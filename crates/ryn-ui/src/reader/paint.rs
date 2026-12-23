use super::*;
use ryn_view::reader::highlights::note_mark_on;

impl ReaderView {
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

    pub(super) fn sheets_ready(&self, turn: &Turn) -> bool {
        self.paint
            .sheets
            .as_ref()
            .is_some_and(|s| s.from == turn.from && s.to == turn.to)
    }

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
            // The page that leaves holds the document for a screen reader until the turn ends:
            // without it, the focus goes to the window.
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
        let mut spoken = self.listen_marks(chapter, page, measure);
        spoken.append(&mut marks);
        spoken
    }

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

    pub fn visible_note_marks(&self) -> Vec<String> {
        self.shown_highlights(note_mark_on)
    }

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

    pub fn marked_term(&self) -> Option<std::ops::Range<u32>> {
        self.model
            .marks
            .lookup
            .as_ref()
            .and_then(LookupPopover::marked)
            .or_else(|| self.popovers.word_menu.as_ref().and_then(WordMenu::marked))
    }

    /// The first reading: the popover stays there when a tab changes the mark.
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
            let dimmed = self
                .model
                .find
                .as_ref()
                .is_some_and(|find| find.dims_page(spread.chapter, &ranges, i));
            let text = if dimmed { text.opacity(0.55) } else { text };
            let marked = self.page_is_marked(spread.chapter, number);
            let (head, number) = self.folio_of(spread.chapter, number, page, &counts);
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
            container = container.child(
                div()
                    .absolute()
                    .left(px(i as f32 * geometry.page_width))
                    .top_0()
                    .w(px(geometry.page_width))
                    .h(px(geometry.page_height))
                    .overflow_hidden()
                    .children(head.map(|head| {
                        band(geometry.head_top, HEAD_HEIGHT).child(
                            div()
                                .debug_selector(move || format!("running-head {i}"))
                                .min_w_0()
                                .overflow_hidden()
                                .child(fit_text(theme::tracked(&head, 0.02), 1)),
                        )
                    }))
                    .child(text)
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
