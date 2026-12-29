use std::time::Duration;

use ryn_formats::pdf::read_metadata_bytes;

#[test]
fn fuzz_pdf_author_with_many_ands_returns() {
    const ANDS: usize = 40_000;
    let pdf = format!(
        "%PDF-1.4\n1 0 obj\n<< /Author ({}b) >>\nendobj\ntrailer\n<< /Info 1 0 R >>\n%%EOF\n",
        "a and ".repeat(ANDS)
    );
    let meta = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        &format!("the metadata of an author field with {ANDS} times \"and\""),
        move || read_metadata_bytes(pdf.as_bytes()).unwrap(),
    );
    assert_eq!(meta.authors, ["a", "b"]);
}
