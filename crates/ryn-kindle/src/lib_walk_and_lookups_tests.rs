use super::*;

#[test]
fn the_walk_counts_an_sdr_folder_and_does_not_enter_it() {
    let root = tempfile::tempdir().unwrap();
    let documents = root.path().join("documents");
    for i in 0..2_000 {
        let sdr = documents.join(format!("Book {i}.SDR"));
        fs::create_dir_all(&sdr).unwrap();
        fs::write(sdr.join("Book.mbp1"), b"state").unwrap();
    }
    fs::create_dir_all(documents.join("Folder")).unwrap();
    fs::write(documents.join("Folder/Dune.mobi"), b"book").unwrap();
    let (folders, files) = walk(&documents);
    assert_eq!(folders.len(), 2_002);
    assert_eq!(files, [documents.join("Folder/Dune.mobi")]);
    assert!(is_sdr("Dune.sdr") && is_sdr("x.SdR") && !is_sdr("sdr") && !is_sdr("ä"));
}

fn entry(lpath: &str, title: &str) -> CalibreEntry {
    CalibreEntry {
        lpath: lpath.into(),
        on_card: false,
        uuid: None,
        application_id: None,
        title: title.into(),
        authors: None,
    }
}

#[test]
fn the_first_entry_of_the_path_in_calibres_list_counts() {
    let list = [
        entry("Other.mobi", "Other"),
        entry("documents/Books/A.mobi", "Later"),
        entry("Books/A.mobi", "First"),
        entry("Books/A.mobi", "Again"),
    ];
    let index = CalibreIndex::new(&list);
    let found = calibre_entry(&index, "documents/Books/A.mobi").unwrap();
    assert_eq!(found.title, "Later");
    let list = [
        entry("Books/A.mobi", "First"),
        entry("documents/Books/A.mobi", "Later"),
    ];
    let index = CalibreIndex::new(&list);
    assert_eq!(
        calibre_entry(&index, "documents/Books/A.mobi")
            .unwrap()
            .title,
        "First"
    );
    assert!(calibre_entry(&index, "documents/Books/B.mobi").is_none());
}

#[test]
fn many_annotations_of_an_mbp_file_merge_by_their_ids() {
    // 100,000 highlights, each with a note of its range: a walk of the list for each
    // annotation takes some 10^10 comparisons.
    let mut found = Vec::new();
    for i in 0..100_000u32 {
        for (kind, text) in [
            (mbp::MbpKind::Highlight, "mark"),
            (mbp::MbpKind::Note, "note"),
        ] {
            found.push(mbp::MbpAnnotation {
                kind,
                header: i,
                start: i * 10,
                end: Some(i * 10 + 4),
                text: text.into(),
            });
        }
    }
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.43 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let merged = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(5),
        "a merge of 200,000 annotations",
        move || merge("documents/Dune.mobi", Some(7), &found),
    );
    assert_eq!(merged.len(), 100_000);
    assert!(merged.iter().all(|a| a.kind == AnnotationKind::Note));
    assert_eq!(
        (merged[5].text.as_str(), merged[5].note.as_deref()),
        ("mark", Some("note"))
    );
}
