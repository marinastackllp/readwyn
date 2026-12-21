//! The chapters and their pages on the desktop: the load of a chapter, the text measure of
//! the window, and the counting of the pages between frames. `ryn_view::reader::pages`
//! holds the rules.

use super::*;

impl ReaderView {
    /// Asks the backend for the dictionaries, for the lookup popover: the credits, and
    /// the download that the popover offers while no dictionary is ready.
    pub(super) fn load_dictionaries(&mut self, cx: &mut Context<Self>) {
        self.call(
            cx,
            ryn_view::reader::pages::load_dictionaries,
            |view, dictionaries, cx| {
                view.model.doc.apply_dictionaries(dictionaries);
                view.follow_offer(cx);
            },
        );
    }

    /// Asks the backend once for the voice of the book, for "Speaking, English (UK)".
    /// The first speech asks: the backend can read the book to find the voice.
    pub(super) fn load_voice(&mut self, cx: &mut Context<Self>) {
        let Some((library, book)) = self.model.doc.voice_request() else {
            return;
        };
        self.call(
            cx,
            move |backend| ryn_view::reader::pages::load_voice(backend, &library, book),
            |view, voice, _| view.model.doc.voice = voice,
        );
    }

    pub(super) fn load_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        self.fetch_chapter(index, false, cx);
    }

    /// Loads a chapter for its page count: the reader draws again when it arrives only
    /// if the chapter is near the spread then, or if the load fails.
    pub(super) fn load_for_count(&mut self, index: u32, cx: &mut Context<Self>) {
        self.fetch_chapter(index, true, cx);
    }

    fn fetch_chapter(&mut self, index: u32, quiet: bool, cx: &mut Context<Self>) {
        let Some(request) = self.model.begin_chapter(index) else {
            return;
        };
        self.call_quietly(
            cx,
            move |backend| ryn_view::reader::pages::fetch_chapter(backend, &request),
            move |view, (chapter, read), _| view.model.apply_chapter(index, quiet, chapter, read),
        );
    }

    /// Takes the layouts of `geometry` and the current settings: a new size or new
    /// settings drop the layouts that do not fit, and keep the place. It returns the
    /// text measure of the reader font.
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
        });
        self.layout_measure(window)
    }

    pub(super) fn update_layouts(&mut self, window: &Window, geometry: Geometry) {
        let measure = self.use_layout_key(window, geometry);
        if geometry.scroll {
            // The view Scroll has no spreads: a later view Pages starts its count again.
            self.model.pages.spread_pages = None;
            self.model.update_column(geometry, measure.as_ref());
            return;
        }
        self.model.update_spread_layouts(geometry, measure.as_ref());
    }

    /// Lays out `chapter` until it has `need`, with the measure of the last render.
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

    /// The text measure of the reader font, with the widths that it measured before.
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

    /// Starts the counting of the pages of the whole book, if a chapter has no page
    /// count and no counting runs. The counting lays out a slice every few milliseconds
    /// (`paginate_slice`), outside the frames, until every chapter has its count. A new
    /// size or new settings give new layouts: the slices that follow count for them.
    pub(super) fn start_counting(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.model.pages.closed
            || self.tasks.counting.is_some()
            || self.model.pages.layout_key.is_none()
            || !(self.model.counts_missing() || self.model.near_chapter_missing())
        {
            return;
        }
        self.tasks.counting = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(COUNT_PAUSE).await;
                let more = this.update_in(cx, |view, window, cx| view.paginate_slice(window, cx));
                if !matches!(more, Ok(true)) {
                    break;
                }
            }
            this.update_in(cx, |view, _, _| view.tasks.counting = None)
                .ok();
        }));
    }

    /// One slice of the counting of the pages: it loads a few chapters ahead, and lays
    /// out loaded chapters for a few milliseconds. It waits while a page turns and while
    /// the reader has no layout. The reader draws again only when the page numbers that
    /// it shows change, or when a chapter near the spread gets all its pages. False when
    /// every chapter has its page count.
    ///
    /// In the view Scroll the chapters near the view come first, in full, so that the
    /// column can go on into them. A slice lasts at most 6 ms. While the column moves, a
    /// slice lasts at most 2 ms and does only that work: a slice is time that a frame waits
    /// for.
    fn paginate_slice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        const AHEAD: usize = 4;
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
        for chapter in self.model.chapters_to_count(AHEAD, moving) {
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

    /// Gives the backend the page starts of the whole book once the count of the whole
    /// book ended (`ReaderModel::page_starts_to_keep`): the Highlights tab of a later
    /// session gives the page of a highlight from them. An error changes nothing that the
    /// reader shows.
    fn keep_page_starts(&mut self, cx: &mut Context<Self>) {
        let Some((target, starts)) = self.model.page_starts_to_keep() else {
            return;
        };
        self.call_quietly(
            cx,
            move |backend| ryn_view::book::actions::keep_page_starts(backend, &target, &starts),
            |_, (), _| false,
        );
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

    /// Keeps `chapter` as chapter `index`, from read `read` of the backend, unless the
    /// reader has the chapter from a later read.
    pub fn keep_chapter(&mut self, index: u32, read: u64, chapter: RenderChapter) {
        self.model.keep_chapter(index, read, chapter);
    }

    /// Loads a chapter again after its highlights changed. The layout stays.
    pub(super) fn refresh_chapter(&mut self, index: u32, cx: &mut Context<Self>) {
        let request = self.model.chapter_request(index);
        self.call(
            cx,
            move |backend| ryn_view::reader::pages::fetch_chapter(backend, &request),
            move |view, (chapter, read), _| view.model.keep_chapter(index, read, chapter),
        );
    }
}
