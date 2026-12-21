use super::*;

#[test]
fn the_page_of_a_download_names_its_file_on_the_same_host() {
    let page = r#"<html><head><meta http-equiv="refresh" content="0; url=/ebooks/a/b/downloads/a_b.epub?download-token=1.ab" /></head></html>"#;
    assert_eq!(
        refresh_target(
            page,
            "https://standardebooks.org/ebooks/a/b/downloads/a_b.epub"
        ),
        Some("https://standardebooks.org/ebooks/a/b/downloads/a_b.epub?download-token=1.ab".into())
    );
}

#[test]
fn a_page_without_a_refresh_names_no_file() {
    assert_eq!(refresh_target("<html></html>", "https://x.org/a"), None);
}

#[test]
fn the_list_of_the_repository_reads() {
    let Some(list) = ryn_test_rules::private::file(LIST) else {
        return;
    };
    let books = read_list_at(&list).expect("corpus/book-styles.json reads");
    assert!(books.len() > 200, "{} books", books.len());
    let mut ids: Vec<&str> = books.iter().map(|b| b.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), books.len(), "each id is one book");
    for book in &books {
        assert_eq!(book.sha256.len(), 64, "{}: a SHA-256", book.id);
        assert!(
            book.url.is_some() != book.file.is_some(),
            "{}: a URL or a file of corpus/",
            book.id
        );
        assert!(!book.licence.is_empty(), "{}: a licence", book.id);
    }
}
