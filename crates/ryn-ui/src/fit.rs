//! GPUI cuts a line by the sum of the widths of its characters, each measured alone in the first
//! face, so a script that joins its characters (Tamil) measures too wide.
//! Do not use `.truncate()` or `text_ellipsis` for a text that a translation makes longer: they
//! also keep the width of the first layout.

use std::panic::Location;

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, ShapedLine, SharedString, Style, TextStyle, Window, point, px,
    size,
};
use ryn_text::line_break;
use unicode_segmentation::UnicodeSegmentation;

pub const ELLIPSIS: &str = "…";

pub fn fit_lines(
    text: &str,
    width: f32,
    max_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    fit_lines_indented(text, width, 0., max_lines, measure)
}

/// A measure of all of a long text for each of its lines takes minutes. The head is twice as wide
/// as the line, so that no break of the line depends on the end of the head.
fn head_of<'a>(text: &'a str, width: f32, measure: &mut dyn FnMut(&str) -> f32) -> (&'a str, f32) {
    let mut len = 64;
    loop {
        let head = &text[..text.ceil_char_boundary(len)];
        let head_width = measure(head);
        if head.len() == text.len() || head_width > 2. * width {
            return (head, head_width);
        }
        len *= 2;
    }
}

pub fn fit_lines_indented(
    text: &str,
    width: f32,
    indent: f32,
    max_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    let text = text.replace(line_break::separates_paragraphs, " ");
    let max_lines = max_lines.max(1);
    let room = |line: usize| if line == 0 { width - indent } else { width };
    let (head, head_width) = head_of(&text, room(0), measure);
    if head.len() == text.len() && head_width <= room(0) {
        return vec![text];
    }
    let mut lines = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let width = room(lines.len());
        let (head, head_width) = head_of(rest, width, measure);
        if head.len() == rest.len() && head_width <= width {
            lines.push(rest.to_owned());
            return lines;
        }
        if max_lines == 1 {
            lines.push(cut(head, width, measure));
            return lines;
        }
        // The word goes to the next line whole, as a browser breaks after an inline icon.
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
        let end = wrap_end(head, &mut |end| measure(head[..end].trim_end()) <= width);
        if lines.len() + 1 == max_lines {
            // The last of several lines ends after its last whole word, as `-webkit-line-clamp`
            // does.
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

/// A last line with one grapheme alone reads as a cut word: "ハイコントラス" / "ト" becomes "ハイコントラ" /
/// "スト".
fn keep_company(rest: &str, end: usize, next: f32, measure: &mut dyn FnMut(&str) -> f32) -> usize {
    let after = &rest[end..];
    if rest[..end].ends_with(char::is_whitespace)
        || after.starts_with(char::is_whitespace)
        || after.graphemes(true).take(2).count() != 1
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

fn break_points(text: &str) -> Vec<usize> {
    let mut points = Vec::new();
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

pub fn wrap_end(text: &str, fits: &mut dyn FnMut(usize) -> bool) -> usize {
    let points = break_points(text);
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

/// The layout rounds both edges of the box to whole pixels, so the box can be up to 1 px narrower
/// than its widest line.
/// A text that then fits on fewer lines than the layout gave it keeps the lines of the exact width.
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
    pub fn indent(mut self, indent: f32) -> FitText {
        self.indent = indent;
        self
    }

    pub fn fills_when_wrapped(mut self) -> FitText {
        self.fills_when_wrapped = true;
        self
    }

    /// The smallest width is the widest word. A box with `min_w_0` between the text and its row
    /// sets it to zero again.
    pub fn keeps_words(mut self) -> FitText {
        self.keeps_words = true;
        self
    }

    pub fn centres_lines(mut self) -> FitText {
        self.centres_lines = true;
        self
    }

    pub fn shrinks_long_words(mut self, least_size: f32) -> FitText {
        self.least_size = Some(least_size);
        self
    }
}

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

pub fn size_for_words(size: f32, widest: f32, room: f32, least: f32) -> f32 {
    if widest <= room || widest <= 0. {
        return size;
    }
    (((size * room / widest) * 2.).floor() / 2.).max(least)
}

/// Rounded down, so that a text on one line, whose box is its width rounded up, keeps its place.
pub fn centred_offset(room: f32, line: f32) -> f32 {
    ((room - line) / 2.).floor().max(0.)
}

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
                // GPUI also rounds the width of a text up to a whole pixel.
                let Some(room) = room else {
                    let width = shape(
                        window,
                        &style,
                        &text.replace(line_break::separates_paragraphs, " "),
                    )
                    .width
                        + px(indent);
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
        // A box that a flex row centres has edges at fractions of a pixel.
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
