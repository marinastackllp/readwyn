use super::*;

const W: f32 = 600.0;
const H: f32 = 900.0;
const STYLES: [CurlStyle; 2] = [CurlStyle::Roll, CurlStyle::Flip];

fn view() -> View {
    View {
        width: W,
        height: H,
        eye_x: 0.0,
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

#[test]
fn the_curl_rolls_the_sheet_the_flip_keeps_it_straight_and_no_other_turn_has_a_sheet() {
    let backs = |kind: PageTurn| -> Option<Vec<bool>> {
        let sheet = frame(CurlStyle::of(kind)?, 0.4, view());
        Some(sheet.pieces.iter().map(|piece| piece.back).collect())
    };
    let curl = backs(PageTurn::Curl).expect("a sheet");
    assert!(curl.contains(&true) && curl.contains(&false), "{curl:?}");
    let flip = backs(PageTurn::Flip).expect("a sheet");
    assert!(!flip.contains(&true), "{flip:?}");
    for kind in [
        PageTurn::None,
        PageTurn::Slide,
        PageTurn::Cover,
        PageTurn::Fade,
    ] {
        assert_eq!(backs(kind), None, "{kind:?}");
    }
}

#[test]
fn at_the_start_the_sheet_lies_flat_with_its_front_up() {
    for style in STYLES {
        let frame = frame(style, 0.0, view());
        for piece in &frame.pieces {
            assert!(!piece.back, "{style:?}");
            assert!(
                close(piece.x0, piece.u0) && close(piece.x1, piece.u1),
                "{style:?}"
            );
            assert!(close(piece.scale, 1.0), "{style:?}");
            assert_eq!(piece.shade, 0.0, "{style:?}");
        }
        let covered: f32 = frame
            .pieces
            .iter()
            .filter(|p| p.y0 == 0.0)
            .map(|p| p.u1 - p.u0)
            .sum();
        assert!(close(covered, W), "{style:?}: {covered}");
    }
}

#[test]
fn at_the_end_the_sheet_lies_flat_on_the_other_side_with_its_back_up() {
    for style in STYLES {
        let frame = frame(style, 1.0, view());
        for piece in &frame.pieces {
            assert!(piece.back, "{style:?}: {piece:?}");
            assert!(
                close(piece.x0, -piece.u0) && close(piece.x1, -piece.u1),
                "{style:?}"
            );
            assert!(close(piece.scale, 1.0), "{style:?}");
        }
    }
}

#[test]
fn the_sheet_keeps_its_length_and_stays_on_its_hinge() {
    for p in [0.1, 0.3, 0.5, 0.7, 0.9] {
        let r = roll_radius(W, p);
        let edge = free_edge(W, p);
        let samples = roll_profile(W, roll_fold(W, edge, r), r);
        let flip = turn_profile(W, |_| PI * p);
        for samples in [samples, flip] {
            assert_eq!((samples[0].x, samples[0].z), (0.0, 0.0));
            assert!(close(samples.last().unwrap().u, W));
            let length: f32 = samples
                .windows(2)
                .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].z - w[0].z).powi(2)).sqrt())
                .sum();
            assert!(length <= W + 0.5 && length > W * 0.99, "{p}: {length}");
        }
    }
}

#[test]
fn the_free_edge_moves_from_right_to_left() {
    let mut last = f32::MAX;
    for i in 0..=10 {
        let frame = frame(CurlStyle::Roll, i as f32 / 10.0, view());
        let edge = frame.pieces.iter().find(|p| close(p.u1, W)).unwrap().x1;
        assert!(edge < last + 0.01, "at {i}: {edge} after {last}");
        last = edge;
    }
    assert!(close(last, -W));
}

#[test]
fn a_rolled_sheet_shows_its_back_over_the_roll_and_casts_a_shadow() {
    let frame = frame(CurlStyle::Roll, 0.4, view());
    assert!(frame.pieces.iter().any(|p| !p.back));
    assert!(frame.pieces.iter().any(|p| p.back));
    let front = frame.pieces.iter().filter(|p| !p.back).map(|p| p.z);
    let back = frame.pieces.iter().filter(|p| p.back).map(|p| p.z);
    assert!(back.fold(f32::MAX, f32::min) >= front.fold(0.0, f32::max) - 1.0);
    assert!(frame.pieces.iter().any(|p| p.shade > 0.3));
    assert!(!frame.shadows.is_empty());
}

#[test]
fn the_shadow_of_a_sheet_starts_at_its_free_edge_and_falls_away_from_the_sheet() {
    let reach = W * (0.3 * PI).cos();
    for (style, p, edge, falls_right) in [
        (CurlStyle::Roll, 0.3, (1.0 - 2.0 * 0.3) * W, false),
        (CurlStyle::Flip, 0.3, reach, true),
        (CurlStyle::Flip, 0.7, -reach, false),
    ] {
        let shadows = frame(style, p, view()).shadows;
        let shadow = shadows.iter().find(|shadow| close(shadow.x, edge));
        let shadow = shadow.unwrap_or_else(|| panic!("{style:?} at {p}: {shadows:?}"));
        assert_eq!(shadow.width > 0.0, falls_right, "{style:?} at {p}");
        assert!(shadow.width.abs() > 10.0, "{style:?} at {p}: {shadow:?}");
        assert!(shadow.alpha > 0.1, "{style:?} at {p}: {shadow:?}");
    }
    for p in [0.0, 1.0] {
        for shadow in frame(CurlStyle::Flip, p, view()).shadows {
            assert!(shadow.alpha < 0.001, "a flat sheet at {p}: {shadow:?}");
        }
    }
}

#[test]
fn a_nearly_flat_sheet_is_one_piece_so_its_print_stays_sharp() {
    let start = frame(CurlStyle::Flip, 0.01, view());
    assert_eq!(start.pieces.len(), 1, "{:?}", start.pieces);
    let middle = frame(CurlStyle::Flip, 0.4, view());
    assert!(middle.pieces.len() > 4);
    let p = 0.3;
    let r = roll_radius(W, p);
    let fold = roll_fold(W, free_edge(W, p), r);
    let roll = frame(CurlStyle::Roll, p, view());
    assert_eq!(roll.pieces[0].u0, 0.0);
    assert!(
        roll.pieces[0].u1 >= fold && roll.pieces[0].u1 < fold + r,
        "{fold}"
    );
}

#[test]
fn a_flipped_sheet_grows_toward_the_eye() {
    let frame = frame(CurlStyle::Flip, 0.4, view());
    let edge = frame.pieces.iter().find(|p| close(p.u1, W)).unwrap();
    assert!(edge.scale > 1.05, "{edge:?}");
    let hinge = frame.pieces.iter().find(|p| p.u0 == 0.0).unwrap();
    assert!(hinge.scale < edge.scale);
}
