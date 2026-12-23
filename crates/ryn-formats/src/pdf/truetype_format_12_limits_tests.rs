use super::*;

fn format12(groups: u32, first: u32) -> Vec<u8> {
    let mut sub = Vec::new();
    sub.extend_from_slice(&12u16.to_be_bytes());
    sub.extend_from_slice(&0u16.to_be_bytes());
    sub.extend_from_slice(&(16 + 12 * groups).to_be_bytes());
    sub.extend_from_slice(&0u32.to_be_bytes());
    sub.extend_from_slice(&groups.to_be_bytes());
    for i in 0..groups {
        let start = first + i * 0x10000;
        sub.extend_from_slice(&start.to_be_bytes());
        sub.extend_from_slice(&(start + 0xFFFF).to_be_bytes());
        sub.extend_from_slice(&1u32.to_be_bytes());
    }
    sub
}

#[core::prelude::v1::test]
fn sec_cmap_format12_map_stays_bounded() {
    let sub = format12(64, 0x0100_0000);
    assert_eq!(sub.len(), 16 + 12 * 64);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut budget = MAX_CMAP_CODES;
        let map = subtable(&sub, 0, &mut budget);
        let _ = tx.send(map.len());
    });
    let len = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("a format 12 subtable of 768 bytes took more than 10 s to read");
    assert!(
        len <= 0x11_0000,
        "a format 12 subtable of 64 groups (768 bytes) gave a map of {len} entries; \
         the map must stay within the Unicode range (at most 0x110000 entries)"
    );
}

#[core::prelude::v1::test]
fn sec_cmap_format12_overlapping_groups_stop_at_the_budget() {
    let mut sub = Vec::new();
    sub.extend_from_slice(&12u16.to_be_bytes());
    sub.extend_from_slice(&0u16.to_be_bytes());
    sub.extend_from_slice(&(16 + 12 * 1000u32).to_be_bytes());
    sub.extend_from_slice(&0u32.to_be_bytes());
    sub.extend_from_slice(&1000u32.to_be_bytes());
    for _ in 0..1000 {
        sub.extend_from_slice(&0u32.to_be_bytes());
        sub.extend_from_slice(&0xFFFFu32.to_be_bytes());
        sub.extend_from_slice(&1u32.to_be_bytes());
    }
    let mut budget = MAX_CMAP_CODES;
    let map = subtable(&sub, 0, &mut budget);
    assert_eq!(budget, 0);
    assert_eq!(map.len(), 0xFFFF);
    assert_eq!(map.get(&0x41), Some(&0x42));
}
