use super::*;

const LEXEND: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Bold.ttf");

/// A collection of `fonts`: the header, the offsets, and each font with its table
/// offsets moved to the place of the font in the collection.
pub(crate) fn collection(fonts: &[&[u8]]) -> Vec<u8> {
    let mut out = b"ttcf\0\x01\0\0".to_vec();
    out.extend_from_slice(&(fonts.len() as u32).to_be_bytes());
    let head = 12 + 4 * fonts.len();
    let mut at = head;
    for font in fonts {
        out.extend_from_slice(&(at as u32).to_be_bytes());
        at += font.len();
    }
    let mut base = head;
    for font in fonts {
        let mut font = font.to_vec();
        let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
        for record in (0..tables).map(|i| 12 + 16 * i) {
            let offset = u32::from_be_bytes(font[record + 8..record + 12].try_into().unwrap());
            let moved = offset + base as u32;
            font[record + 8..record + 12].copy_from_slice(&moved.to_be_bytes());
        }
        base += font.len();
        out.extend_from_slice(&font);
    }
    out
}

/// The font without a cmap subtable: the table stays, its records do not.
fn without_letters() -> Vec<u8> {
    let original = FontRef::new(LEXEND).unwrap();
    let cmap = original.table_data(tag(b"cmap")).unwrap();
    let at = cmap.as_bytes().as_ptr() as usize - LEXEND.as_ptr() as usize;
    let mut font = LEXEND.to_vec();
    font[at + 2..at + 4].copy_from_slice(&0u16.to_be_bytes());
    font
}

/// The font of the app keeps the outlines and the character map of the file, and reads
/// again as itself.
#[test]
fn a_font_gives_its_family_and_the_font_of_the_app() {
    let faces = read_faces(LEXEND).unwrap();
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].family, "Lexend");
    let font = FontRef::new(&faces[0].data).unwrap();
    let original = FontRef::new(LEXEND).unwrap();
    for name in [b"glyf", b"cmap", b"GSUB"] {
        assert_eq!(
            font.table_data(tag(name)).unwrap().as_bytes(),
            original.table_data(tag(name)).unwrap().as_bytes()
        );
    }
    let again = read_faces(&faces[0].data).unwrap();
    assert_eq!(again[0].family, "Lexend");
    assert_eq!(again[0].data, faces[0].data);
}

#[test]
fn a_collection_gives_each_face_of_its_family_as_a_font() {
    let faces = read_faces(&collection(&[LEXEND, BOLD])).unwrap();
    assert_eq!(faces.len(), 2);
    for face in &faces {
        assert_eq!(face.family, "Lexend");
        let again = read_faces(&face.data).unwrap();
        assert_eq!(again[0].family, "Lexend");
        assert_eq!(again[0].data, face.data);
    }
    assert_ne!(faces[0].data, faces[1].data);
    let font = FontRef::new(&faces[0].data).unwrap();
    let original = FontRef::new(LEXEND).unwrap();
    for name in [b"glyf", b"cmap"] {
        assert_eq!(
            font.table_data(tag(name)).unwrap().as_bytes(),
            original.table_data(tag(name)).unwrap().as_bytes()
        );
    }
}

#[test]
fn a_later_face_that_fails_stays_out_of_a_collection() {
    let ornaments = without_letters();
    let faces = read_faces(&collection(&[LEXEND, &ornaments])).unwrap();
    assert_eq!(faces.len(), 1);
    assert_eq!(
        read_faces(&collection(&[&ornaments, LEXEND])),
        Err(FontError::NoLatinLetters),
        "the first face decides"
    );
}

#[test]
fn a_file_of_another_kind_is_not_a_font() {
    for bytes in [
        &b""[..],
        b"PK\x03\x04 not a font",
        b"wOF2aaaaaaaa",
        b"%PDF-1.7",
    ] {
        assert_eq!(read_faces(bytes), Err(FontError::NotAFont), "{bytes:?}");
    }
}

#[test]
fn a_cut_font_is_damaged() {
    for length in [4, 12, 40, 300, LEXEND.len() / 2, LEXEND.len() - 1] {
        assert_eq!(
            read_faces(&LEXEND[..length]),
            Err(FontError::Damaged),
            "{length}"
        );
    }
}

#[test]
fn a_table_record_past_the_end_is_damaged() {
    let mut font = LEXEND.to_vec();
    font[12 + 8..12 + 12].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(read_faces(&font), Err(FontError::Damaged));
}

#[test]
fn a_font_without_the_letter_m_cannot_set_a_book() {
    assert_eq!(
        read_faces(&without_letters()),
        Err(FontError::NoLatinLetters)
    );
}

#[test]
fn a_font_without_names_has_no_name() {
    let original = FontRef::new(LEXEND).unwrap();
    let name = original.table_data(tag(b"name")).unwrap().as_bytes();
    let at = name.as_ptr() as usize - LEXEND.as_ptr() as usize;
    let mut font = LEXEND.to_vec();
    font[at + 2..at + 4].copy_from_slice(&0u16.to_be_bytes());
    assert_eq!(read_faces(&font), Err(FontError::NoName));
}

/// A name gets the clean text rule (`docs/security.md`, "Clean text"): a break becomes a
/// space, and a control character goes.
#[test]
fn a_name_that_the_ui_cannot_show_is_cleaned_or_no_name() {
    assert_eq!(usable_name(" Bookerly "), Some("Bookerly".to_owned()));
    assert_eq!(usable_name("  "), None);
    assert_eq!(usable_name("Book\nerly"), Some("Book erly".to_owned()));
    assert_eq!(usable_name("Book\u{1b}[31m"), Some("Book[31m".to_owned()));
    assert_eq!(usable_name("\u{3164}\u{3164}\u{200B}"), None);
    assert_eq!(usable_name(&"x".repeat(MAX_FAMILY + 1)), None);
    assert!(usable_name(&"x".repeat(MAX_FAMILY)).is_some());
}

#[test]
fn a_file_over_the_limit_is_refused_before_it_is_read() {
    let mut bytes = LEXEND.to_vec();
    bytes.resize(MAX_FONT_FILE as usize + 1, 0);
    assert_eq!(read_faces(&bytes), Err(FontError::TooLarge));
}

/// The reader reads `MAX_FACES` directories: a face after them stays out. Faces that give
/// the same font are one face.
#[test]
fn a_collection_stops_at_the_limit_of_faces() {
    let mut fonts = vec![LEXEND; MAX_FACES];
    fonts.push(BOLD);
    let faces = read_faces(&collection(&fonts)).unwrap();
    assert_eq!(faces.len(), 1);
    fonts.insert(0, BOLD);
    let faces = read_faces(&collection(&fonts)).unwrap();
    assert_eq!(faces.len(), 2);
}

/// The PostScript name of a family without ASCII letters is stored in the rebuilt face:
/// its hash is the 64-bit FNV-1a of the family.
#[test]
fn the_postscript_name_of_a_family_without_ascii_letters_is_its_fnv1a() {
    assert_eq!(postscript_name("日本", ""), "Font121d7e35a6d3ce91");
}
