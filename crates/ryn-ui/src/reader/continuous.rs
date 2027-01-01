use std::rc::Rc;
use std::sync::Arc;

use gpui::{Context, Window};
use ryn_view::reader::continuous::{CursorAt, PicturePlace, Reach, ReadPoint};
use ryn_view::reader::flow::{COLUMN_MARGIN, Place, Strip};
use ryn_view::reader::geometry::Geometry;
use ryn_view::reader::layout::Page;

use super::ReaderView;
use super::canvas_a11y::{ChapterText, OwnPage, PageA11y, Reached};

/// The chapter, the page of the canvas that gives it, and for each page: its index, the place of
/// its text column from that canvas, and whether it shows.
type Places = (u32, usize, Vec<(usize, (f32, f32), bool)>);

/// While the chapter of the place loads, a strip above the view keeps the focus: without it, the
/// focus goes to the window.
pub(super) fn own_strip(strips: &[Strip], place: Place) -> Option<Strip> {
    let own = |strip: &&Strip| (strip.chapter, strip.page) == (place.chapter, place.page);
    strips.iter().find(own).or(strips.first()).copied()
}

impl ReaderView {
    pub(super) fn shown_ranges(&self) -> Vec<(u32, std::ops::Range<u32>)> {
        if let Some(geometry) = self.model.pages.geometry.filter(|g| g.scroll) {
            let column = self.model.column();
            return column.lines_in_view(self.model.column_place(), geometry.view_height);
        }
        self.shown_pages()
            .into_iter()
            .map(|shown| (shown.chapter, shown.page.start..shown.page.end))
            .collect()
    }

    pub(super) fn prepare_chapter_text(
        &mut self,
        geometry: Geometry,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // After a jump, only the pages up to the spread have a layout: the counting completes the
        // chapter for the document.
        self.model.pages.whole_chapter = window.a11y_collecting();
        self.model.leave_cursor_of_other_chapter();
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
                    move |chapter, reached, _window: &mut Window, cx: &mut gpui::App| {
                        view.update(cx, |view, cx| match reached {
                            Reached::Text { offset, puts_caret } => {
                                view.reach(chapter, offset, puts_caret, cx)
                            }
                            Reached::Picture(picture) => view.reach_picture(chapter, picture, cx),
                            Reached::Asked(at) => view.reach_asked(chapter, at, cx),
                        })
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
        let cursor = self.cursor_goes_to().filter(|(of, _)| *of == chapter);
        // VoiceOver goes there, and it does not always ask the reader to show the line.
        if let Some((_, at)) = cursor {
            self.model.reach_cursor(chapter, at);
        }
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
                .map(|(_, offset)| offset)
                .or_else(|| self.first_line_in_view(geometry, chapter)),
            reads_on_from: self
                .model
                .reads_on_from()
                .filter(|(c, _)| *c == chapter)
                .map(|(_, offset)| offset),
            cursor: cursor.map(|(_, at)| at),
            on_reach,
            layout,
        });
    }

    /// See `ReaderModel::cursor_goes_to`. A scroll must rest first: each frame of it would move the
    /// cursor.
    pub fn cursor_goes_to(&self) -> Option<(u32, CursorAt)> {
        let rests = self.tasks.settling.is_none();
        rests.then(|| self.model.cursor_goes_to(&self.shown_ranges()))?
    }

    /// The other spreads stand also above or under the window: the flat review of Orca searches for
    /// the lines in the window by the top of the text. With all spreads side by side, it asks for
    /// each word of the chapter and says nothing for minutes.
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

    fn first_line_in_view(&self, geometry: Geometry, chapter: u32) -> Option<u32> {
        let first = self.model.first_line_in_view();
        first
            .filter(|(of, _)| geometry.scroll && *of == chapter)
            .map(|(_, offset)| offset)
    }

    fn column_places(&self, geometry: Geometry, scale: f32) -> Option<Places> {
        let place = Place {
            y: (self.model.place.scroll_y * scale).round() / scale,
            ..self.model.column_place()
        };
        let strips = self
            .model
            .column()
            .shown(place, geometry.view_height, COLUMN_MARGIN);
        let own = own_strip(&strips, place)?;
        let layout = self.model.pages.layouts.get(&own.chapter)?;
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
                    .find(|s| s.chapter == own.chapter && s.page == page);
                match strip {
                    Some(strip) => (page, (0.0, strip.text_top() - own.text_top()), true),
                    None => (page, (0.0, (page as f32 - own.page as f32) * step), false),
                }
            })
            .collect();
        Some((own.chapter, own.page, places))
    }

    pub(super) fn page_a11y(&self, chapter: u32, page: &Arc<Page>, focused: bool) -> PageA11y {
        let Some(text) = &self.paint.chapter_text else {
            return PageA11y::Own(None);
        };
        if text.chapter != chapter {
            let own = self.model.pages.layouts.get(&chapter).and_then(|layout| {
                let index = layout.pages.iter().position(|p| Arc::ptr_eq(p, page))?;
                Some(OwnPage {
                    chapter,
                    index,
                    layout: layout.clone(),
                    on_reach: text.on_reach.clone(),
                })
            });
            return PageA11y::Own(own);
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

    /// Say All of Orca ends with its caret after the last character of the chapter. The caret stays
    /// there, and the quiet place ends: otherwise Where Am I says the place where Say All began.
    pub fn reach(&mut self, chapter: u32, offset: u32, caret: bool, cx: &mut Context<Self>) {
        let end = self.model.chapter_end(chapter).filter(|end| offset >= *end);
        let offset = end.unwrap_or(offset);
        let lines = self.model.lines_to(ReadPoint::text(chapter, offset));
        let mut read_end = self.model.end_ahead_of(chapter, offset);
        if !caret {
            self.model.pin_caret();
            self.model.reach_cursor(chapter, CursorAt::Line(offset));
        }
        let after = self.model.caret_after_reach(chapter, offset, caret);
        if caret && end.is_none() {
            self.model.say_caret_reach(chapter, offset);
        }
        let quiet = self.words_of_quiet_place();
        let shown = self.shown_ranges();
        let reach = self.model.reach(chapter, offset, &shown);
        match reach {
            Reach::Shown => read_end = self.model.read_shown_line(chapter, offset),
            Reach::Next => self.next_page(cx),
            Reach::Previous => self.previous_page(cx),
            Reach::Scroll(dy) => {
                self.model.read_over_kept_place(chapter, offset);
                self.scroll_by(dy, cx);
            }
            Reach::Go => {
                self.model.read_over_kept_place(chapter, offset);
                let to = self.model.offset_in_line(chapter, offset);
                self.go_to(chapter, to, cx);
            }
        }
        self.model.finish_reading(lines, read_end);
        if caret {
            self.model.place.a11y_caret = after;
        } else {
            self.model.put_back_caret(after);
        }
        self.model.place.quiet_place = (end.is_none() || !caret).then_some(quiet);
        cx.notify();
    }

    /// The start of what shows can be a line above the view, so the view and the place stay.
    fn reach_asked(&mut self, chapter: u32, at: CursorAt, cx: &mut Context<Self>) {
        self.model.pin_caret();
        self.model.reach_cursor(chapter, at);
        self.model.place.quiet_place = Some(self.words_of_quiet_place());
        cx.notify();
    }

    pub(super) fn reach_picture(
        &mut self,
        chapter: u32,
        picture: PicturePlace,
        cx: &mut Context<Self>,
    ) {
        let Some(start) = self.model.pages.page_start(chapter, picture.page) else {
            return;
        };
        let mut read_end = self.model.end_ahead_of_picture(chapter, picture);
        self.model.pin_caret();
        self.model.reach_cursor(chapter, CursorAt::Picture(picture));
        let after = self.model.caret_after_reach(chapter, start, false);
        let quiet = self.words_of_quiet_place();
        let at = self.model.picture_point(chapter, picture);
        let lines = at.map(|at| self.model.lines_to(at));
        let reach = self.model.reach_picture(chapter, picture);
        match reach {
            Reach::Shown => read_end = self.model.read_shown_picture(chapter, picture),
            Reach::Next => self.next_page(cx),
            Reach::Previous => self.previous_page(cx),
            Reach::Scroll(dy) => {
                self.model.read_over_kept_place(chapter, start);
                self.scroll_by(dy, cx);
            }
            Reach::Go => {
                self.model.read_over_kept_place(chapter, start);
                self.go_to(chapter, start, cx);
                self.model.show_picture(chapter, picture);
            }
        }
        if let Some(lines) = lines {
            self.model.finish_reading(lines, read_end);
        }
        self.model.put_back_caret(after);
        self.model.place.quiet_place = Some(quiet);
        cx.notify();
    }

    /// The words that the footer shows, not new ones: a total of the pages that came after them
    /// would be a new announcement.
    fn words_of_quiet_place(&self) -> String {
        self.model
            .place
            .quiet_place
            .clone()
            .or_else(|| self.model.place.spoken.shown().map(str::to_owned))
            .unwrap_or_else(|| self.spoken_place())
    }

    /// Also at a bare modifier: Ctrl stops Say All of Orca, and Where Am I (the Enter of the
    /// keypad) never reaches the app.
    pub(super) fn end_quiet_place(&mut self, cx: &mut Context<Self>) {
        if self.model.place.quiet_place.take().is_some() {
            cx.notify();
        }
    }
}
