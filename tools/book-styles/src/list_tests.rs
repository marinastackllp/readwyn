use super::*;

#[test]
fn the_page_of_a_download_names_the_address_of_its_file() {
    let refresh = |to: &str| {
        format!(r#"<html><head><meta http-equiv="refresh" content="0; url={to}" /></head></html>"#)
    };
    let cases = [
        (
            refresh("/ebooks/a_b.epub?download-token=1.ab"),
            Some("https://standardebooks.org/ebooks/a_b.epub?download-token=1.ab"),
        ),
        (
            refresh("/a_b.epub?a=1&amp;b=2"),
            Some("https://standardebooks.org/a_b.epub?a=1&b=2"),
        ),
        (
            refresh("https://example.org/a_b.epub"),
            Some("https://example.org/a_b.epub"),
        ),
        ("<html></html>".to_owned(), None),
    ];
    for (page, file) in cases {
        let named = refresh_target(&page, "https://standardebooks.org/ebooks/a_b.epub");
        assert_eq!(named.as_deref(), file, "{page}");
    }
}

#[test]
fn a_new_sha256_keeps_the_other_edits_of_the_entry_in_the_clone() {
    let pinned = Book {
        id: "a_b".into(),
        source: "standard-ebooks".into(),
        url: Some("https://standardebooks.org/old.epub".into()),
        file: None,
        sha256: "11".into(),
        licence: "old licence".into(),
        styles: vec!["old style".into()],
    };
    let edited = Book {
        url: Some("https://standardebooks.org/new.epub".into()),
        sha256: "22".into(),
        licence: "new licence".into(),
        styles: vec!["new style".into()],
        ..pinned.clone()
    };
    let other = Book {
        id: "c_d".into(),
        ..pinned.clone()
    };
    let fetched = Book {
        sha256: "33".into(),
        ..pinned
    };

    let mut clone = vec![other.clone(), edited.clone()];
    take_sha256(&mut clone, &[fetched]);

    let accepted = Book {
        sha256: "33".into(),
        ..edited
    };
    assert_eq!(clone, [other, accepted]);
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
