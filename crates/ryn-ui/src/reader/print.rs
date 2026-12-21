//! The pages of the reader as print on the paper of a book: the open book of the 3D
//! library shows the spread that the reader shows (`docs/library/3d.md`, "Reading at a
//! table").
//!
//! The reader paints its pages with the page painter of the curl turns (`snapshot`), so
//! the print has the lines, the pictures, the marks, the running head, and the page
//! number of the screen. The paper of the print is white and its ink is the ink of the
//! light scheme, whatever the colours of the reader: the renderer multiplies the paper
//! of the book by the print, so a dark page of the reader keeps the paper of the book.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, Context, Window};
use ryn_view::reader::layout::Need;

use super::snapshot::{self, OwnedArt, PageLook, Pictures, Side};
use super::{HEAD_HEIGHT, NUMBER_HEIGHT, ReaderView, SpreadRef, color, palette, reader_theme};
use crate::theme::{self, Theme};

/// The height of a page of the print, in pixels. A page of the open book on a table
/// covers about 700 pixels of the seated view at 5K: the print has more, so that the
/// text stays sharp there (docs/engine/render3d.md, "The open book").
pub const PRINT_HEIGHT: usize = 1536;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrintedSpread {
    pub spread: SpreadRef,
    /// The share of the book before the right page (0 to 1): the leaves read.
    pub share: f32,
    pub left: bool,
}

/// The pages of a spread, ready to paint on a background thread.
pub struct PrintJob {
    look: PageLook,
    left: Option<OwnedArt>,
    right: Option<OwnedArt>,
    pictures: Arc<Pictures>,
    /// The size of one page of the print, in pixels.
    page: (usize, usize),
}

/// A painted print: the left page and the right page side by side, RGBA8, rows from the
/// top.
pub struct Print {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    /// The time of the painting, in milliseconds.
    pub ms: f64,
}

/// The size in pixels of one page of the print for a leaf of `leaf` millimetres (across
/// and high): the shape of the leaf, [`PRINT_HEIGHT`] high.
pub fn page_size(leaf: [f32; 2]) -> (usize, usize) {
    let aspect = (leaf[0] / leaf[1].max(1.0)).clamp(0.3, 1.5);
    (
        (PRINT_HEIGHT as f32 * aspect).round() as usize,
        PRINT_HEIGHT,
    )
}

/// The look of `look` as print: white paper, the ink of the light scheme of `theme`, no
/// fold at the spine.
pub fn print_look(look: PageLook, theme: &'static Theme) -> PageLook {
    let ink = palette(Theme::of(false, theme.accent));
    PageLook {
        paper: gpui::white(),
        text: color(ink.text),
        link: color(ink.link),
        rule: color(ink.rule),
        muted: color(ink.muted),
        spine: gpui::transparent_black(),
        ribbon: gpui::transparent_black(),
        ..look
    }
}

impl PrintJob {
    pub fn new(
        look: PageLook,
        left: Option<OwnedArt>,
        right: Option<OwnedArt>,
        pictures: Arc<Pictures>,
        leaf: [f32; 2],
    ) -> PrintJob {
        PrintJob {
            look,
            left,
            right,
            pictures,
            page: page_size(leaf),
        }
    }

    /// Paints the print: each page in its half, as large as the half holds it, in the
    /// middle of the half, on white paper.
    pub fn paint(self) -> Print {
        let start = Instant::now();
        let (pw, ph) = self.page;
        let width = 2 * pw;
        let mut rgba = vec![255u8; width * ph * 4];
        let scale = (pw as f32 / self.look.page_width.max(1.0))
            .min(ph as f32 / self.look.page_height.max(1.0));
        let look = PageLook {
            scale,
            ..self.look.clone()
        };
        for (half, art) in [(0, &self.left), (1, &self.right)] {
            let Some(art) = art else { continue };
            let bitmap = snapshot::paint(&art.art(), &look, Side::Front, &self.pictures);
            let (bw, bh) = (bitmap.width.min(pw), bitmap.height.min(ph));
            let (x0, y0) = (half * pw + (pw - bw) / 2, (ph - bh) / 2);
            for y in 0..bh {
                for x in 0..bw {
                    // The bitmap is B, G, R, A on opaque paper.
                    let s = (y * bitmap.width + x) * 4;
                    let d = ((y0 + y) * width + x0 + x) * 4;
                    rgba[d] = bitmap.bytes[s + 2];
                    rgba[d + 1] = bitmap.bytes[s + 1];
                    rgba[d + 2] = bitmap.bytes[s];
                }
            }
        }
        Print {
            width,
            height: ph,
            rgba,
            ms: start.elapsed().as_secs_f64() * 1000.0,
        }
    }
}

impl ReaderView {
    /// Prepares the reader before it shows (`docs/library/3d.md`, "Reading at a table"):
    /// the geometry of the reader in `window`, the chapter of the place, and the layout of
    /// the spread that shows first, with at most `budget` of layout in one call, so that a
    /// frame of the 3D library never waits for it. True when the spread is laid out.
    pub fn prepare(&mut self, window: &Window, budget: Duration, cx: &mut Context<Self>) -> bool {
        let geometry = self.area_geometry(window);
        self.model.pages.geometry = Some(geometry);
        self.load_chapter(self.model.place.spread.chapter, cx);
        let chapter = self.model.place.spread.chapter;
        if !self.model.pages.chapters.contains_key(&chapter) {
            return false;
        }
        self.use_layout_key(window, geometry);
        if self.shows_spread() {
            return true;
        }
        let need = match self.model.place.target {
            Some(offset) => Need::Offset(offset),
            None => Need::Pages(self.model.place.spread.page + 2 * geometry.pages),
        };
        self.lay_out(chapter, need, Some(Instant::now() + budget));
        let ready = self
            .model
            .pages
            .layouts
            .get(&chapter)
            .is_some_and(|l| l.complete)
            || self
                .model
                .pages
                .paginators
                .get(&chapter)
                .is_some_and(|p| p.has(need));
        if !ready {
            return false;
        }
        self.update_layouts(window, geometry);
        self.shows_spread()
    }

    /// The print of the spread that the reader shows, for a book whose leaves are `leaf`
    /// millimetres (across and high), and what it shows. `None` until the spread is laid
    /// out.
    ///
    /// Two pages in the reader: its left page and its right page. One page: the page on
    /// the right, as on the right page of a book, and the page before it in the chapter
    /// on the left (blank paper at the start of a chapter, the endpaper at the start of
    /// the book).
    pub fn print(&self, leaf: [f32; 2], cx: &App) -> Option<(PrintedSpread, PrintJob)> {
        let geometry = self.model.pages.geometry?;
        if self.model.place.target.is_some() {
            return None;
        }
        let layout = self
            .model
            .pages
            .layouts
            .get(&self.model.place.spread.chapter)?
            .clone();
        let first = layout.pages.get(self.model.place.spread.page)?;
        let measure = self.paint.measure.as_ref()?.3.clone();
        let counts = self.page_counts();
        let chapter = self.model.place.spread.chapter;
        let theme = reader_theme(self.model.doc.settings.page_theme, theme::active(cx));
        let art = |index: usize| -> Option<OwnedArt> {
            let page = layout.pages.get(index)?;
            let (head, number) = self.folio_of(chapter, index, page, &counts);
            Some(OwnedArt {
                page: Some(page.clone()),
                marks: self.marks(chapter, page, measure.as_ref()),
                notes: self.note_marks(chapter, page, measure.as_ref()),
                head: head.map(|head| theme::tracked(&head, 0.02)),
                number,
                spine: None,
                ribbon: false,
            })
        };
        let page = self.model.place.spread.page;
        let (left, right) = if geometry.pages == 2 {
            (art(page), art(page + 1))
        } else {
            (page.checked_sub(1).and_then(&art), art(page))
        };
        // The leaves read end at the right page.
        let right_start = if geometry.pages == 2 {
            layout.pages.get(page + 1).map_or(first.end, |p| p.start)
        } else {
            first.start
        };
        let look = PageLook {
            family: self.family().to_owned(),
            spacing: self.spacing(),
            folio_family: theme.text.body.family.to_owned(),
            paper: gpui::white(),
            text: gpui::black(),
            link: gpui::black(),
            rule: gpui::black(),
            muted: gpui::black(),
            spine: gpui::transparent_black(),
            ribbon: gpui::transparent_black(),
            page_width: geometry.page_width,
            page_height: geometry.page_height,
            margin_x: geometry.margin_x,
            margin_top: geometry.margin_top,
            head_top: geometry.head_top,
            head_height: HEAD_HEIGHT,
            number_top: geometry.number_top,
            number_height: NUMBER_HEIGHT,
            scale: 1.0,
        };
        let printed = PrintedSpread {
            spread: self.model.place.spread,
            share: ryn_api::reading_place::share_at(
                &self.model.doc.book.chapter_lengths,
                chapter,
                right_start,
            ),
            left: left.is_some(),
        };
        Some((
            printed,
            PrintJob::new(
                print_look(look, theme),
                left,
                right,
                self.paint.pictures.clone(),
                leaf,
            ),
        ))
    }
}

#[cfg(test)]
#[path = "print_tests.rs"]
mod tests;
