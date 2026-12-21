use super::*;

pub fn string(text: &str) -> Vec<u8> {
    let mut out = vec![0x03, 0x00];
    out.extend((text.len() as u16).to_be_bytes());
    out.extend(text.as_bytes());
    out
}

pub fn long(value: i64) -> Vec<u8> {
    let mut out = vec![0x02];
    out.extend(value.to_be_bytes());
    out
}

pub fn int(value: i32) -> Vec<u8> {
    let mut out = vec![0x01];
    out.extend(value.to_be_bytes());
    out
}

pub fn object(name: &str, values: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0xFE, 0x00];
    out.extend((name.len() as u16).to_be_bytes());
    out.extend(name.as_bytes());
    for v in values {
        out.extend(v);
    }
    out.push(0xFF);
    out
}

pub fn file(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend(long(1));
    out.extend(int(entries.len() as i32));
    for e in entries {
        out.extend(e);
    }
    out
}

const TEMPLATE: [u8; 9] = [0x03, 0x00, 0x00, 0x05, 0x30, 0xEF, 0xBF, 0xBC, 0x30];

pub fn annotation(kind: &str, start: &str, end: &str, time: i64, note: Option<&str>) -> Vec<u8> {
    let mut values = vec![
        string(start),
        string(end),
        long(time),
        long(time),
        TEMPLATE.to_vec(),
    ];
    if let Some(note) = note {
        values.push(string(note));
    }
    object(&format!("annotation.personal.{kind}"), &values)
}

pub fn cache(groups: &[(i32, Vec<Vec<u8>>)]) -> Vec<u8> {
    let mut values = vec![int(groups.len() as i32)];
    for (kind, items) in groups {
        values.push(int(*kind));
        let mut tree = vec![int(items.len() as i32)];
        tree.extend(items.iter().cloned());
        values.push(object("saved.avl.interval.tree", &tree));
    }
    object("annotation.cache.object", &values)
}

#[test]
fn the_last_read_position_of_both_forms() {
    // The current form, as the worked example of the specification gives it.
    let current = file(&[object(
        "lpr",
        &[vec![0x07, 0x02], string("123456"), long(1_791_201_600_000)],
    )]);
    let entries = parse(&current).unwrap();
    assert_eq!(
        last_read(&entries),
        Some(("123456".into(), Some(Timestamp(1_791_201_600_000))))
    );
    let old = file(&[object("lpr", &[string("98")])]);
    assert_eq!(last_read(&parse(&old).unwrap()), Some(("98".into(), None)));
    assert_eq!(byte_offset("123456"), Some(123_456));
    assert_eq!(byte_offset("AdwFAAAlAAAA:48213"), None);
}

#[test]
fn a_position_with_fields_after_its_number_is_a_byte_offset() {
    // Firmware 5.17 writes the `lpr` of an AZW3 book in this form: the position, two
    // numbers, and Base64 (`docs/devices/kindle.md`, "The KRDS files").
    assert_eq!(byte_offset("224199:224198:83:AbCdEfGh"), Some(224_199));
    assert_eq!(byte_offset(":224199"), None);
    assert_eq!(byte_offset(""), None);
}

#[test]
fn highlights_and_notes_of_the_annotation_cache() {
    let data = file(&[
        object("font.prefs", &[string("serif"), int(3)]),
        cache(&[
            (
                1,
                vec![annotation(
                    "highlight",
                    "100",
                    "124",
                    1_791_201_600_000,
                    None,
                )],
            ),
            (
                2,
                vec![annotation(
                    "note",
                    "118",
                    "124",
                    1_791_201_810_000,
                    Some("Siehe Grüße"),
                )],
            ),
            (0, vec![annotation("bookmark", "50", "50", 1, None)]),
        ]),
    ]);
    let entries = parse(&data).unwrap();
    let found = annotations(&entries);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].kind, 1);
    assert_eq!(
        (found[0].start.as_str(), found[0].end.as_str()),
        ("100", "124")
    );
    assert_eq!(found[1].note.as_deref(), Some("Siehe Grüße"));
    assert_eq!(found[1].created, Some(Timestamp(1_791_201_810_000)));
}

#[test]
fn a_damaged_or_foreign_file_gives_nothing() {
    assert_eq!(parse(b"not krds at all"), None);
    let mut data = file(&[object("lpr", &[string("98")])]);
    data.pop();
    assert_eq!(parse(&data), None);
    let mut unknown = file(&[]);
    unknown[21] = 1;
    unknown.extend([0x08, 0x00]);
    assert_eq!(parse(&unknown), None);
}
