//! The texts of `ComicInfo.xml` get the clean text rule (`docs/security.md`, "Clean text").

use super::*;

fn scan_with(info: ComicInfo) -> ComicScan {
    ComicScan {
        format: Format::Cbz,
        pages: Vec::new(),
        direction: ReadingDirection::LeftToRight,
        info: Some(info),
        cover_index: 0,
        cover: None,
    }
}

#[test]
fn the_texts_of_the_comic_info_lose_their_hidden_characters() {
    let info = ComicInfo {
        title: Some("Zoo \u{202e}doc.exe\u{2066} Comic".into()),
        series: Some("\u{202d}Zoo\u{200f} Series".into()),
        writers: vec!["Zoo\u{200b}\u{7} Writer".into(), "\u{200b}\u{feff}".into()],
        publisher: Some("Zoo\t\nPress".into()),
        tags: vec!["Tag\u{e0041}".into(), "\u{2060}".into()],
        ..ComicInfo::default()
    };
    let meta = metadata(&scan_with(info));
    assert_eq!(meta.title.as_deref(), Some("Zoo doc.exe Comic"));
    assert_eq!(meta.series.map(|s| s.name).as_deref(), Some("Zoo Series"));
    assert_eq!(meta.authors, ["Zoo Writer"]);
    assert_eq!(meta.publisher.as_deref(), Some("Zoo Press"));
    assert_eq!(meta.subjects, ["Tag"]);
}

#[test]
fn a_title_of_only_hidden_characters_gives_the_series() {
    let info = ComicInfo {
        title: Some("\u{200b}\u{202e}".into()),
        series: Some("Zoo Series".into()),
        number: Some("3".into()),
        ..ComicInfo::default()
    };
    assert_eq!(
        metadata(&scan_with(info)).title.as_deref(),
        Some("Zoo Series #3")
    );
}
