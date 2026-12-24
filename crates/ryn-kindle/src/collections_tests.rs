use super::*;

#[test]
fn collections_name_books_by_path_hash_or_asin() {
    let dune = "documents/Dune - Frank Herbert.mobi";
    let emma = "documents/Emma.azw";
    let json = format!(
        r##"{{"Science fiction@en-US":{{"items":["{}","#NOPE^EBOK"],"lastAccess":1}},
                "Classics@en-US":{{"items":["#B00EMMA^EBOK"],"lastAccess":0}},
                "Empty@en-US":{{"items":[],"lastAccess":0}}}}"##,
        path_item(dune)
    );
    let books = vec![
        (dune.to_owned(), None),
        (emma.to_owned(), Some("B00EMMA".to_owned())),
    ];
    let found = read(json.as_bytes(), &books).unwrap();
    assert_eq!(
        found,
        vec![
            Membership {
                collection: "Classics".into(),
                content_id: emma.into()
            },
            Membership {
                collection: "Science fiction".into(),
                content_id: dune.into()
            },
        ]
    );
    assert_eq!(read(b"[1, 2]", &books), None);
}

#[test]
fn an_asin_names_each_file_that_has_it() {
    let copies = ["documents/a/Dune.mobi", "documents/b/Dune.mobi"];
    let books = copies.map(|path| (path.to_owned(), Some("u1".to_owned())));
    let json = br##"{"Favourites@en-US":{"items":["#u1^EBOK"],"lastAccess":1}}"##;
    let found = read(json, &books).unwrap();
    let paths: Vec<&str> = found.iter().map(|m| m.content_id.as_str()).collect();
    assert_eq!(paths, copies);
}

#[test]
fn the_path_hash_is_the_sha1_of_the_full_path() {
    let item = path_item("documents/a.mobi");
    assert_eq!(item.len(), 41);
    assert!(item.starts_with('*'));
    let digest = Sha1::digest(b"/mnt/us/documents/a.mobi");
    let hex = hex::encode(digest);
    assert_eq!(item, format!("*{hex}"));
}

fn items(json: &[u8], key: &str) -> Vec<String> {
    let value: serde_json::Value = serde_json::from_slice(json).unwrap();
    value[key]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_new_file_gets_a_collection_for_each_shelf_with_the_path_hash() {
    let dune = path_item("documents/Dune - Frank Herbert.mobi");
    let edits = CollectionEdits {
        adds: vec![("Science fiction".into(), dune.clone())],
        removes: Vec::new(),
    };
    let json = edit(None, &edits, 1_795_000_000_000).unwrap();
    assert_eq!(items(&json, "Science fiction@en-US"), vec![dune]);
    let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(
        value["Science fiction@en-US"]["lastAccess"],
        serde_json::json!(1_795_000_000_000_i64)
    );
}

#[test]
fn an_edit_keeps_what_readwyn_does_not_change() {
    let dune = path_item("documents/Dune.mobi");
    let emma = path_item("documents/Emma.mobi");
    let old = format!(
        r##"{{"Krimi@de-DE":{{"items":["#B00X^EBOK"],"lastAccess":5,"extra":true}},
                "Klassiker@de-DE":{{"items":["{emma}"],"lastAccess":7}},
                "Urlaub@de-DE":{{"items":["{dune}"],"lastAccess":9}}}}"##
    );
    let edits = CollectionEdits {
        adds: vec![
            ("Klassiker".into(), emma.clone()),
            ("Klassiker".into(), dune.clone()),
            ("Neu".into(), dune.clone()),
        ],
        removes: vec![("Urlaub".into(), vec![dune.clone()])],
    };
    let json = edit(Some(old.as_bytes()), &edits, 100).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(items(&json, "Krimi@de-DE"), vec!["#B00X^EBOK".to_owned()]);
    assert_eq!(value["Krimi@de-DE"]["extra"], serde_json::json!(true));
    assert_eq!(value["Krimi@de-DE"]["lastAccess"], serde_json::json!(5));
    assert_eq!(items(&json, "Klassiker@de-DE"), vec![emma, dune.clone()]);
    assert_eq!(value["Klassiker@de-DE"]["lastAccess"], serde_json::json!(7));
    assert_eq!(items(&json, "Neu@de-DE"), vec![dune]);
    assert!(items(&json, "Urlaub@de-DE").is_empty());
}

#[test]
fn a_removal_takes_out_the_asin_item_of_any_content_type() {
    let old = br##"{"Classics@en-US":{"items":["#B00EMMA^EBOK","#B00X^EBOK"],"lastAccess":1}}"##;
    let edits = CollectionEdits {
        adds: Vec::new(),
        removes: vec![("Classics".into(), vec!["#B00EMMA".into()])],
    };
    let json = edit(Some(old), &edits, 2).unwrap();
    assert_eq!(
        items(&json, "Classics@en-US"),
        vec!["#B00X^EBOK".to_owned()]
    );
}

#[test]
fn a_written_file_reads_back_as_the_shelves() {
    let dune = "documents/Dune - Frank Herbert.mobi";
    let edits = CollectionEdits {
        adds: vec![
            ("Favourites".into(), path_item(dune)),
            ("Science fiction".into(), path_item(dune)),
        ],
        removes: Vec::new(),
    };
    let json = edit(Some(b"{}"), &edits, 1).unwrap();
    let found = read(&json, &[(dune.to_owned(), None)]).unwrap();
    let names: Vec<&str> = found.iter().map(|m| m.collection.as_str()).collect();
    assert_eq!(names, ["Favourites", "Science fiction"]);
}

#[test]
fn a_file_that_is_not_a_collections_file_is_not_written() {
    let edits = CollectionEdits {
        adds: vec![("A".into(), "*00".into())],
        removes: Vec::new(),
    };
    assert!(edit(Some(b"[1]"), &edits, 1).is_err());
    assert!(edit(Some(b"not json"), &edits, 1).is_err());
}

#[test]
fn the_language_is_the_most_common_one_of_the_keys() {
    assert_eq!(language(&serde_json::Map::new()), "en-US");
    let keys: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(r#"{"A@fr-FR":{},"B@fr-FR":{},"C@en-US":{},"D":{}}"#).unwrap();
    assert_eq!(language(&keys), "fr-FR");
}

#[test]
fn an_amazon_book_is_named_by_its_asin_and_a_sent_book_by_its_path() {
    let path = "documents/A.azw";
    let amazon = header::BookHeader {
        asin: Some("B00A".into()),
        cde_type: Some("EBOK".into()),
        ..Default::default()
    };
    assert_eq!(book_item(path, Some(&amazon)), "#B00A^EBOK");
    let personal = header::BookHeader {
        asin: Some("B00A".into()),
        cde_type: Some("PDOC".into()),
        ..Default::default()
    };
    assert_eq!(book_item(path, Some(&personal)), path_item(path));
    assert_eq!(book_item(path, None), path_item(path));
}

#[test]
fn a_book_keeps_the_form_of_id_that_the_kindle_gave_it() {
    let path = "documents/A.mobi";
    let calibre = header::BookHeader {
        asin: Some("3f2a-uuid".into()),
        cde_type: Some("EBOK".into()),
        ..Default::default()
    };
    let file = |item: &str| -> Map<String, Value> {
        serde_json::from_str(&format!(r#"{{"X@en-US":{{"items":["{item}"]}}}}"#)).unwrap()
    };
    assert_eq!(
        item_in(&file(&path_item(path)), path, Some(&calibre)),
        path_item(path)
    );
    assert_eq!(
        item_in(&file("#3f2a-uuid^EBOK"), path, Some(&calibre)),
        "#3f2a-uuid^EBOK"
    );
    assert_eq!(
        item_in(&Map::new(), path, Some(&calibre)),
        "#3f2a-uuid^EBOK"
    );
    assert_eq!(item_in(&Map::new(), path, None), path_item(path));
}

#[test]
fn the_probe_of_a_fault_of_the_e_reader_tries_the_collections() {
    assert!(ryn_device::files::SYNCED_FILES.contains(&FILE));
}
