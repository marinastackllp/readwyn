//! The highlight of a book in a read-only text (`TextInput::with_mark`).

use super::*;

#[derive(Debug, Clone)]
pub(super) struct Mark {
    pub(super) range: Range<usize>,
    pub(super) color: ryn_api::HighlightColor,
    pub(super) reader_ink: bool,
    pub(super) height: f32,
}

/// How far the wash of a highlight reaches past the text at its end `end`: 1 px, or none
/// where the label of a footnote follows (the `<sup>` after `</mark>` of
/// `NotebookContext.dc.html`).
pub(super) fn mark_overhang_after(end: usize, labels: &[Range<usize>]) -> Pixels {
    if labels.iter().any(|label| label.start == end) {
        px(0.)
    } else {
        px(1.)
    }
}

/// The top and the bottom of the box of a mark `height` high, in the middle of the row of
/// `line_height` that starts at `y`.
pub(super) fn mark_row(
    y: Pixels,
    line_height: Pixels,
    height: Pixels,
    scale: f32,
) -> (Pixels, Pixels) {
    let on_pixel = |y: Pixels| px((f32::from(y) * scale).round() / scale);
    let height = height.min(line_height);
    let top = y + (line_height - height) / 2.;
    (on_pixel(top), on_pixel(top + height))
}

/// The fills of `mark`: one rounded box for each row of wrapped text that it covers,
/// without the space at the end of a row. The top and the bottom of each box lie on a
/// pixel of the screen (`scale` pixels for each px): two boxes that meet inside a pixel
/// leave a light line between them.
#[allow(clippy::too_many_arguments)]
pub(super) fn mark_quads(
    lines: &[LaidLine],
    content: &str,
    mark: &Mark,
    labels: &[Range<usize>],
    fill_color: theme::Rgba,
    origin: Point<Pixels>,
    line_height: Pixels,
    scale: f32,
) -> Vec<PaintQuad> {
    let range = &mark.range;
    let mut quads = Vec::new();
    for laid in lines {
        let starts = laid.row_starts();
        for (row, &row_start) in starts.iter().enumerate() {
            let row_end = starts.get(row + 1).copied().unwrap_or(laid.line.len());
            let (from, mut to) = (laid.start + row_start, laid.start + row_end);
            while to > from && content[..to].ends_with(' ') {
                to -= 1;
            }
            let (start, end) = (range.start.max(from), range.end.min(to));
            if start >= end {
                continue;
            }
            // The first index of a wrapped row is also the end of the row above, and
            // `position_for_index` gives that end. A row starts at the left edge.
            let x_of = |offset: usize| {
                if offset == from {
                    return px(0.);
                }
                laid.line
                    .position_for_index(offset - laid.start, line_height)
                    .map(|p| p.x)
                    .unwrap_or_default()
            };
            let y = origin.y + laid.y + line_height * row as f32;
            let (top, bottom) = mark_row(y, line_height, px(mark.height), scale);
            quads.push(
                fill(
                    Bounds::from_corners(
                        point(origin.x + x_of(start) - px(1.), top),
                        point(
                            origin.x + x_of(end) + mark_overhang_after(end, labels),
                            bottom,
                        ),
                    ),
                    theme::color(fill_color),
                )
                .corner_radii(px(2.)),
            );
        }
    }
    quads
}
