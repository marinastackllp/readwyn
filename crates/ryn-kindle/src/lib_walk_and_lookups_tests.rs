use super::*;

#[test]
fn the_walk_counts_an_sdr_folder_and_does_not_enter_it() {
    let root = tempfile::tempdir().unwrap();
    let documents = root.path().join("documents");
    for i in 0..3 {
        let sdr = documents.join(format!("Book {i}.SDR"));
        fs::create_dir_all(&sdr).unwrap();
        fs::write(sdr.join("Book.mbp1"), b"state").unwrap();
    }
    fs::create_dir_all(documents.join("Folder")).unwrap();
    fs::write(documents.join("Folder/Dune.mobi"), b"book").unwrap();
    let (folders, files) = walk(&documents);
    assert_eq!(folders.len(), 5);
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
