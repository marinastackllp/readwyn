use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Bounds, Element, ElementId, Font, FontFeatures, FontStyle, FontWeight, GlobalElementId,
    Hsla, IntoElement, LayoutId, Pixels, ShapedLine, SharedString, StrikethroughStyle, Style,
    TextRun, UnderlineStyle, Window, WindowTextSystem, fill, font, point, px, relative, size,
};

use ryn_api::RenderChapter;
use ryn_api::math::layout::{Glyphs as MathGlyphs, Item as MathItem, MathBox, PathStep};
use ryn_view::reader::layout::{
    Fragment, FragmentFont, Line, Marker, Measure, Page, Rect, Spacing,
};
use ryn_view::reader::links::PageLink;
use ryn_view::reader::structure::spoken_formulas;

use super::canvas_a11y::{PageA11y, PageRuns, ShapedFragment, join_hyphenated, line_pieces};
use super::shapes::Shapes;

pub(crate) const MONOSPACE: &str = if cfg!(target_os = "macos") {
    "Menlo" // Not UI text: the name of a font family.
} else if cfg!(windows) {
    "Cascadia Mono" // Not UI text: the name of a font family.
} else {
    "DejaVu Sans Mono" // Not UI text: the name of a font family.
};

pub(crate) const MONOSPACE_FALLBACK: Option<&str> = if cfg!(windows) {
    Some("Consolas") // Not UI text: the name of a font family.
} else {
    None
};

const LINK_RADIUS: f32 = 2.0;

/// Text with a letter space has no ligatures: a ligature is one glyph, so no space can go between
/// its letters.
pub fn gpui_font(family: &SharedString, fragment: FragmentFont, spacing: Spacing) -> Font {
    let mut out = font(if fragment.monospace {
        SharedString::from(MONOSPACE)
    } else {
        family.clone()
    });
    if fragment.monospace
        && let Some(fallback) = MONOSPACE_FALLBACK
    {
        out.fallbacks = Some(gpui::FontFallbacks::from_fonts(vec![fallback.to_owned()]));
    }
    if fragment.bold {
        out.weight = FontWeight::BOLD;
    } else if fragment.medium {
        out.weight = FontWeight::MEDIUM;
    }
    if fragment.italic {
        out.style = FontStyle::Italic;
    }
    if spacing.of(fragment).letter != 0.0 {
        out.features = FontFeatures(Arc::new(vec![("liga".into(), 0), ("clig".into(), 0)]));
    }
    out
}

// Not UI text: a sample text that no one sees.
const WARM_UP_TEXT: &str = "\u{201c}The quick brown fox, jumping over 12 lazy dogs\u{2014}it was the best of times; it was the worst of times!\u{201d} WHY? 0123456789 (and) [so] on\u{2026}";

/// The first measure of a font in a process is slow: 21 to 24 ms for the first spread, 8 to 12 ms
/// later. So the window calls this while the backend opens the book.
pub fn warm_up(text_system: Arc<WindowTextSystem>, family: &'static str, cx: &App) {
    cx.background_executor()
        .spawn(async move {
            let family = SharedString::from(family);
            let size = px(ryn_api::ReaderSettings::DEFAULT_FONT_SIZE);
            let faces = [
                FragmentFont::default(),
                FragmentFont {
                    italic: true,
                    ..FragmentFont::default()
                },
                FragmentFont {
                    bold: true,
                    ..FragmentFont::default()
                },
            ];
            for face in faces {
                let font = gpui_font(&family, face, Spacing::NONE);
                let runs = [run(WARM_UP_TEXT, font, gpui::black())];
                text_system.layout_line_uncached(WARM_UP_TEXT, size, &runs);
            }
        })
        .detach();
}

fn run(text: &str, font: Font, color: Hsla) -> TextRun {
    TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

fn byte_index(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(i, _)| i)
}

type Ink = Option<(f32, f32)>;

/// A layout asks for the width of each word, and a page has few fonts: the search in the list is
/// cheaper than a hash of the font.
struct Widths {
    font: FragmentFont,
    size: u32,
    of: HashMap<String, f32>,
}

/// A frame measures with its line cache, because its paint finds the lines there. The page counts
/// lay out the whole book between frames, where a line stays in the cache until the next frame
/// ends: they measure outside it.
pub struct GpuiMeasure {
    text_system: Arc<WindowTextSystem>,
    family: SharedString,
    spacing: Spacing,
    widths: RefCell<Vec<Widths>>,
    metrics: RefCell<HashMap<(FragmentFont, u32), (f32, f32)>>,
    inks: RefCell<HashMap<(String, FragmentFont, u32), Ink>>,
    between_frames: Cell<bool>,
}

impl GpuiMeasure {
    pub fn new(window: &Window, family: &str) -> GpuiMeasure {
        GpuiMeasure::spaced(window, family, Spacing::NONE)
    }

    pub fn spaced(window: &Window, family: &str, spacing: Spacing) -> GpuiMeasure {
        GpuiMeasure {
            text_system: window.text_system().clone(),
            family: SharedString::from(family.to_owned()),
            spacing,
            widths: RefCell::new(Vec::new()),
            metrics: RefCell::new(HashMap::new()),
            inks: RefCell::new(HashMap::new()),
            between_frames: Cell::new(false),
        }
    }

    fn layout(&self, text: &str, fragment: FragmentFont, size: f32) -> Arc<gpui::LineLayout> {
        let font = gpui_font(&self.family, fragment, self.spacing);
        self.text_system
            .layout_line(text, px(size), &[run(text, font, gpui::black())], None)
    }

    pub fn set_between_frames(&self, between: bool) {
        self.between_frames.set(between);
    }

    fn measured<R>(
        &self,
        text: &str,
        fragment: FragmentFont,
        size: f32,
        read: impl FnOnce(&gpui::LineLayout) -> R,
    ) -> R {
        if self.between_frames.get() {
            let font = gpui_font(&self.family, fragment, self.spacing);
            let runs = [run(text, font, gpui::black())];
            read(&self.text_system.layout_line_uncached(text, px(size), &runs))
        } else {
            read(&self.layout(text, fragment, size))
        }
    }
}

impl Measure for GpuiMeasure {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        let bits = size.to_bits();
        let is_in = |widths: &Widths| widths.font == font && widths.size == bits;
        let mut widths = self.widths.borrow_mut();
        let at = widths.iter().position(is_in).unwrap_or_else(|| {
            widths.push(Widths {
                font,
                size: bits,
                of: HashMap::new(),
            });
            widths.len() - 1
        });
        let of = &mut widths[at].of;
        if let Some(width) = of.get(text) {
            return *width;
        }
        let width = self.measured(text, font, size, |layout| f32::from(layout.width));
        of.insert(text.to_owned(), width);
        width
    }

    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        let key = (font, size.to_bits());
        if let Some(metrics) = self.metrics.borrow().get(&key) {
            return *metrics;
        }
        // Not UI text: the letters that the app measures for the ascent and the descent.
        let metrics = self.measured("Hg", font, size, |layout| {
            (f32::from(layout.ascent), f32::from(layout.descent))
        });
        self.metrics.borrow_mut().insert(key, metrics);
        metrics
    }

    /// Only Core Text gives the bounds of the ink: the text system of GPUI on Linux gives the
    /// advance.
    fn ink(&self, text: &str, font: FragmentFont, size: f32) -> Option<(f32, f32)> {
        if !cfg!(target_os = "macos") {
            return None;
        }
        let mut chars = text.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return None;
        };
        let key = (text.to_owned(), font, size.to_bits());
        if let Some(ink) = self.inks.borrow().get(&key) {
            return *ink;
        }
        let font_id = self.measured(text, font, size, |layout| {
            layout.runs.first().map(|run| run.font_id)
        });
        let ink = font_id
            .and_then(|id| self.text_system.typographic_bounds(id, px(size), c).ok())
            .map(|bounds| {
                // The bounds are y up: their origin is the foot of the ink.
                let below = -f32::from(bounds.origin.y);
                (f32::from(bounds.size.height) - below, below)
            })
            .filter(|(above, below)| above + below > 0.0);
        self.inks.borrow_mut().insert(key, ink);
        ink
    }

    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32 {
        let layout = self.layout(text, font, size);
        f32::from(layout.x_for_index(byte_index(text, index)))
    }

    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize {
        let layout = self.layout(text, font, size);
        let byte = layout.closest_index_for_x(px(x));
        text[..byte.min(text.len())].chars().count()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PageColors {
    pub text: Hsla,
    pub link: Hsla,
    pub rule: Hsla,
}

pub struct PageCanvas {
    pub page: Arc<Page>,
    pub family: SharedString,
    pub colors: PageColors,
    pub marks: Vec<(Rect, Hsla)>,
    pub spacing: Spacing,
    pub focus: Option<gpui::FocusHandle>,
    pub selection: Option<std::ops::Range<u32>>,
    pub shapes: Rc<RefCell<Shapes>>,
    pub structure: Option<PageStructure>,
    pub links: Vec<CanvasLink>,
    pub a11y: PageA11y,
    pub scrolls: bool,
    pub place: Option<SharedString>,
}

#[derive(Clone)]
pub struct CanvasLink {
    pub link: PageLink,
    pub focus: Option<gpui::FocusHandle>,
}

#[derive(Clone)]
pub struct PageStructure {
    pub chapter: Arc<RenderChapter>,
    pub book_language: Option<SharedString>,
}

fn fragment_color(fragment: &Fragment, colors: &PageColors) -> Hsla {
    if fragment.link.is_some() {
        colors.link
    } else {
        colors.text
    }
}

pub fn fragment_run(
    fragment: &Fragment,
    family: &SharedString,
    colors: &PageColors,
    spacing: Spacing,
) -> TextRun {
    let color = fragment_color(fragment, colors);
    let mut text_run = run(
        &fragment.text,
        gpui_font(family, fragment.font, spacing),
        color,
    );
    if fragment.underline {
        text_run.underline = Some(UnderlineStyle {
            thickness: px(1.0),
            color: Some(color),
            wavy: false,
        });
    }
    if fragment.strikethrough {
        text_run.strikethrough = Some(StrikethroughStyle {
            thickness: px(1.0),
            color: Some(color),
        });
    }
    text_run
}

pub fn math_run(
    glyphs: &MathGlyphs,
    family: &SharedString,
    color: Hsla,
) -> (SharedString, Pixels, TextRun) {
    let font = FragmentFont::of_math(glyphs.style);
    (
        SharedString::from(glyphs.text.clone()),
        px(glyphs.size),
        run(&glyphs.text, gpui_font(family, font, Spacing::NONE), color),
    )
}

impl IntoElement for PageCanvas {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl PageCanvas {
    pub(super) fn shape(&self, fragment: &Fragment, window: &Window) -> Rc<ShapedLine> {
        let text_run = fragment_run(fragment, &self.family, &self.colors, self.spacing);
        self.shapes.borrow_mut().shape(
            SharedString::from(fragment.text.clone()),
            px(fragment.size),
            text_run,
            window,
        )
    }

    fn paint_note_label(
        &self,
        marker: &Marker,
        origin: gpui::Point<Pixels>,
        baseline: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut face = font(crate::theme::UI_FACE);
        face.weight = FontWeight::SEMIBOLD;
        let text_run = run(&marker.text, face, self.colors.link);
        let line = self.shapes.borrow_mut().shape(
            SharedString::from(marker.text.clone()),
            px(marker.size),
            text_run,
            window,
        );
        let at = point(
            origin.x + px(marker.x),
            origin.y + px(baseline) - line.ascent,
        );
        line.paint(at, line.ascent + line.descent, window, cx).ok();
    }

    fn paint_fragment(
        &self,
        fragment: &Fragment,
        origin: gpui::Point<Pixels>,
        baseline: f32,
        gap: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<ShapedLine> {
        let color = fragment_color(fragment, &self.colors);
        let line = self.shape(fragment, window);
        let ascent = f32::from(line.ascent);
        let height = line.ascent + line.descent;
        let at = point(
            origin.x + px(fragment.x),
            origin.y + px(baseline + fragment.shift - ascent),
        );
        let spacing = self.spacing.of(fragment.font);
        if spacing.is_none() {
            line.paint(at, height, window, cx).ok();
        } else {
            Self::paint_spaced(&line, fragment, spacing, at, color, window);
        }
        let own = !spacing.is_none();
        Self::paint_lines(
            fragment,
            &line,
            at,
            (0.0, fragment.width),
            own,
            color,
            window,
        );
        if gap > 0.0 {
            Self::paint_lines(
                fragment,
                &line,
                at,
                (fragment.width, gap),
                true,
                color,
                window,
            );
        }
        line
    }

    fn paint_math(
        &self,
        fragment: &Fragment,
        math: &MathBox,
        origin: gpui::Point<Pixels>,
        baseline: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let color = fragment_color(fragment, &self.colors);
        let x0 = origin.x + px(fragment.x);
        let y0 = origin.y + px(baseline);
        let at = |x: f32, y: f32| point(x0 + px(x), y0 + px(y));
        for item in &math.items {
            match item {
                MathItem::Glyphs(glyphs) => {
                    let (text, size, text_run) = math_run(glyphs, &self.family, color);
                    let line = self.shapes.borrow_mut().shape(text, size, text_run, window);
                    let top = at(glyphs.x, glyphs.y) - point(px(0.), line.ascent);
                    line.paint(top, line.ascent + line.descent, window, cx).ok();
                }
                MathItem::Rule(rule) => {
                    let bounds =
                        Bounds::new(at(rule.x, rule.y), size(px(rule.width), px(rule.height)));
                    window.paint_quad(fill(bounds, color));
                }
                MathItem::Path(shape) => {
                    let mut builder = match shape.stroke {
                        Some(width) => gpui::PathBuilder::stroke(px(width)),
                        None => gpui::PathBuilder::fill(),
                    };
                    for step in &shape.steps {
                        match *step {
                            PathStep::MoveTo(x, y) => builder.move_to(at(x, y)),
                            PathStep::LineTo(x, y) => builder.line_to(at(x, y)),
                            PathStep::CurveTo(ax, ay, bx, by, x, y) => {
                                builder.cubic_bezier_to(at(x, y), at(ax, ay), at(bx, by))
                            }
                        }
                    }
                    if shape.stroke.is_none() {
                        builder.close();
                    }
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, color);
                    }
                }
            }
        }
    }

    /// GPUI has no letter spacing. The shaping stays that of the whole fragment, so that joined
    /// scripts and the kerning stay right.
    fn paint_spaced(
        line: &ShapedLine,
        fragment: &Fragment,
        spacing: Spacing,
        at: gpui::Point<Pixels>,
        color: Hsla,
        window: &mut Window,
    ) {
        let gaps = spacing.gaps(&fragment.text, fragment.size);
        let baseline = at.y + line.ascent;
        for run in &line.runs {
            for glyph in &run.glyphs {
                let x = at.x + glyph.position.x + px(Spacing::before(&gaps, glyph.index));
                let origin = point(x, baseline + glyph.position.y);
                if glyph.is_emoji {
                    window
                        .paint_emoji(origin, run.font_id, glyph.id, line.font_size)
                        .ok();
                } else {
                    window
                        .paint_glyph(origin, run.font_id, glyph.id, line.font_size, color)
                        .ok();
                }
            }
        }
    }

    /// The lines stand at the places of GPUI's own lines. If `own` is false, GPUI draws the lines
    /// under and through the text; it has no line over it.
    fn paint_lines(
        fragment: &Fragment,
        line: &ShapedLine,
        at: gpui::Point<Pixels>,
        (from, width): (f32, f32),
        own: bool,
        color: Hsla,
        window: &mut Window,
    ) {
        let x = at.x + px(from);
        let width = px(width);
        if own && fragment.underline {
            let style = UnderlineStyle {
                thickness: px(1.0),
                color: Some(color),
                wavy: false,
            };
            let y = at.y + line.ascent + line.descent * 0.618;
            window.paint_underline(point(x, y), width, &style);
        }
        if own && fragment.strikethrough {
            let style = StrikethroughStyle {
                thickness: px(1.0),
                color: Some(color),
            };
            let y = at.y + (line.ascent * 0.5 + line.ascent) * 0.5;
            window.paint_strikethrough(point(x, y), width, &style);
        }
        if fragment.overline {
            let top = point(x, at.y + line.ascent * 0.15);
            window.paint_quad(fill(Bounds::new(top, size(width, px(1.0))), color));
        }
    }
}

impl Element for PageCanvas {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        // The keys go to the page while one of its links has the focus.
        for focus in self.links.iter().filter_map(|l| l.focus.as_ref()) {
            window.set_focus_handle(focus, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = bounds.origin;
        let to_bounds = |rect: &Rect| {
            Bounds::new(
                point(origin.x + px(rect.x), origin.y + px(rect.y)),
                size(px(rect.width), px(rect.height)),
            )
        };
        for (rect, color) in &self.marks {
            let mut quad = fill(to_bounds(rect), *color);
            quad.corner_radii = gpui::Corners::all(px(2.0));
            window.paint_quad(quad);
        }
        for rule in &self.page.rules {
            window.paint_quad(fill(to_bounds(rule), self.colors.rule));
        }
        let mask = window.content_mask().bounds;
        let page = self.page.clone();
        let (collecting, own) = match &self.a11y {
            PageA11y::Own(own) => (window.a11y_collecting(), own.clone()),
            _ => (false, None),
        };
        let keyed = own.as_ref().map(|own| own.chapter);
        let mut runs: PageRuns = Vec::new();
        let mut painted: Vec<bool> = Vec::with_capacity(page.lines.len());
        let formulas = match (&self.structure, collecting) {
            (Some(structure), true) => spoken_formulas(&structure.chapter, &page),
            _ => Vec::new(),
        };
        for line in &page.lines {
            let top = origin.y + px(line.top);
            let shows = top <= mask.bottom() && top + px(line.height) >= mask.top();
            painted.push(shows);
            if !shows {
                if collecting {
                    // A screen reader that reads on to a line under the view scrolls to it.
                    let reads_on = own.is_some() && top > mask.bottom();
                    let fragments = line.fragments.iter().chain(&line.hyphen);
                    let shaped: Vec<ShapedFragment> = fragments.map(|f| (f, None)).collect();
                    let pieces = reads_on.then(|| {
                        line_pieces(line, &shaped, &self.links, None, &formulas, origin, keyed)
                    });
                    runs.push(pieces.filter(|pieces| !pieces.is_empty()));
                }
                continue;
            }
            let mut shaped: Vec<ShapedFragment> = Vec::new();
            if let Some(marker) = line.marker.as_ref().filter(|m| m.note) {
                self.paint_note_label(marker, origin, line.top + line.baseline, window, cx);
            } else if let Some(marker) = &line.marker {
                let marker_fragment = Fragment {
                    text: marker.text.clone(),
                    start: 0,
                    x: marker.x,
                    width: 0.0,
                    size: marker.size,
                    font: FragmentFont::default(),
                    shift: 0.0,
                    underline: false,
                    strikethrough: false,
                    overline: false,
                    link: None,
                    math: None,
                    generated: false,
                    ruby: None,
                    picture: None,
                };
                let _ = self.paint_fragment(
                    &marker_fragment,
                    origin,
                    line.top + line.baseline,
                    0.0,
                    window,
                    cx,
                );
            }
            for (index, fragment) in line.fragments.iter().chain(&line.hyphen).enumerate() {
                let baseline = line.top + line.baseline;
                if let Some(math) = &fragment.math {
                    self.paint_math(fragment, math, origin, baseline, window, cx);
                    shaped.push((fragment, None));
                    continue;
                }
                let gap = line.rule_gap(index);
                let shape = self.paint_fragment(fragment, origin, baseline, gap, window, cx);
                shaped.push((fragment, Some(shape)));
            }
            // The texts of `::before` and `::after` are no text for a screen reader.
            for fragment in &line.generated {
                let baseline = line.top + line.baseline;
                let _ = self.paint_fragment(fragment, origin, baseline, 0.0, window, cx);
            }
            if collecting {
                let pieces = line_pieces(
                    line,
                    &shaped,
                    &self.links,
                    self.selection.as_ref(),
                    &formulas,
                    origin,
                    keyed,
                );
                runs.push((!pieces.is_empty()).then_some(pieces));
            }
        }
        if let Some(focus) = &self.focus {
            window.insert_tab_stop(focus);
        }
        self.paint_link_stops(&page, &painted, origin, window, cx);
        if collecting {
            join_hyphenated(&page.lines, &mut runs, keyed);
            self.give_structure(&page, own.as_ref(), runs, &formulas, bounds, window);
        } else if window.a11y_collecting()
            && let PageA11y::Chapter(text) = &self.a11y
        {
            self.give_chapter(text, bounds, window);
        }
    }
}

fn link_text_box(rect: &Rect, line: Option<&Line>) -> Rect {
    let Some(line) = line else {
        return *rect;
    };
    let size = line
        .fragments
        .iter()
        .find(|f| f.x >= rect.x - 0.5 && f.link.is_some())
        .map_or(line.height, |f| f.size);
    let baseline = line.top + line.baseline;
    let top = (baseline - size).max(line.top);
    let bottom = (baseline + size / 3.0).min(line.top + line.height);
    Rect {
        y: top,
        height: (bottom - top).max(0.0),
        ..*rect
    }
}

impl PageCanvas {
    fn paint_link_stops(
        &self,
        page: &Page,
        painted: &[bool],
        origin: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &App,
    ) {
        let mask = window.content_mask().bounds;
        for link in &self.links {
            let Some(focus) = &link.focus else {
                continue;
            };
            let picture = link.link.picture.and_then(|i| page.images.get(i));
            let line_of = |rect: &Rect| page.lines.iter().position(|l| l.top == rect.y);
            let shows = match picture {
                Some(image) => {
                    let top = origin.y + px(image.rect.y);
                    top <= mask.bottom() && top + px(image.rect.height) >= mask.top()
                }
                None => link
                    .link
                    .rects
                    .first()
                    .and_then(line_of)
                    .is_some_and(|i| painted.get(i).copied().unwrap_or(false)),
            };
            if !shows {
                continue;
            }
            window.insert_tab_stop(focus);
            if focus.is_focused(window) {
                for rect in &link.link.rects {
                    let line = line_of(rect)
                        .filter(|_| picture.is_none())
                        .and_then(|i| page.lines.get(i));
                    let text = link_text_box(rect, line);
                    let ring = Bounds::new(
                        point(origin.x + px(text.x), origin.y + px(text.y)),
                        size(px(text.width), px(text.height)),
                    );
                    window.paint_focus_ring(ring, px(LINK_RADIUS), cx);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "canvas_font_tests.rs"]
mod font_tests;
