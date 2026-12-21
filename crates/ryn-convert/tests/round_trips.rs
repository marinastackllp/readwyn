//! `docs/conversion/ebook.md` sections 3.3 and 4.3: the round trips. Each of the 10
//! source EPUBs goes through each writer of a row; Readwyn converts the writer's file
//! back to EPUB 3.
//!
//! Each run gets the checks of section 4.1 against the writer's file. Then the converted
//! EPUB 3 is compared with the source EPUB:
//!
//! - The canonical text is equal, except for the known exceptions in [`EXCEPTIONS`].
//! - Each table-of-contents entry and each link points to the same target. Positions can
//!   move when a known exception changes the text, so an entry or a link is found by the
//!   text at it and at its target (40 characters each).
//! - Each image is the same image: byte-identical, or, if the writer re-encoded it, the
//!   same picture (compared on a 32 × 32 grey grid).
//! - What the converted EPUB 3 lacks, the writer's file lacks too: it is the writer's
//!   loss, not Readwyn's.

mod support;

use std::collections::HashMap;

use ryn_convert::inspect::Inspection;
use support::writers::{Output, Writer};
use support::{Entry, assert_runs, check_run, parallel, source_epubs};
use unicode_normalization::UnicodeNormalization;

/// A change that a writer makes to the text. Each one is the writer's, not Readwyn's: the
/// writer's own file has it (the checks of section 4.1 show that the converted EPUB 3 has
/// the writer file's text exactly).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Exception {
    /// calibre adds a page "Table of Contents" with the entries of the table of contents
    /// at the end of the book (MOBI 6, AZW3, and combo files).
    CalibreTocPage,
    /// calibre's MOBI 6 output has no CSS: it writes text in small capitals or with
    /// `text-transform` in upper case, so the case of letters changes.
    CalibreMobi6Case,
    /// calibre's MOBI 6 output writes text in composed Unicode form (NFC), for example
    /// Tamil `ெ` + `ௗ` as `ௌ`.
    CalibreMobi6Nfc,
}

const EXCEPTIONS: [(Writer, Output, &[Exception]); 7] = [
    (
        Writer::Calibre,
        Output::Mobi6,
        &[
            Exception::CalibreTocPage,
            Exception::CalibreMobi6Case,
            Exception::CalibreMobi6Nfc,
        ],
    ),
    (Writer::Calibre, Output::Azw3, &[Exception::CalibreTocPage]),
    (Writer::Calibre, Output::Combo, &[Exception::CalibreTocPage]),
    (Writer::Kindling, Output::Mobi6, &[]),
    (Writer::Kindling, Output::Azw3, &[]),
    (Writer::Kindling, Output::Combo, &[]),
    (Writer::Leotaku, Output::Azw3, &[]),
];

fn exceptions(writer: Writer, output: Output) -> &'static [Exception] {
    EXCEPTIONS
        .iter()
        .find(|(w, o, _)| *w == writer && *o == output)
        .map(|(_, _, e)| *e)
        .unwrap_or(&[])
}

fn normal(text: &str, exceptions: &[Exception]) -> String {
    let mut t = text.to_owned();
    if exceptions.contains(&Exception::CalibreMobi6Nfc) {
        t = t.nfc().collect();
    }
    if exceptions.contains(&Exception::CalibreMobi6Case) {
        t = t.to_lowercase();
    }
    t
}

fn without_toc_page<'a>(source: &str, converted: &'a str) -> &'a str {
    if converted.len() > source.len()
        && let Some(at) = converted.rfind(" Table of Contents")
        && at + 1 >= source.len().min(converted.len()) / 2
    {
        return &converted[..at];
    }
    converted
}

fn compare_text(source: &str, converted: &str, exceptions: &[Exception]) -> Option<String> {
    let mut converted = converted;
    if exceptions.contains(&Exception::CalibreTocPage) {
        converted = without_toc_page(source, converted);
    }
    support::difference(&normal(source, exceptions), &normal(converted, exceptions))
}

fn at(chars: &[char], position: usize) -> String {
    chars[position.min(chars.len())..(position + 40).min(chars.len())]
        .iter()
        .collect()
}

/// Links as `(text at the link, text at the target)`, as a multiset.
fn link_keys(book: &Inspection, exceptions: &[Exception]) -> HashMap<(String, String), usize> {
    let chars: Vec<char> = book.text.chars().collect();
    let mut out = HashMap::new();
    for &(from, to) in &book.links {
        let key = (
            normal(&at(&chars, from), exceptions),
            normal(&at(&chars, to), exceptions),
        );
        *out.entry(key).or_insert(0) += 1;
    }
    out
}

/// Table-of-contents entries as `(label, text at the target)`.
fn toc_keys(book: &Inspection, exceptions: &[Exception]) -> HashMap<(String, String), usize> {
    let chars: Vec<char> = book.text.chars().collect();
    let mut out = HashMap::new();
    for (label, to) in &book.toc {
        let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
        let key = (
            normal(&label, exceptions),
            normal(&at(&chars, *to), exceptions),
        );
        *out.entry(key).or_insert(0) += 1;
    }
    out
}

fn missing(
    a: &HashMap<(String, String), usize>,
    b: &HashMap<(String, String), usize>,
) -> Vec<(String, String)> {
    a.iter()
        .filter(|(k, n)| b.get(*k).copied().unwrap_or(0) < **n)
        .map(|(k, _)| k.clone())
        .collect()
}

/// A picture as a 32 × 32 grid of grey values, on a white background.
fn grid(bytes: &[u8]) -> Option<Vec<f32>> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let mut out = Vec::with_capacity(1024);
    for gy in 0..32 {
        for gx in 0..32 {
            let (x0, x1) = (gx * w / 32, ((gx + 1) * w / 32).max(gx * w / 32 + 1).min(w));
            let (y0, y1) = (gy * h / 32, ((gy + 1) * h / 32).max(gy * h / 32 + 1).min(h));
            let mut sum = 0f32;
            let mut n = 0f32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = image.get_pixel(x, y).0;
                    let alpha = p[3] as f32 / 255.0;
                    let grey =
                        (p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) / 255.0;
                    sum += grey * alpha + (1.0 - alpha);
                    n += 1.0;
                }
            }
            out.push(sum / n.max(1.0));
        }
    }
    Some(out)
}

fn same_picture(a: &[u8], b: &[u8]) -> bool {
    match (grid(a), grid(b)) {
        (Some(x), Some(y)) => {
            let d: f32 = x.iter().zip(&y).map(|(p, q)| (p - q).abs()).sum::<f32>() / 1024.0;
            d < 0.04
        }
        _ => false,
    }
}

/// The source images that `book` does not have, byte-identical or as the same picture.
fn missing_images(source: &Inspection, book: &Inspection) -> (Vec<usize>, usize) {
    let mut pool: Vec<&Vec<u8>> = book.images.iter().collect();
    let mut lost = Vec::new();
    let mut visual = 0;
    for (i, image) in source.images.iter().enumerate() {
        if let Some(k) = pool.iter().position(|p| *p == image) {
            pool.remove(k);
        } else if let Some(k) = pool.iter().position(|p| same_picture(image, p)) {
            pool.remove(k);
            visual += 1;
        } else {
            lost.push(i);
        }
    }
    (lost, visual)
}

/// One round-trip run: the checks of section 4.1 and the comparison of section 4.3.
fn round_trip(source: &Entry, writer: Writer, output: Output) -> support::Run {
    let name = format!("{} via {} {output:?}", source.file, writer.name());
    let written = match writer.write(output, &source.path()) {
        Ok(path) => path,
        Err(e) => {
            return support::Run {
                name,
                epub: None,
                failures: vec![format!("the writer fails: {e}")],
                converted: None,
            };
        }
    };
    let bytes = std::fs::read(&written).unwrap();
    let mut run = check_run(&name, &written, &bytes);
    let Some(converted) = run.converted.clone() else {
        return run;
    };
    let exceptions = exceptions(writer, output);
    let source_book = ryn_convert::inspect::epub(&source.path()).unwrap();
    let writer_book = ryn_convert::inspect::original(&bytes).unwrap();
    if let Some(d) = compare_text(&source_book.text, &converted.text, exceptions) {
        run.failures
            .push(format!("the canonical text differs from the source {d}"));
    }
    // Links and entries: what the converted EPUB lacks, the writer's file lacks too.
    let (sl, cl, wl) = (
        link_keys(&source_book, exceptions),
        link_keys(&converted, exceptions),
        link_keys(&writer_book, exceptions),
    );
    let lost: Vec<_> = missing(&sl, &cl)
        .into_iter()
        .filter(|k| wl.get(k).copied().unwrap_or(0) >= sl[k])
        .collect();
    if !lost.is_empty() {
        run.failures.push(format!(
            "{} links that the writer kept are not in the converted EPUB, for example {:?}",
            lost.len(),
            &lost[..lost.len().min(2)]
        ));
    }
    let (st, ct, wt) = (
        toc_keys(&source_book, exceptions),
        toc_keys(&converted, exceptions),
        toc_keys(&writer_book, exceptions),
    );
    let lost: Vec<_> = missing(&st, &ct)
        .into_iter()
        .filter(|k| wt.get(k).copied().unwrap_or(0) >= st[k])
        .collect();
    if !lost.is_empty() {
        run.failures.push(format!(
            "{} table-of-contents entries that the writer kept are not in the converted EPUB, for example {:?}",
            lost.len(),
            &lost[..lost.len().min(2)]
        ));
    }
    let (lost_converted, _) = missing_images(&source_book, &converted);
    let (lost_writer, _) = missing_images(&source_book, &writer_book);
    let readwyn_lost: Vec<usize> = lost_converted
        .iter()
        .filter(|i| !lost_writer.contains(i))
        .copied()
        .collect();
    if !readwyn_lost.is_empty() {
        run.failures.push(format!(
            "{} images that the writer kept are not in the converted EPUB",
            readwyn_lost.len()
        ));
    }
    run
}

fn row(writers: &[(Writer, Output)]) {
    let Some(sources) = source_epubs() else {
        return;
    };
    assert_eq!(
        sources.len(),
        10,
        "rows 17, 18, and 19 use the same 10 source EPUBs"
    );
    let jobs: Vec<(Entry, Writer, Output)> = sources
        .iter()
        .flat_map(|s| writers.iter().map(move |(w, o)| (s.clone(), *w, *o)))
        .collect();
    let runs = parallel(&jobs, |(s, w, o)| round_trip(s, *w, *o));
    assert_runs(&runs);
}

#[test]
fn the_source_epubs_are_a_mix_of_epub_2_and_epub_3_with_tamil() {
    let Some(sources) = source_epubs() else {
        return;
    };
    let kinds: Vec<ryn_convert::SourceKind> = sources
        .iter()
        .map(|s| ryn_convert::classify(&s.bytes()).unwrap())
        .collect();
    assert!(kinds.contains(&ryn_convert::SourceKind::Epub3));
    assert!(
        kinds
            .iter()
            .any(|k| matches!(k, ryn_convert::SourceKind::Epub2(_)))
    );
    let tamil = sources.iter().any(|s| {
        ryn_formats::read_metadata(&s.path(), ryn_api::Format::Epub)
            .unwrap()
            .languages
            .iter()
            .any(|l| l.starts_with("ta"))
    });
    assert!(tamil, "at least one source EPUB is in Tamil");
}

#[test]
fn row_17_epub_to_mobi6_to_epub3() {
    row(&[
        (Writer::Calibre, Output::Mobi6),
        (Writer::Kindling, Output::Mobi6),
    ]);
}

#[test]
fn row_18_epub_to_azw3_to_epub3() {
    row(&[
        (Writer::Calibre, Output::Azw3),
        (Writer::Kindling, Output::Azw3),
        (Writer::Leotaku, Output::Azw3),
    ]);
}

#[test]
fn row_19_epub_to_combo_to_epub3() {
    row(&[
        (Writer::Calibre, Output::Combo),
        (Writer::Kindling, Output::Combo),
    ]);
}

#[test]
fn the_known_exceptions_are_found_by_their_rules() {
    let e = exceptions(Writer::Calibre, Output::Mobi6);
    assert_eq!(
        compare_text(
            "Enter Bertram, the End.",
            "Enter BERTRAM, the End. Table of Contents Act I",
            e
        ),
        None
    );
    assert!(compare_text("Enter Bertram", "Enter Bertrand", e).is_some());
    // Kindling has no exception: a case change is a failure.
    assert!(
        compare_text(
            "Enter Bertram",
            "Enter BERTRAM",
            exceptions(Writer::Kindling, Output::Mobi6)
        )
        .is_some()
    );
}
