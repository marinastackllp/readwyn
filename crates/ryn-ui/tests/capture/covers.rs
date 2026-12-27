use std::path::PathBuf;
use std::sync::OnceLock;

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
    ("The Harbour at Wexley", "111c23bf3d9f9a52cb92d3d6cfff5b61"),
    ("The Grammar of Rivers", "6e05d8c113ef401e111ea727af032d17"),
    (
        "The Voyage of the Constance, and of Those Who Sailed in Her",
        "b15829b707918550711ca0078fa1f4a8"
    ),
    ("The Miller’s Orchards", "7de796f754d662bee9075ba9011c35c8"),
    ("The Clocks of Lindau", "1aac497b3c0c6eee82aeacadec940848"),
    ("Evenings at Thornby", "7af7840d5472e049eecdb82ed483f4a5"),
    ("The Keeping of Bees", "e1635c2ece38a8e49fd773f2d056ff62"),
    (
        "Letters from the High Pass",
        "ac7d9ff5235ee7d6a6720e9f8db44e5b"
    ),
    ("The Old Observatory", "2be4ec8eaba149b86ba6ca9e2a38c157"),
];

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

pub(crate) fn cover_of(title: &str) -> Option<PathBuf> {
    let (_, name, _) = COVERS.iter().find(|(t, _, _)| *t == title)?;
    Some(folder()?.join(name))
}
