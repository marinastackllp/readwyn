use super::*;

#[test]
fn publish_copies_each_file_under_its_name_and_hashes_it() {
    let dir = tempfile::tempdir().expect("temp");
    let from = dir.path().join("a.json");
    std::fs::write(&from, b"{}").expect("write");
    let site = dir.path().join("static");
    let entries = publish(&[("us_gold.json".to_owned(), from)], &site).expect("publish");
    assert_eq!(
        entries,
        vec![crate::Entry {
            path: "us_gold.json".to_owned(),
            size: 2,
            sha256: "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a".to_owned(),
        }]
    );
    let copy = site.join(SITE_FOLDER).join("us_gold.json");
    assert_eq!(std::fs::read(copy).expect("copy"), b"{}");
}

#[test]
fn a_missing_source_is_an_error_that_names_it() {
    let dir = tempfile::tempdir().expect("temp");
    let missing = dir.path().join("tagger.bin");
    let error = publish(&[("tagger.bin".to_owned(), missing)], dir.path()).unwrap_err();
    assert!(error.contains("tagger.bin"), "{error}");
}

#[test]
fn the_table_names_each_file_in_the_pronunciation_folder_of_a_pack() {
    let source = catalog_source(&[crate::Entry {
        path: "tagger.bin".to_owned(),
        size: 6,
        sha256: "ab".repeat(32),
    }]);
    assert!(
        source.contains("name: concat!(\"pronunciation/\", $path)"),
        "{source}"
    );
    assert!(
        source.contains("\"https://readwyn.com/voices/pronunciation/1/\""),
        "{source}"
    );
    assert!(
        source.contains("pronunciation_file!(\"tagger.bin\", 6,"),
        "{source}"
    );
    assert!(source.contains("do not edit it"), "{source}");
}

#[test]
fn the_sources_are_the_data_of_misaki_and_the_english_dictionary() {
    let names: Vec<String> = sources(Path::new("/m"), Path::new("/p"))
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for name in [
        "us_gold.json",
        "us_silver.json",
        "gb_gold.json",
        "gb_silver.json",
        "tagger.bin",
        "LICENSE-misaki-rs",
        "cmudict_data.json",
        "LICENSE-piper-plus-g2p",
    ] {
        assert!(names.contains(&name.to_owned()), "{name}");
    }
}

#[test]
fn the_notices_are_beside_the_data_and_in_no_pack() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let misaki = root.join("vendor/misaki-rs");
    let data = sources(&misaki, Path::new("/p"));
    let notices = notices(&misaki);
    assert!(!notices.is_empty());
    for (name, from) in notices {
        assert!(data.iter().all(|(of, _)| *of != name), "{name}");
        let served = root.join("site/static").join(SITE_FOLDER).join(&name);
        let read = |path: &Path| std::fs::read(path).expect("a notice");
        assert_eq!(read(&served), read(&from), "{name}");
    }
}

#[test]
fn other_bytes_for_a_published_file_are_an_error_and_change_no_file() {
    let dir = tempfile::tempdir().expect("temp");
    let site = dir.path().join("static");
    let sources =
        ["tagger.bin", "us_gold.json"].map(|name| (name.to_owned(), dir.path().join(name)));
    std::fs::write(&sources[1].1, b"{}").expect("write");
    let first = publish(&sources[1..], &site).expect("first");
    assert_eq!(
        publish(&sources[1..], &site).expect("the same bytes"),
        first
    );

    std::fs::write(&sources[0].1, b"new").expect("write");
    std::fs::write(&sources[1].1, br#"{"a":"b"}"#).expect("write");
    let error = publish(&sources, &site).expect_err("other bytes");

    assert!(error.contains("us_gold.json"), "{error}");
    assert!(error.contains("SITE_FOLDER"), "{error}");
    let folder = site.join(SITE_FOLDER);
    assert_eq!(
        std::fs::read(folder.join("us_gold.json")).expect("copy"),
        b"{}"
    );
    assert!(!folder.join("tagger.bin").exists());
}

#[test]
fn a_changed_notice_replaces_the_published_one() {
    let dir = tempfile::tempdir().expect("temp");
    let from = dir.path().join("NOTICE.md");
    let site = dir.path().join("static");
    let notices = [("NOTICE.md".to_owned(), from.clone())];
    for text in ["old", "new"] {
        std::fs::write(&from, text).expect("write");
        publish_notices(&notices, &site).expect("publish");
        let copy = std::fs::read_to_string(site.join(SITE_FOLDER).join("NOTICE.md"));
        assert_eq!(copy.expect("copy"), text);
    }
}
