//! Polish: the fault W19 of the Windows captures (`docs/ui/text.md`, "The check of the
//! screens in each language"). The path of the settings in the foot of the look-up without
//! a dictionary is longer than the room beside Listen and the save button. The language of
//! a process is set once, before its first text, so these tests have a binary of their own.
//! Each test sets Polish at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_text::text;

fn in_polish() {
    ryn_text::set_language(ryn_text::Decision {
        language: "pl".to_owned(),
        wanted: "pl".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "pl",
        "the texts of this process are Polish"
    );
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// W19: "Ustawienia › Czytanie › Sprawdzanie w słowniku" had about 75 px beside Listen and
/// "Zapisz na liście „Moje słowa”" on Windows. It wrapped on 3 lines and the third line was
/// cut to "Sprawdzanie…", which hid where the dictionaries are. A path that does not fit
/// beside them takes a row of its own over them, and shows whole on one line there
/// (`LinuxLookupDownload.dc.html`, "A long path").
#[test]
fn a_long_path_of_the_settings_takes_a_row_over_listen_and_save() {
    in_polish();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut fake = middlemarch();
    fake.lookup = Some(Lookup {
        source: String::new(),
        sources: Vec::new(),
        readings: vec![Reading {
            text: "Some".into(),
            start: 0,
            end: 4,
            entry: None,
            saved: false,
        }],
    });
    fake.dictionaries = vec![DictionaryInfo {
        name: "Open English WordNet".into(),
        state: DictionaryState::NotDownloaded,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(22_900_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }];
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(1, cx));
    settle(vcx);
    let card = bounds(vcx, "lookup-card");
    let source = bounds(vcx, "lookup-foot-source");
    let listen = bounds(vcx, "lookup-listen");
    let save = bounds(vcx, "lookup-save");
    let path = text!("reader-lookup-settings-path");
    assert!(
        f(source.size.width) >= width_of(path, 11.5) - 0.5,
        "the path is whole: {source:?}, {} px",
        width_of(path, 11.5)
    );
    assert!(
        (f(source.size.height) - 16.).abs() < 0.5,
        "the path is one line: {source:?}"
    );
    assert!(
        f(source.bottom()) <= f(listen.top()) && f(source.bottom()) <= f(save.top()),
        "the path {source:?} over Listen {listen:?} and Save {save:?}"
    );
    assert!(
        (f(listen.top()) - f(save.top())).abs() < 0.5 && f(listen.right()) <= f(save.left()),
        "Listen {listen:?} beside Save {save:?}"
    );
    for part in [source, listen, save] {
        assert!(
            f(part.left()) >= f(card.left()) && f(part.right()) <= f(card.right()),
            "{part:?} in {card:?}"
        );
    }
    // Listen and the save button keep their place at the right of the foot.
    assert!(
        f(save.right()) >= f(card.right()) - 16.,
        "{save:?} at the right of {card:?}"
    );
}
