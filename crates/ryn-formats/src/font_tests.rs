use super::*;

const LEXEND: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Bold.ttf");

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

fn small_font(font: &[u8], glyf: [u8; 4]) -> Vec<u8> {
    let original = FontRef::new(font).unwrap();
    let tables = [
        b"cmap", b"glyf", b"head", b"hhea", b"hmtx", b"loca", b"maxp", b"name",
    ];
    let mut out = font[..4].to_vec();
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    let mut body: Vec<u8> = Vec::new();
    for name in tables {
        let data = match name {
            b"glyf" => &glyf[..],
            _ => original.table_data(tag(name)).unwrap().as_bytes(),
        };
        let offset = 12 + 16 * tables.len() + body.len();
        out.extend_from_slice(name);
        for value in [0, offset as u32, data.len() as u32] {
            out.extend_from_slice(&value.to_be_bytes());
        }
        body.extend_from_slice(data);
        body.resize(padded(body.len()), 0);
    }
    out.extend_from_slice(&body);
    out
}

fn without_letters() -> Vec<u8> {
    let original = FontRef::new(LEXEND).unwrap();
    let cmap = original.table_data(tag(b"cmap")).unwrap();
    let at = cmap.as_bytes().as_ptr() as usize - LEXEND.as_ptr() as usize;
    let mut font = LEXEND.to_vec();
    font[at + 2..at + 4].copy_from_slice(&0u16.to_be_bytes());
    font
}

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
    let mut bytes = vec![0; MAX_FONT_FILE as usize + 1];
    bytes[..4].copy_from_slice(&LEXEND[..4]);
    assert_eq!(read_faces(&bytes), Err(FontError::TooLarge));
}

#[test]
fn a_collection_stops_at_the_limit_of_faces() {
    let (first, other) = (small_font(LEXEND, *b"one."), small_font(LEXEND, *b"two."));
    let mut fonts = vec![&first[..]; 64];
    fonts.push(&other);
    assert_eq!(read_faces(&collection(&fonts)).unwrap().len(), 1);
    fonts.insert(0, &other);
    assert_eq!(read_faces(&collection(&fonts)).unwrap().len(), 2);
}

#[test]
fn the_faces_of_a_collection_have_a_limit_of_data() {
    let fonts: Vec<Vec<u8>> = (0..5).map(|k| small_font(LEXEND, [k; 4])).collect();
    let fonts: Vec<&[u8]> = fonts.iter().map(Vec::as_slice).collect();
    let one = read_faces(fonts[0]).unwrap()[0].data.len();
    let faces = |file: &[u8], max_data| faces_within(file, max_data).map(|faces| faces.len());
    assert_eq!(faces(&collection(&fonts), 5 * one), Ok(5));
    assert_eq!(faces(&collection(&fonts), 5 * one - 1), Ok(4));
    assert_eq!(faces(fonts[0], one - 1), Err(FontError::TooLarge));

    let mut same = collection(&[fonts[0], fonts[0], fonts[0], fonts[1]]);
    let head = 12 + 4 * 4;
    let directory = 12 + 16 * usize::from(be_u16(fonts[0], 4).unwrap());
    for k in 1..3 {
        same.copy_within(head..head + directory, head + k * fonts[0].len());
    }
    assert_eq!(
        faces(&same, 2 * one),
        Ok(2),
        "a second directory of the same tables takes no data"
    );
}

#[test]
fn the_checksum_of_a_table_is_the_sum_of_its_words() {
    assert_eq!(
        checksum(b"\x00\x00\x00\x01\xFF\xFF\xFF\xFF\x00\x00\x01\x02"),
        0x102
    );
    assert_eq!(checksum(b"\x00\x00\x00\x01\x80"), 0x8000_0001);
}

#[test]
fn a_changed_table_directory_gives_a_font_that_reads_again_or_an_error() {
    let small = small_font(LEXEND, *b"one.");
    let mut read = 0;
    for at in 0..12 + 16 * 8 {
        for value in [0, 0xFF] {
            let mut font = small.clone();
            font[at] = value;
            let Ok(faces) = read_faces(&font) else {
                continue;
            };
            read += 1;
            for face in faces {
                let again = read_faces(&face.data);
                assert_eq!(again, Ok(vec![face]), "{value} at {at}");
            }
        }
    }
    assert!(read > 0, "no font reads");
}

#[test]
fn each_family_and_style_has_its_own_postscript_name() {
    let long = "Zoo".repeat(30);
    let fonts = [
        ("方正书宋_GBK", "Regular"),
        ("方正楷体_GBK", "Regular"),
        ("Literata 明朝", "Regular"),
        ("日本", "標準"),
        ("日本", "太字"),
        ("Zoo-Sans", "Regular"),
        ("Zoo Sans", "Regular"),
        ("Zoo", "Sans Regular"),
        (&long, "Regular"),
        (&long, "Bold"),
    ];
    let names: HashSet<String> = fonts
        .iter()
        .map(|(family, style)| postscript_name(family, style))
        .collect();
    assert_eq!(names.len(), fonts.len(), "{names:?}");
    assert!(!names.contains("Literata-Regular"), "{names:?}");
    assert!(
        names
            .iter()
            .all(|name| name.len() <= 63 && name.chars().all(|c| c.is_ascii_alphanumeric())),
        "{names:?}"
    );
}
