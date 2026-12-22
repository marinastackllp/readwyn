//! The drawing of the pages: the sheets, the spread, the page turn, the highlights, and
//! the marks of the notes.

use super::*;
use ryn_view::reader::highlights::note_mark_on;

impl ReaderView {
    /// What the pictures of the sheet that a curl turn moves show: on two pages, the
    /// right page of the earlier spread with the left page of the later spread on its
    /// back; on one page, the earlier page with its own print showing through on the back.
    /// `None` while a chapter of the turn is not laid out. The pictures paint later, on a
    /// background thread (`SheetJob::paint`).
    fn sheet_job(&self, turn: &Turn, geometry: Geometry, window: &Window) -> Option<SheetJob> {
        let (earlier, later) = match turn.direction {
            Direction::Forward => (turn.from, turn.to),
            Direction::Backward => (turn.to, turn.from),
        };
        if earlier.page == usize::MAX || later.page == usize::MAX {
            return None;
        }
        let early = self.model.pages.layouts.get(&earlier.chapter)?.clone();
        let late = self.model.pages.layouts.get(&later.chapter)?.clone();
        let palette = palette(self.theme);
        let look = snapshot::PageLook {
            family: self.family().to_owned(),
            spacing: self.spacing(),
            folio_family: self.theme.text.body.family.to_owned(),
            paper: color(palette.page),
            text: color(palette.text),
            link: color(palette.link),
            rule: color(palette.rule),
            muted: color(palette.muted),
            spine: color(palette.spine),
            ribbon: color(self.theme.colors.accent),
            page_width: geometry.page_width,
            page_height: geometry.page_height,
            margin_x: geometry.margin_x,
            margin_top: geometry.margin_top,
            head_top: geometry.head_top,
            head_height: HEAD_HEIGHT,
            number_top: geometry.number_top,
            number_height: NUMBER_HEIGHT,
            scale: window.scale_factor(),
        };
        let measure = self.page_measure(window);
        let counts = self.page_counts();
        let art =
            |layout: &ChapterLayout, chapter: u32, index: usize, spine: Option<snapshot::Spine>| {
                let page = layout.pages.get(index);
                let marks = page
                    .map(|p| self.marks(chapter, p, &measure))
                    .unwrap_or_default();
                let notes = page
                    .map(|p| self.note_marks(chapter, p, &measure))
                    .unwrap_or_default();
                let (head, number) = page
                    .map(|p| self.folio_of(chapter, index, p, &counts))
                    .unwrap_or((None, None));
                snapshot::OwnedArt {
                    page: page.cloned(),
                    marks,
                    notes,
                    head: head.map(|head| theme::tracked(&head, 0.02)),
                    // As on the page: no number under the player bar.
                    number: number.filter(|_| !self.model.listen.open),
                    spine,
                    ribbon: self.page_is_marked(chapter, index),
                }
            };
        let (front, back) = if geometry.pages == 2 {
            (
                (
                    art(
                        &early,
                        earlier.chapter,
                        earlier.page + 1,
                        Some(snapshot::Spine::Left),
                    ),
                    snapshot::Side::Front,
                ),
                (
                    art(
                        &late,
                        later.chapter,
                        later.page,
                        Some(snapshot::Spine::Right),
                    ),
                    snapshot::Side::Front,
                ),
            )
        } else {
            (
                (
                    art(&early, earlier.chapter, earlier.page, None),
                    snapshot::Side::Front,
                ),
                (
                    art(&early, earlier.chapter, earlier.page, None),
                    snapshot::Side::Back,
                ),
            )
        };
        Some(SheetJob {
            from: turn.from,
            to: turn.to,
            look,
            front,
            back,
            pictures: self.paint.pictures.clone(),
        })
    }

    /// Whether the pictures of the sheet of `turn` are painted.
    pub(super) fn sheets_ready(&self, turn: &Turn) -> bool {
        self.paint
            .sheets
            .as_ref()
            .is_some_and(|s| s.from == turn.from && s.to == turn.to)
    }

    /// Paints the pictures of the turn's sheet on a background thread. The turn waits
    /// for them: it starts in the frame after they arrive.
    pub(super) fn start_sheets(
        &mut self,
        turn: &Turn,
        geometry: Geometry,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let pending = self
            .tasks
            .sheet_task
            .as_ref()
            .is_some_and(|(from, to, _)| *from == turn.from && *to == turn.to);
        if pending {
            return;
        }
        let Some(job) = self.sheet_job(turn, geometry, window) else {
            return;
        };
        let (from, to) = (job.from, job.to);
        let task = cx.spawn(async move |this, cx| {
            let sheets = cx
                .background_executor()
                .spawn(async move { job.paint() })
                .await;
            this.update(cx, |reader, cx| {
                reader.tasks.sheet_task = None;
                let current = reader
                    .model
                    .place
                    .turn
                    .is_some_and(|t| t.from == sheets.from && t.to == sheets.to);
                if current {
                    if let Some(old) = reader.paint.sheets.replace(sheets) {
                        reader.paint.stale_pictures.extend([old.front, old.back]);
                    }
                    if let Some(turn) = &mut reader.model.place.turn {
                        turn.started = Instant::now();
                    }
                } else {
                    reader
                        .paint
                        .stale_pictures
                        .extend([sheets.front, sheets.back]);
                }
                cx.notify();
            })
            .ok();
        });
        self.tasks.sheet_task = Some((from, to, task));
    }

    /// The part of a spread from `x` to `x + width`, in place.
    fn clip_spread(
        &self,
        content: AnyElement,
        x: f32,
        width: f32,
        geometry: Geometry,
    ) -> AnyElement {
        div()
            .absolute()
            .left(px(x))
            .top_0()
            .w(px(width))
            .h(px(geometry.page_height))
            .overflow_hidden()
            .child(div().absolute().left(px(-x)).top_0().child(content))
            .into_any_element()
    }

    /// One frame of a curl turn at time `t` (0 to 1): the pages under the sheet, and the
    /// sheet.
    pub(super) fn render_curl(
        &self,
        turn: &Turn,
        sheets: &Sheets,
        t: f32,
        geometry: Geometry,
        measure: &dyn Measure,
    ) -> Vec<AnyElement> {
        let Some(style) = CurlStyle::of(turn.kind) else {
            return Vec::new();
        };
        let (earlier, later, p) = match turn.direction {
            Direction::Forward => (turn.from, turn.to, turn::swing(t)),
            Direction::Backward => (turn.to, turn.from, 1.0 - turn::swing(t)),
        };
        let w = geometry.page_width;
        let two = geometry.pages == 2;
        let mut layers = Vec::new();
        if two {
            layers.push(self.clip_spread(
                self.render_spread(earlier, geometry, measure),
                0.0,
                w,
                geometry,
            ));
            layers.push(self.clip_spread(
                self.render_spread(later, geometry, measure),
                w,
                w,
                geometry,
            ));
        } else {
            // The page that leaves holds the document of the page for a screen reader until
            // the turn ends (`Self::page_text`, `focused`): without it, a turn forward of
            // one page takes the document away, and the focus goes to the window ("Readwyn
            // frame"). The page that comes covers it whole.
            if turn.direction == Direction::Forward {
                layers.push(self.clip_spread(
                    self.render_spread(earlier, geometry, measure),
                    0.0,
                    w,
                    geometry,
                ));
            }
            layers.push(self.clip_spread(
                self.render_spread(later, geometry, measure),
                0.0,
                w,
                geometry,
            ));
        }
        let view = curl::View {
            width: w,
            height: geometry.page_height,
            eye_x: if two { 0.0 } else { w / 2.0 },
        };
        layers.push(
            div()
                .absolute()
                .left_0()
                .top_0()
                .w(px(geometry.spread_width()))
                .h(px(geometry.page_height))
                .child(SheetCanvas {
                    front: sheets.front.clone(),
                    back: sheets.back.clone(),
                    frame: curl::frame(style, p, view),
                    hinge: if two { w } else { 0.0 },
                    page_width: w,
                    page_height: geometry.page_height,
                    clip_to_page: !two,
                })
                .into_any_element(),
        );
        layers
    }

    /// The marks of a page: its highlights in their colours, and the selection.
    pub(super) fn marks(
        &self,
        chapter: u32,
        page: &layout::Page,
        measure: &dyn Measure,
    ) -> Vec<(Rect, Hsla)> {
        let Some(render) = self.model.pages.chapters.get(&chapter) else {
            return Vec::new();
        };
        let theme = self.theme;
        // A mark covers the letters with 1 px above and under them (`.prose mark`).
        let letters = |range: std::ops::Range<u32>| {
            layout::text_rects(page, range, measure)
                .into_iter()
                .map(|rect| Rect {
                    y: rect.y - 1.0,
                    height: rect.height + 2.0,
                    ..rect
                })
        };
        let mut marks: Vec<(Rect, Hsla)> = Vec::new();
        // The note that "Go to the note" reached: the accent wash under its block, until the
        // page turns or a click on the page (`ReaderFootnoteEnd.dc.html`, `.fnote.go`).
        if let Some((washed, range)) = &self.model.place.note_wash
            && *washed == chapter
            && let Some(geometry) = self.model.pages.geometry
            && let Some(rect) = layout::wash_rect(page, range, geometry.text_width())
        {
            marks.push((rect, color(theme.colors.accent_wash)));
        }
        marks.extend(
            render
                .highlights
                .iter()
                .filter(|h| h.start < page.end && h.end > page.start)
                .flat_map(|h| {
                    let colour = color(theme.colors.mark(h.color));
                    letters(h.start..h.end).map(move |rect| (rect, colour))
                }),
        );
        if chapter == self.text_chapter()
            && let Some(selection) = &self.model.marks.selection
        {
            let colour = color(palette(theme).selection);
            marks.extend(letters(selection.clone()).map(|rect| (rect, colour)));
        }
        // The looked-up term (`.mk-look`): a fill and a 2 px line under the letters. Over
        // a highlight it keeps the highlight's fill and adds the line only.
        if chapter == self.text_chapter()
            && let Some(term) = self.marked_term()
        {
            let over = render
                .highlights
                .iter()
                .any(|h| h.start < term.end && h.end > term.start);
            let (fill, line) = (color(theme.lookup.mark_fill), color(theme.lookup.mark_line));
            for rect in layout::text_rects(page, term, measure) {
                let rect = if over {
                    rect
                } else {
                    Rect {
                        x: rect.x - 1.0,
                        width: rect.width + 2.0,
                        ..rect
                    }
                };
                if !over {
                    marks.push((rect, fill));
                }
                marks.push((
                    Rect {
                        y: rect.y + rect.height - 2.0,
                        height: 2.0,
                        ..rect
                    },
                    line,
                ));
            }
        }
        marks.extend(self.find_marks(chapter, page, measure));
        // The sentence that is spoken lies under every other mark.
        let mut spoken = self.listen_marks(chapter, page, measure);
        spoken.append(&mut marks);
        spoken
    }

    /// The note marks of a page: the box of the mark of each highlight with a note that
    /// ends on the page (`.nm`).
    pub(super) fn note_marks(
        &self,
        chapter: u32,
        page: &layout::Page,
        measure: &dyn Measure,
    ) -> Vec<Rect> {
        self.model
            .pages
            .noted_highlights(chapter)
            .filter_map(|h| layout::note_mark(page, h.start..h.end, measure))
            .collect()
    }

    pub(super) fn note_mark_at(
        &self,
        window: &Window,
        position: gpui::Point<gpui::Pixels>,
    ) -> Option<ryn_api::PlacedHighlight> {
        let measure = self.page_measure(window);
        let (x, y) = (f32::from(position.x), f32::from(position.y));
        self.shown_pages().into_iter().find_map(|shown| {
            self.model
                .pages
                .noted_highlights(shown.chapter)
                .find(|h| {
                    layout::note_mark(&shown.page, h.start..h.end, &measure)
                        .is_some_and(|mark| mark.contains(x - shown.left, y - shown.top))
                })
                .cloned()
        })
    }

    /// The IDs of the highlights with a note whose note mark is on the spread: the
    /// highlights with a note that end on one of its pages.
    pub fn visible_note_marks(&self) -> Vec<String> {
        self.shown_highlights(note_mark_on)
    }

    /// The IDs of the highlights of the pages that show, for which `shows` is true on one
    /// of the pages.
    fn shown_highlights(
        &self,
        shows: impl Fn(&ryn_api::PlacedHighlight, &layout::Page) -> bool,
    ) -> Vec<String> {
        let shown = self.shown_pages();
        let mut chapters: Vec<u32> = shown.iter().map(|s| s.chapter).collect();
        chapters.dedup();
        let mut ids = Vec::new();
        for chapter in chapters {
            let Some(render) = self.model.pages.chapters.get(&chapter) else {
                continue;
            };
            ids.extend(
                render
                    .highlights
                    .iter()
                    .filter(|h| {
                        shown
                            .iter()
                            .any(|s| s.chapter == chapter && shows(h, &s.page))
                    })
                    .map(|h| h.id.clone()),
            );
        }
        ids
    }

    /// The lookup popover and the right-click menu at their last frame, in window
    /// coordinates.
    pub fn lookup_bounds(
        &self,
    ) -> (
        Option<gpui::Bounds<gpui::Pixels>>,
        Option<gpui::Bounds<gpui::Pixels>>,
    ) {
        let shown = |b: Option<gpui::Bounds<gpui::Pixels>>, open: bool| b.filter(|_| open);
        (
            shown(
                self.popovers.lookup_measure.bounds.get(),
                self.model.marks.lookup.is_some(),
            ),
            shown(
                self.popovers.lookup_measure.menu_bounds.get(),
                self.popovers.word_menu.is_some(),
            ),
        )
    }

    /// The term that the page marks: the reading of the lookup popover that shows, or the
    /// word of the right-click menu.
    pub fn marked_term(&self) -> Option<std::ops::Range<u32>> {
        self.model
            .marks
            .lookup
            .as_ref()
            .and_then(LookupPopover::marked)
            .or_else(|| self.popovers.word_menu.as_ref().and_then(WordMenu::marked))
    }

    /// The first and the last line of the term of the lookup popover on the spread, in
    /// window coordinates. The popover stays at the first reading when a tab changes the
    /// mark.
    pub(super) fn lookup_term(&self, measure: &dyn Measure) -> Option<(Rect, Rect)> {
        let range = self.model.marks.lookup.as_ref()?.ranges.first()?.clone();
        let chapter = self.text_chapter();
        let mut rects = Vec::new();
        for shown in self.shown_pages() {
            if shown.chapter != chapter {
                continue;
            }
            rects.extend(
                layout::text_rects(&shown.page, range.clone(), measure)
                    .into_iter()
                    .map(|r| Rect {
                        x: shown.left + r.x,
                        y: shown.top + r.y,
                        ..r
                    }),
            );
        }
        Some((*rects.first()?, *rects.last()?))
    }

    pub fn visible_highlights(&self) -> Vec<String> {
        self.shown_highlights(|h, p| h.start < p.end && h.end > p.start)
    }

    /// The text of `page` of `chapter` in the box `text`: the lines, the rules, the marks,
    /// the note marks, and the images. `index` names the page in the debug selectors.
    /// The page that is `focused` holds the focus of the reader for a screen reader: one
    /// page at a time, also while a page turns.
    pub(super) fn page_text(
        &self,
        mut text: Div,
        chapter: u32,
        page: &Arc<layout::Page>,
        index: usize,
        focused: bool,
        measure: &dyn Measure,
    ) -> Div {
        let palette = palette(self.theme);
        text = text.child(PageCanvas {
            page: page.clone(),
            family: SharedString::from(self.family()),
            colors: PageColors {
                text: color(palette.text),
                link: color(palette.link),
                rule: color(palette.rule),
            },
            marks: self.marks(chapter, page, measure),
            spacing: self.spacing(),
            focus: focused.then(|| self.focus.clone()),
            selection: (chapter == self.text_chapter())
                .then(|| self.model.marks.selection.clone())
                .flatten(),
            shapes: self.paint.shapes.clone(),
            links: self.canvas_links(chapter, page),
            a11y: self.page_a11y(chapter, page, focused),
            scrolls: self.scrolls(),
            place: focused.then(|| SharedString::from(self.document_place())),
            structure: self.model.pages.chapters.get(&chapter).map(|render| {
                super::canvas::PageStructure {
                    chapter: render.clone(),
                    book_language: self.model.doc.book.language.clone().map(SharedString::from),
                }
            }),
        });
        // The note marks (`.nm`): the 12 px note icon in `reader-ink-2`, in the room that
        // the layout keeps after each highlight with a note.
        for (n, mark) in self
            .note_marks(chapter, page, measure)
            .into_iter()
            .enumerate()
        {
            text = text.child(
                div()
                    .debug_selector(move || format!("note-mark {index} {n}"))
                    .absolute()
                    .left(px(mark.x))
                    .top(px(mark.y))
                    .size(px(mark.width))
                    .child(icon(Icon::Note, mark.width, color(palette.muted))),
            );
        }
        for image in &page.images {
            let picture = img(image.path.clone())
                .absolute()
                .left(px(image.rect.x))
                .top(px(image.rect.y))
                .w(px(image.rect.width))
                .h(px(image.rect.height))
                .object_fit(ObjectFit::Contain);
            text = text.child(if self.scrolls() {
                picture.image_cache(&self.paint.column_images)
            } else {
                picture
            });
        }
        text
    }

    pub(super) fn render_spread(
        &self,
        spread: SpreadRef,
        geometry: Geometry,
        measure: &dyn Measure,
    ) -> AnyElement {
        let palette = palette(self.theme);
        let mut container = div()
            .relative()
            .w(px(geometry.spread_width()))
            .h(px(geometry.page_height))
            .rounded(px(self.theme.spread_radius))
            .bg(color(palette.page));
        if geometry.pages == 2 {
            // The soft fold at the spine (`.spread`): the `spine` shade at the middle of
            // the sheet, fading to nothing 64 px to each side.
            let shade = palette.spine;
            let clear = shade & 0xffffff00;
            let fold = |left: f32, from: theme::Rgba, to: theme::Rgba| {
                div()
                    .absolute()
                    .left(px(left))
                    .top_0()
                    .w(px(snapshot::SPINE))
                    .h(px(geometry.page_height))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(color(from), 0.),
                        linear_color_stop(color(to), 1.),
                    ))
            };
            container = container
                .child(fold(geometry.page_width - snapshot::SPINE, clear, shade))
                .child(fold(geometry.page_width, shade, clear));
        }
        let Some(layout) = self.model.pages.layouts.get(&spread.chapter) else {
            return container
                .flex()
                .items_center()
                .justify_center()
                .text_color(color(palette.muted))
                .child(text!("reader-loading"))
                .into_any_element();
        };
        let counts = self.page_counts();
        let ranges: Vec<std::ops::Range<u32>> = (0..geometry.pages)
            .filter_map(|i| layout.pages.get(spread.page.min(usize::MAX - 2) + i))
            .map(|page| page.start..page.end)
            .collect();
        for i in 0..geometry.pages {
            let number = spread.page.min(usize::MAX - 2) + i;
            let Some(page) = layout.pages.get(number) else {
                continue;
            };
            let text = self.page_text(
                div()
                    .absolute()
                    .left(px(geometry.margin_x))
                    .top(px(geometry.margin_top))
                    .w(px(geometry.text_width()))
                    .h(px(geometry.text_height())),
                spread.chapter,
                page,
                i,
                i == 0 && spread == self.model.place.spread,
                measure,
            );
            // While the result list of find is open, the page without the current match
            // is at 55 % (`ReaderFind.dc.html`).
            let dimmed = self
                .model
                .find
                .as_ref()
                .is_some_and(|find| find.dims_page(spread.chapter, &ranges, i));
            let text = if dimmed { text.opacity(0.55) } else { text };
            let marked = self.page_is_marked(spread.chapter, number);
            let (head, number) = self.folio_of(spread.chapter, number, page, &counts);
            // The running head (`.run`) and the page number (`.folio`): 11.5 px in the app
            // face, in `reader-ink-2`, in the middle of the text column.
            let app_face = self.theme.text.body.family;
            let band = |top: f32, height: f32| {
                div()
                    .absolute()
                    .left(px(geometry.margin_x))
                    .top(px(top))
                    .w(px(geometry.text_width()))
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_family(app_face)
                    .text_size(px(snapshot::FOLIO_SIZE))
                    .text_color(color(palette.muted))
            };
            // Each page clips its own content: nothing crosses the spine.
            container = container.child(
                div()
                    .absolute()
                    .left(px(i as f32 * geometry.page_width))
                    .top_0()
                    .w(px(geometry.page_width))
                    .h(px(geometry.page_height))
                    .overflow_hidden()
                    .children(head.map(|head| {
                        // The head shrinks to the column and ends with "…", as the
                        // pictures of a curl draw it.
                        band(geometry.head_top, HEAD_HEIGHT).child(
                            div()
                                .debug_selector(move || format!("running-head {i}"))
                                .min_w_0()
                                .overflow_hidden()
                                .child(fit_text(theme::tracked(&head, 0.02), 1)),
                        )
                    }))
                    .child(text)
                    // The player bar floats over the page number: the number hides while
                    // listening is open (`ReaderView::player_bottom`).
                    .children(number.filter(|_| !self.model.listen.open).map(|number| {
                        band(geometry.number_top, NUMBER_HEIGHT)
                            .tnum()
                            .child(number.to_string())
                    }))
                    .children(marked.then(|| self.page_ribbon())),
            );
        }
        container.into_any_element()
    }

    fn layer(&self, content: AnyElement, layer: turn::Layer, geometry: Geometry) -> AnyElement {
        let width = geometry.spread_width();
        div()
            .absolute()
            .left(px(layer.x))
            .top_0()
            .w(px(width.max(0.0)))
            .h(px(geometry.page_height))
            .overflow_hidden()
            .opacity(layer.opacity)
            .child(content)
            .into_any_element()
    }

    pub(super) fn render_turn(
        &self,
        turn: &Turn,
        frame: TurnFrame,
        geometry: Geometry,
        measure: &dyn Measure,
    ) -> Vec<AnyElement> {
        let from = self.layer(
            self.render_spread(turn.from, geometry, measure),
            frame.from,
            geometry,
        );
        let to = self.layer(
            self.render_spread(turn.to, geometry, measure),
            frame.to,
            geometry,
        );
        let mut layers = if frame.from_on_top {
            vec![to, from]
        } else {
            vec![from, to]
        };
        if let Some(edge) = frame.edge {
            layers.push(
                div()
                    .absolute()
                    .left(px(edge - 18.0))
                    .top_0()
                    .w(px(18.0))
                    .h(px(geometry.page_height))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui::rgba(0x00000000), 0.),
                        linear_color_stop(gpui::rgba(0x00000040), 1.),
                    ))
                    .into_any_element(),
            );
        }
        layers
    }

    pub(super) fn render_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.render_contents(window, cx)
            .or_else(|| self.render_text_panel(window, cx))
    }
}
