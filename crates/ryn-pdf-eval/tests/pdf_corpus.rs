//! The PDF corpus against the calibre baseline.
//!
//! The test converts each PDF of `corpus/pdf/manifest.json` twice and measures the
//! output against the reference edition (`ryn-pdf-eval`). It checks:
//!
//! - Over the corpus, the total word error rate is at most the baseline's.
//! - The mean paragraph-break F1, heading recall, TOC coverage, and image coverage are
//!   each at least the baseline's.
//! - For each book, the word error rate is at most 0.5 percentage points above the
//!   baseline's, and on at least 45 books it is at most the baseline's.
//! - `epubcheck` reports no errors.
//! - The two conversions give the same bytes.
//! - The Readwyn reader opens the converted EPUB 3 and lays out each chapter.
//!
//! The baseline is `corpus/pdf/baseline.json`, which `tools/pdf-baseline` makes with
//! calibre. The test does not need calibre. The corpus is in the private files
//! (`ryn_test_rules::private`).
//!
//! The test is in `ryn-pdf-eval`, not in `ryn-convert`, because `ryn-pdf-eval` depends on
//! `ryn-convert` (`north-star.md`, rule 3). It uses the shared code of the corpus tests of
//! `ryn-convert`.

#[path = "../../ryn-convert/tests/support/mod.rs"]
mod support;

use std::path::PathBuf;

use support::{epubcheck, parallel, sha256, write_atomic};

/// A book may be this much above the baseline's word error rate.
const WER_MARGIN: f64 = 0.005;
/// The number of books that must be at or below the baseline's word error rate.
const AT_OR_BELOW: usize = 45;

struct Book {
    number: u64,
    pdf: PathBuf,
    epub: PathBuf,
    baseline: ryn_pdf_eval::Measures,
}

/// The books of the PDF corpus, or `None` after a skip (`support::corpus`).
fn books() -> Option<Vec<Book>> {
    let corpus = support::corpus()?.join("pdf");
    let read = |name: &str| -> serde_json::Value {
        let path = corpus.join(name);
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&text).expect("JSON")
    };
    let manifest = read("manifest.json");
    let baseline = read("baseline.json");
    let baselines: Vec<&serde_json::Value> = baseline["books"]
        .as_array()
        .expect("books")
        .iter()
        .collect();
    let entries = manifest.as_array().expect("a JSON array").iter();
    let books = entries
        .map(|entry| {
            let number = entry["number"].as_u64().expect("number");
            let base = baselines
                .iter()
                .find(|b| b["number"].as_u64() == Some(number))
                .unwrap_or_else(|| panic!("no baseline for {number}: run tools/pdf-baseline"));
            Book {
                number,
                pdf: corpus.join(entry["pdf"].as_str().expect("pdf")),
                epub: corpus.join(entry["epub"].as_str().expect("epub")),
                baseline: serde_json::from_value(base["measures"].clone()).expect("measures"),
            }
        })
        .collect();
    Some(books)
}

struct Outcome {
    number: u64,
    measures: ryn_pdf_eval::Measures,
    baseline: ryn_pdf_eval::Measures,
    epubcheck: Vec<String>,
    deterministic: bool,
    reader: Vec<String>,
}

fn mean(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let values: Vec<f64> = values.flatten().collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

#[test]
fn pdf_conversions_match_or_beat_the_calibre_baseline() {
    let Some(books) = books() else {
        return;
    };
    assert!(!books.is_empty(), "the PDF corpus is empty");
    let outcomes = parallel(&books, |book| {
        let pdf = std::fs::read(&book.pdf).expect("the PDF");
        let first =
            ryn_convert::convert(&pdf).unwrap_or_else(|e| panic!("{}: {e}", book.pdf.display()));
        let second = ryn_convert::convert(&pdf).expect("the second conversion");
        let path = support::cache().join(format!("pdf-{}.epub", sha256(&first.epub)));
        write_atomic(&path, &first.epub);
        let reference = std::fs::read(&book.epub).expect("the reference edition");
        let measures = ryn_pdf_eval::measure(&pdf, &reference, &first.epub)
            .unwrap_or_else(|e| panic!("{}: {e}", book.number));
        Outcome {
            number: book.number,
            measures,
            baseline: book.baseline.clone(),
            epubcheck: epubcheck(&path),
            deterministic: first.epub == second.epub,
            reader: support::opens_in_the_reader(&path),
        }
    });

    let mut failures = Vec::new();
    // The total word error rate.
    let words: usize = outcomes.iter().map(|o| o.measures.reference_words).sum();
    let ours: usize = outcomes.iter().map(|o| o.measures.word_errors).sum();
    let theirs: usize = outcomes.iter().map(|o| o.baseline.word_errors).sum();
    eprintln!(
        "total word error rate: Readwyn {:.4}, baseline {:.4}",
        ours as f64 / words as f64,
        theirs as f64 / words as f64
    );
    if ours > theirs {
        failures.push(format!("total word errors {ours} > baseline {theirs}"));
    }
    // The means, over the books that have each measure in both.
    type Get = fn(&ryn_pdf_eval::Measures) -> Option<f64>;
    let measures: [(&str, Get); 4] = [
        ("paragraph-break F1", |m| Some(m.paragraph_f1)),
        ("heading recall", |m| m.heading_recall),
        ("TOC coverage", |m| m.toc_coverage),
        ("image coverage", |m| m.image_coverage),
    ];
    for (name, get) in measures {
        let both: Vec<&Outcome> = outcomes
            .iter()
            .filter(|o| get(&o.measures).is_some() && get(&o.baseline).is_some())
            .collect();
        let (a, b) = (
            mean(both.iter().map(|o| get(&o.measures))),
            mean(both.iter().map(|o| get(&o.baseline))),
        );
        eprintln!(
            "mean {name}: Readwyn {a:?}, baseline {b:?} ({} books)",
            both.len()
        );
        if let (Some(a), Some(b)) = (a, b)
            && a < b
        {
            failures.push(format!("mean {name} {a:.4} < baseline {b:.4}"));
        }
    }
    // The word error rate of each book.
    let mut at_or_below = 0;
    for o in &outcomes {
        let (a, b) = (o.measures.word_error_rate, o.baseline.word_error_rate);
        if a <= b {
            at_or_below += 1;
        }
        if a > b + WER_MARGIN {
            failures.push(format!(
                "book {}: word error rate {a:.4} > baseline {b:.4} + 0.005",
                o.number
            ));
        }
    }
    eprintln!(
        "books at or below the baseline word error rate: {at_or_below} of {}",
        outcomes.len()
    );
    if at_or_below < AT_OR_BELOW.min(outcomes.len()) {
        failures.push(format!(
            "only {at_or_below} books at or below the baseline word error rate"
        ));
    }
    // `epubcheck`, the two conversions, and the reader, for each book.
    for o in &outcomes {
        if !o.epubcheck.is_empty() {
            failures.push(format!(
                "book {}: epubcheck: {}",
                o.number,
                o.epubcheck.join("; ")
            ));
        }
        if !o.deterministic {
            failures.push(format!("book {}: two conversions differ", o.number));
        }
        if !o.reader.is_empty() {
            failures.push(format!("book {}: {}", o.number, o.reader.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_corpus_has_fifty_pdfs_with_reference_editions() {
    let Some(books) = books() else {
        return;
    };
    assert_eq!(books.len(), 50);
    for book in &books {
        assert!(book.pdf.exists(), "{}", book.pdf.display());
        assert!(book.epub.exists(), "{}", book.epub.display());
    }
}
