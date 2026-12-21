use super::*;

#[test]
fn a_small_set_is_kept() {
    let mut recent = Recent::new(3);
    for key in 0..3 {
        recent.touch(key);
    }
    for _ in 0..5 {
        recent.next_frame();
    }
    assert!(recent.evict().is_empty());
    assert_eq!(recent.len(), 3);
}

#[test]
fn the_oldest_unused_entries_go_first() {
    let mut recent = Recent::new(2);
    recent.touch("a");
    recent.next_frame();
    recent.touch("b");
    recent.next_frame();
    recent.touch("c");
    recent.next_frame();
    recent.touch("d");
    // "a" and "b" are older than the frame before; "c" and "d" are recent.
    assert_eq!(recent.evict(), vec!["a", "b"]);
    assert!(recent.contains(&"c") && recent.contains(&"d"));
}

#[test]
fn entries_of_the_last_two_frames_stay_over_the_limit() {
    let mut recent = Recent::new(1);
    recent.next_frame();
    recent.touch(1);
    recent.touch(2);
    recent.next_frame();
    recent.touch(3);
    // Frame 1 is the frame before frame 2: nothing goes, although 3 > 1.
    assert!(recent.evict().is_empty());
    recent.next_frame();
    recent.touch(3);
    assert_eq!(recent.evict().len(), 2);
    assert!(recent.contains(&3));
}

#[test]
fn a_scroll_keeps_the_cache_bounded() {
    let mut recent = Recent::new(150);
    for frame in 0..5000u64 {
        for i in 0..40 {
            recent.touch(frame * 2 + i);
        }
        recent.evict();
        recent.next_frame();
    }
    assert!(recent.len() <= 150, "{}", recent.len());
}

const THUMB: u64 = 320 * 480 * 4;
const MIB: u64 = 1024 * 1024;

fn bytes_of(keys: &[u64]) -> u64 {
    keys.len() as u64 * THUMB
}

#[test]
fn a_byte_budget_bounds_a_scroll_through_new_covers() {
    let mut recent = Recent::with_budget(150, 36 * MIB);
    let mut last: Vec<u64> = Vec::new();
    for frame in 0..50u64 {
        let keys: Vec<u64> = (0..40).map(|i| frame * 40 + i).collect();
        for &key in &keys {
            recent.touch_sized(key, THUMB);
        }
        recent.evict();
        let mut last_two = keys.clone();
        last_two.extend(&last);
        let limit = (36 * MIB).max(2 * bytes_of(&last_two));
        assert!(
            recent.total_bytes() <= limit,
            "frame {frame}: {} > {limit}",
            recent.total_bytes()
        );
        assert!(recent.len() <= 150, "frame {frame}: {}", recent.len());
        last = keys;
        recent.next_frame();
    }
}

#[test]
fn views_held_for_some_frames_keep_about_two_views() {
    // Each view of 30 covers stays on the screen for 3 frames; the count limit alone
    // would keep 150 of them.
    let mut recent = Recent::with_budget(150, 36 * MIB);
    for view in 0..20u64 {
        for _ in 0..3 {
            for i in 0..30 {
                recent.touch_sized(view * 30 + i, THUMB);
            }
            recent.evict();
            recent.next_frame();
        }
    }
    assert!(recent.total_bytes() <= 36 * MIB, "{}", recent.total_bytes());
    assert!(recent.len() <= 61, "{}", recent.len());
    assert!((18 * 30..20 * 30).all(|key| recent.contains(&key)));
}

#[test]
fn a_frame_over_the_budget_keeps_all_its_entries() {
    let mut recent = Recent::with_budget(150, 36 * MIB);
    for key in 0..200u64 {
        recent.touch_sized(key, THUMB);
    }
    assert!(recent.evict().is_empty());
    recent.next_frame();
    assert!(recent.evict().is_empty());
    assert_eq!(recent.len(), 200);
    assert_eq!(recent.total_bytes(), 200 * THUMB);
}

#[test]
fn a_toggle_between_two_views_evicts_nothing() {
    let mut recent = Recent::with_budget(150, 36 * MIB);
    let a: Vec<u64> = (0..30).collect();
    let b: Vec<u64> = (100..130).collect();
    for switch in 0..10 {
        let view = if switch % 2 == 0 { &a } else { &b };
        for _ in 0..3 {
            for &key in view {
                recent.touch_sized(key, THUMB);
            }
            assert!(recent.evict().is_empty(), "switch {switch}");
            recent.next_frame();
        }
    }
    assert_eq!(recent.len(), 60);
    assert_eq!(recent.total_bytes(), 60 * THUMB);
}

#[test]
fn a_loading_entry_counts_a_thumbnail_until_its_size_is_known() {
    let mut recent = Recent::with_budget(150, 36 * MIB);
    recent.touch(7u64);
    assert_eq!(recent.total_bytes(), LOADING_BYTES);
    assert_eq!(LOADING_BYTES, THUMB);
    recent.set_size(&7, 1_000_000);
    assert_eq!(recent.total_bytes(), 1_000_000);
    recent.next_frame();
    recent.touch(7);
    assert_eq!(recent.total_bytes(), 1_000_000);
    recent.touch(8);
    assert_eq!(recent.total_bytes(), 1_000_000 + LOADING_BYTES);
    recent.set_size(&8, 0);
    assert_eq!(recent.total_bytes(), 1_000_000);
    recent.set_size(&9, 5);
    assert_eq!(recent.total_bytes(), 1_000_000);
}

#[test]
fn eviction_keeps_the_total_right() {
    let mut recent = Recent::with_budget(2, 36 * MIB);
    recent.touch_sized(1u64, 100);
    recent.touch_sized(2, 200);
    recent.next_frame();
    recent.next_frame();
    recent.touch_sized(3, 300);
    recent.touch_sized(4, 400);
    let mut gone = recent.evict();
    gone.sort();
    assert_eq!(gone, vec![1, 2]);
    assert_eq!(recent.total_bytes(), 700);
}

#[test]
fn a_count_only_cache_ignores_the_bytes() {
    let mut recent = Recent::new(8);
    for key in 0..8u64 {
        recent.touch_sized(key, 100 * MIB);
    }
    for _ in 0..3 {
        recent.next_frame();
    }
    assert!(recent.evict().is_empty());
    assert_eq!(recent.len(), 8);
}
