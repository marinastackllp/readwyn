//! The shaped text of the pages. GPUI keeps a shaped line only while some frame uses it,
//! and it rasterizes a glyph into the sprite atlas only when it paints it. So without a
//! preparation, the frames of a page turn shape the lines of the spread that comes and
//! rasterize its new glyphs: in a VM, that made one frame of the turn take up to 29 ms.
//!
//! - After each turn and after the book opens, a task between frames lays out the pages
//!   that a turn to the next spread needs: up to the spread after it (`spread_need`). The
//!   task then shapes the lines of the next and the previous spread, and puts their glyphs
//!   into the sprite atlas in each subpixel position (`Window::prepare_glyphs`,
//!   `vendor/gpui/READWYN.md`). The pages paint from these shapes.
//! - The task starts [`PREPARE_DELAY`] after the frame that asked for it, so that frame goes
//!   out first. A turn of the harness starts at least 50 ms after the last frame, and a
//!   reader pauses longer.
//! - The task runs again only for another spread, layout, or page colour, and it waits
//!   while a page turns. If the chapter of the spread has not arrived yet, the task runs
//!   again at the next render.

use std::collections::HashMap;

use gpui::{Font, Hsla, Pixels, Rgba, ShapedLine, SharedString, TextRun, Window, px};
use ryn_view::reader::model::LayoutKey;
use ryn_view::reader::pages::spread_need;

use ryn_api::math::layout::Item as MathItem;

use super::canvas::{PageColors, fragment_run, math_run};

/// A shape is dropped when no paint and no preparation used it for this many preparations.
const KEEP: u64 = 3;

/// The pause between the frame that asks for a preparation and the preparation: the
/// frame that shows a new spread goes out first.
pub const PREPARE_DELAY: std::time::Duration = std::time::Duration::from_millis(20);

/// What makes a shape: the text, its size, its font, its colour, and its rules.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ShapeKey {
    text: SharedString,
    size: u32,
    font: Font,
    color: [u32; 4],
    underline: bool,
    strikethrough: bool,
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

/// The shapes of the lines of the pages near the spread.
#[derive(Default)]
pub struct Shapes {
    lines: HashMap<ShapeKey, (ShapedLine, u64)>,
    generation: u64,
}

impl Shapes {
    /// The shape of `text` in `run` at `size`: the kept one, or a new one.
    pub fn shape(
        &mut self,
        text: SharedString,
        size: Pixels,
        run: TextRun,
        window: &Window,
    ) -> ShapedLine {
        let key = ShapeKey::new(&text, size, &run);
        let generation = self.generation;
        let entry = self.lines.entry(key).or_insert_with(|| {
            let line = window.text_system().shape_line(text, size, &[run], None);
            (line, generation)
        });
        entry.1 = generation;
        entry.0.clone()
    }

    /// A new preparation: the shapes that nothing used in the last `KEEP` go.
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
    /// Starts the shaping of the spreads next to the one that shows, between frames,
    /// unless they have their shapes for this spread, layout, and colours. It waits while
    /// a page turns: the turn has its pages.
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

    /// Asks for the chapter of the next spread if that spread is in a chapter that the
    /// reader does not hold. True while the chapter is on its way. A chapter whose load
    /// ended without it is not asked for again: the shaping then goes on without it.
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

    /// Shapes the lines of the next and the previous spread. The next spread is laid out
    /// first, as a turn forward does. If the next spread is in the next chapter and that
    /// chapter has not arrived, it asks for the chapter, and shapes again when the
    /// chapter arrives.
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
            // A turn to the next spread lays out the spread after it too: here, not in
            // the first frame of the turn.
            if let Some(next) = self.model.next_spread() {
                self.model
                    .lay_out(next.chapter, spread_need(next, per), None, measure);
            }
        }
        // Before its chapter arrives, the spread has no pages: the next render asks again.
        // The same holds for the next chapter: a turn into it would lay it out in its first
        // frame (the module doc).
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
