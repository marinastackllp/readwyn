use std::time::Duration;

use crate::common::write_temp;

const FONTS: usize = 20_000;
const SWITCHES: usize = 10_000;

fn pdf() -> Vec<u8> {
    let fonts: String = (0..FONTS).map(|i| format!("/F{i} 4 0 R ")).collect();
    let last = format!("/F{} 12 Tf ", FONTS - 1);
    let content = format!("BT 72 720 Td {}(Words) Tj ET", last.repeat(SWITCHES));
    format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << {fonts}>> >> /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{content}\nendstream endobj\n\
         trailer << /Root 1 0 R >>\n",
        content.len()
    )
    .into_bytes()
}

fn within_the_time<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        &format!("a page with {SWITCHES} changes of font and a dictionary of {FONTS} fonts"),
        work,
    )
}

#[test]
fn sec_many_tf_operators_with_a_long_font_dictionary_read_in_time() {
    let (_dir, path) = write_temp("many-fonts.pdf", &pdf());
    let text = within_the_time(move || ryn_formats::pdf::extract_text(&path).unwrap());
    assert_eq!(text, "Words");
}

#[test]
fn sec_many_tf_operators_with_a_long_font_dictionary_lay_out_in_time() {
    let bytes = pdf();
    let pages = within_the_time(move || {
        let document = ryn_formats::pdf::PdfDocument::load(&bytes).unwrap();
        document.pages(1)
    });
    assert_eq!(pages[0].content.spans[0].text, "Words");
}
