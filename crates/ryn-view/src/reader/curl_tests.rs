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
fn the_curl_and_the_flip_have_a_style() {
    assert_eq!(CurlStyle::of(PageTurn::Curl), Some(CurlStyle::Roll));
    assert_eq!(CurlStyle::of(PageTurn::Flip), Some(CurlStyle::Flip));
    assert_eq!(CurlStyle::of(PageTurn::Slide), None);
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
        let flip = turn_profile(W, |u| (PI * p + 0.5 * u / W).min(PI));
        for samples in [samples, flip] {
            assert_eq!((samples[0].x, samples[0].z), (0.0, 0.0));
            assert!(close(samples.last().unwrap().u, W));
            let length: f32 = samples
                .windows(2)
                .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].z - w[0].z).powi(2)).sqrt())
                .sum();
            // The chords of the curve are a little shorter than the curve.
            assert!(length <= W + 0.5 && length > W * 0.99, "{p}: {length}");
        }
    }
}

#[test]
fn the_free_edge_moves_from_right_to_left() {
    // A flip seen in perspective swings a little past its place before it lands, so
    // only the roll moves strictly from right to left.
    for style in [CurlStyle::Roll] {
        let mut last = f32::MAX;
        for i in 0..=10 {
            let frame = frame(style, i as f32 / 10.0, view());
            let edge = frame.pieces.iter().find(|p| close(p.u1, W)).unwrap().x1;
            assert!(edge < last + 0.01, "{style:?} at {i}: {edge} after {last}");
            last = edge;
        }
        assert!(close(last, -W));
    }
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
fn a_nearly_flat_sheet_is_one_piece_so_its_print_stays_sharp() {
    let start = frame(CurlStyle::Flip, 0.01, view());
    assert_eq!(start.pieces.len(), 1, "{:?}", start.pieces);
    let middle = frame(CurlStyle::Flip, 0.4, view());
    assert!(middle.pieces.len() > 4);
    // The flat part before the roll is one piece, up to the fold or a little past
    // it, where the roll is still straight.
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
