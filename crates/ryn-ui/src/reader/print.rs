//! The print has white paper and the ink of the light scheme in each theme: the renderer multiplies
//! the paper of the book by the print.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use gpui::{App, Context, Window};
use ryn_view::reader::layout::Need;

use super::snapshot::{self, OwnedArt, PageLook, Pictures, Side};
use super::{HEAD_HEIGHT, NUMBER_HEIGHT, ReaderView, SpreadRef, color, palette, reader_theme};
use crate::theme::{self, Theme};

/// In pixels. A page covers about 700 pixels of the seated view at 5K: with more, the text stays
/// sharp.
pub static PRINT_HEIGHT: AtomicUsize = AtomicUsize::new(1536);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrintedSpread {
    pub spread: SpreadRef,
    /// The share of the book before the right page, 0 to 1.
    pub share: f32,
    pub left: bool,
}

pub struct PrintJob {
    look: PageLook,
    left: Option<OwnedArt>,
    right: Option<OwnedArt>,
    pictures: Arc<Pictures>,
    page: (usize, usize),
}

/// The left page and the right page side by side, rows from the top.
pub struct Print {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub ms: f64,
}

pub fn page_size(leaf: [f32; 2]) -> (usize, usize) {
    let aspect = (leaf[0] / leaf[1].max(1.0)).clamp(0.3, 1.5);
    let height = PRINT_HEIGHT.load(Ordering::Relaxed);
    ((height as f32 * aspect).round() as usize, height)
}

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
                    // The bitmap is B, G, R, A.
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
        let need = match self.model.place.target_spot() {
            Some(target) => Need::of(target),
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

    pub fn print(&self, leaf: [f32; 2], cx: &App) -> Option<(PrintedSpread, PrintJob)> {
        let geometry = self.model.pages.geometry?;
        if self.model.place.target().is_some() {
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
        let theme = reader_theme(
            crate::a11y::page_colour(&self.model.doc.settings, cx),
            theme::active(cx),
        );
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
