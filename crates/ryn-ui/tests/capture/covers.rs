//! The covers of the sample books of the capture screens.
//!
//! The covers are the files of `design/quire/covers/`, which `ryn-make-brand covers` draws
//! (`tools/make-brand/src/covers.rs`): the boards show the same files. The binary holds the
//! files, and writes them to a folder of the temporary folder of the system before the
//! first screen needs one. So a capture needs no file beside the binary, and a capture
//! never shows another picture: no variable names a folder of covers.

use std::path::PathBuf;
use std::sync::OnceLock;

/// The covers by title, each with its data: `(title, id)` names `design/quire/covers/<id>.jpg`,
/// and a board names the same cover as `/_blob/<id>`.
macro_rules! covers {
    ($(($title:literal, $id:literal)),* $(,)?) => {
        const COVERS: &[(&str, &str, &[u8])] = &[$((
            $title,
            concat!($id, ".jpg"),
            include_bytes!(concat!("../../../../design/quire/covers/", $id, ".jpg")),
        )),*];
    };
}

covers![
    ("Middlemarch", "9b44e71b3afd349252d784403214dea6"),
    (
        "Tomorrow, and Tomorrow, and Tomorrow",
        "0000f742168d09e111a122597f799205"
    ),
    ("பொன்னியின் செல்வன்", "a85168fdd9dcfd63cdc01e1ed7807c93"),
    ("Persuasion", "ee11d266856f27904ffe479b32ef46e8"),
    ("Piranesi", "97b2cddc4bb4dfee750585f69f7bd3b6"),
    ("Klara and the Sun", "201323320a97fa8b93ee7db4918d7c88"),
    ("Frankenstein", "98a746acd552474ada91c2659a1f9134"),
    ("Project Hail Mary", "62d184e5493d58aece6597d8d737633f"),
    ("Station Eleven", "47d662afef4b8d890b8c4fc2fc597db2"),
    ("Jane Eyre", "ad9e50c620ef9c68d15cca9b55e53f9c"),
    ("The Remains of the Day", "262a5a6e78911767da324e1b53fe6016"),
    ("The Warden", "a4d39055927b6c735802152afdaba8ea"),
    ("Barchester Towers", "e87d2c08db4842c22d454fbd703dd838"),
    ("Doctor Thorne", "f1f85e1cc102324f7c878796bd5f3220"),
    (
        "The Small House at Allington",
        "0f55f0cf5a2c1f1ac0d9cf0d19fd5606"
    ),
    (
        "The Last Chronicle of Barset",
        "1d80dc8f4cdafae151e7b84ce20f14f5"
    ),
    ("A Wizard of Earthsea", "d7203c66357f55a865aa9793f8da7802"),
    ("The Tombs of Atuan", "c322025677e53f79d4bc27fc6216b822"),
    ("The Farthest Shore", "38749d7a631861f54fff513a6920f937"),
];

/// The folder of the covers on this machine. The first call writes each cover that the
/// folder does not hold with the data of this binary.
fn folder() -> Option<&'static PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let folder = std::env::temp_dir().join("ryn-capture-covers");
            std::fs::create_dir_all(&folder).ok()?;
            for (_, name, data) in COVERS {
                let path = folder.join(name);
                if std::fs::read(&path).ok().as_deref() != Some(*data) {
                    std::fs::write(&path, data).ok()?;
                }
            }
            Some(folder)
        })
        .as_ref()
}

/// The file of the cover of the sample book `title`. A book without a cover has none: the
/// app draws its cover.
pub(crate) fn cover_of(title: &str) -> Option<PathBuf> {
    let (_, name, _) = COVERS.iter().find(|(t, _, _)| *t == title)?;
    Some(folder()?.join(name))
}
