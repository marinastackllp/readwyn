use super::*;

const ELEMENTS: usize = 100;
const MOST: usize = 10_000;

fn folder() -> String {
    "f".repeat(1_000)
}

const FITTING: usize = MOST / (1_000 + "/a".len());

#[test]
fn sec_the_folder_in_each_path_of_the_contents_stays_within_the_limit() {
    let room = || Room {
        paths: MOST,
        ..Room::new()
    };
    let nav = format!(
        "<html><body><nav epub:type=\"toc\"><ol>{}</ol></nav></body></html>",
        "<li><a href=\"a\">Two</a></li>".repeat(ELEMENTS)
    );
    let ncx = format!(
        "<ncx><navMap>{}</navMap></ncx>",
        "<navPoint><navLabel><text>Two</text></navLabel><content src=\"a\"/></navPoint>"
            .repeat(ELEMENTS)
    );
    let file = format!("{}/contents", folder());
    for (what, toc) in [
        ("nav", nav_toc(&xml::parse(&nav), &file, room())),
        ("ncx", ncx_toc(&xml::parse(&ncx), &file, room())),
    ] {
        assert_eq!(toc.len(), FITTING, "{what}");
        assert!(
            toc.iter().all(|e| e.href == format!("{}/a", folder())),
            "{what}"
        );
    }
}

#[test]
fn sec_the_folder_in_each_path_of_the_manifest_stays_within_the_limit() {
    let items: String = (0..ELEMENTS)
        .map(|n| format!("<item id=\"i{n}\" href=\"a\"/>"))
        .collect();
    let doc = xml::parse(&format!("<manifest>{items}</manifest>"));
    let manifest = doc.find("manifest").unwrap();
    let files = BTreeMap::new();
    let (items, _) = manifest_items(
        manifest,
        &format!("{}/", folder()),
        &files,
        &Paths::new(&files),
        MOST,
    );
    assert_eq!(items.len(), FITTING);
    assert!(items.iter().all(|i| i.full == format!("{}/a", folder())));
}
