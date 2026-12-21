#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::AppCalls;
use ryn_api::{ErrorKind, ReaderFont, ReaderSettings};
use support::Env;

const REGULAR: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

/// `font` with each copy of `from` replaced by `to`, of the same length.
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

/// A copy of a bundled font under the family name `family`, as a font of the reader. The
/// family has as many characters as "Lexend" in each record of the `name` table: the
/// Windows records in UTF-16 and the Mac records in ASCII.
fn renamed(family: &str) -> Vec<u8> {
    assert_eq!(family.len(), "Lexend".len());
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16(family));
    replaced(font, b"Lexend", family.as_bytes())
}

/// `font` with the weight class `weight` in its table `OS/2`: another face of the family.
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
    assert!(env.core.reader_fonts().unwrap().is_empty());
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap();
    assert_eq!(added.family, "Booker");
    assert_eq!(added.faces.len(), 1);
    // The core keeps its own copy: the file of the reader can go.
    std::fs::remove_file(&file).unwrap();
    let kept: Vec<_> = std::fs::read_dir(env.paths.fonts_dir()).unwrap().collect();
    assert_eq!(kept.len(), 1);

    let settings = ReaderSettings {
        font: ReaderFont::Added(added.id),
        ..ReaderSettings::default()
    };
    env.core.set_reader_settings(settings).unwrap();
    env.restart();
    assert_eq!(env.core.reader_fonts().unwrap(), vec![added.clone()]);
    assert_eq!(
        env.core.reader_settings().unwrap().font,
        ReaderFont::Added(added.id)
    );
}

#[test]
fn a_removed_font_is_gone_and_a_second_add_changes_nothing() {
    let env = Env::new();
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap();
    assert_eq!(env.core.add_reader_font(&file).unwrap(), added);
    assert_eq!(env.core.reader_fonts().unwrap().len(), 1);
    env.core.remove_reader_font(added.id).unwrap();
    assert!(env.core.reader_fonts().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 0);
    env.core.remove_reader_font(added.id).unwrap();
}

#[test]
fn a_second_face_of_a_family_joins_its_font() {
    let env = Env::new();
    let one = renamed("Booker");
    let two = with_weight(one.clone(), 700);
    let first = write(&env, "Booker-Regular.ttf", &one);
    let second = write(&env, "Booker-Bold.ttf", &two);
    let id = env.core.add_reader_font(&first).unwrap().id;
    let font = env.core.add_reader_font(&second).unwrap();
    assert_eq!(font.id, id);
    assert_eq!(font.faces.len(), 2);
    assert_eq!(env.core.reader_fonts().unwrap().len(), 1);
    env.core.remove_reader_font(id).unwrap();
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 0);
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
    assert!(env.core.reader_fonts().unwrap().is_empty());
    assert!(!env.paths.fonts_dir().exists());
}

/// A font of the reader cannot take the name of a face of the app: it would replace it.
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
    assert!(env.core.reader_fonts().unwrap().is_empty());
}

/// A file of the fonts folder that a program changed does not reach the text system, and
/// a link there is not followed.
#[test]
fn a_changed_file_of_the_fonts_folder_does_not_load() {
    let env = Env::new();
    let file = write(&env, "Booker.ttf", &renamed("Booker"));
    let added = env.core.add_reader_font(&file).unwrap();
    let folder = env.paths.fonts_dir();
    std::fs::write(folder.join("bad.font"), b"not a font").unwrap();
    std::fs::write(folder.join("cut.font"), &REGULAR[..3000]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&file, folder.join("link.font")).unwrap();
    std::fs::write(folder.join("note.txt"), renamed("Marker")).unwrap();
    assert_eq!(env.core.reader_fonts().unwrap(), vec![added]);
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
    let added = env.core.add_reader_font(&path).unwrap();
    assert_eq!(added.family, "Booker");
    assert_eq!(added.faces.len(), 1);
    assert_eq!(std::fs::read_dir(env.paths.fonts_dir()).unwrap().count(), 1);
}

/// A family that looks like a family of the app in one record takes that family, even if
/// another record gives another name.
#[test]
fn a_font_that_looks_like_a_face_of_the_app_is_refused() {
    let env = Env::new();
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16("L\u{0435}xend"));
    let font = replaced(font, b"Lexend", b"Booker");
    let file = write(&env, "Lookalike.ttf", &font);
    let error = env.core.add_reader_font(&file).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(error.message.contains("“Lexend”"), "{}", error.message);
    assert!(env.core.reader_fonts().unwrap().is_empty());
}

/// A family name with a control of the direction is kept without it, and the font of the
/// fonts folder gives the same name.
#[test]
fn a_family_with_a_control_of_the_direction_is_kept_clean() {
    let env = Env::new();
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16("Bo\u{202E}ker"));
    let font = replaced(font, b"Lexend", b"Bo\x00ker");
    let file = write(&env, "Bidi.ttf", &font);
    let added = env.core.add_reader_font(&file).unwrap();
    assert_eq!(added.family, "Boker");
    assert_eq!(env.core.reader_fonts().unwrap(), vec![added]);
}

/// "Add font…" of a named pipe without a writer: the open must not wait for a writer.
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
            // Free the waiting open so that the scope can end, then fail.
            let _ = std::fs::OpenOptions::new().write(true).open(&pipe);
            panic!("the read of a pipe as a font waited for a writer");
        }
        let error = result.unwrap().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{error:?}");
        assert!(error.message.contains("not a font"), "{}", error.message);
    });
}
