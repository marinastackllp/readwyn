//! The font of the app that `read_faces` makes from a hostile font file (`docs/security.md`,
//! "Files from outside"): only the tables that a text system needs, a `name` table with one
//! clean family, and vertical metrics in range.

use super::*;

const LEXEND: &[u8] = include_bytes!("../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

/// The place of a table of a test font: in the font, after it, or a raw offset.
#[derive(Clone, Copy)]
enum At {
    Font(u32),
    Extra(u32),
    Raw(u32),
}

type Record = ([u8; 4], At, u32);

/// The table records of `font`.
fn font_records(font: &[u8]) -> Vec<Record> {
    let count = u16::from_be_bytes([font[4], font[5]]) as usize;
    (0..count)
        .map(|i| {
            let r = 12 + 16 * i;
            let tag: [u8; 4] = font[r..r + 4].try_into().unwrap();
            let offset = u32::from_be_bytes(font[r + 8..r + 12].try_into().unwrap());
            let length = u32::from_be_bytes(font[r + 12..r + 16].try_into().unwrap());
            (tag, At::Font(offset), length)
        })
        .collect()
}

/// A font file: a new table directory of `records` (sorted by tag), then `font`, then
/// `extra`.
fn assemble(font: &[u8], mut records: Vec<Record>, extra: &[u8]) -> Vec<u8> {
    records.sort_by_key(|record| record.0);
    let directory = (12 + 16 * records.len()) as u32;
    let mut out = font[..4].to_vec();
    out.extend_from_slice(&(records.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0; 6]);
    for (tag, at, length) in &records {
        let offset = match at {
            At::Font(offset) => directory + offset,
            At::Extra(offset) => directory + font.len() as u32 + offset,
            At::Raw(offset) => *offset,
        };
        out.extend_from_slice(tag);
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(&offset.to_be_bytes());
        out.extend_from_slice(&length.to_be_bytes());
    }
    out.extend_from_slice(font);
    out.extend_from_slice(extra);
    out
}

/// `font` with `data` as its table `tag`, in place of its own table of that tag.
fn with_table(font: &[u8], tag: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut records: Vec<Record> = font_records(font)
        .into_iter()
        .filter(|record| &record.0 != tag)
        .collect();
    records.push((*tag, At::Extra(0), data.len() as u32));
    assemble(font, records, data)
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

/// A `name` table of `records`: platform, encoding, language, name ID, and the bytes.
fn name_records(records: &[(u16, u16, u16, u16, Vec<u8>)]) -> Vec<u8> {
    let count = records.len() as u16;
    let mut out = Vec::new();
    for value in [0, count, 6 + 12 * count] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    let mut offset = 0u16;
    for (platform, encoding, language, id, bytes) in records {
        let length = bytes.len() as u16;
        for value in [*platform, *encoding, *language, *id, length, offset] {
            out.extend_from_slice(&value.to_be_bytes());
        }
        offset += length;
    }
    for (.., bytes) in records {
        out.extend_from_slice(bytes);
    }
    out
}

/// Lexend with a `name` table of `records`.
fn named(records: &[(u16, u16, u16, u16, Vec<u8>)]) -> Vec<u8> {
    with_table(LEXEND, b"name", &name_records(records))
}

/// Windows records of English (US) for the family IDs 1 and 16.
fn windows_family(bytes: Vec<u8>) -> Vec<(u16, u16, u16, u16, Vec<u8>)> {
    vec![(3, 1, 0x0409, 1, bytes.clone()), (3, 1, 0x0409, 16, bytes)]
}

/// Mac Roman records of English for the family IDs 1 and 16.
fn mac_family(text: &str) -> Vec<(u16, u16, u16, u16, Vec<u8>)> {
    let bytes = text.as_bytes().to_vec();
    vec![(1, 0, 0, 1, bytes.clone()), (1, 0, 0, 16, bytes)]
}

/// The names that the `name` table of the font of the app gives.
fn names_of(face: &FontFace) -> Names {
    let font = FontRef::new(&face.data).unwrap();
    names(font.table_data(tag(b"name")).unwrap().as_bytes()).unwrap()
}

/// The text system finds the font by the family that the app shows, and by no other.
fn assert_found_by_its_family(face: &FontFace) {
    let names = names_of(face);
    assert_eq!(names.family, face.family);
    assert_eq!(names.families, vec![face.family.clone()]);
}

fn contains(data: &[u8], needle: &[u8]) -> bool {
    data.windows(needle.len()).any(|window| window == needle)
}

#[test]
fn a_table_that_a_text_system_does_not_need_goes() {
    let svg = b"<svg onload=\"alert(1)\"><a href=\"javascript:x\"/><image href=\"https://example.com/a.png\"/></svg>";
    let font = with_table(LEXEND, b"SVG ", svg);
    let faces = read_faces(&font).unwrap();
    assert_eq!(faces[0].family, "Lexend");
    let data = &faces[0].data;
    assert!(!contains(data, b"javascript:"));
    assert!(!contains(data, b"example.com"));
    let kept = FontRef::new(data).unwrap();
    assert!(kept.table_data(tag(b"SVG ")).is_none());
    assert!(kept.table_data(tag(b"DSIG")).is_none());
    assert!(kept.table_data(tag(b"GSUB")).is_some());
}

#[test]
fn the_bytes_after_the_tables_stay_out_of_the_font() {
    let mut font = LEXEND.to_vec();
    font.extend_from_slice(b"PK\x03\x04 META-INF/container.xml of a book behind the font");
    let faces = read_faces(&font).unwrap();
    assert!(!contains(&faces[0].data, b"META-INF/container.xml"));
}

#[test]
fn a_family_with_a_control_of_the_direction_is_shown_and_found_clean() {
    let font = named(&windows_family(utf16("Zoo Sans \u{202E}fdp.exe.ttf")));
    let faces = read_faces(&font).unwrap();
    assert_eq!(faces[0].family, "Zoo Sans fdp.exe.ttf");
    assert_found_by_its_family(&faces[0]);

    let mut records = windows_family(utf16("Zoo Sans \u{202E}fdp.exe.ttf"));
    records.extend(mac_family("Zoo Hostile Sans"));
    let faces = read_faces(&named(&records)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans", "a clean record first");
    assert_found_by_its_family(&faces[0]);
}

#[test]
fn a_family_with_a_line_separator_is_one_row() {
    let font = named(&windows_family(utf16("Zoo Sans\u{2028}Literata")));
    let faces = read_faces(&font).unwrap();
    assert_eq!(faces[0].family, "Zoo Sans Literata");
    assert_found_by_its_family(&faces[0]);
}

#[test]
fn a_family_in_an_encoding_that_does_not_decode_falls_back_to_another_record() {
    let mut records = vec![
        (3, 2, 0x0409, 1, b"Zoo".to_vec()),
        (3, 2, 0x0409, 16, b"Zoo".to_vec()),
    ];
    records.extend(mac_family("Zoo Hostile Sans"));
    let faces = read_faces(&named(&records)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans");
    assert_found_by_its_family(&faces[0]);
}

#[test]
fn a_family_with_a_reversed_byte_order_mark_falls_back_to_another_record() {
    let mut reversed = vec![0xFF, 0xFE];
    reversed.extend("Zoo Hostile".encode_utf16().flat_map(u16::to_le_bytes));
    let mut records = windows_family(reversed);
    records.extend(mac_family("Zoo Hostile Sans"));
    let faces = read_faces(&named(&records)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans");
}

#[test]
fn a_family_of_blank_fillers_is_no_name() {
    let mut records = windows_family(utf16("\u{3164}\u{3164}\u{3164}\u{3164}\u{3164}"));
    records.extend(mac_family(&" ".repeat(21)));
    assert_eq!(read_faces(&named(&records)), Err(FontError::NoName));
}

/// A `name` table of thousands of records, with the family at its end and no PostScript
/// name: the font of the app has the family and a PostScript name, which `fontdb` needs.
#[test]
fn a_family_after_thousands_of_records_is_found() {
    let mut records: Vec<_> = (0..5000)
        .map(|_| (3, 1, 0x0409, 500, utf16("Filler")))
        .collect();
    records.extend(windows_family(utf16("Zoo Hostile Sans")));
    records.push((3, 1, 0x0409, 2, utf16("Regular")));
    let faces = read_faces(&named(&records)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans");
    let font = FontRef::new(&faces[0].data).unwrap();
    let name = Name::read(font.table_data(tag(b"name")).unwrap()).unwrap();
    let postscript: Vec<String> = name
        .name_record()
        .iter()
        .filter(|record| record.name_id() == NameId::new(6))
        .map(|record| record.string(name.string_data()).unwrap().to_string())
        .collect();
    assert_eq!(postscript, vec!["ZooHostileSans-Regular".to_owned()]);
    assert!(name.name_record().len() < 10);
}

#[test]
fn a_family_that_hides_or_imitates_a_family_of_the_app_takes_it() {
    let face =
        |records: &[(u16, u16, u16, u16, Vec<u8>)]| read_faces(&named(records)).unwrap().remove(0);
    let hidden = face(&windows_family(utf16("Lit\u{200B}erata")));
    assert_eq!(reserved_family(&hidden), Some("Literata"));
    let lookalike = face(&windows_family(utf16("L\u{0435}xend")));
    assert_eq!(reserved_family(&lookalike), Some("Lexend"));
    let capital = face(&windows_family(utf16("ATKINSON HYPERLEGIBLE")));
    assert_eq!(reserved_family(&capital), Some("Atkinson Hyperlegible"));
    let other = face(&[
        (3, 1, 0x0409, 1, utf16("Literata")),
        (3, 1, 0x0409, 16, utf16("Zoo Hostile Sans")),
    ]);
    assert_eq!(other.family, "Zoo Hostile Sans");
    assert_eq!(
        reserved_family(&other),
        Some("Literata"),
        "every family record"
    );
    let own = face(&windows_family(utf16("Zoo Hostile Sans")));
    assert_eq!(reserved_family(&own), None);
}

/// The value of the signed 16-bit field at `at` of the table `name` of `data`.
fn field(data: &[u8], name: &[u8; 4], at: usize) -> i16 {
    let font = FontRef::new(data).unwrap();
    let table = font.table_data(tag(name)).unwrap();
    let bytes = table.as_bytes();
    i16::from_be_bytes([bytes[at], bytes[at + 1]])
}

#[test]
fn vertical_metrics_at_the_edges_stay_within_four_ems() {
    let font = FontRef::new(LEXEND).unwrap();
    let hhea = font.table_data(tag(b"hhea")).unwrap().as_bytes().as_ptr() as usize
        - LEXEND.as_ptr() as usize;
    let os2 = font.table_data(tag(b"OS/2")).unwrap().as_bytes().as_ptr() as usize
        - LEXEND.as_ptr() as usize;
    let mut edges = LEXEND.to_vec();
    edges[hhea + 4..hhea + 10].copy_from_slice(&[0x7f, 0xff, 0x80, 0x00, 0x7f, 0xff]);
    edges[os2 + 68..os2 + 78]
        .copy_from_slice(&[0x7f, 0xff, 0x80, 0x00, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff]);
    let faces = read_faces(&edges).unwrap();
    let data = &faces[0].data;
    // Lexend has 1,000 units to the em.
    assert_eq!(field(data, b"hhea", 4), 4000);
    assert_eq!(field(data, b"hhea", 6), -4000);
    assert_eq!(field(data, b"hhea", 8), 4000);
    assert_eq!(field(data, b"OS/2", 68), 4000);
    assert_eq!(field(data, b"OS/2", 70), -4000);
    assert_eq!(field(data, b"OS/2", 74), 4000);
    assert_eq!(field(data, b"OS/2", 76), 4000);
    let plain = read_faces(LEXEND).unwrap();
    assert_eq!(field(&plain[0].data, b"hhea", 6), field(LEXEND, b"hhea", 6));
}

#[test]
fn a_collection_whose_count_lies_gives_the_faces_that_it_holds() {
    let directory = 12 + 4 * 64;
    let mut file = b"ttcf\0\x01\0\0\xff\xff\xff\xff".to_vec();
    for _ in 0..64 {
        file.extend_from_slice(&(directory as u32).to_be_bytes());
    }
    let mut face = LEXEND.to_vec();
    for (i, (_, at, _)) in font_records(LEXEND).iter().enumerate() {
        let At::Font(offset) = at else { continue };
        let r = 12 + 16 * i;
        face[r + 8..r + 12].copy_from_slice(&(offset + directory as u32).to_be_bytes());
    }
    file.extend_from_slice(&face);
    let faces = read_faces(&file).unwrap();
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].family, "Lexend");
}

#[test]
fn records_of_tables_that_the_app_does_not_read_are_not_copied() {
    // 300 records of unknown tables over one region of 1 MiB, and 9,000 empty records at
    // the offset 0.
    let mut records = font_records(LEXEND);
    for i in 0..300u32 {
        let tag: [u8; 4] = format!("t{i:03}").into_bytes().try_into().unwrap();
        records.push((tag, At::Extra(0), 1024 * 1024));
    }
    for i in 1000..1100u32 {
        let tag: [u8; 4] = format!("{i}").into_bytes().try_into().unwrap();
        records.push((tag, At::Raw(0), 0));
    }
    let font = assemble(LEXEND, records, &vec![0; 1024 * 1024]);
    let faces = read_faces(&font).unwrap();
    assert!(
        faces[0].data.len() < LEXEND.len(),
        "{}",
        faces[0].data.len()
    );
}

/// A family record longer than `MAX_NAME_RECORD` gives no name, even if the clean text
/// rule would leave a short name of it: the reader does not decode such a record.
#[test]
fn a_family_record_over_the_limit_of_bytes_gives_no_name() {
    let mut long = "Long".to_owned();
    long.push_str(&"\u{AD}".repeat(MAX_NAME_RECORD));
    assert!(utf16(&long).len() > MAX_NAME_RECORD);
    let records = [
        (3, 1, 0x0409, 16, utf16(&long)),
        (3, 1, 0x0409, 1, utf16("Zoo Hostile Sans")),
    ];
    let faces = read_faces(&named(&records)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans");
    assert_eq!(faces[0].names, vec!["Zoo Hostile Sans".to_owned()]);
}

/// A `name` table whose 10,000 Mac family records all name one string of 65,535 bytes,
/// and then the records of the font: the reader skips the long
/// records and takes the family of the font.
#[test]
fn many_family_records_that_share_a_long_string_are_skipped() {
    let shared = 10_000u16;
    let family = utf16("Zoo Hostile Sans Text");
    let style = utf16("Regular");
    let count = shared + 3;
    let storage = 6 + 12 * u32::from(count);
    let mut table = Vec::new();
    for value in [0u16, count, u16::MAX] {
        table.extend_from_slice(&value.to_be_bytes());
    }
    // The string data starts at 65,535, inside the records: each offset counts from there.
    let start = u32::from(u16::MAX);
    let at = |place: u32| u16::try_from(place - start).unwrap();
    let family_at = storage;
    let style_at = family_at + family.len() as u32;
    let long_at = style_at + style.len() as u32;
    for _ in 0..shared {
        for value in [1, 0, 0, 1, u16::MAX, at(long_at)] {
            table.extend_from_slice(&value.to_be_bytes());
        }
    }
    for (id, bytes, place) in [
        (1, &family, family_at),
        (16, &family, family_at),
        (2, &style, style_at),
    ] {
        let length = bytes.len() as u16;
        for value in [3, 1, 0x0409, id, length, at(place)] {
            table.extend_from_slice(&value.to_be_bytes());
        }
    }
    assert_eq!(table.len() as u32, storage);
    table.extend_from_slice(&family);
    table.extend_from_slice(&style);
    table.extend(std::iter::repeat_n(b'A', usize::from(u16::MAX)));
    let faces = read_faces(&with_table(LEXEND, b"name", &table)).unwrap();
    assert_eq!(faces[0].family, "Zoo Hostile Sans Text");
    assert_found_by_its_family(&faces[0]);
}
