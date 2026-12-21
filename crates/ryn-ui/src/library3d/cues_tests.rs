use super::*;

#[test]
fn each_cue_is_short_soft_and_starts_and_ends_in_silence() {
    for (cue, longest) in [(Cue::Edge, 0.06), (Cue::End, 0.2), (Cue::Door, 0.4)] {
        let s = samples(cue, 48_000);
        let seconds = s.len() as f64 / 48_000.0;
        assert!(seconds > 0.02 && seconds <= longest, "{cue:?}: {seconds}");
        let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.05 && peak <= VOLUME + 1e-6, "{cue:?}: {peak}");
        assert!(s[0].abs() < 0.01 && s[s.len() - 1].abs() < 0.01, "{cue:?}");
    }
    // The three cues differ.
    assert_ne!(samples(Cue::Edge, 8_000), samples(Cue::End, 8_000));
    assert_ne!(samples(Cue::End, 8_000), samples(Cue::Door, 8_000));
}

#[test]
fn the_pan_gives_equal_power_to_the_two_sides() {
    let (l, r) = gains(-1.0);
    assert!((l - 1.0).abs() < 1e-6 && r.abs() < 1e-6);
    let (l, r) = gains(1.0);
    assert!(l.abs() < 1e-6 && (r - 1.0).abs() < 1e-6);
    let (l, r) = gains(0.0);
    assert!((l - r).abs() < 1e-6 && (l * l + r * r - 1.0).abs() < 1e-6);
    // Out of range is the side.
    assert_eq!(gains(3.0), gains(1.0));
}

#[test]
fn the_mix_fills_stereo_and_mono_and_then_silence() {
    let mut mix = Mix::default();
    mix.add(&[0.5, 0.5], 1.0);
    let mut out = [9.0f32; 6];
    mix.fill(&mut out, 2);
    assert!(out[0].abs() < 1e-6 && (out[1] - 0.5).abs() < 1e-6);
    assert_eq!(&out[4..], &[0.0, 0.0]);
    // Two cues at once add up.
    mix.add(&[0.2], -1.0);
    mix.add(&[0.2], -1.0);
    let mut mono = [9.0f32; 2];
    mix.fill(&mut mono, 1);
    assert!((mono[0] - 0.2).abs() < 1e-6, "{mono:?}");
    assert_eq!(mono[1], 0.0);
    // A third channel stays silent.
    mix.add(&[0.3], 0.0);
    let mut three = [9.0f32; 3];
    mix.fill(&mut three, 3);
    assert_eq!(three[2], 0.0);
}
