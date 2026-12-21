use super::*;
use crate::actions;
use crate::keys;

const AREA: Area = Area {
    x: 100,
    y: 80,
    width: 1400,
    height: 1000,
};

#[test]
fn one_seed_gives_one_sequence() {
    let first: Vec<u64> = {
        let mut rng = Rng::new(42);
        (0..8).map(|_| rng.next_u64()).collect()
    };
    let again: Vec<u64> = {
        let mut rng = Rng::new(42);
        (0..8).map(|_| rng.next_u64()).collect()
    };
    let other: Vec<u64> = {
        let mut rng = Rng::new(43);
        (0..8).map(|_| rng.next_u64()).collect()
    };
    assert_eq!(first, again);
    assert_ne!(first, other);
    // SplitMix64 of the seed 0 (the reference value of the generator).
    assert_eq!(Rng::new(0).next_u64(), 0xe220_a839_7b1d_cdaf);
}

#[test]
fn below_and_between_stay_in_their_range() {
    let mut rng = Rng::new(7);
    for _ in 0..10_000 {
        assert!(rng.below(5) < 5);
        let n = rng.between(3, 9);
        assert!((3..=9).contains(&n));
    }
    assert_eq!(rng.below(0), 0);
    assert_eq!(rng.between(4, 4), 4);
    assert!((2..=6).contains(&rng.between(6, 2)));
}

#[test]
fn every_value_of_a_small_range_comes() {
    let mut rng = Rng::new(1);
    let mut seen = [false; 6];
    for _ in 0..1000 {
        seen[rng.below(6) as usize] = true;
    }
    assert!(seen.iter().all(|s| *s));
}

#[test]
fn rounds_of_one_seed_differ_and_repeat() {
    assert_eq!(round_seed(5, 3), round_seed(5, 3));
    assert_ne!(round_seed(5, 3), round_seed(5, 4));
    assert_ne!(round_seed(5, 3), round_seed(6, 3));
    let a: Vec<_> = Steps::new(5, 3, AREA).take(50).collect();
    let b: Vec<_> = Steps::new(5, 3, AREA).take(50).collect();
    let c: Vec<_> = Steps::new(5, 4, AREA).take(50).collect();
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn the_area_parses_and_rejects_bad_text() {
    assert_eq!(Area::parse("100,80,1400,1000"), Ok(AREA));
    assert_eq!(Area::parse(" 100, 80, 1400, 1000 "), Ok(AREA));
    assert!(Area::parse("100,80,1400").is_err());
    assert!(Area::parse("100,80,1400,1000,5").is_err());
    assert!(Area::parse("100,80,0,1000").is_err());
    assert!(Area::parse("a,80,1400,1000").is_err());
    assert!(Area::parse("65000,80,1000,10").is_err());
}

#[test]
fn a_point_is_inside_the_area() {
    let mut rng = Rng::new(9);
    let mut corners = (u16::MAX, u16::MAX, 0, 0);
    for _ in 0..20_000 {
        let (x, y) = AREA.point(&mut rng);
        assert!(AREA.contains(x, y), "{x},{y}");
        corners = (
            corners.0.min(x),
            corners.1.min(y),
            corners.2.max(x),
            corners.3.max(y),
        );
    }
    // The points fill the area up to its edges.
    assert!(corners.0 < 110 && corners.1 < 90);
    assert!(corners.2 > 1490 && corners.3 > 1070);
    assert!(!AREA.contains(99, 500));
    assert!(!AREA.contains(1500, 500));
    assert!(AREA.contains(1499, 1079));
}

#[test]
fn the_kind_follows_the_weights() {
    assert_eq!(kind_for(0), Kind::Move);
    assert_eq!(kind_for(7), Kind::Move);
    assert_eq!(kind_for(8), Kind::Click);
    assert_eq!(kind_for(total_weight() - 1), Kind::Pause);
    let mut count = std::collections::HashMap::new();
    for roll in 0..total_weight() {
        *count.entry(kind_for(roll)).or_insert(0u64) += 1;
    }
    for (kind, weight) in KINDS {
        assert_eq!(count.get(&kind), Some(&weight), "{kind:?}");
    }
}

#[test]
fn every_kind_comes_in_a_round() {
    let mut seen = std::collections::HashSet::new();
    let mut rng = Rng::new(round_seed(1, 0));
    for _ in 0..2000 {
        seen.insert(kind_for(rng.below(total_weight())));
    }
    assert_eq!(seen.len(), KINDS.len());
}

#[test]
fn every_key_and_shortcut_is_a_key_name() {
    for name in KEYS.iter().chain(SHORTCUTS) {
        assert!(keys::parse(name).is_ok(), "{name}");
    }
}

#[test]
fn the_keys_that_leave_the_app_are_left_out() {
    for name in [
        "cmd-q",
        "cmd-tab",
        "cmd-h",
        "cmd-m",
        "cmd-space",
        "cmd-option-esc",
        "cmd-option-shift-esc",
        "ctrl-up",
        "ctrl-down",
        "ctrl-left",
        "ctrl-right",
        "cmd-ctrl-q",
        "cmd-ctrl-f",
        "cmd-shift-3",
        "cmd-shift-4",
        "cmd-shift-5",
        "cmd-shift-q",
        "f1",
        "f11",
        "cmd-f3",
    ] {
        assert!(is_left_out(name), "{name}");
    }
    for name in KEYS.iter().chain(SHORTCUTS) {
        assert!(!is_left_out(name), "{name}");
    }
    assert!(!is_left_out("f"));
    assert!(!is_left_out("cmd-f"));
}

#[test]
fn every_step_parses_as_actions_and_keeps_the_pointer_in_the_area() {
    for round in 0..20 {
        for (words, gap) in Steps::new(11, round, AREA).take(500) {
            assert!(!words.is_empty());
            let list = actions::parse(&words).unwrap();
            for action in &list {
                if let actions::Action::Move(x, y) = action {
                    assert!(AREA.contains(*x, *y), "{words:?}");
                }
            }
            assert!(gap >= Duration::from_millis(40) && gap <= Duration::from_millis(300));
            // A drag ends with the button up.
            if words.iter().any(|w| w == "mousedown") {
                assert_eq!(words[words.len() - 2..], ["mouseup", "1"]);
            }
            // No step names a key that leaves the app.
            for pair in words.windows(2) {
                if pair[0] == "key" {
                    assert!(!is_left_out(&pair[1]), "{}", pair[1]);
                }
            }
        }
    }
}

#[test]
fn the_text_has_the_four_scripts_and_no_control_character() {
    let mut rng = Rng::new(3);
    let (mut ascii, mut latin, mut cjk, mut emoji) = (false, false, false, false);
    for _ in 0..2000 {
        let text = text(&mut rng, 24);
        let count = text.chars().count();
        assert!((1..=24).contains(&count), "{text:?}");
        for c in text.chars() {
            assert!(!c.is_control(), "{text:?}");
            match c as u32 {
                0x20..=0x7e => ascii = true,
                0xc0..=0xff => latin = true,
                0x4e00..=0x9fff | 0xac00..=0xd7a3 => cjk = true,
                0x1f300..=0x1f64f => emoji = true,
                _ => panic!("unexpected character {c:?}"),
            }
            assert!(c as u32 != 0xd7 && c as u32 != 0xf7);
        }
    }
    assert!(ascii && latin && cjk && emoji);
}

#[test]
fn the_log_line_quotes_only_what_needs_it() {
    let words: Vec<String> = [
        "move", "10", "20", "type", "a b", "type", "é中", "key", "cmd-,",
    ]
    .iter()
    .map(|w| w.to_string())
    .collect();
    assert_eq!(
        log_line(&words),
        r#"move 10 20 type "a b" type "é中" key cmd-,"#
    );
    assert_eq!(log_line(&["type".into(), "\"".into()]), r#"type "\"""#);
}

#[test]
fn the_name_of_the_app_in_front_comes_from_lsappinfo() {
    assert_eq!(front_name("\"LSDisplayName\"=\"readwyn\"\n"), "readwyn");
    assert_eq!(front_name("  \"LSDisplayName\"=\"Finder\"  \n"), "Finder");
    assert_eq!(front_name(""), "");
    assert_eq!(front_name("\"LSBundleID\"=\"com.apple.finder\"\n"), "");
}

#[test]
fn cmd_w_is_a_rare_shortcut() {
    assert!(!SHORTCUTS.contains(&CLOSE));
    let mut rng = Rng::new(21);
    let closes = (0..20_000)
        .map(|_| step(Kind::Shortcut, &mut rng, AREA))
        .filter(|words| words[1] == CLOSE)
        .count();
    assert!((100..=300).contains(&closes), "{closes}");
}
