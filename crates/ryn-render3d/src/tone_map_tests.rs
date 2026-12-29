use super::*;

#[test]
fn neutral_keeps_mid_tones_and_rolls_off_highlights() {
    assert_eq!(neutral([0.0; 3]), [0.0; 3]);
    let g = neutral([0.5; 3]);
    assert!((g[0] - 0.46).abs() < 1e-6);
    let w = neutral([100.0; 3]);
    assert!(w[0] > 0.99 && w[0] <= 1.0);
    // Worked by hand from the specification of the Khronos PBR Neutral tone mapper, but with the toe of
    // `neutral`: each channel loses the same share, not the same amount.
    for (hdr, expected) in [
        ([2.0, 2.0, 2.0], [0.96, 0.96, 0.96]),
        ([2.04, 1.04, 0.54], [0.96108, 0.55348, 0.34968]),
    ] {
        let found = neutral(hdr);
        for (v, e) in found.into_iter().zip(expected) {
            assert!(
                (v - e).abs() < 1e-4,
                "{hdr:?}: {found:?}, expected {expected:?}"
            );
        }
    }
    let mut last = 0.0;
    for i in 0..200 {
        let v = neutral([i as f32 * 0.05; 3])[0];
        assert!(v >= last);
        last = v;
    }
}

#[test]
fn the_toe_of_neutral_keeps_the_hue_of_a_dark_warm_colour() {
    let c = [0.17, 0.09, 0.007];
    let t = neutral(c);
    assert!(t[0] < c[0], "the toe darkens: {t:?}");
    for i in 1..3 {
        let ratio = (t[i] / t[0]) / (c[i] / c[0]);
        assert!((ratio - 1.0).abs() < 0.02, "channel {i}: {t:?}");
    }
    let grey = neutral([0.05; 3])[0];
    let specified = 0.015_625;
    assert!(
        (grey - specified).abs() < 1e-6,
        "{grey}, the grey of Khronos is {specified}"
    );
}

#[test]
fn agx_is_monotonic_and_keeps_grey_neutral() {
    let mut last = 0.0;
    for i in 0..400 {
        let v = agx([i as f32 * 0.05; 3]);
        assert!(
            (v[0] - v[1]).abs() < 2e-3 && (v[1] - v[2]).abs() < 2e-3,
            "{v:?}"
        );
        assert!(v[1] >= last - 1e-6);
        last = v[1];
    }
    let g = agx([0.18; 3])[1];
    assert!(g > 0.12 && g < 0.3, "{g}");
    assert!(agx([60.0; 3])[1] > 0.9);
}

#[test]
fn srgb_round_trips() {
    for i in 0..=255 {
        let v = i as f32 / 255.0;
        assert!((srgb_encode(srgb_decode(v)) - v).abs() < 1e-5);
    }
    assert_eq!(
        display_value(ToneMap::Neutral, 1.0, [0.5; 3]),
        [181, 181, 181]
    );
}
