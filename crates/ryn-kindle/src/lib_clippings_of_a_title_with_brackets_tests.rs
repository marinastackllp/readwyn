use std::fs;

use super::KindleDevice;

const PART: &str = "documents/Faust (Erster Teil)_B00B7NPRY8.kfx";
const FAUST: &str = "documents/Faust_B00B7NPRY9.kfx";

fn clipping(title: &str, location: u32, text: &str) -> String {
    format!(
        "{title}\r\n\
         - Your Highlight on page 3 | Location {location}-{location} | Added on Monday, September 28, 2026 1:03:31 AM\r\n\
         \r\n\
         {text}\r\n\
         ==========\r\n"
    )
}

#[test]
fn a_clipping_of_a_book_without_an_author_goes_to_the_title_with_its_brackets() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(
        mount.join("system/version.txt"),
        b"Kindle 5.16.2.1.1 (4001)\n",
    )
    .unwrap();
    for path in [PART, FAUST] {
        fs::write(mount.join(path), b"a KFX container").unwrap();
    }
    let clippings = [
        clipping("Faust (Erster Teil)", 40, "Es irrt der Mensch."),
        clipping("Faust (Goethe, Johann Wolfgang von)", 50, "Der Worte."),
    ]
    .concat();
    fs::write(mount.join("documents/My Clippings.txt"), clippings).unwrap();

    let device = KindleDevice::at(&mount).unwrap();
    let mut found: Vec<(String, String)> = device
        .read_annotations_checked()
        .unwrap()
        .found
        .into_iter()
        .map(|a| (a.book_path, a.text))
        .collect();
    found.sort();
    let expected = [(PART, "Es irrt der Mensch."), (FAUST, "Der Worte.")];
    assert_eq!(found, expected.map(|(p, t)| (p.to_owned(), t.to_owned())));
    let mut books: Vec<(String, Option<String>)> = device
        .list_books_checked()
        .unwrap()
        .into_iter()
        .map(|b| (b.title, b.attribution))
        .collect();
    books.sort();
    assert_eq!(
        books,
        [
            (
                "Faust".to_owned(),
                Some("Johann Wolfgang von Goethe".to_owned())
            ),
            ("Faust (Erster Teil)".to_owned(), None),
        ]
    );
}
