// This test uses 1,000 pages that share one array of 1,500 link annotations by reference.
// Without a limit, the link lists hold 1,500,000 links. A document must not give more than
// MAX_TOTAL_LINKS links in total.

use std::fmt::Write as _;

use ryn_formats::pdf::PdfDocument;

const PAGES: usize = 1_000;
const LINKS_PER_ARRAY: usize = 1_500;
const MAX_TOTAL_LINKS: usize = 1_000_000;

fn shared_annots_pdf() -> Vec<u8> {
    let mut pdf = String::from("%PDF-1.4\n");
    pdf.push_str("1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
    pdf.push_str("2 0 obj << /Type /Pages /MediaBox [0 0 600 800] /Count ");
    write!(pdf, "{PAGES} /Kids [").unwrap();
    for i in 0..PAGES {
        write!(pdf, "{} 0 R ", 100 + i).unwrap();
    }
    pdf.push_str("] >> endobj\n");
    pdf.push_str("9 0 obj [");
    for _ in 0..LINKS_PER_ARRAY {
        pdf.push_str("<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (http://a) >> >> ");
    }
    pdf.push_str("] endobj\n");
    for i in 0..PAGES {
        writeln!(
            pdf,
            "{} 0 obj << /Type /Page /Parent 2 0 R /Annots 9 0 R >> endobj",
            100 + i
        )
        .unwrap();
    }
    pdf.push_str("trailer << /Root 1 0 R >>\n%%EOF\n");
    pdf.into_bytes()
}

#[test]
fn sec_shared_annots_array_does_not_multiply_the_links() {
    let data = shared_annots_pdf();
    let doc = PdfDocument::load(&data).expect("the PDF loads");
    assert_eq!(doc.page_count(), PAGES, "the test PDF has its pages");
    let pages = doc.pages(1);
    let total: usize = pages.iter().map(|page| page.links.len()).sum();
    assert!(
        total <= MAX_TOTAL_LINKS,
        "a PDF of {} bytes gave {total} link annotations: {PAGES} pages share one Annots \
         array of {LINKS_PER_ARRAY} links, and Navigator::links expands it for each page \
         without a limit",
        data.len()
    );
}
