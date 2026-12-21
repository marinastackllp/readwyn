use super::*;

fn controller() -> Controller {
    Controller::new(AdaptiveQuality::default(), Settings::default())
}

#[test]
fn the_levels_lower_the_shadows_then_the_occlusion_then_the_render_scale() {
    let c = controller();
    assert_eq!(c.levels[0].shadows, ShadowQuality::Soft);
    assert!(c.levels[0].ao);
    assert!(c.levels[0].detail && !c.levels[1].detail);
    assert_eq!(c.levels[1].shadows, ShadowQuality::Soft);
    assert_eq!(c.levels[2].shadows, ShadowQuality::Hard);
    assert_eq!(c.levels[3].shadows, ShadowQuality::Off);
    assert!(c.levels[3].ao);
    assert!(!c.levels[4].ao);
    assert_eq!(c.levels[4].scale, 1.0);
    assert!(c.levels[5].scale < 1.0);
    assert!(!c.levels[5].ao);
    assert_eq!(c.levels.last().unwrap().scale, 0.38);
    let state = Controller::new(AdaptiveQuality::default(), c.apply(Settings::default()));
    assert!(state.state().ambient_occlusion);
}

#[test]
fn the_lens_goes_first_and_does_not_come_back() {
    let settings = Settings {
        grade: crate::Grade {
            bloom: 0.1,
            softness: 0.6,
            ..crate::Grade::default()
        },
        ..Settings::default()
    };
    let c = Controller::new(AdaptiveQuality::default(), settings);
    assert!(c.levels[0].lens && c.levels[0].detail);
    assert!(!c.levels[1].lens && !c.levels[1].detail);
    assert_eq!(c.levels[1].shadows, ShadowQuality::Soft);
    // The passes of the bloom cost little GPU time below the full render scale, but a
    // frame of many passes waits for the work of other processes on a busy GPU.
    assert!(c.levels[1..].iter().all(|l| !l.lens));
    let mut c = c;
    for level in [1, c.levels.len() - 1] {
        c.level = level;
        let lowered = c.apply(settings);
        assert!(!lowered.grade.lens(), "{:?}", lowered.grade);
        assert!(!lowered.fine_detail);
    }
}

#[test]
fn the_frame_takes_four_lamps_at_half_the_render_scale_before_the_scale_goes_lower() {
    let c = controller();
    let few = c.levels.iter().position(|l| l.lamps == 4).unwrap();
    assert!(
        c.levels[..few]
            .iter()
            .all(|l| l.lamps == crate::MAX_LAMPS as u32)
    );
    assert!(c.levels[few..].iter().all(|l| l.lamps == 4));
    assert_eq!(c.levels[few - 1].scale, 0.5);
    assert_eq!(c.levels[few].scale, 0.5);
    // Below half the render scale: two more steps, about 0.58 × the pixels of 0.5, for
    // a GPU that other processes keep busy (docs/engine/render3d.md, "Adaptive quality").
    let lower: Vec<f32> = c.levels[few + 1..].iter().map(|l| l.scale).collect();
    assert_eq!(lower.len(), 2, "{lower:?}");
    assert!((lower[0] - 0.435).abs() < 1e-3, "{lower:?}");
    assert_eq!(lower[1], 0.38);
    let mut c = c;
    c.level = few;
    assert_eq!(c.apply(Settings::default()).max_lamps, 4);
    c.level = few - 1;
    assert_eq!(
        c.apply(Settings::default()).max_lamps,
        crate::MAX_LAMPS as u32
    );
    c.level = c.levels.len() - 1;
    let lowest = c.apply(Settings::default());
    assert_eq!((lowest.max_lamps, lowest.render_scale), (4, 0.38));
}

#[test]
fn fast_frames_keep_the_full_quality() {
    let mut c = controller();
    for _ in 0..1000 {
        c.frame(3.0);
    }
    assert_eq!(c.state().level, 0);
}

#[test]
fn slow_frames_lower_the_detail_before_the_refresh_is_missed() {
    let mut c = controller();
    // 6.5 ms: over the share (6.25 ms) of a 120 Hz frame, under the refresh.
    c.frame(6.5);
    assert_eq!(c.state().level, 0, "one frame over the share is not enough");
    c.frame(6.5);
    assert_eq!(c.state().level, 1);
    let mut c = controller();
    c.frame(16.0);
    let s = c.state();
    assert!(s.render_scale < 0.8, "{s:?}");
}

#[test]
fn the_detail_rises_only_after_a_long_run_of_fast_frames() {
    let mut c = controller();
    c.frame(16.0);
    let low = c.state().level;
    for _ in 0..RAISE_AFTER - 1 {
        c.frame(3.0);
    }
    assert_eq!(c.state().level, low);
    c.frame(3.0);
    assert_eq!(c.state().level, low - 1);
}

#[test]
fn a_cut_lowers_the_detail_until_fast_frames_show_the_new_view() {
    let mut c = controller();
    c.frame(16.0);
    let low = c.state().level;
    for _ in 0..3 * RAISE_AFTER {
        c.frame(2.0);
    }
    assert_eq!(c.state().level, low - 3);
    c.cut();
    assert_eq!(c.state().level, low);
    for _ in 0..SETTLE + RAISE_AFTER_CUT {
        c.frame(2.0);
    }
    assert_eq!(c.state().level, low - 1);
    let mut c = controller();
    c.frame(16.0);
    for _ in 0..RECALL + 3 * RAISE_AFTER {
        c.frame(2.0);
    }
    let level = c.state().level;
    c.cut();
    assert_eq!(c.state().level, level + CUT_STEPS as u32);
}

#[test]
fn the_level_does_not_swing_near_the_target() {
    let mut c = controller();
    // A GPU time that the full quality cannot keep, and one level below can.
    let mut changes = 0;
    let mut last = c.state().level;
    for _ in 0..2000 {
        let cost = 7.0 * c.cost_ratio(0, c.level);
        c.frame(cost);
        if c.state().level != last {
            changes += 1;
            last = c.state().level;
        }
    }
    assert!(changes <= 2, "{changes} changes");
}
