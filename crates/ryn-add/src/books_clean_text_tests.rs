//! The texts that "Add books" stores of a file get the clean text rule (`docs/security.md`,
//! "Clean text").

use super::*;

#[test]
fn a_title_from_the_name_of_the_file_loses_its_hidden_characters() {
    let metadata = EmbeddedMetadata::default();
    let path = Path::new("/books/Invoice \u{202e}gpj\u{200b}.exe\u{feff}.cbz");
    let (title, authors) = title_and_authors(&metadata, path);
    assert_eq!(title, "Invoice gpj.exe");
    assert_eq!(authors, ["Unknown"]);
}

#[test]
fn a_name_of_only_hidden_characters_gives_the_fallback() {
    let metadata = EmbeddedMetadata::default();
    let (title, _) = title_and_authors(&metadata, Path::new("/books/\u{200b}\u{2066}.epub"));
    assert_eq!(title, "Untitled");
}

#[test]
fn the_genres_of_a_comic_lose_their_hidden_characters() {
    let info = ryn_formats::comic::ComicInfo {
        genres: vec!["Zoo\u{202e} Genre".to_owned(), "\u{200b}".to_owned()],
        ..ryn_formats::comic::ComicInfo::default()
    };
    let scan = ComicScan {
        format: Format::Cbz,
        pages: Vec::new(),
        direction: ryn_api::ReadingDirection::LeftToRight,
        info: Some(info),
        cover_index: 0,
        cover: None,
    };
    let events = comic_events(BookId(1), &EmbeddedMetadata::default(), None, &scan);
    let genres: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::GenresSet { genres, .. } => Some(genres.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(genres, [vec!["Zoo Genre".to_owned()]]);
}
