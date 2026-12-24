use std::path::Path;
use std::process::{Command, Output};

use ryn_fixtures::books::{BookSpec, epub, pdf};
use serde_json::json;

const GOOD: u64 = 11;
const OTHER: u64 = 22;

fn write_book(corpus: &Path, number: u64) {
    let mut spec = BookSpec::new("The Lantern Shore", "Ada Brook");
    spec.chapters = vec![vec!["The lamp burned at the end of the pier.".to_owned()]];
    std::fs::write(corpus.join(format!("{number}.pdf")), pdf(&spec)).unwrap();
    std::fs::write(corpus.join(format!("{number}.epub")), epub(&spec)).unwrap();
}

fn write_lists(corpus: &Path, with_baseline: &[u64]) {
    let manifest = [GOOD, OTHER].map(|number| {
        json!({
            "number": number,
            "title": "The Lantern Shore",
            "pdf": format!("{number}.pdf"),
            "epub": format!("{number}.epub"),
        })
    });
    let books: Vec<_> = with_baseline
        .iter()
        .map(|number| {
            json!({
                "number": number,
                "engine": "heuristic",
                "seconds": 3600.0,
                "measures": ryn_pdf_eval::Measures {
                    reference_words: 9,
                    word_errors: 9,
                    word_error_rate: 1.0,
                    paragraph_f1: 0.0,
                    heading_recall: None,
                    toc_coverage: None,
                    image_coverage: None,
                    headings: 0,
                    toc_entries: 0,
                    images: 0,
                },
            })
        })
        .collect();
    std::fs::write(corpus.join("manifest.json"), json!(manifest).to_string()).unwrap();
    std::fs::write(
        corpus.join("baseline.json"),
        json!({ "books": books }).to_string(),
    )
    .unwrap();
}

fn corpus() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    write_book(folder.path(), GOOD);
    write_book(folder.path(), OTHER);
    write_lists(folder.path(), &[GOOD, OTHER]);
    folder
}

/// Without `--no-write` the program overwrites the report of the checkout.
fn report(corpus: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pdf-report"))
        .arg("--no-write")
        .arg("--corpus")
        .arg(corpus)
        .output()
        .unwrap()
}

fn assert_no_result_for_the_other_book(corpus: &Path) {
    let output = report(corpus);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        errors.contains("no result for 1 of 2 books: 22"),
        "{errors}"
    );
    let summary = String::from_utf8_lossy(&output.stdout);
    assert!(!summary.contains("within 0.5 pp"), "{summary}");
}

#[test]
fn a_report_with_a_result_for_each_book_succeeds() {
    let corpus = corpus();
    let output = report(corpus.path());
    assert!(output.status.success(), "{output:?}");
    let summary = String::from_utf8_lossy(&output.stdout);
    assert!(summary.contains("within 0.5 pp 2/2"), "{summary}");
}

#[test]
fn a_pdf_that_does_not_convert_fails_the_report() {
    let corpus = corpus();
    std::fs::write(corpus.path().join("22.pdf"), b"not a PDF").unwrap();
    assert_no_result_for_the_other_book(corpus.path());
}

#[test]
fn a_book_without_a_baseline_fails_the_report() {
    let corpus = corpus();
    write_lists(corpus.path(), &[GOOD]);
    assert_no_result_for_the_other_book(corpus.path());
}

#[test]
fn a_book_that_cannot_be_measured_fails_the_report() {
    let corpus = corpus();
    std::fs::write(corpus.path().join("22.epub"), b"not a book").unwrap();
    assert_no_result_for_the_other_book(corpus.path());
}
