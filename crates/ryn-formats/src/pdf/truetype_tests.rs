use super::*;

/// A font program with a (3,0) format 4 `cmap` and a format 2.0 `post` table.
fn font() -> Vec<u8> {
    // cmap: one encoding record (3,0) to a format 4 subtable with one segment
    // 0xF041-0xF042 -> glyphs 1-2 (delta), and the end segment.
    let mut sub = Vec::new();
    let segs: u16 = 2;
    for v in [4u16, 0, 0, segs * 2, 0, 0, 0] {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    for v in [0xF042u16, 0xFFFF, 0, 0xF041, 0xFFFF] {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    for v in [(1i32 - 0xF041) as u16, 1, 0, 0] {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    let mut cmap = Vec::new();
    for v in [0u16, 1, 3, 0] {
        cmap.extend_from_slice(&v.to_be_bytes());
    }
    cmap.extend_from_slice(&12u32.to_be_bytes());
    cmap.extend_from_slice(&sub);
    // post 2.0: three glyphs: .notdef, "alpha" (new name), "B" (standard index 37).
    let mut post = vec![0, 2, 0, 0];
    post.extend_from_slice(&[0; 28]);
    post.extend_from_slice(&3u16.to_be_bytes());
    for v in [0u16, 258, 37] {
        post.extend_from_slice(&v.to_be_bytes());
    }
    post.push(5);
    post.extend_from_slice(b"alpha");
    let mut out = vec![0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
    let base = 12 + 2 * 16;
    let entries = [(b"cmap", &cmap), (b"post", &post)];
    let mut offset = base;
    for (tag, table) in entries {
        out.extend_from_slice(tag);
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(table.len() as u32).to_be_bytes());
        offset += table.len();
    }
    out.extend_from_slice(&cmap);
    out.extend_from_slice(&post);
    out
}

#[test]
fn maps_codes_through_the_font_program() {
    let tt = TrueType::parse(&font()).unwrap();
    assert_eq!(tt.text(0x41).as_deref(), Some("α"));
    assert_eq!(tt.text(0x42).as_deref(), Some("B"));
    assert_eq!(tt.text(0x43), None);
    assert_eq!(MAC_NAMES[257], "dcroat");
    assert_eq!(MAC_NAMES[37], "B");
}
