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

/// The notices lie beside the data on readwyn.com, and no pack downloads them.
#[test]
fn the_notices_are_beside_the_data_and_in_no_pack() {
    let misaki = Path::new("/m");
    let notices = notices(misaki);
    let names: Vec<&str> = notices.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["NOTICE.md", "LICENSE-misaki"]);
    assert_eq!(notices[0].1, Path::new("/m/data/NOTICE.md"));
    let data = sources(misaki, Path::new("/p"));
    for name in names {
        assert!(data.iter().all(|(of, _)| of != name), "{name}");
    }
}
