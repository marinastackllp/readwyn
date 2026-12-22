//! Text that fits its box: it wraps at spaces onto at most a number of lines, and the
//! last line ends with "…" if the text goes on.
//!
//! GPUI cuts a line with "…" by the sum of the widths of its characters, each measured
//! alone in the first face of the font. A script that needs another face or joins its
//! characters (Tamil) then measures too wide, and a line that fits gets cut. GPUI also
//! measures text on one line when a flex layout asks for its smallest width, so a text
//! in a flex row does not shrink below its one-line width. This element measures each
//! line as GPUI shapes it, and its smallest width is zero, or its widest word
//! ([`FitText::keeps_words`]).
//!
//! A title of a card or a row wraps, and a long word gets smaller
//! ([`FitText::shrinks_long_words`], down to 10 px; [`FitText::centres_lines`]). Do not use
//! `.truncate()` or `text_ellipsis` for a text that a translation makes longer: they keep
//! the width of the first layout and measure Tamil wrong. `TRUNCATIONS` of
//! `tools/repo-rules/tests/sources.rs` counts them.

use std::panic::Location;

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, ShapedLine, SharedString, Style, TextStyle, Window, point, px,
    size,
};
use ryn_text::line_break;
use unicode_segmentation::UnicodeSegmentation;

pub const ELLIPSIS: &str = "…";

/// The lines of `text` in `width`: at most `max_lines`, wrapped at spaces, and the last
/// line ends with "…" if the text goes on. One line is cut where the width ends; the last
/// of several lines ends after its last whole word, as a browser's `-webkit-line-clamp`
/// draws it. A word wider than `width` breaks between graphemes. The last line holds
/// no grapheme alone after a break inside Japanese or Chinese text ([`keep_company`]).
/// `measure` gives the width of a line.
pub fn fit_lines(
    text: &str,
    width: f32,
    max_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    fit_lines_indented(text, width, 0., max_lines, measure)
}

pub fn fit_lines_indented(
    text: &str,
    width: f32,
    indent: f32,
    max_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    let text = text.replace(['\n', '\r'], " ");
    let max_lines = max_lines.max(1);
    let room = |line: usize| if line == 0 { width - indent } else { width };
    if measure(&text) <= room(0) {
        return vec![text];
    }
    let mut lines = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let width = room(lines.len());
        if measure(rest) <= width {
            lines.push(rest.to_owned());
            return lines;
        }
        if max_lines == 1 {
            // One line fills its width, as `text-overflow: ellipsis` does.
            lines.push(cut(rest, width, measure));
            return lines;
        }
        // A first word that fits a whole line but not the indented first line goes to the
        // next line, as a browser breaks after an inline icon.
        if lines.is_empty() && indent > 0. {
            let word = rest.split_whitespace().next().unwrap_or("");
            if !word.chars().any(line_break::breaks_between_characters)
                && measure(word) > width
                && measure(word) <= room(1)
            {
                lines.push(String::new());
                continue;
            }
        }
        let end = wrap_end(rest, &mut |end| measure(rest[..end].trim_end()) <= width);
        if lines.len() + 1 == max_lines {
            // The last line keeps the words that wrap onto it and ends with the mark, as
            // `-webkit-line-clamp` does: "Tomorrow, and…". A mark that does not fit cuts
            // the line between graphemes.
            let line = rest[..end].trim_end();
            let marked = format!("{line}{ELLIPSIS}");
            lines.push(if measure(&marked) <= width {
                marked
            } else {
                cut(line, width, measure)
            });
            return lines;
        }
        let end = keep_company(rest, end, room(lines.len() + 1), measure);
        lines.push(rest[..end].trim_end().to_owned());
        rest = rest[end..].trim_start();
    }
    lines
}

/// The end of a line of `rest` that ends at `end`, so that the next line, if it is the
/// last, does not hold one grapheme alone: a line of Japanese or Chinese may break between
/// any two characters, and "ハイコントラス" / "ト" reads as a cut word. The line then ends
/// at its break point before `end`, if the rest fits `next` px: "ハイコントラ" / "スト". A
/// line that ends at a space keeps its end: the word after it is whole. GPUI's own wrap
/// has no such rule: a short name that can wrap in a narrow box is a [`fit_text`].
fn keep_company(rest: &str, end: usize, next: f32, measure: &mut dyn FnMut(&str) -> f32) -> usize {
    let after = &rest[end..];
    if rest[..end].ends_with(char::is_whitespace)
        || after.starts_with(char::is_whitespace)
        || after.graphemes(true).count() != 1
    {
        return end;
    }
    match break_points(rest)
        .into_iter()
        .rfind(|&point| point < end && !rest[..point].trim().is_empty())
    {
        Some(point) if measure(rest[point..].trim_start()) <= next => point,
        _ => end,
    }
}

/// The places where a line of `text` may end: after each space (the space goes with the
/// line), between two graphemes where Japanese or Chinese text may break, and after a
/// hyphen before a letter (`ryn_text::line_break::breaks_between`). Korean breaks at its
/// spaces. They grow.
fn break_points(text: &str) -> Vec<usize> {
    let mut points = Vec::new();
    // The last characters of the two graphemes before this one.
    let mut earlier: Option<char> = None;
    let mut previous: Option<char> = None;
    for (i, grapheme) in text.grapheme_indices(true) {
        let first = grapheme.chars().next().unwrap_or(' ');
        if let Some(before) = previous
            && i > 0
            && line_break::breaks_between(earlier, before, first)
        {
            points.push(i);
        }
        if grapheme == " " && i > 0 {
            points.push(i + 1);
        }
        earlier = previous;
        previous = grapheme.chars().last();
    }
    points
}

/// The end of the first line of `text`: at the last break point (after a space, or next
/// to a Chinese or Japanese character) where the line fits, or else after the
/// last grapheme that fits (at least one). `fits` tells if the line `text[..end]`, without
/// its last spaces, fits.
pub fn wrap_end(text: &str, fits: &mut dyn FnMut(usize) -> bool) -> usize {
    let points = break_points(text);
    // The widths grow with the end: the last point that fits by binary search.
    let fitting = points.partition_point(|&i| fits(i));
    if fitting > 0 {
        return points[fitting - 1];
    }
    let ends: Vec<usize> = text
        .grapheme_indices(true)
        .map(|(i, g)| i + g.len())
        .collect();
    let fitting = ends.partition_point(|&i| fits(i));
    ends[fitting.saturating_sub(1).min(ends.len() - 1)]
}

/// The lines that the paint draws in a box of `width` that the layout gave `layout_lines`
/// lines. The box is as wide as the widest line, rounded up, but the layout rounds its
/// left and its right edge to whole pixels: it can be up to 1 px narrower than that line,
/// so the lines are measured in 1 px more. A text that is wider than the room by less
/// than 1 px fits on fewer lines in that width than the layout gave it: it keeps the lines
/// of the exact width, as the layout measured them.
pub fn paint_lines(
    text: &str,
    width: f32,
    indent: f32,
    max_lines: usize,
    layout_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    let lines = fit_lines_indented(text, width + 1.0, indent, max_lines, measure);
    if lines.len() < layout_lines {
        fit_lines_indented(text, width, indent, max_lines, measure)
    } else {
        lines
    }
}

/// The width of the widest part of `text` that a line never breaks inside
/// (`ryn_text::line_break::unbreakable_parts`): the smallest width at which
/// [`fit_lines`] breaks no word.
pub fn widest_word(text: &str, measure: &mut dyn FnMut(&str) -> f32) -> f32 {
    line_break::unbreakable_parts(text)
        .into_iter()
        .map(|(_, word)| measure(word))
        .fold(0., f32::max)
}

fn cut(text: &str, width: f32, measure: &mut dyn FnMut(&str) -> f32) -> String {
    let ends: Vec<usize> = text
        .grapheme_indices(true)
        .map(|(i, g)| i + g.len())
        .collect();
    let with_mark = |end: usize| format!("{}{ELLIPSIS}", text[..end].trim_end());
    let fitting = ends.partition_point(|&i| measure(&with_mark(i)) <= width);
    match fitting {
        0 => ELLIPSIS.to_owned(),
        n => with_mark(ends[n - 1]),
    }
}

/// Text in the text style of its parent that fits its box on at most `max_lines` lines.
/// The box is as wide as the widest line, and never wider than the room it has. With several
/// lines, the last line ends after its last whole word, as `-webkit-line-clamp` draws it.
pub fn fit_text(text: impl Into<SharedString>, max_lines: usize) -> FitText {
    FitText {
        text: text.into(),
        max_lines,
        indent: 0.,
        fills_when_wrapped: false,
        keeps_words: false,
        least_size: None,
        centres_lines: false,
    }
}

pub struct FitText {
    text: SharedString,
    max_lines: usize,
    indent: f32,
    fills_when_wrapped: bool,
    keeps_words: bool,
    least_size: Option<f32>,
    centres_lines: bool,
}

impl FitText {
    /// Starts the first line `indent` px in, after an icon that the parent places there
    /// (the kept book of `LibraryOffline.dc.html`). The next lines start at the edge.
    pub fn indent(mut self, indent: f32) -> FitText {
        self.indent = indent;
        self
    }

    /// A text that wraps takes the whole width of its room, as a block of the boards does
    /// (the chip of a value of `HealthMissingReview.dc.html`, `display: -webkit-box`). A
    /// text on one line keeps the width of its line.
    pub fn fills_when_wrapped(mut self) -> FitText {
        self.fills_when_wrapped = true;
        self
    }

    /// The smallest width of the text is its widest word ([`widest_word`]), as the
    /// smallest width of a text of a browser (`min-width: auto`). A translation can have
    /// a word wider than the column that English leaves it (Tamil): a flex row that wraps
    /// (`flex_wrap`) then moves its next item, a button, to a line of its own, and the
    /// column grows to the word, before the text breaks inside the word. The boxes
    /// between the text and the row need no `min_w_0` for this: `min_w_0` sets the
    /// smallest width to zero again. A word wider than the whole row runs past the row.
    pub fn keeps_words(mut self) -> FitText {
        self.keeps_words = true;
        self
    }

    /// Each line stands in the middle of the box (`text-align: center` of a board): a hint
    /// that wraps (a translation) under a centred title. The offset of a line rounds down
    /// to a whole pixel, so a text on one line, whose box is its width rounded up, keeps
    /// the place of a text that is not centred: `text_center` of GPUI moved it by a fraction
    /// of a pixel.
    pub fn centres_lines(mut self) -> FitText {
        self.centres_lines = true;
        self
    }

    /// If a word is wider than the room, the text gets smaller until the word fits, but
    /// not smaller than `least_size` px. The lines keep their height. For a column that
    /// cannot grow and has no line for a button to move to (the library switcher in the
    /// sidebar): a translation can have a word wider than the column (Tamil
    /// "இறக்குமதிசெய்கிறது"). English words fit, and English keeps its size.
    pub fn shrinks_long_words(mut self, least_size: f32) -> FitText {
        self.least_size = Some(least_size);
        self
    }
}

/// The text style of `text` in `room` px: `style`, with a smaller font size if
/// [`FitText::shrinks_long_words`] and the widest word is wider than `room`.
fn style_in(
    window: &Window,
    style: &TextStyle,
    text: &str,
    room: f32,
    least_size: Option<f32>,
) -> TextStyle {
    let Some(least) = least_size else {
        return style.clone();
    };
    let widest = widest_word(text, &mut |word| {
        f32::from(shape(window, style, word).width)
    });
    let size = f32::from(style.font_size.to_pixels(window.rem_size()));
    let mut style = style.clone();
    style.font_size = px(size_for_words(size, widest, room, least)).into();
    style
}

/// The font size at which a word `widest` px wide at `size` fits `room`: `size` if it
/// fits, else a smaller size in half pixels, but not smaller than `least`.
pub fn size_for_words(size: f32, widest: f32, room: f32, least: f32) -> f32 {
    if widest <= room || widest <= 0. {
        return size;
    }
    (((size * room / widest) * 2.).floor() / 2.).max(least)
}

/// The offset of a centred line `line` px wide in a box `room` px wide: half the room that
/// is left, rounded down to a whole pixel ([`FitText::centres_lines`]).
pub fn centred_offset(room: f32, line: f32) -> f32 {
    ((room - line) / 2.).floor().max(0.)
}

/// The width of the box of a fitted text: its widest line, rounded up to a whole pixel,
/// within `room`; the whole room for a text on more than one line that
/// [`FitText::fills_when_wrapped`].
fn box_width(widest: Pixels, room: Pixels, lines: usize, fills_when_wrapped: bool) -> Pixels {
    if fills_when_wrapped && lines > 1 {
        room
    } else {
        widest.ceil().min(room)
    }
}

impl IntoElement for FitText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

fn shape(window: &Window, style: &TextStyle, text: &str) -> ShapedLine {
    let font_size = style.font_size.to_pixels(window.rem_size());
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        font_size,
        &[style.to_run(text.len())],
        None,
    )
}

fn lines_in(
    window: &Window,
    style: &TextStyle,
    text: &str,
    width: f32,
    indent: f32,
    max: usize,
) -> Vec<String> {
    fit_lines_indented(text, width, indent, max, &mut |line| {
        f32::from(shape(window, style, line).width)
    })
}

impl Element for FitText {
    type RequestLayoutState = ();
    type PrepaintState = Vec<ShapedLine>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = window.text_style();
        let line_height = window.line_height();
        let text = self.text.clone();
        let max = self.max_lines;
        let indent = self.indent;
        let fills = self.fills_when_wrapped;
        let keeps_words = self.keeps_words;
        let least_size = self.least_size;
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                if keeps_words
                    && known.width.is_none()
                    && available.width == AvailableSpace::MinContent
                {
                    let widest = px(widest_word(&text, &mut |word| {
                        f32::from(shape(window, &style, word).width)
                    }))
                    .ceil();
                    let lines = lines_in(window, &style, &text, f32::from(widest), 0., max);
                    return size(widest, line_height * lines.len().max(1) as f32);
                }
                let room = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent => Some(px(0.)),
                    AvailableSpace::MaxContent => None,
                });
                // A width is rounded up to a whole pixel, as GPUI rounds the width of a
                // text: a chip or a column around this text is as wide as around a text.
                let Some(room) = room else {
                    let width =
                        shape(window, &style, &text.replace(['\n', '\r'], " ")).width + px(indent);
                    return size(width.ceil(), line_height);
                };
                let style = style_in(window, &style, &text, f32::from(room), least_size);
                let lines = lines_in(window, &style, &text, f32::from(room), indent, max);
                let widest = lines
                    .iter()
                    .enumerate()
                    .map(|(i, line)| {
                        shape(window, &style, line).width + px(if i == 0 { indent } else { 0. })
                    })
                    .fold(px(0.), Pixels::max);
                let width = known
                    .width
                    .unwrap_or(box_width(widest, room, lines.len(), fills));
                size(width, line_height * lines.len().max(1) as f32)
            });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) -> Vec<ShapedLine> {
        let style = style_in(
            window,
            &window.text_style(),
            &self.text,
            f32::from(bounds.size.width),
            self.least_size,
        );
        // The layout made the box as high as its lines (`paint_lines`). A box that a flex
        // row centres has edges at fractions of a pixel.
        let layout_lines = (bounds.size.height / window.line_height()).round() as usize;
        paint_lines(
            &self.text,
            f32::from(bounds.size.width),
            self.indent,
            self.max_lines,
            layout_lines,
            &mut |line| f32::from(shape(window, &style, line).width),
        )
        .iter()
        .map(|line| shape(window, &style, line))
        .collect()
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        lines: &mut Vec<ShapedLine>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_height = window.line_height();
        // A screen reader reads the whole text, also the part after the "…".
        window.a11y_text(&self.text, bounds);
        for (index, line) in lines.iter().enumerate() {
            let mut indent = px(if index == 0 { self.indent } else { 0. });
            if self.centres_lines {
                indent += px(centred_offset(
                    f32::from(bounds.size.width),
                    f32::from(line.width),
                ));
            }
            let origin = point(
                bounds.left() + indent,
                bounds.top() + line_height * index as f32,
            );
            line.paint(origin, line_height, window, cx).ok();
        }
    }
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
