use super::*;

const LIMIT: usize = 4096;

const SMALL: Limits = Limits {
    entry: LIMIT as u64,
    book: 1 << 20,
    span_tags: LIMIT,
};

fn epub(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn converted(epub: &[u8], limits: Limits) -> Result<Vec<(String, Vec<u8>)>, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.epub");
    std::fs::write(&path, epub).unwrap();
    let kepub = rebuild(&path, true, None, limits)?;
    let mut kepub = zip::ZipArchive::new(Cursor::new(kepub)).unwrap();
    let mut out = Vec::new();
    for index in 0..kepub.len() {
        let mut entry = kepub.by_index(index).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        out.push((entry.name().to_owned(), bytes));
    }
    Ok(out)
}

fn chapter(text: &str) -> Vec<u8> {
    format!("<html><body><p>{text}</p></body></html>").into_bytes()
}

/// The directory of the archive then says that the entry `name` holds 10 bytes.
fn with_a_false_size(mut epub: Vec<u8>, name: &str) -> Vec<u8> {
    let at = (0..epub.len())
        .find(|at| {
            epub[*at..].starts_with(b"PK\x01\x02") && epub[*at + 46..].starts_with(name.as_bytes())
        })
        .unwrap();
    epub[at + 24..at + 28].copy_from_slice(&10u32.to_le_bytes());
    epub
}

#[test]
fn sec_an_entry_over_the_limit_is_left_out_and_the_rest_of_the_book_converts() {
    let page = chapter("One sentence.");
    let epub = epub(&[
        ("fits.jpg", &[0; LIMIT]),
        ("large.jpg", &[0; LIMIT + 1]),
        ("false.jpg", &[0; LIMIT + 1]),
        ("c.xhtml", &page),
    ]);
    let kepub = converted(&with_a_false_size(epub, "false.jpg"), SMALL).unwrap();
    let names: Vec<&str> = kepub.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["mimetype", "fits.jpg", "c.xhtml"]);
    assert_eq!(kepub[1].1.len(), LIMIT);
    let page = String::from_utf8_lossy(&kepub[2].1);
    assert!(page.contains(">One sentence.</span>"), "{page}");
}

#[test]
fn sec_a_package_file_over_the_limit_refuses_the_book() {
    for name in ["OEBPS/content.opf", "META-INF/container.xml"] {
        let error = converted(&epub(&[(name, &[b' '; LIMIT + 1])]), SMALL).unwrap_err();
        assert!(error.contains(name) && error.contains("4096"), "{error}");
        assert!(converted(&epub(&[(name, &[b' '; LIMIT])]), SMALL).is_ok());
    }
}

#[test]
fn sec_a_book_over_the_limit_of_all_its_files_is_refused() {
    let book = epub(&[("a.jpg", &[0; 1000]), ("b.jpg", &[0; 1000])]);
    let limits = |book| Limits { book, ..SMALL };
    assert!(converted(&book, limits(2000)).is_ok());
    let error = converted(&book, limits(1999)).unwrap_err();
    assert!(error.contains("1999"), "{error}");
}

/// Each sentence gets some 50 bytes of tags, so a chapter of dots could grow 25 times.
#[test]
fn sec_the_spans_of_a_book_stay_in_one_budget_and_no_text_goes() {
    let few = chapter(&". ".repeat(60));
    let many = chapter(&". ".repeat(1000));
    let kepub = converted(
        &epub(&[("a.xhtml", &few), ("b.xhtml", &many), ("c.xhtml", &few)]),
        SMALL,
    );
    let kepub = kepub.unwrap();
    let spans = |index: usize| {
        let page = String::from_utf8_lossy(&kepub[index].1).into_owned();
        assert_eq!(
            page.matches(". ").count(),
            if index == 2 { 1000 } else { 60 }
        );
        page.matches("koboSpan").count()
    };
    assert_eq!((spans(1), spans(2), spans(3)), (60, 0, 0));
}
