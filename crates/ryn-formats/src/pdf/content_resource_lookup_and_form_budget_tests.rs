//! A `Tf` of a resource dictionary of many names takes constant time, and the form
//! XObjects of all pages of one document run within one budget.

use std::time::Duration;

use super::*;

const NAMES: usize = 200_000;
const SWITCHES: usize = 200_000;

/// One page whose font dictionary names one font `NAMES` times, and whose content sets
/// the last name `SWITCHES` times before it shows a line of text.
fn many_names_pdf() -> Vec<u8> {
    let mut fonts = String::new();
    for k in 0..NAMES {
        fonts.push_str(&format!("/F{k} 4 0 R "));
    }
    let mut content = String::from("BT 72 720 Td\n");
    let last = format!("/F{} 12 Tf ", NAMES - 1);
    for _ in 0..SWITCHES {
        content.push_str(&last);
    }
    content.push_str("(words that a reader can search) Tj ET\n");
    format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << {fonts}>> >> /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /Encoding /WinAnsiEncoding >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{content}\nendstream endobj\n\
         trailer << /Root 1 0 R >>\n",
        content.len()
    )
    .into_bytes()
}

#[test]
fn sec_font_switches_of_a_large_resource_dictionary_take_constant_time() {
    // The CPU time (`ryn_test_rules::cpu`): the work took 1.4 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    // A Tf that searches every name takes many times the budget.
    let text = ryn_test_rules::cpu::within(
        Duration::from_secs(15),
        "a page that sets one font 200,000 times through a font dictionary of 200,000 names",
        || {
            let pdf = many_names_pdf();
            let doc = Document::load(&pdf).unwrap();
            let pages = doc.pages();
            let content = page_content(&doc, &FontCache::default(), &pages[0]);
            content
                .spans
                .into_iter()
                .map(|s| s.text)
                .collect::<Vec<String>>()
        },
    );
    assert_eq!(text, ["words that a reader can search"]);
}

#[test]
fn sec_form_runs_of_all_pages_stay_within_the_budget_of_the_document() {
    // Each page runs form X `MAX_FORM_RUNS` times, the limit of one page. The pages
    // share one font cache, as the pages of one document do.
    let runs = "/X Do ".repeat(MAX_FORM_RUNS);
    let form = "BT /F1 10 Tf 72 700 Td (form) Tj ET";
    let source = format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << /F1 4 0 R >> /XObject << /X 6 0 R >> >> \
         /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{runs}\nendstream endobj\n\
         6 0 obj << /Type /XObject /Subtype /Form /BBox [0 0 612 792] /Length {} >>\n\
         stream\n{form}\nendstream endobj\n\
         trailer << /Root 1 0 R >>\n",
        runs.len(),
        form.len()
    );
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    let cache = FontCache::default();
    let full_pages = MAX_DOCUMENT_FORM_RUNS.div_ceil(MAX_FORM_RUNS);
    for _ in 0..full_pages {
        let content = page_content(&doc, &cache, &pages[0]);
        assert!(!content.spans.is_empty());
    }
    let late = page_content(&doc, &cache, &pages[0]);
    assert!(
        late.spans.is_empty(),
        "a page after {MAX_DOCUMENT_FORM_RUNS} form runs of the document still ran its forms"
    );
    assert_eq!(
        cache.form_runs.load(Ordering::Relaxed),
        MAX_DOCUMENT_FORM_RUNS
    );
}
