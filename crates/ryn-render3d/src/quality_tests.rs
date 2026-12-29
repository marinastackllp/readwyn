use super::*;

fn controller() -> Controller {
    Controller::new(AdaptiveQuality::default(), Settings::default())
}

/// The settings of the first level and of each level that a little too slow frames give after it.
fn steps(settings: Settings) -> Vec<Settings> {
    let config = AdaptiveQuality::default();
    let mut c = Controller::new(config, settings);
    let mut steps = vec![c.apply(settings)];
    loop {
        let level = c.state().level;
        for _ in 0..20 {
            if c.state().level == level {
                c.frame(config.frame_budget_ms * 0.8);
            }
        }
        if c.state().level == level {
            return steps;
        }
        assert_eq!(c.state().level, level + 1, "one step at a time");
        steps.push(c.apply(settings));
    }
}

#[test]
fn the_levels_lower_the_shadows_then_the_occlusion_then_the_render_scale() {
    use ShadowQuality::{Hard, Off, Soft};
    let steps = steps(Settings::default());
    assert_eq!(steps[0], Settings::default());
    let found: Vec<_> = steps[..5]
        .iter()
        .map(|s| {
            (
                s.fine_detail,
                s.shadows,
                s.ambient_occlusion,
                s.render_scale,
            )
        })
        .collect();
    let expected = [
        (true, Soft, true, 1.0),
        (false, Soft, true, 1.0),
        (false, Hard, true, 1.0),
        (false, Off, true, 1.0),
        (false, Off, false, 1.0),
    ];
    assert_eq!(found, expected);
    let scales: Vec<f32> = steps[4..].iter().map(|s| s.render_scale).collect();
    assert!(scales[1] < 1.0, "{scales:?}");
    assert!(scales.is_sorted_by(|a, b| a >= b), "{scales:?}");
    assert_eq!(scales.last(), Some(&0.38), "{scales:?}");
    for s in &steps[4..] {
        assert_eq!((s.shadows, s.ambient_occlusion), (Off, false), "{s:?}");
    }
}

#[test]
fn the_lens_goes_first_and_does_not_come_back() {
    let settings = Settings {
        grade: crate::Grade {
            bloom: 0.1,
            softness: 0.6,
            chromatic_aberration: 0.2,
            distortion: 0.1,
            ..crate::Grade::default()
        },
        ..Settings::default()
    };
    let without_lens = crate::Grade {
        bloom: 0.0,
        softness: 0.0,
        chromatic_aberration: 0.0,
        distortion: 0.0,
        ..settings.grade
    };
    let steps = steps(settings);
    assert_eq!(steps[0], settings);
    assert_eq!(steps[1].shadows, ShadowQuality::Soft);
    for (level, s) in steps.iter().enumerate().skip(1) {
        assert_eq!(
            (s.grade, s.fine_detail),
            (without_lens, false),
            "level {level}"
        );
    }

    let grade = without_lens;
    let plain = Settings {
        grade,
        fine_detail: false,
        ..Settings::default()
    };
    let first_step = |settings| self::steps(settings)[1].shadows;
    assert_eq!(
        first_step(plain),
        ShadowQuality::Hard,
        "no lens to take away"
    );
    for lens in [
        crate::Grade {
            bloom: 0.1,
            ..grade
        },
        crate::Grade {
            softness: 0.6,
            ..grade
        },
        crate::Grade {
            chromatic_aberration: 0.2,
            ..grade
        },
        crate::Grade {
            distortion: -0.1,
            ..grade
        },
    ] {
        let settings = Settings {
            grade: lens,
            ..plain
        };
        assert_eq!(first_step(settings), ShadowQuality::Soft, "{lens:?}");
    }
}

#[test]
fn the_frame_takes_four_lamps_at_half_the_render_scale_before_the_scale_goes_lower() {
    let steps: Vec<(u32, f32)> = steps(Settings::default())
        .iter()
        .map(|s| (s.max_lamps, s.render_scale))
        .collect();
    let few = steps.iter().position(|s| s.0 == 4).unwrap();
    let all = crate::MAX_LAMPS as u32;
    assert!(steps[..few].iter().all(|s| s.0 == all), "{steps:?}");
    assert_eq!(steps[few - 1..=few], [(all, 0.5), (4, 0.5)], "{steps:?}");
    assert!(
        steps[few + 1..].iter().all(|s| s.0 == 4 && s.1 < 0.5),
        "{steps:?}"
    );
    assert_eq!(steps.last(), Some(&(4, 0.38)), "{steps:?}");
}

#[test]
fn slow_frames_lower_the_detail_before_the_refresh_is_missed() {
    let mut c = controller();
    for _ in 0..1000 {
        c.frame(3.0);
    }
    assert_eq!(c.state().level, 0, "fast frames keep the full quality");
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
    const TARGET_MS: f32 = 6.25;
    // In ms: the pixels at the full scale, the soft shadows, and the occlusion.
    for (pixels, soft, occlusion) in [(5.3, 1.0, 0.7), (3.7, 3.0, 1.0)] {
        let gpu_ms = |s: QualityState| {
            let shadows = match s.shadows {
                ShadowQuality::Soft => soft,
                ShadowQuality::Hard => soft / 2.0,
                ShadowQuality::Off => 0.0,
            };
            let occlusion = if s.ambient_occlusion { occlusion } else { 0.0 };
            pixels * s.render_scale * s.render_scale + shadows + occlusion
        };
        let mut c = controller();
        assert!(gpu_ms(c.state()) > TARGET_MS);
        let mut levels = vec![0];
        for _ in 0..2000 {
            c.frame(gpu_ms(c.state()));
            let level = c.state().level;
            if levels.last() != Some(&level) {
                levels.push(level);
            }
        }
        assert!(levels.is_sorted(), "the levels in turn: {levels:?}");
        assert!(gpu_ms(c.state()) <= TARGET_MS, "{:?}", c.state());
    }
}
