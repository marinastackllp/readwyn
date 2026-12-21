//! `My Clippings.txt` on real files of Kindles (`docs/devices/kindle.md`, "Highlights from
//! My Clippings.txt"). The files are private files (`ryn_test_rules::private`), in
//! `crates/ryn-kindle/tests/real/`: they hold the text of books in copyright and the data of
//! a real person.

use std::collections::HashMap;

use ryn_kindle::KindleDevice;
use ryn_kindle::clippings::{self, ClipKind, Clipping};

/// The text of the private file `name`, or `None` after a skip if the private files are
/// absent. The caller returns.
fn real(name: &str) -> Option<String> {
    let path = ryn_test_rules::private::file(&format!("crates/ryn-kindle/tests/real/{name}"))?;
    Some(std::fs::read_to_string(path).unwrap())
}

#[test]
fn a_kindle_of_firmware_5_17_gives_its_highlights_and_the_note_on_one() {
    let Some(text) = real("red-rising-clippings.txt") else {
        return;
    };
    let clips = clippings::parse(&text);
    let kinds: Vec<ClipKind> = clips.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        [ClipKind::Highlight, ClipKind::Note, ClipKind::Highlight]
    );
    assert!(clips.iter().all(|c| {
        c.title == "Red Rising (The Red Rising Trilogy, Book 1)"
            && c.author.as_deref() == Some("Pierce Brown")
            && c.added.is_some()
    }));
    assert_eq!(clips[0].page, Some(44));
    assert_eq!(clips[0].location, Some((661, 662)));
    let refs: Vec<&Clipping> = clips.iter().collect();
    let found = clippings::annotations("documents/Red Rising_X.azw", &refs);
    assert_eq!(found.len(), 2);
    assert!(
        found[0]
            .text
            .starts_with("They make a show of stripping away")
    );
    assert_eq!(found[0].note, None);
    // The note at location 648 belongs to the highlight that ends there.
    assert_eq!(
        found[1].text,
        "He does not speak to us. He speaks to another Gold,"
    );
    assert_eq!(found[1].note.as_deref(), Some("This is a test of a note"));
}

#[test]
fn four_thousand_clippings_of_years_of_reading_parse_and_merge() {
    let Some(text) = real("kintrospect-clippings.txt") else {
        return;
    };
    let clips = clippings::parse(&text);
    assert_eq!(clips.len(), 4126);
    let count = |kind| clips.iter().filter(|c| c.kind == kind).count();
    assert_eq!(count(ClipKind::Highlight), 4036);
    assert_eq!(count(ClipKind::Note), 1);
    assert_eq!(count(ClipKind::Bookmark), 89);
    assert!(clips.iter().all(|c| c.added.is_some()));
    // Two highlights of a PDF have a page and no location.
    assert_eq!(clips.iter().filter(|c| c.location.is_none()).count(), 2);
    // The older forms of extended or shortened highlights, repeats, and highlights with
    // only the clipping-limit mark go.
    let mut by_title: HashMap<&str, Vec<&Clipping>> = HashMap::new();
    for clip in &clips {
        by_title.entry(clip.title.as_str()).or_default().push(clip);
    }
    let kept: usize = by_title
        .values()
        .map(|c| clippings::annotations("documents/x.azw", c).len())
        .sum();
    assert_eq!(kept, 3103);
    assert!(
        by_title
            .values()
            .flat_map(|c| clippings::annotations("documents/x.azw", c))
            .all(|a| !a.text.contains("<You have reached"))
    );
}

#[test]
fn the_clippings_find_their_books_by_the_real_file_names() {
    let (Some(names), Some(text)) = (
        real("kintrospect-sdr-names.txt"),
        real("kintrospect-clippings.txt"),
    ) else {
        return;
    };
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(mount.join("system/version.txt"), "Kindle 5.10").unwrap();
    let documents = mount.join("documents");
    for name in names.lines() {
        std::fs::create_dir_all(documents.join(format!("{name}.sdr"))).unwrap();
        std::fs::write(documents.join(format!("{name}.azw")), b"").unwrap();
    }
    std::fs::write(documents.join("My Clippings.txt"), text).unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    let books = device.list_books();
    assert!(books.iter().all(|b| !b.path.ends_with(".txt")));
    let money = books
        .iter()
        .find(|b| b.path.contains("Money_ The Unauthorized Biography"))
        .unwrap();
    assert_eq!(money.title, "Money: The Unauthorized Biography");
    assert_eq!(money.attribution.as_deref(), Some("Felix Martin"));
    // A title with a series after it keeps the name of the file.
    let apocalypse = books
        .iter()
        .find(|b| b.path.contains("(Singularity Series Book 2)"))
        .unwrap();
    assert_eq!(
        apocalypse.title,
        "A.I. Apocalypse (Singularity Series Book 2)"
    );

    let mut per_book: HashMap<String, usize> = HashMap::new();
    for annotation in device.read_annotations() {
        assert!(annotation.position.starts_with("loc:"));
        *per_book.entry(annotation.book_path).or_default() += 1;
    }
    // 25 books of the clippings are on this Kindle; the PDF has no locations.
    assert_eq!(per_book.len(), 25, "{per_book:#?}");
    // The longest name wins: the book with the series in its name, not the short one.
    assert!(!per_book.contains_key("documents/A.I. Apocalypse_B007FZVI2M.azw"));
    // Names that the Kindle cut short in the middle of a word.
    assert!(
        per_book
            .keys()
            .any(|p| p.contains("economics textbook, econo"))
    );
    assert!(per_book.keys().any(|p| p.contains("Healthy Relationship_")));
}
