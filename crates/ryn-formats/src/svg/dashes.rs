use usvg::tiny_skia_path::{Path, PathSegment, Point};

/// The renderer does not draw a path with more dashes.
const MAX_DASHES: f64 = 1_000_000.0;

/// In the unit of [`super::MAX_SVG_WORK`], about one nanosecond.
const DASH_WORK: f64 = 2048.0;
const ROW_WORK: f64 = 64.0;
const PIECE_WORK: f64 = 16.0;

/// To measure a curve, the renderer cuts it into straight pieces.
const MAX_PIECES: f64 = (1 << 20) as f64;

/// The work to cut the stroke of a path into dashes and to draw them. The renderer does it for the
/// whole path, also for the part outside the canvas. `rows` is the height of its visible part.
pub(super) fn dash_work(path: &Path, stroke: &usvg::Stroke, scale: f32, rows: f64) -> u64 {
    let Some(dashes) = stroke.dasharray() else {
        return 0;
    };
    let scale = f64::from(scale);
    let mut length = 0.0;
    let mut pieces = 0.0;
    let mut start = Point::zero();
    let mut at = start;
    for segment in path.segments() {
        let (points, count) = match segment {
            PathSegment::MoveTo(to) => {
                (start, at) = (to, to);
                continue;
            }
            PathSegment::LineTo(to) => ([to; 3], 1),
            PathSegment::QuadTo(control, to) => ([control, to, to], 2),
            PathSegment::CubicTo(first, second, to) => ([first, second, to], 3),
            PathSegment::Close => ([start; 3], 1),
        };
        // The curve is not longer than the line through its control points.
        let mut reach = 0.0;
        for point in &points[..count] {
            let (x, y) = (f64::from(point.x - at.x), f64::from(point.y - at.y));
            reach += x.hypot(y);
            at = *point;
        }
        length += reach;
        pieces += if count == 1 {
            1.0
        } else {
            (2.0 * (2.0 * reach * scale).sqrt()).clamp(1.0, MAX_PIECES)
        };
    }
    let round = dashes.iter().copied().map(f64::from).sum::<f64>();
    let interval = 2.0 * round / dashes.len() as f64;
    let count = (length / interval).min(MAX_DASHES);
    let height = (f64::from(stroke.width().get()) + interval) * scale + 1.0;
    let work = count * (DASH_WORK + ROW_WORK * height.min(rows)) + pieces * PIECE_WORK;
    work as u64
}
