use super::*;

fn bytes(bits: &str) -> Vec<u8> {
    let bits: Vec<u8> = bits
        .bytes()
        .filter(|b| *b != b' ')
        .map(|b| b - b'0')
        .collect();
    bits.chunks(8)
        .map(|c| {
            c.iter()
                .enumerate()
                .fold(0u8, |acc, (i, b)| acc | b << (7 - i))
        })
        .collect()
}

#[test]
fn the_code_tables_are_prefix_free() {
    for table in [
        WHITE.iter().chain(&EXTENDED).collect::<Vec<_>>(),
        BLACK.iter().chain(&EXTENDED).collect(),
    ] {
        for (i, (_, a)) in table.iter().enumerate() {
            for (j, (_, b)) in table.iter().enumerate() {
                assert!(i == j || !b.starts_with(a), "{a} is a prefix of {b}");
            }
        }
    }
}

#[test]
fn decodes_group_4_lines() {
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << /K -1 >> endobj").unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let data = bytes("001 0111 10 1  1 1 1");
    let out = decode(&doc, &data, params, 8, 2).unwrap();
    assert_eq!(out, [0b1100_0111, 0b1100_0111]);
    let data = bytes("001 0111 10 1  011 1 1");
    let out = decode(&doc, &data, params, 8, 2).unwrap();
    assert_eq!(out, [0b1100_0111, 0b1110_0111]);
}

#[test]
fn decodes_group_3_lines() {
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << /K 0 >> endobj").unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let data = bytes("0111 10 1000");
    let out = decode(&doc, &data, params, 8, 1).unwrap();
    assert_eq!(out, [0b1100_0111]);
}

#[test]
fn a_long_fill_before_an_eol_does_not_end_the_picture() {
    let doc = Document::load(b"%PDF-1.4\n1 0 obj << /K 0 >> endobj").unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let fill = "0".repeat(160);
    let data = bytes(&format!("0111 10 1000 {fill} 000000000001 0111 10 1000"));
    let out = decode(&doc, &data, params, 8, 2).unwrap();
    assert_eq!(out, [0b1100_0111, 0b1100_0111]);
}

#[test]
fn an_eol_that_ends_on_a_byte_boundary_does_not_end_the_picture() {
    for (params, data) in [
        (
            "/K 0 /EndOfLine true",
            "0111 10 1000 00 000000000001 0111 10 1000",
        ),
        (
            "/K 0",
            "0000 000000000001 0111 10 1000 00 000000000001 0111 10 1000",
        ),
        (
            "/K 4",
            "0000 000000000001 1 0111 10 1000 0 000000000001 0 1 1 1",
        ),
    ] {
        let source = format!("%PDF-1.4\n1 0 obj << {params} /EncodedByteAlign true >> endobj");
        let doc = Document::load(source.as_bytes()).unwrap();
        let dict = doc.resolve(&Object::Ref(1, 0)).as_dict();
        let out = decode(&doc, &bytes(data), dict, 8, 2).unwrap();
        assert_eq!(out, [0b1100_0111, 0b1100_0111], "{params}");
    }
}

#[test]
fn the_fill_before_a_wide_white_row_is_not_an_eol() {
    let doc =
        Document::load(b"%PDF-1.4\n1 0 obj << /K 0 /EncodedByteAlign true >> endobj").unwrap();
    let params = doc.resolve(&Object::Ref(1, 0)).as_dict();
    let white = "00000001000 00110101 00000";
    let black = "00110101 00000001000 0000110111";
    let data = bytes(&format!("{white} {white} {black}"));
    let out = decode(&doc, &data, params, 1792, 3).unwrap();
    let rows: Vec<&[u8]> = out.chunks(1792 / 8).collect();
    assert_eq!(rows, [[0xFF; 224], [0xFF; 224], [0; 224]]);
}

#[test]
fn sec_the_changes_of_one_line_are_bounded_by_its_columns() {
    let columns = 8;
    let vertical_left = [0x49, 0x24, 0x92].repeat(1 << 16);
    let empty_runs_2d = bytes(&"001 00110101 0000110111".repeat(1 << 14));
    let empty_runs_1d = bytes(&"00110101 0000110111".repeat(1 << 14));
    for (name, two_d, data) in [
        ("vertical left", true, vertical_left),
        ("empty runs of a 2D line", true, empty_runs_2d),
        ("empty runs of a 1D line", false, empty_runs_1d),
    ] {
        let mut changes = Vec::new();
        let mut bits = Bits {
            data: &data,
            position: 0,
        };
        let line = if two_d {
            line_2d(&mut bits, columns, &[columns, columns], &mut changes)
        } else {
            line_1d(&mut bits, columns, &mut changes)
        };
        let count = changes.len();
        assert!(count <= columns + 2, "{name}: {count} changes");
        assert!(line.is_none(), "{name}");
    }
}

#[test]
fn sec_a_vertical_code_that_does_not_move_right_ends_the_line() {
    let columns = 64_000;
    let mut changes = Vec::new();
    let mut bits = Bits {
        data: &[0x49, 0x24, 0x92].repeat(1 << 13),
        position: 0,
    };
    let line = line_2d(&mut bits, columns, &[columns, columns], &mut changes);
    assert!(line.is_none());
    assert_eq!(changes, [columns - 1]);
}
