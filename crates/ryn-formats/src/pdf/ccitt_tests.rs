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
