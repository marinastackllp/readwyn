use super::*;

const SHARED: u8 = 3;

fn format0(codes: &[u8]) -> Vec<u8> {
    let mut sub = vec![0, 0, 1, 6, 0, 0];
    sub.extend((0..=255u8).map(|code| if codes.contains(&code) { SHARED } else { 0 }));
    sub
}

fn format4(codes: &[u16]) -> Vec<u8> {
    let segments = u16::try_from(codes.len()).unwrap();
    let mut words = vec![4, 0, 0, segments * 2, 0, 0, 0];
    words.extend_from_slice(codes);
    words.push(0);
    words.extend_from_slice(codes);
    words.extend(codes.iter().map(|c| u16::from(SHARED).wrapping_sub(*c)));
    words.extend(codes.iter().map(|_| 0));
    words.into_iter().flat_map(u16::to_be_bytes).collect()
}

fn program(mac: &[u8], unicode: &[u8]) -> Vec<u8> {
    let mut cmap = vec![0, 0, 0, 2];
    let mut offset = 20u32;
    for (platform, encoding, sub) in [(1u16, 0u16, mac), (3, 1, unicode)] {
        cmap.extend_from_slice(&platform.to_be_bytes());
        cmap.extend_from_slice(&encoding.to_be_bytes());
        cmap.extend_from_slice(&offset.to_be_bytes());
        offset += u32::try_from(sub.len()).unwrap();
    }
    cmap.extend_from_slice(mac);
    cmap.extend_from_slice(unicode);
    let mut out = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    out.extend_from_slice(b"cmap");
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&28u32.to_be_bytes());
    out.extend_from_slice(&u32::try_from(cmap.len()).unwrap().to_be_bytes());
    out.extend_from_slice(&cmap);
    out
}

#[test]
fn a_glyph_of_two_characters_always_gives_the_lower_one() {
    for (codes, text) in [([0x2D, 0xAD], "-"), ([0x3A9, 0x2126], "Ω")] {
        let program = program(&format0(b"-"), &format4(&codes));
        for _ in 0..64 {
            let font = TrueType::parse(&program).unwrap();
            assert_eq!(font.text(b'-').as_deref(), Some(text));
        }
    }
}
