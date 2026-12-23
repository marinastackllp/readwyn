use std::time::Duration;

use super::cmap::CMap;
use super::document::Document;
use super::font::Font;
use super::truetype::TrueType;

fn load_font(source: &str) -> Font {
    let doc = Document::load(source.as_bytes()).expect("the test PDF loads");
    let dict = doc.object(1).as_dict().expect("object 1 is a dictionary");
    Font::load(&doc, dict)
}

fn be16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn be32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn font_program(cmap: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    be32(&mut out, 0x0001_0000);
    be16(&mut out, 1);
    be16(&mut out, 0);
    be16(&mut out, 0);
    be16(&mut out, 0);
    out.extend_from_slice(b"cmap");
    be32(&mut out, 0);
    be32(&mut out, 12 + 16);
    be32(&mut out, cmap.len() as u32);
    out.extend_from_slice(cmap);
    out
}

fn cmap_table(records: u16, platform: u16, encoding: u16, subtable: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    be16(&mut out, 0);
    be16(&mut out, records);
    let offset = 4 + 8 * u32::from(records);
    for _ in 0..records {
        be16(&mut out, platform);
        be16(&mut out, encoding);
        be32(&mut out, offset);
    }
    out.extend_from_slice(subtable);
    out
}

fn format4(segments: u16) -> Vec<u8> {
    let mut out = Vec::new();
    be16(&mut out, 4);
    be16(&mut out, 0);
    be16(&mut out, 0);
    be16(&mut out, segments * 2);
    be16(&mut out, 0);
    be16(&mut out, 0);
    be16(&mut out, 0);
    for _ in 0..segments {
        be16(&mut out, 0xFFFE);
    }
    be16(&mut out, 0);
    for _ in 0..segments {
        be16(&mut out, 0);
    }
    for _ in 0..segments {
        be16(&mut out, 1);
    }
    for _ in 0..segments {
        be16(&mut out, 0);
    }
    out
}

fn format12(groups: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut out = Vec::new();
    be16(&mut out, 12);
    be16(&mut out, 0);
    be32(&mut out, 16 + 12 * groups.len() as u32);
    be32(&mut out, 0);
    be32(&mut out, groups.len() as u32);
    for &(start, end, glyph) in groups {
        be32(&mut out, start);
        be32(&mut out, end);
        be32(&mut out, glyph);
    }
    out
}

#[test]
fn fuzz_cid_range_with_a_large_first_cid_does_not_overflow() {
    let cmap = CMap::parse(
        b"1 begincodespacerange <00> <FF> endcodespacerange\n\
          1 begincidrange <00> <FF> 4294967295 endcidrange",
    );
    assert_eq!(cmap.cid(b"\x00"), Some(u32::MAX));
    assert_ne!(cmap.cid(b"\x01"), Some(0));
}

#[test]
fn fuzz_composite_font_width_list_after_the_largest_cid_does_not_overflow() {
    let font = load_font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
         /DescendantFonts [2 0 R] >> endobj\n\
         2 0 obj << /Subtype /CIDFontType2 /DW 500 /W [9223372036854775807 [100 200]] >> endobj",
    );
    assert_eq!(font.decode(b"\x00\x03").len(), 1);
}

#[test]
fn fuzz_composite_font_width_range_at_the_largest_cid_does_not_overflow() {
    let font = load_font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
         /DescendantFonts [2 0 R] >> endobj\n\
         2 0 obj << /Subtype /CIDFontType2 /DW 500 \
         /W [9223372036854775807 9223372036854775807 700] >> endobj",
    );
    assert_eq!(font.decode(b"\x00\x03").len(), 1);
}

#[test]
fn fuzz_simple_font_first_char_at_the_largest_integer_does_not_overflow() {
    let font = load_font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Roman \
         /FirstChar 9223372036854775807 /Widths [500 600] >> endobj",
    );
    assert_eq!(font.decode(b"A").len(), 1);
}

#[test]
fn fuzz_truetype_format_12_group_with_the_largest_glyph_does_not_overflow() {
    let program = font_program(&cmap_table(
        1,
        3,
        1,
        &format12(&[(0x41, 0x42, 0xFFFF_FFFF)]),
    ));
    let _ = TrueType::parse(&program);
}

#[test]
fn fuzz_truetype_format_4_segments_repeated_by_many_records_parse_in_time() {
    let program = font_program(&cmap_table(64, 3, 1, &format4(1000)));
    ryn_test_rules::cpu::within(
        Duration::from_secs(7),
        "TrueType::parse of 64 records of one subtable of 1,000 segments",
        move || TrueType::parse(&program).map(|font| font.unicode.len()),
    );
}

#[test]
fn fuzz_tounicode_cmap_with_many_unmatched_ranges_parses_in_time() {
    let mut data = String::from("1 begincodespacerange <00000000> <FFFFFFFF> endcodespacerange\n");
    for _ in 0..2 {
        data.push_str("33000 beginbfrange\n");
        for _ in 0..33_000 {
            data.push_str("<0000000000> <0000000000> <00>\n");
        }
        data.push_str("endbfrange\n");
    }
    data.push_str("1 beginbfrange <00000000> <0001FFFF> <0041> endbfrange\n");
    let found = ryn_test_rules::cpu::within(
        Duration::from_secs(4),
        "CMap::parse of 66,000 unmatched ranges before a large range",
        move || {
            CMap::parse(data.as_bytes())
                .lookup(b"\x00\x00\x00\x01")
                .is_some()
        },
    );
    assert!(found, "the large range maps its first code");
}
