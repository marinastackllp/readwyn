//! GPUI keeps a shaped line only while a frame uses it, and it rasterizes a glyph only when it
//! paints it. Without this preparation, one frame of a page turn took up to 29 ms in a VM.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use gpui::{Font, Hsla, Pixels, Rgba, ShapedLine, SharedString, TextRun, Window, px};
use ryn_view::reader::model::LayoutKey;
use ryn_view::reader::pages::spread_need;

use ryn_api::math::layout::Item as MathItem;

use super::canvas::{PageColors, fragment_run, math_run};
use super::canvas_a11y::KeptRuns;

const KEEP: u64 = 3;

/// The frame that shows the new spread goes out first.
pub const PREPARE_DELAY: std::time::Duration = std::time::Duration::from_millis(20);

#[derive(Clone, PartialEq, Eq)]
pub struct ShapeKey {
    text: SharedString,
    size: u32,
    font: Font,
    color: [u32; 4],
    underline: bool,
    strikethrough: bool,
}

/// Few shapes differ only in their font or their colour, and a hash of these for each word of a page
/// took a seventh of the time of a frame in a test.
impl Hash for ShapeKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
        self.size.hash(state);
    }
}

impl ShapeKey {
    pub fn new(text: &SharedString, size: Pixels, run: &TextRun) -> ShapeKey {
        let rgba = |c: Hsla| {
            let Rgba { r, g, b, a } = c.to_rgb();
            [r.to_bits(), g.to_bits(), b.to_bits(), a.to_bits()]
        };
        ShapeKey {
            text: text.clone(),
            size: f32::from(size).to_bits(),
            font: run.font.clone(),
            color: rgba(run.color),
            underline: run.underline.is_some(),
            strikethrough: run.strikethrough.is_some(),
        }
    }
}

#[derive(Default)]
pub struct Shapes {
    /// A `ShapedLine` has 3 KB: a page must not copy it for each word.
    lines: HashMap<ShapeKey, (Rc<ShapedLine>, u64)>,
    pub(super) runs: KeptRuns,
    generation: u64,
    fonts: u64,
}

impl Shapes {
    pub fn shape(
        &mut self,
        text: SharedString,
        size: Pixels,
        run: TextRun,
        window: &Window,
    ) -> Rc<ShapedLine> {
        let fonts = crate::languages::fonts::generation();
        if self.fonts != fonts {
            self.fonts = fonts;
            self.lines.clear();
        }
        let key = ShapeKey::new(&text, size, &run);
        let generation = self.generation;
        let entry = self.lines.entry(key).or_insert_with(|| {
            let line = window.text_system().shape_line(text, size, &[run], None);
            (Rc::new(line), generation)
        });
        entry.1 = generation;
        entry.0.clone()
    }

    pub fn next_generation(&mut self) {
        self.generation += 1;
        let keep = self.generation.saturating_sub(KEEP);
        self.lines.retain(|_, (_, used)| *used >= keep);
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

impl super::ReaderView {
    pub(super) fn schedule_shaping(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        if self.scrolls() || self.model.place.turn.is_some() || self.tasks.shaping.is_some() {
            return;
        }
        if self.paint.shaped_for == Some(self.shaping_key()) {
            return;
        }
        self.tasks.shaping = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PREPARE_DELAY).await;
            this.update_in(cx, |view, window, cx| {
                view.tasks.shaping = None;
                view.shape_neighbours(window, cx);
            })
            .ok();
        }));
    }

    /// True while the chapter is on its way. A chapter whose load ended without it is not asked for
    /// again.
    fn ask_next_chapter(&mut self, cx: &mut gpui::Context<Self>) -> bool {
        let Some(next) = self.model.next_spread().map(|n| n.chapter) else {
            return false;
        };
        if self.model.pages.chapters.contains_key(&next) {
            return false;
        }
        if self.model.pages.loading.contains(&next) {
            return true;
        }
        if self.paint.next_asked == Some(next) {
            return false;
        }
        self.paint.next_asked = Some(next);
        self.load_for_count(next, cx);
        true
    }

    fn shaping_key(&self) -> (super::SpreadRef, Option<LayoutKey>, u32) {
        (
            self.model.place.spread,
            self.model.pages.layout_key,
            super::palette(self.theme).text,
        )
    }

    fn shape_neighbours(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        if self.scrolls() || self.model.place.turn.is_some() {
            return;
        }
        let measure = self.paint.measure.clone().map(|(_, _, _, measure)| measure);
        if let Some(measure) = measure.as_deref() {
            let per = self.model.pages.pages_per_spread();
            let spread = self.model.place.spread;
            self.model
                .lay_out(spread.chapter, spread_need(spread, per), None, measure);
            // A turn to the next spread also lays out the spread after it. Do it here, not in the
            // first frame of the turn.
            if let Some(next) = self.model.next_spread() {
                self.model
                    .lay_out(next.chapter, spread_need(next, per), None, measure);
            }
        }
        let spread = self.model.place.spread;
        let waits_for_next = self.ask_next_chapter(cx);
        if self.model.pages.layouts.contains_key(&spread.chapter) && !waits_for_next {
            self.paint.shaped_for = Some(self.shaping_key());
        }
        let family = SharedString::from(self.family());
        let palette = super::palette(self.theme);
        let colors = PageColors {
            text: super::color(palette.text),
            link: super::color(palette.link),
            rule: super::color(palette.rule),
        };
        let spacing = self.spacing();
        let per = self.model.pages.pages_per_spread();
        let neighbours = [self.model.next_spread(), self.model.previous_spread()];
        let mut shapes = self.paint.shapes.borrow_mut();
        shapes.next_generation();
        for spread in neighbours.into_iter().flatten() {
            let Some(layout) = self.model.pages.layouts.get(&spread.chapter) else {
                continue;
            };
            for page in layout.pages.iter().skip(spread.page).take(per) {
                for line in &page.lines {
                    for fragment in line
                        .fragments
                        .iter()
                        .chain(&line.hyphen)
                        .chain(&line.generated)
                    {
                        let run = fragment_run(fragment, &family, &colors, spacing);
                        if let Some(math) = &fragment.math {
                            for item in &math.items {
                                if let MathItem::Glyphs(glyphs) = item {
                                    let (text, size, run) = math_run(glyphs, &family, run.color);
                                    let line = shapes.shape(text, size, run, window);
                                    window.prepare_glyphs(&line).ok();
                                }
                            }
                            continue;
                        }
                        let text = SharedString::from(fragment.text.clone());
                        let line = shapes.shape(text, px(fragment.size), run, window);
                        window.prepare_glyphs(&line).ok();
                    }
                }
            }
        }
    }
}
