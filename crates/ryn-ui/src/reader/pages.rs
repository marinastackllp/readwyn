use super::*;

const COUNT_AHEAD: usize = 4;

fn chapter_not_loaded(reason: &str) -> String {
    text!("reader-chapter-not-loaded", reason = reason)
}

impl ReaderView {
    pub(super) fn load_dictionaries(&mut self, cx: &mut Context<Self>) {
        self.call_result(
            cx,
            ryn_view::reader::pages::load_dictionaries,
            |view, dictionaries, cx| {
                view.model.doc.apply_dictionaries(dictionaries);
                view.follow_offer(cx);
                true
            },
        );
    }

    pub(super) fn load_voice(&mut self, turn: u64, term: &str, cx: &mut Context<Self>) {
        let Some(request) = self.model.doc.voice_request(term) else {
            return;
        };
        self.call_result(
            cx,
            move |backend| ryn_view::reader::pages::load_voice(backend, &request),
            move |view, voice, _| {
                view.model.apply_voice(turn, voice);
                true
            },
        );
    }

    pub(super) fn load_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        self.fetch_chapter(index, false, cx);
    }

    pub(super) fn visit_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        self.model.pages.forget_failure(index);
        self.load_chapter(index, cx);
    }

    pub(super) fn load_for_count(&mut self, index: u32, cx: &mut Context<Self>) {
        self.fetch_chapter(index, true, cx);
    }

    fn fetch_chapter(&mut self, index: u32, quiet: bool, cx: &mut Context<Self>) {
        let Some(request) = self.model.begin_chapter(index) else {
            return;
        };
        self.call_result(
            cx,
            move |backend| ryn_view::reader::pages::fetch_chapter(backend, &request),
            move |view, result, cx| match result {
                Ok((chapter, read)) => view.model.apply_chapter(index, quiet, chapter, read),
                Err(error) => {
                    view.retry_loads_later(cx);
                    let says = view.model.chapter_failed(index, quiet);
                    if says {
                        view.show_failure(chapter_not_loaded, error);
                    }
                    says
                }
            },
        );
    }

    pub(super) fn retry_loads_later(&mut self, cx: &mut Context<Self>) {
        if self.tasks.load_retry.is_some() || self.model.pages.closed {
            return;
        }
        self.tasks.load_retry = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LOAD_RETRY).await;
            this.update(cx, |view, cx| {
                view.tasks.load_retry = None;
                view.model.end_load_pause();
                cx.notify();
            })
            .ok();
        }));
    }

    pub(super) fn use_layout_key(
        &mut self,
        window: &Window,
        geometry: Geometry,
    ) -> Rc<Spaced<GpuiMeasure>> {
        self.model.use_layout_key(LayoutKey {
            width: geometry.text_width(),
            height: geometry.text_height(),
            family: self.family(),
            font_size: self.page_font_size(),
            line_spacing: self.line_spacing(),
            spacing: self.spacing(),
            fonts: crate::languages::fonts::generation(),
            scroll: geometry.scroll,
        });
        self.layout_measure(window)
    }

    pub(super) fn update_layouts(&mut self, window: &Window, geometry: Geometry) {
        let measure = self.use_layout_key(window, geometry);
        self.lay_out_shown(geometry, measure.as_ref());
    }

    pub(super) fn load_shown_chapters(&mut self, geometry: Geometry, cx: &mut Context<Self>) {
        self.load_chapter(self.model.place.spread.chapter, cx);
        if let Some(turn) = self.model.place.turn {
            self.load_chapter(turn.to.chapter, cx);
        }
        if geometry.scroll {
            for chapter in self.model.column_loads() {
                self.load_chapter(chapter, cx);
            }
        }
    }

    pub(super) fn lay_out_shown(&mut self, geometry: Geometry, measure: &dyn Measure) {
        if geometry.scroll {
            self.model.pages.spread_pages = None;
            self.model.update_column(geometry, measure);
            return;
        }
        self.model.update_spread_layouts(geometry, measure);
    }

    pub(super) fn lay_out(&mut self, chapter: u32, need: Need, deadline: Option<Instant>) {
        let Some((_, _, _, measure)) = self.paint.measure.clone() else {
            return;
        };
        self.model
            .lay_out(chapter, need, deadline, measure.as_ref());
    }

    pub fn page_count(&self, chapter: u32) -> Option<usize> {
        self.model.pages.page_count(chapter)
    }

    pub(super) fn page_counts(&self) -> Vec<Option<usize>> {
        self.model.page_counts()
    }

    fn layout_measure(&mut self, window: &Window) -> Rc<Spaced<GpuiMeasure>> {
        let (family, spacing) = (self.family(), self.spacing());
        let fonts = crate::languages::fonts::generation();
        match &self.paint.measure {
            Some((cached, kept, made, measure))
                if *cached == family && *kept == spacing && *made == fonts =>
            {
                measure.clone()
            }
            _ => {
                let measure = Rc::new(self.page_measure(window));
                self.paint.measure = Some((family, spacing, fonts, measure.clone()));
                measure
            }
        }
    }

    pub(super) fn page_measure(&self, window: &Window) -> Spaced<GpuiMeasure> {
        let spacing = self.spacing();
        Spaced::new(GpuiMeasure::spaced(window, self.family(), spacing), spacing)
    }

    pub(super) fn start_counting(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.model.pages.closed
            || self.tasks.counting.is_some()
            || self.model.pages.layout_key.is_none()
            || !(self.model.counts_missing() || self.model.near_chapter_missing())
        {
            return;
        }
        self.tasks.counting = Some(cx.spawn_in(window, async move |this, cx| {
            let mut pause = COUNT_PAUSE;
            loop {
                cx.background_executor().timer(pause).await;
                let next = this.update_in(cx, |view, window, cx| {
                    let more = view.paginate_slice(window, cx);
                    let waits = view.model.counting_waits(COUNT_AHEAD);
                    more.then_some(if waits { COUNT_WAIT } else { COUNT_PAUSE })
                });
                let Ok(Some(next)) = next else { break };
                pause = next;
            }
            this.update_in(cx, |view, _, _| view.tasks.counting = None)
                .ok();
        }));
    }

    /// A slice is time that a frame waits for.
    fn paginate_slice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        const BUDGET: Duration = Duration::from_millis(6);
        const MOVING_BUDGET: Duration = Duration::from_millis(2);
        if self.model.pages.layout_key.is_none() || self.model.place.turn.is_some() {
            return true;
        }
        let moving = self.tasks.settling.is_some();
        let near = self.model.near_chapter_missing();
        if !near && !self.model.counts_missing() {
            self.keep_page_starts(cx);
            return false;
        }
        if moving && !near {
            return true;
        }
        for chapter in self.model.chapters_to_count(COUNT_AHEAD, moving) {
            self.load_for_count(chapter, cx);
        }
        let measure = self.layout_measure(window);
        measure.natural.set_between_frames(true);
        let deadline = Instant::now() + if moving { MOVING_BUDGET } else { BUDGET };
        let mut near_done = false;
        while Instant::now() < deadline {
            let Some(chapter) = self.model.next_count_chapter(moving) else {
                break;
            };
            self.lay_out(chapter, Need::All, Some(deadline));
            near_done |=
                self.model.pages.counts.contains_key(&chapter) && self.model.is_near(chapter);
        }
        measure.natural.set_between_frames(false);
        if near_done || self.shown_numbers() != self.model.pages.shown {
            cx.notify();
        }
        let more = self.model.counts_missing() || self.model.near_chapter_missing();
        if !more {
            self.keep_page_starts(cx);
        }
        more
    }

    fn keep_page_starts(&mut self, cx: &mut Context<Self>) {
        let Some((target, starts)) = self.model.page_starts_to_keep() else {
            return;
        };
        background::send(&self.backend, cx, move |backend| {
            ryn_view::book::actions::keep_page_starts(backend, &target, &starts)
        });
    }

    pub(super) fn shown_numbers(&self) -> ShownNumbers {
        self.model
            .shown_numbers(self.panels.panel == Some(ReaderPanel::Contents))
    }

    pub(super) fn folio_of(
        &self,
        chapter: u32,
        index: usize,
        page: &layout::Page,
        counts: &[Option<usize>],
    ) -> (Option<String>, Option<usize>) {
        self.model.folio_of(chapter, index, page, counts)
    }

    pub fn keep_chapter(&mut self, index: u32, read: u64, chapter: RenderChapter) {
        self.model.keep_chapter(index, read, chapter);
    }

    pub(super) fn follow_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        let request = self.model.chapter_request(index);
        self.call_result(
            cx,
            move |backend| ryn_view::reader::pages::fetch_chapter(backend, &request),
            move |view, reply, _| {
                match reply {
                    Ok((chapter, read)) if view.model.holds_chapter(index) => {
                        view.model.keep_chapter(index, read, chapter);
                    }
                    Ok(_) => {}
                    Err(_) => view.model.follow.ask_again(),
                }
                true
            },
        );
    }

    pub(super) fn refresh_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        let request = self.model.chapter_request(index);
        self.call(
            chapter_not_loaded,
            cx,
            move |backend| ryn_view::reader::pages::fetch_chapter(backend, &request),
            move |view, (chapter, read), _| view.model.keep_chapter(index, read, chapter),
        );
    }
}
