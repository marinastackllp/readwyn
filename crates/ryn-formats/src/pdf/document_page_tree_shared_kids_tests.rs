use std::time::Duration;

use super::*;

const SHARED_KIDS: &str = "%PDF-1.4\n\
    1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
    2 0 obj << /Type /Pages /Kids 9 0 R /Count 1 >> endobj\n\
    9 0 obj [<< /Type /Pages /Kids 9 0 R /Count 1 >> << /Type /Pages /Kids 9 0 R /Count 1 >> \
    << /Type /Page /MediaBox [0 0 612 792] >>] endobj\n\
    trailer << /Root 1 0 R >>\n";

#[test]
fn sec_page_tree_of_direct_nodes_that_share_their_kids_gives_one_page() {
    let pages = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        "the walk of a page tree whose direct nodes share their kids",
        || {
            Document::load(SHARED_KIDS.as_bytes())
                .unwrap()
                .pages()
                .len()
        },
    );
    assert_eq!(pages, 1);
}

#[test]
fn page_tree_with_direct_pages_keeps_each_page() {
    let source = "%PDF-1.4\n\
        1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [<< /Type /Page /Rotate 90 >> << /Type /Page >> 3 0 R] \
        /Count 3 /MediaBox [0 0 612 792] >> endobj\n\
        3 0 obj << /Type /Page >> endobj\n\
        trailer << /Root 1 0 R >>\n";
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0].rotate, 90);
    assert_eq!(pages[2].id, Some(3));
}

#[test]
fn a_file_without_a_page_tree_has_its_page_objects_as_pages() {
    for catalog in ["", "/Pages 9 0 R", "/Pages 1 0 R"] {
        let source = format!(
            "%PDF-1.4\n1 0 obj << /Type /Catalog {catalog} /Kids [] >> endobj\n\
             3 0 obj << /Type /Page /Rotate 90 /MediaBox [0 0 612 792] >> endobj\n\
             2 0 obj << /Type /Page /MediaBox [0 0 300 400] >> endobj\n\
             trailer << /Root 1 0 R >>\n"
        );
        let doc = Document::load(source.as_bytes()).unwrap();
        let pages: Vec<_> = doc
            .pages()
            .iter()
            .map(|page| (page.id, page.rotate, page.area))
            .collect();
        assert_eq!(
            pages,
            [
                (Some(2), 0, Some([0.0, 0.0, 300.0, 400.0])),
                (Some(3), 90, Some([0.0, 0.0, 612.0, 792.0])),
            ],
            "a catalog with {catalog:?}"
        );
    }
}
