use super::*;

const ONE: &str = r#"[{
  "id": "finding-01", "area": "finding", "goal": "Find Emma.", "home": "base",
  "setup": [["set-status", "{book:Emma}", "to-read"]], "args": [],
  "check": ".state.libraries[0].books | length > 0", "shortest": 9
}]"#;

#[test]
fn a_task_reads_with_its_setup_and_its_home() {
    let tasks = parse(ONE).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, "finding-01");
    assert_eq!(
        tasks[0].setup,
        vec![vec!["set-status", "{book:Emma}", "to-read"]]
    );
    assert_eq!(tasks[0].home, "base");
    assert_eq!(tasks[0].device(), None);
}

#[test]
fn an_unknown_area_or_home_and_a_second_id_are_errors() {
    assert!(parse(&ONE.replace("\"finding\"", "\"cooking\"")).is_err());
    assert!(parse(&ONE.replace("\"base\"", "\"attic\"")).is_err());
    let two = format!("[{0},{0}]", &ONE[1..ONE.len() - 1]);
    assert!(parse(&two).unwrap_err().contains("twice"));
}

#[test]
fn the_kobo_and_kindle_homes_connect_their_device() {
    let kobo = parse(&ONE.replace("\"base\"", "\"kobo\"")).unwrap();
    assert_eq!(kobo[0].device(), Some("kobo"));
}

#[test]
fn placeholders_take_their_values() {
    let books = vec![("Emma".to_owned(), 3), ("Walden".to_owned(), 12)];
    let peer = vec![("code".to_owned(), "482913".to_owned())];
    let values = Values {
        home: "/home/robot2",
        books: &books,
        peer: &peer,
        device: Some("/media/robot2/KOBOeReader"),
    };
    assert_eq!(
        fill("{device:mount}", &values).unwrap(),
        "/media/robot2/KOBOeReader"
    );
    assert_eq!(fill("{book:Walden}", &values).unwrap(), "12");
    assert_eq!(
        fill("{home}/Downloads/a.epub", &values).unwrap(),
        "/home/robot2/Downloads/a.epub"
    );
    assert_eq!(
        fill("Type {peer:code} now", &values).unwrap(),
        "Type 482913 now"
    );
    assert_eq!(fill("a {brace} here", &values).unwrap(), "a {brace} here");
    assert!(fill("{book:Dune Messiah}", &values).is_err());
}
