//! A copy of a source EPUB with the book's own metadata and cover. The text stays.

use std::io::{Cursor, Read, Write};

use ryn_parse::escape;
use zip::write::SimpleFileOptions;

use crate::plan::BookPlan;

const COVER_ID: &str = "ryn-perf-cover";

pub struct Source {
    bytes: Vec<u8>,
    opf_path: String,
    opf: String,
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!("{name}=\""))? + name.len() + 2;
    let end = tag[at..].find('"')?;
    Some(&tag[at..at + end])
}

/// The byte range of the first start tag of element `local` (with any namespace prefix)
/// from `from` on.
fn start_tag(xml: &str, local: &str, from: usize) -> Option<(usize, usize)> {
    let mut at = from;
    while let Some(open) = xml[at..].find('<').map(|i| at + i) {
        let name_end = xml[open + 1..]
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .map(|i| open + 1 + i)?;
        let name = &xml[open + 1..name_end];
        let bare = name.rsplit(':').next().unwrap_or(name);
        let close = xml[open..].find('>').map(|i| open + i + 1)?;
        if bare == local && !name.starts_with('/') {
            return Some((open, close));
        }
        at = close;
    }
    None
}

/// Removes every element named `name` (with its prefix, for example `dc:title`) whose
/// start tag passes `remove`, from the region `from..to` of `xml`. Returns the new end of
/// the region.
fn strip(
    xml: &mut String,
    name: &str,
    from: usize,
    mut to: usize,
    remove: impl Fn(&str) -> bool,
) -> usize {
    let open_pattern = format!("<{name}");
    let close_pattern = format!("</{name}>");
    let mut at = from;
    while let Some(open) = xml[at..to].find(&open_pattern).map(|i| at + i) {
        let after = xml.as_bytes()[open + open_pattern.len()];
        let Some(tag_end) = xml[open..].find('>').map(|i| open + i + 1) else {
            break;
        };
        if !(after.is_ascii_whitespace() || after == b'>' || after == b'/')
            || !remove(&xml[open..tag_end])
        {
            at = tag_end;
            continue;
        }
        let end = if xml[open..tag_end].ends_with("/>") {
            tag_end
        } else {
            match xml[tag_end..].find(&close_pattern) {
                Some(i) => tag_end + i + close_pattern.len(),
                None => tag_end,
            }
        };
        xml.replace_range(open..end, "");
        to -= end - open;
        at = open;
    }
    to
}

impl Source {
    pub fn read(bytes: Vec<u8>) -> Result<Source, String> {
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).map_err(|e| e.to_string())?;
        let mut container = String::new();
        zip.by_name("META-INF/container.xml")
            .map_err(|e| e.to_string())?
            .read_to_string(&mut container)
            .map_err(|e| e.to_string())?;
        let (open, close) =
            start_tag(&container, "rootfile", 0).ok_or("the container names no package")?;
        let opf_path = attribute(&container[open..close], "full-path")
            .ok_or("the rootfile has no full-path")?
            .to_owned();
        let mut opf = String::new();
        zip.by_name(&opf_path)
            .map_err(|e| e.to_string())?
            .read_to_string(&mut opf)
            .map_err(|e| e.to_string())?;
        drop(zip);
        Ok(Source {
            bytes,
            opf_path,
            opf,
        })
    }

    fn package(&self, book: &BookPlan, index_in_library: &str) -> Result<String, String> {
        let mut opf = self.opf.clone();
        let (package_open, package_close) =
            start_tag(&opf, "package", 0).ok_or("no package element")?;
        let uid = attribute(&opf[package_open..package_close], "unique-identifier")
            .unwrap_or("uid")
            .to_owned();
        let (_, meta_open_end) = start_tag(&opf, "metadata", 0).ok_or("no metadata element")?;
        let mut end = {
            // The end tag, with any prefix: `</metadata>` or `</opf:metadata>`.
            let mut at = meta_open_end;
            loop {
                let name = opf[at..].find("metadata>").ok_or("no metadata end")? + at;
                let open = opf[..name].rfind('<').ok_or("no metadata end")?;
                if opf[open..].starts_with("</") {
                    break open;
                }
                at = name + "metadata>".len();
            }
        };
        for name in [
            "dc:title",
            "dc:creator",
            "dc:language",
            "dc:identifier",
            "dc:date",
        ] {
            end = strip(&mut opf, name, meta_open_end, end, |_| true);
        }
        strip(&mut opf, "meta", meta_open_end, end, |tag| {
            attribute(tag, "name").is_some_and(|n| n.starts_with("calibre:series"))
                || attribute(tag, "property") == Some("belongs-to-collection")
        });
        let mut metadata = format!(
            "\n<meta name=\"cover\" content=\"{COVER_ID}\"/>\n<dc:identifier id=\"{uid}\">urn:readwyn-perf:{index_in_library}</dc:identifier>\n<dc:title>{}</dc:title>\n",
            escape::quoted(&book.title)
        );
        for author in &book.authors {
            metadata.push_str(&format!(
                "<dc:creator>{}</dc:creator>\n",
                escape::quoted(author)
            ));
        }
        metadata.push_str(&format!(
            "<dc:language>{}</dc:language>\n<dc:date>{}</dc:date>\n",
            book.language, book.pubdate
        ));
        if let Some((name, index)) = &book.series {
            metadata.push_str(&format!(
                "<meta name=\"calibre:series\" content=\"{}\"/>\n<meta name=\"calibre:series_index\" content=\"{index}\"/>\n",
                escape::quoted(name)
            ));
        }
        opf.insert_str(meta_open_end, &metadata);
        let (_, manifest_open_end) = start_tag(&opf, "manifest", 0).ok_or("no manifest element")?;
        opf.insert_str(
            manifest_open_end,
            &format!(
                "\n<item id=\"{COVER_ID}\" href=\"{COVER_ID}.jpg\" media-type=\"image/jpeg\"/>"
            ),
        );
        Ok(opf)
    }

    /// The EPUB of `book`: the source's files, its package document with the book's
    /// metadata, and the cover JPEG.
    pub fn copy(
        &self,
        book: &BookPlan,
        index_in_library: &str,
        cover: &[u8],
    ) -> Result<Vec<u8>, String> {
        let opf = self.package(book, index_in_library)?;
        let folder = match self.opf_path.rfind('/') {
            Some(i) => &self.opf_path[..=i],
            None => "",
        };
        let mut zip = zip::ZipArchive::new(Cursor::new(&self.bytes)).map_err(|e| e.to_string())?;
        let mut out = zip::ZipWriter::new(Cursor::new(Vec::with_capacity(
            self.bytes.len() + cover.len() + 4096,
        )));
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let deflated = SimpleFileOptions::default();
        out.start_file("mimetype", stored)
            .map_err(|e| e.to_string())?;
        out.write_all(b"application/epub+zip")
            .map_err(|e| e.to_string())?;
        for i in 0..zip.len() {
            let file = zip.by_index_raw(i).map_err(|e| e.to_string())?;
            let name = file.name().to_owned();
            if name == "mimetype" || name == self.opf_path {
                continue;
            }
            out.raw_copy_file(file).map_err(|e| e.to_string())?;
        }
        out.start_file(self.opf_path.as_str(), deflated)
            .map_err(|e| e.to_string())?;
        out.write_all(opf.as_bytes()).map_err(|e| e.to_string())?;
        out.start_file(format!("{folder}{COVER_ID}.jpg"), stored)
            .map_err(|e| e.to_string())?;
        out.write_all(cover).map_err(|e| e.to_string())?;
        Ok(out.finish().map_err(|e| e.to_string())?.into_inner())
    }
}

#[cfg(test)]
#[path = "epub_tests.rs"]
mod tests;
