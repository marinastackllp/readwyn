//! Continuous reading with a screen reader (`docs/ui/accessibility.md`, "Continuous
//! reading"): the canvas of the first page that shows gives the document of the whole
//! chapter (`super::canvas_a11y`), and the reader shows the page of a line that the
//! screen reader reaches (`ryn_view::reader::continuous`).
//!
//! While a screen reader reads the window, the document "Page" holds the text of the
//! whole chapter, not only of the spread (`ReaderView::page_a11y`). Without a screen
//! reader, the reader makes no document of the chapter and the canvas gives nothing
//! (`Window::a11y_collecting`).

use std::rc::Rc;
use std::sync::Arc;

use gpui::{Context, Window};
use ryn_view::reader::continuous::Reach;
use ryn_view::reader::flow::{COLUMN_MARGIN, Place};
use ryn_view::reader::geometry::Geometry;
use ryn_view::reader::layout::Page;

use super::ReaderView;
use super::canvas_a11y::{ChapterText, PageA11y};

/// The chapter of the document, the page of the canvas that gives it, and for each page
/// of the chapter the place of its text column from that canvas and whether it shows.
type Places = (u32, usize, Vec<(usize, (f32, f32), bool)>);

impl ReaderView {
    /// The text of the pages that show: a chapter and a range of offsets for each.
    fn shown_ranges(&self) -> Vec<(u32, std::ops::Range<u32>)> {
        self.shown_pages()
            .into_iter()
            .map(|shown| (shown.chapter, shown.page.start..shown.page.end))
            .collect()
    }

    /// Makes the document of the chapter for the canvas of the first page that shows,
    /// while a screen reader reads the window. Without one, the reader makes nothing: each
    /// canvas then gives nothing either.
    pub(super) fn prepare_chapter_text(
        &mut self,
        geometry: Geometry,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // The counting completes the chapter of the spread while a screen reader reads:
        // after a jump, the reader lays out only the pages up to the spread.
        self.model.pages.whole_chapter = window.a11y_collecting();
        if !window.a11y_collecting() {
            self.paint.chapter_text = None;
            return;
        }
        let on_reach = self
            .paint
            .on_reach
            .get_or_insert_with(|| {
                let view = cx.entity().downgrade();
                Rc::new(
                    move |chapter, offset, caret, _window: &mut Window, cx: &mut gpui::App| {
                        view.update(cx, |view, cx| view.reach(chapter, offset, caret, cx))
                            .ok();
                    },
                )
            })
            .clone();
        let viewport = window.viewport_size();
        let Some((chapter, own, places)) = (if geometry.scroll {
            self.column_places(geometry, window.scale_factor())
        } else {
            self.spread_places(
                geometry,
                f32::from(viewport.width),
                f32::from(viewport.height),
            )
        }) else {
            self.paint.chapter_text = None;
            return;
        };
        let Some(layout) = self.model.pages.layouts.get(&chapter).cloned() else {
            self.paint.chapter_text = None;
            return;
        };
        let shown = places
            .iter()
            .filter(|(_, _, shows)| *shows)
            .filter_map(|(index, _, _)| {
                let page = layout.pages.get(*index)?;
                (*index != own).then(|| (*index, self.canvas_links(chapter, page)))
            })
            .collect();
        self.paint.chapter_text = Some(ChapterText {
            chapter,
            own,
            places: places.iter().map(|(_, place, _)| *place).collect(),
            shown,
            caret: self
                .model
                .place
                .a11y_caret
                .filter(|(c, _)| *c == chapter)
                .map(|(_, offset)| offset),
            on_reach,
            layout,
        });
    }

    /// The view Pages: the chapter of the spread, the page of its first canvas, and the
    /// place of the text column of each page of the chapter from that canvas, with whether
    /// it shows. The other spreads stand outside the window: to the left and above it
    /// before the spread, to the right and under it after the spread.
    ///
    /// The place under or above the window keeps the top of the text in the order of the
    /// text, as on a page. The flat review of Orca looks for the lines in the window with a
    /// search by the top of the text: if all spreads stood side by side at the top of the
    /// window, it would take every line of the chapter as a line in the window, and ask the
    /// app for each line and each word of the whole chapter. Orca then says nothing for
    /// minutes (`docs/ui/accessibility.md`, "Continuous reading").
    fn spread_places(&self, geometry: Geometry, width: f32, height: f32) -> Option<Places> {
        let spread = self.model.place.spread;
        if spread.page == usize::MAX {
            return None;
        }
        let layout = self.model.pages.layouts.get(&spread.chapter)?;
        let per = geometry.pages.max(1);
        let stride = width + geometry.spread_width();
        let rise = height + geometry.view_height;
        let places = (0..layout.pages.len())
            .map(|page| {
                let spreads = (page / per) as f32 - (spread.page / per) as f32;
                let column = (page % per) as f32;
                let shows = page / per == spread.page / per;
                (
                    page,
                    (
                        spreads * stride + column * geometry.page_width,
                        spreads * rise,
                    ),
                    shows,
                )
            })
            .collect();
        Some((spread.chapter, spread.page, places))
    }

    /// The view Scroll: as [`Self::spread_places`], from the first page of the column. The
    /// pages of its chapter in the column are at their place, and the other pages above or
    /// under the view.
    fn column_places(&self, geometry: Geometry, scale: f32) -> Option<Places> {
        let place = Place {
            y: (self.model.place.scroll_y * scale).round() / scale,
            ..self.model.column_place()
        };
        let strips = self
            .model
            .column()
            .shown(place, geometry.view_height, COLUMN_MARGIN);
        let first = strips.first()?;
        let layout = self.model.pages.layouts.get(&first.chapter)?;
        let tallest = layout
            .pages
            .iter()
            .map(|p| p.height)
            .fold(0.0_f32, f32::max);
        let step = geometry.view_height + 2.0 * tallest;
        let places = (0..layout.pages.len())
            .map(|page| {
                let strip = strips
                    .iter()
                    .find(|s| s.chapter == first.chapter && s.page == page);
                match strip {
                    Some(strip) => (page, (0.0, strip.text_top() - first.text_top()), true),
                    None => (page, (0.0, (page as f32 - first.page as f32) * step), false),
                }
            })
            .collect();
        Some((first.chapter, first.page, places))
    }

    /// What the canvas of `page` (index `index` of `chapter`) gives a screen reader: the
    /// document of the chapter for the first page that shows (`focused`), nothing for the
    /// other pages of that chapter (`PageA11y::Elsewhere`), and its own page for a page of
    /// another chapter (the view Scroll, a turn into the next chapter).
    pub(super) fn page_a11y(&self, chapter: u32, page: &Arc<Page>, focused: bool) -> PageA11y {
        let Some(text) = &self.paint.chapter_text else {
            return PageA11y::Own;
        };
        if text.chapter != chapter {
            return PageA11y::Own;
        }
        let own = text
            .layout
            .pages
            .get(text.own)
            .is_some_and(|p| Arc::ptr_eq(p, page));
        if focused && own {
            PageA11y::Chapter(text.clone())
        } else {
            PageA11y::Elsewhere
        }
    }

    /// A screen reader reached `offset` of `chapter`: it reads there, or it put its caret
    /// there (`caret`). The reader shows that page, with a turn if it is the next spread or
    /// the one before. The caret of the document stays where it was, unless the screen
    /// reader moved it (`ReaderModel::caret_after_reach`).
    ///
    /// A caret that the screen reader puts in another cell of a table, or on a highlight,
    /// says the cell or the colour (`ReaderModel::say_caret_reach`).
    ///
    /// Say All of Orca ends with its caret at the end of the chapter, after its last
    /// character: the caret stays there, at the end of the chapter, and the place is no
    /// longer quiet. If the reader moved the caret back to the start of the spread, Where
    /// Am I would say the place where Say All began.
    pub fn reach(&mut self, chapter: u32, offset: u32, caret: bool, cx: &mut Context<Self>) {
        let end = self.model.chapter_end(chapter).filter(|end| offset >= *end);
        let offset = end.unwrap_or(offset);
        let after = self.model.caret_after_reach(chapter, offset, caret);
        // A caret that the screen reader puts in another cell of a table says the cell, as
        // a live status (`ReaderModel::say_caret_reach`). Say All moves no caret while it
        // reads: its reach of a line says nothing.
        if caret && end.is_none() {
            self.model.say_caret_reach(chapter, offset);
        }
        // The footer keeps the words that it shows: a total of the pages that came
        // after them would be a new announcement (`folio::SpokenPlace`).
        let quiet = self
            .model
            .place
            .quiet_place
            .clone()
            .or_else(|| self.model.place.spoken.shown().map(str::to_owned))
            .unwrap_or_else(|| self.spoken_place());
        let shown = self.shown_ranges();
        match self.model.reach(chapter, offset, &shown) {
            Reach::Shown => {}
            Reach::Next => self.next_page(cx),
            Reach::Previous => self.previous_page(cx),
            Reach::Go => {
                self.model.read_over_kept_place(chapter, offset);
                self.go_to(chapter, offset, cx);
            }
        }
        self.model.place.a11y_caret = after;
        self.model.place.quiet_place = (end.is_none() || !caret).then_some(quiet);
        cx.notify();
    }

    /// Ends the quiet place of Say All (`ReaderPlace::quiet_place`) at a key of the reader,
    /// a bare modifier too: Ctrl stops Say All of Orca, and Where Am I (the Enter of the
    /// keypad) never reaches the app. Otherwise Where Am I says the place where Say All
    /// began after Say All turned the pages.
    pub(super) fn end_quiet_place(&mut self, cx: &mut Context<Self>) {
        if self.model.place.quiet_place.take().is_some() {
            cx.notify();
        }
    }
}
