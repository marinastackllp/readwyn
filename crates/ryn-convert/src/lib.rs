//! Converts books in older formats to EPUB 3: PalmDOC, MOBI 1 to 6, AZW3 (KF8), combo
//! files, OEB 1.x packages, and EPUB 2. The original file stays as it is; the converter
//! writes a new EPUB 3 with the same canonical text (`ryn_formats::CANONICAL_RULES`).
//! It also converts PDF to EPUB 3: it reflows the text of the pages (see [`pdf`]); the
//! guarantees of the other formats do not apply to PDF.
//! It also writes MOBI 6 from an EPUB for Kindle e-readers ([`epub_to_mobi6`]), with the
//! same canonical text in each section.
//! This crate has no UI dependency and no storage dependency.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::Path;

mod book;
mod css;
mod device_text;
mod epub_out;
mod html;
mod huff;
mod indx;
pub mod inspect;
mod kf8;
mod mobi;
mod mobi6;
mod mobi_out;
pub mod omnibus;
mod opf;
mod palmdoc;
mod parallel;
mod pdb;
pub mod pdf;
mod split;
mod xml;

pub use device_text::{MobiText, mobi_facts, mobi_text};
pub use mobi_out::{MobiMeta, MobiOutput, MobiSection, epub_bytes_to_mobi6, epub_to_mobi6};
pub use split::split_combo;

pub use epub_out::MODIFIED;

/// The version of the converter. Each conversion record holds it, also the record of a
/// failed conversion or of a file that needed no conversion; raise it when the output of
/// the same file changes. A record of an older version without a converted EPUB 3 (the
/// conversion failed, or that version needed no conversion) converts again
/// (`ryn_store::Cache::files_to_convert`). A file with a converted EPUB 3 does not convert
/// again: it keeps the output of the version that converted it. Version 3 adds PDF: a PDF
/// that version 2 recorded as needing no conversion converts again. Version 4 keeps the
/// attributes that hide text (`hidden`, `aria-hidden`) and the attribute `open` of a
/// `details`.
pub const CONVERTER_VERSION: u32 = 4;

/// The stack of the conversion thread. Tag soup can nest unclosed elements very deep.
const STACK: usize = 512 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ConvertError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("corrupt file: {0}")]
    Corrupt(String),
    #[error("the file has DRM")]
    Drm,
    #[error("unsupported: {0}")]
    Unsupported(String),
}

impl ConvertError {
    pub(crate) fn corrupt(message: impl Into<String>) -> ConvertError {
        ConvertError::Corrupt(message.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    PalmDoc,
    /// A Mobipocket book; the file-version field of the MOBI header (1 to 6).
    Mobi(u32),
    /// A standalone KF8 book.
    Azw3,
    /// A MOBI 6 book and a KF8 book in one file.
    Combo,
    /// An OEB package; the version from the DOCTYPE of the package file.
    Oeb(String),
    /// An EPUB 2 book; the version that the package file states.
    Epub2(String),
    Epub3,
    Pdf,
}

impl SourceKind {
    pub fn needs_conversion(&self) -> bool {
        !matches!(self, SourceKind::Epub3)
    }
}

#[derive(Debug, Clone)]
pub struct Conversion {
    pub kind: SourceKind,
    pub epub: Vec<u8>,
    /// What the converter could not keep, for example the KF8 part of a combo file that
    /// failed, so the MOBI 6 part was used, or the text of an EPUB 2 or OEB document after a
    /// limit. The core keeps the notes with the converted EPUB 3, and Library health shows a
    /// book with notes as converted in part.
    pub notes: Vec<ryn_api::conversion::ConversionNote>,
}

pub fn classify(bytes: &[u8]) -> Result<SourceKind, ConvertError> {
    // A ZIP file with a package file is an EPUB or OEB package, also when the name of its
    // first entry puts `BOOKMOBI` at offset 60, where a Palm database has its type
    // (docs/security.md). A Palm book whose header holds a ZIP header is no such package.
    if bytes.starts_with(b"PK\x03\x04")
        && let Some((kind, version)) = opf::classify(bytes)
    {
        return Ok(match kind {
            opf::Kind::Oeb => SourceKind::Oeb(version),
            opf::Kind::Epub2 if version.starts_with('3') => SourceKind::Epub3,
            opf::Kind::Epub2 => SourceKind::Epub2(version),
        });
    }
    // A PDF whose first comment puts `BOOKMOBI` at offset 60 has no Palm record list: it
    // is a PDF (`ryn_formats::pdf::has_false_palm_type`).
    if ryn_formats::palm::is_book(bytes)
        && !ryn_formats::pdf::has_false_palm_type(bytes, bytes.len() as u64)
    {
        let pdb = pdb::Pdb::parse(bytes)?;
        let section = mobi::Section::new(&pdb, 0, pdb.record_count())?;
        // The file-version field alone does not make a KF8 book: a KF8 book has a skeleton
        // index. A header that claims version 8 or more without one is read by what it
        // holds, a Mobipocket book of the newest version, 6 (docs/security.md).
        return Ok(match section.header.mobi.as_ref() {
            None => SourceKind::PalmDoc,
            Some(_) if pdb.boundary().is_some() => SourceKind::Combo,
            Some(m) if m.version >= 8 && m.skeleton_index != mobi::NO_INDEX => SourceKind::Azw3,
            Some(m) if m.version >= 8 => SourceKind::Mobi(6),
            Some(m) => SourceKind::Mobi(m.version),
        });
    }
    if pdf::is_pdf(bytes) {
        return Ok(SourceKind::Pdf);
    }
    Err(ConvertError::Unsupported(
        // Not UI text: a detail of the converter, for developers.
        "not a PalmDOC, MOBI, AZW3, OEB, EPUB, or PDF file".into(),
    ))
}

/// A text dump of the headers and indexes of a MOBI file, for debugging.
pub fn dump(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let Ok(pdb) = pdb::Pdb::parse(bytes) else {
        // Not UI text: the text of the inspection of a file, for developers.
        return "not a Palm database\n".into();
    };
    let boundary = pdb.boundary();
    let mut sections = vec![(0, boundary.unwrap_or(pdb.record_count()))];
    if let Some(b) = boundary {
        sections.push((b + 1, pdb.record_count()));
    }
    for (base, end) in sections {
        let Ok(section) = mobi::Section::new(&pdb, base, end) else {
            continue;
        };
        let _ = writeln!(
            out,
            // Not UI text: the text of the inspection of a file, for developers.
            "== section at record {base}: {:#?}",
            section.header.mobi
        );
        for (k, v) in &section.header.exth {
            let _ = writeln!(
                out,
                // Not UI text: the text of the inspection of a file, for developers.
                "EXTH {k}: {:?}",
                String::from_utf8_lossy(&v[..v.len().min(80)])
            );
        }
        if let Some(m) = &section.header.mobi {
            for (name, index) in [
                ("ncx", m.ncx_index),
                ("skeleton", m.skeleton_index),
                ("fragment", m.fragment_index),
                ("guide", m.guide_index),
            ] {
                if index == mobi::NO_INDEX {
                    continue;
                }
                match indx::Index::read(&section, index) {
                    Ok(ix) => {
                        let _ = writeln!(out, "-- {name} index: {} entries", ix.entries.len());
                        for e in ix.entries.iter().take(40) {
                            let label = e
                                .tag(3)
                                .and_then(|o| ix.cncx(o))
                                .map(|b| String::from_utf8_lossy(b).into_owned());
                            let _ = writeln!(out, "  {:?} {:?} {:?}", e.name_text(), e.tags, label);
                        }
                    }
                    Err(err) => {
                        let _ = writeln!(out, "-- {name} index: {err}");
                    }
                }
            }
        }
    }
    for i in 0..pdb.record_count() {
        let r = pdb.record(i).unwrap_or_default();
        let head: String = r
            .iter()
            .take(4)
            .map(|&b| if b.is_ascii_graphic() { b as char } else { '.' })
            .collect();
        if i < 3 || !head.chars().all(|c| c == '.') && i > 0 {
            // Not UI text: the text of the inspection of a file, for developers.
            let _ = writeln!(out, "record {i}: {} bytes {head}", r.len());
        }
    }
    out
}

pub fn convert(bytes: &[u8]) -> Result<Conversion, ConvertError> {
    let bytes = bytes.to_vec();
    std::thread::Builder::new()
        .name("ryn-convert".into())
        .stack_size(STACK)
        .spawn(move || convert_here(&bytes))
        .map_err(ConvertError::Io)?
        .join()
        // Not UI text: a detail of the converter, for developers.
        .unwrap_or_else(|_| Err(ConvertError::corrupt("the converter failed on this file")))
}

pub fn convert_file(path: &Path) -> Result<Conversion, ConvertError> {
    convert(&std::fs::read(path)?)
}

fn convert_here(bytes: &[u8]) -> Result<Conversion, ConvertError> {
    let kind = classify(bytes)?;
    let mut notes = Vec::new();
    let package = match &kind {
        SourceKind::Epub2(_) => Some(opf::convert_noting(bytes, opf::Kind::Epub2, &mut notes)?),
        SourceKind::Oeb(_) => Some(opf::convert_noting(bytes, opf::Kind::Oeb, &mut notes)?),
        SourceKind::Epub3 => {
            return Err(ConvertError::Unsupported(
                // Not UI text: a detail of the converter, for developers.
                "an EPUB 3 book needs no conversion".into(),
            ));
        }
        _ => None,
    };
    if kind == SourceKind::Pdf {
        let converted = pdf::convert(bytes)?;
        return Ok(Conversion {
            kind,
            epub: converted.book.into_package().write()?,
            notes: converted.notes,
        });
    }
    if let Some(package) = package {
        return Ok(Conversion {
            kind,
            epub: package.write()?,
            notes,
        });
    }
    let book = match &kind {
        SourceKind::PalmDoc => {
            let pdb = pdb::Pdb::parse(bytes)?;
            let section = mobi::Section::new(&pdb, 0, pdb.record_count())?;
            palmdoc::convert(&section, bytes)?
        }
        SourceKind::Mobi(_) => {
            let pdb = pdb::Pdb::parse(bytes)?;
            let section = mobi::Section::new(&pdb, 0, pdb.record_count())?;
            mobi6::convert(&section, bytes)?
        }
        SourceKind::Azw3 => {
            let pdb = pdb::Pdb::parse(bytes)?;
            let section = mobi::Section::new(&pdb, 0, pdb.record_count())?;
            kf8::convert(&section, bytes)?
        }
        SourceKind::Combo => {
            let pdb = pdb::Pdb::parse(bytes)?;
            let boundary = pdb
                .boundary()
                // Not UI text: a detail of the converter, for developers.
                .ok_or_else(|| ConvertError::corrupt("a combo file has no boundary record"))?;
            let kf8 = mobi::Section::new(&pdb, boundary + 1, pdb.record_count())
                .and_then(|section| kf8::convert(&section, bytes));
            match kf8 {
                Ok(book) => book,
                Err(error) => {
                    // Not UI text: a note of the log for developers.
                    log::warn!("the KF8 part failed ({error}); the MOBI 6 part was used");
                    notes.push(ryn_api::conversion::ConversionNote::Kf8PartLeftOut);
                    let section = mobi::Section::new(&pdb, 0, boundary)?;
                    mobi6::convert(&section, bytes)?
                }
            }
        }
        other => {
            return Err(ConvertError::Unsupported(format!(
                // Not UI text: a detail of the converter, for developers.
                "{other:?} is not supported yet"
            )));
        }
    };
    Ok(Conversion {
        kind,
        epub: book.into_package().write()?,
        notes,
    })
}

// fuzz_api start
/// The parsers that the fuzz targets of `fuzz/` call (`docs/fuzzing.md`, "Fuzzing"). Not an API.
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::css::clean as css_clean;
    pub use crate::css::clean_with as css_clean_with;
    pub use crate::css::urls as css_urls;
    pub use crate::huff::Huff;
    pub use crate::indx::Index;
    pub use crate::kf8::base32 as kf8_base32;
    pub use crate::kf8::decode_font as kf8_decode_font;
    pub use crate::kf8::parts_for_inspection as kf8_parts_for_inspection;
    pub use crate::kf8::resource_files as kf8_resource_files;
    pub use crate::mobi::Header as MobiRecord0Header;
    pub use crate::mobi::Section as MobiSection;
    pub use crate::mobi::Section;
    pub use crate::mobi6::filepos_targets as mobi_filepos_targets;
    pub use crate::mobi6::insert_anchors as mobi_insert_anchors;
    pub use crate::mobi6::read_ncx as mobi_read_ncx;
    pub use crate::opf::Kind as OpfKind;
    pub use crate::opf::classify as opf_classify;
    pub use crate::opf::convert as opf_convert;
    pub use crate::opf::oeb_version as opf_oeb_version;
    pub use crate::pdb::Pdb as MobiPdb;
    pub use crate::pdb::Pdb;
    pub use crate::pdf::flow::blocks as pdf_blocks;
    pub use crate::pdf::flow::body_size as pdf_body_size;
    pub use crate::pdf::flow::dictionary as pdf_dictionary;
    pub use crate::pdf::flow::remove_furniture as pdf_remove_furniture;
    pub use crate::pdf::flow::runs as pdf_runs;
    pub use crate::pdf::layout::page_lines as pdf_page_lines;
    pub use crate::pdf::png::encode as pdf_png_encode;
    pub use crate::pdf::png::encode_indexed as pdf_png_encode_indexed;
    pub use crate::xml::parse as css_xml_parse;
}
// fuzz_api end

#[cfg(test)]
#[path = "lib_classify_by_structure_tests.rs"]
mod lib_classify_by_structure_tests;

#[cfg(test)]
#[path = "lib_pdf_with_palm_type_tests.rs"]
mod lib_pdf_with_palm_type_tests;
