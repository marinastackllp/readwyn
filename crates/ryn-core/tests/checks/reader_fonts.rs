#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::AppCalls;
use ryn_api::{BookId, ErrorKind, LibraryId, ReaderBook, ReaderFont, ReaderSettings};
use ryn_view::reader::model::{ReaderDoc, ReaderModel};
use ryn_view::reader::source::Source;
use ryn_view::reader::text::{add_font_files, forget_font};
use support::Env;

const REGULAR: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

fn replaced(mut font: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut at = 0;
    while let Some(found) = font[at..].windows(from.len()).position(|w| w == from) {
        font[at + found..at + found + to.len()].copy_from_slice(to);
        at += found + to.len();
    }
    font
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

fn renamed(family: &str) -> Vec<u8> {
    assert_eq!(family.len(), "Lexend".len());
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16(family));
    replaced(font, b"Lexend", family.as_bytes())
}

fn with_weight(mut font: Vec<u8>, weight: u16) -> Vec<u8> {
    let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
    let record = (0..tables)
        .map(|i| 12 + 16 * i)
        .find(|&r| &font[r..r + 4] == b"OS/2")
        .unwrap();
    let at = u32::from_be_bytes(font[record + 8..record + 12].try_into().unwrap()) as usize;
    font[at + 4..at + 6].copy_from_slice(&weight.to_be_bytes());
    font
}

fn write(env: &Env, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = env.dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn an_added_font_is_kept_in_the_app_folder_across_a_restart() {
    let mut env = Env::new();
    assert!(env.core.reader_fonts().unwrap().fonts.is_empty());
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap().font;
    assert_eq!(added.family, "Booker");
    assert_eq!(added.faces.len(), 1);
    std::fs::remove_file(&file).unwrap();
    let kept: Vec<_> = std::fs::read_dir(env.paths.fonts_dir()).unwrap().collect();
    assert_eq!(kept.len(), 1);

    let settings = ReaderSettings {
        font: ReaderFont::Added(added.id),
        ..ReaderSettings::default()
    };
    env.core.set_reader_settings(settings).unwrap();
    env.restart();
    assert_eq!(env.core.reader_fonts().unwrap().fonts, vec![added.clone()]);
    assert_eq!(
        env.core.reader_settings().unwrap().font,
        ReaderFont::Added(added.id)
    );
}

#[test]
fn a_removed_font_is_gone_and_a_second_add_changes_nothing() {
    let env = Env::new();
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap().font;
    assert_eq!(env.core.add_reader_font(&file).unwrap().font, added);
    assert_eq!(env.core.reader_fonts().unwrap().fonts.len(), 1);
    env.core.remove_reader_font(added.id, None).unwrap();
    assert!(env.core.reader_fonts().unwrap().fonts.is_empty());
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 0);
    env.core.remove_reader_font(added.id, None).unwrap();
}

#[test]
fn a_second_face_of_a_family_joins_its_font() {
    let env = Env::new();
    let one = renamed("Booker");
    let two = with_weight(one.clone(), 700);
    let first = write(&env, "Booker-Regular.ttf", &one);
    let second = write(&env, "Booker-Bold.ttf", &two);
    let id = env.core.add_reader_font(&first).unwrap().font.id;
    let added = env.core.add_reader_font(&second).unwrap();
    assert_eq!(added.font.id, id);
    assert_eq!((added.font.faces.len(), added.other_faces.len()), (1, 1));
    let fonts = env.core.reader_fonts().unwrap().fonts;
    assert_eq!(fonts.len(), 1);
    assert_eq!(fonts[0].faces.len(), 2);
    env.core.remove_reader_font(id, None).unwrap();
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 0);
}

fn doc() -> ReaderDoc {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "A book".into(),
        chapters: vec![],
        chapter_lengths: vec![],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    )
    .doc
}

#[cfg(unix)]
#[test]
fn a_refused_face_leaves_the_stored_face_that_did_not_read_at_the_add() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let regular = renamed("Booker");
    let bold = with_weight(regular.clone(), 700);
    let first = write(&env, "Booker-Regular.ttf", &regular);
    let second = write(&env, "Booker-Bold.ttf", &bold);
    let kept = env.core.add_reader_font(&first).unwrap().font;
    let stored = std::fs::read_dir(env.paths.fonts_dir())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mode = |mode| std::fs::set_permissions(&stored, PermissionsExt::from_mode(mode)).unwrap();
    mode(0o000);
    if std::fs::read(&stored).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let added = add_font_files(&env.core, vec![second]).unwrap();
    mode(0o600);
    let refused = |_| Err("The system could not load this font.".to_owned());
    for (font, new_files) in doc().apply_add_font_files(added, &[], refused).forget {
        forget_font(&env.core, font, &new_files).unwrap();
    }
    assert!(
        stored.exists(),
        "the refused bold face deleted the regular face"
    );
    assert_eq!(env.core.reader_fonts().unwrap().fonts, vec![kept]);
}

#[test]
fn a_refused_face_leaves_the_good_face_of_the_same_add() {
    let env = Env::new();
    let regular = renamed("Booker");
    let bold = with_weight(regular.clone(), 700);
    let bold = write(&env, "Booker-Bold.ttf", &bold);
    let regular = write(&env, "Booker-Regular.ttf", &regular);
    let refused = Env::new().core.add_reader_font(&bold).unwrap().font.faces;
    let added = add_font_files(&env.core, vec![bold, regular]).unwrap();
    let applied = doc().apply_add_font_files(added, &[], |font| {
        if font.faces.contains(&refused[0]) {
            return Err("The system could not load this font.".to_owned());
        }
        Ok(())
    });
    for (font, new_files) in applied.forget {
        forget_font(&env.core, font, &new_files).unwrap();
    }
    let fonts = env.core.reader_fonts().unwrap().fonts;
    assert_eq!(
        fonts.len(),
        1,
        "the refused bold face deleted the regular face"
    );
    assert_eq!(fonts[0].faces.len(), 1);
    assert_ne!(fonts[0].faces, refused);
    assert_eq!(applied.chosen, Some(ReaderFont::Added(fonts[0].id)));
}

#[test]
fn a_file_that_fails_gives_a_message_and_changes_nothing() {
    let env = Env::new();
    for (name, bytes, message) in [
        (
            "notes.ttf",
            &b"These are my notes, not a font."[..],
            "not a font",
        ),
        ("cut.ttf", &REGULAR[..2000], "damaged"),
    ] {
        let file = write(&env, name, bytes);
        let error = env.core.add_reader_font(&file).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid);
        assert!(error.message.contains(message), "{}", error.message);
    }
    let missing = env.dir.path().join("gone.ttf");
    let error = env.core.add_reader_font(&missing).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Io);
    assert!(
        !error.message.contains("gone.ttf"),
        "the path stays out of the message"
    );
    assert!(env.core.reader_fonts().unwrap().fonts.is_empty());
    assert!(!env.paths.fonts_dir().exists());
}

#[test]
fn a_font_with_the_name_of_a_face_of_the_app_is_refused() {
    let env = Env::new();
    let file = write(&env, "Lexend.ttf", REGULAR);
    let error = env.core.add_reader_font(&file).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(error.message.contains("“Lexend”"), "{}", error.message);
    let other = write(&env, "Other.ttf", &renamed("LEXEND"));
    assert!(
        env.core.add_reader_font(&other).is_err(),
        "the case does not matter"
    );
    assert!(env.core.reader_fonts().unwrap().fonts.is_empty());
}

#[test]
fn a_font_with_the_name_of_a_font_of_the_system_is_kept() {
    let env = Env::new();
    let file = write(&env, "Avenir.ttf", &renamed("Avenir"));
    let added = env.core.add_reader_font(&file).unwrap().font;
    assert_eq!(added.family, "Avenir");
    assert_eq!(env.core.reader_fonts().unwrap().fonts, vec![added]);
}

#[test]
fn a_changed_file_of_the_fonts_folder_does_not_load() {
    let env = Env::new();
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap().font;
    let folder = env.paths.fonts_dir();
    std::fs::write(folder.join("bad.font"), b"not a font").unwrap();
    std::fs::write(folder.join("cut.font"), &REGULAR[..3000]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&file, folder.join("link.font")).unwrap();
    std::fs::write(folder.join("note.txt"), renamed("Marker")).unwrap();
    assert_eq!(env.core.reader_fonts().unwrap().fonts, vec![added]);
}

#[test]
fn a_collection_keeps_each_face_of_its_family() {
    let env = Env::new();
    let one = renamed("Booker");
    let mut file = b"ttcf\0\x01\0\0\0\0\0\x02".to_vec();
    let head = 12u32 + 8;
    file.extend_from_slice(&head.to_be_bytes());
    file.extend_from_slice(&head.to_be_bytes());
    let mut face = one.clone();
    let tables = u16::from_be_bytes([face[4], face[5]]) as usize;
    for record in (0..tables).map(|i| 12 + 16 * i) {
        let offset = u32::from_be_bytes(face[record + 8..record + 12].try_into().unwrap());
        face[record + 8..record + 12].copy_from_slice(&(offset + head).to_be_bytes());
    }
    file.extend_from_slice(&face);
    let path = write(&env, "Booker.ttc", &file);
    let added = env.core.add_reader_font(&path).unwrap().font;
    assert_eq!(added.family, "Booker");
    assert_eq!(added.faces.len(), 1);
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 1);
}

#[test]
fn a_font_that_looks_like_a_face_of_the_app_is_refused() {
    let env = Env::new();
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16("L\u{0435}xend"));
    let font = replaced(font, b"Lexend", b"Booker");
    let file = write(&env, "Lookalike.ttf", &font);
    let error = env.core.add_reader_font(&file).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(error.message.contains("“Lexend”"), "{}", error.message);
    assert!(env.core.reader_fonts().unwrap().fonts.is_empty());
}

#[test]
fn a_family_with_a_control_of_the_direction_is_kept_clean() {
    let env = Env::new();
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16("Bo\u{202E}ker"));
    let font = replaced(font, b"Lexend", b"Bo\x00ker");
    let file = write(&env, "Bidi.ttf", &font);
    let added = env.core.add_reader_font(&file).unwrap().font;
    assert_eq!(added.family, "Boker");
    assert_eq!(env.core.reader_fonts().unwrap().fonts, vec![added]);
}

#[cfg(unix)]
#[test]
fn a_pipe_is_refused_without_a_wait() {
    let env = Env::new();
    let pipe = env.dir.path().join("Serif.ttf");
    let name = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
    // SAFETY: `name` is a valid C string that lives for the call.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let _ = done.send(env.core.add_reader_font(&pipe).map(|_| ()));
        });
        let result = wait.recv_timeout(std::time::Duration::from_secs(10));
        if result.is_err() {
            // This frees the waiting open, so that the scope can end.
            let _ = std::fs::OpenOptions::new().write(true).open(&pipe);
            panic!("the read of a pipe as a font waited for a writer");
        }
        let error = result.unwrap().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
        assert!(error.message.contains("not a font"), "{}", error.message);
    });
}
