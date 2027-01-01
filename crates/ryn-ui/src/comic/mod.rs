use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, Hsla,
    KeyBinding, MouseButton, MouseDownEvent, ObjectFit, Pixels, ScrollWheelEvent, Stateful,
    StyledImage, TouchPhase, Window, actions, div, img, linear_color_stop, linear_gradient,
    prelude::*, px,
};
use ryn_api::{ApiResult, Backend, BookId, ComicBook, LibraryId, ReaderSettings, ReadingDirection};
use ryn_view::comic::ComicState;
use ryn_view::comic::layout::{self, Fit, Spread};
use ryn_view::comic::state::{AHEAD, ComicEscape, ComicFooter, FooterEnd, Pan, TurnButton};
use ryn_view::failure::{already_said, not_done};
use ryn_view::reader::place::BookClose;
use ryn_view::reader::turn::Swipe;

mod bookmarks;

use crate::assets::{Icon, icon};
use crate::background;
use crate::images::RecentImages;
use crate::reader::full_screen::{self, FullScreenUi};
use crate::reader::source::{self, Notice, OutsideFile};
use crate::reader::{
    COMIC_FOOTER_HEIGHT, CloseReader, NextPage, PendingClose, PreviousPage, TOOLBAR_HEIGHT,
    ToggleBookmark, bar, bars, pending_close, reader_theme, scroll_step,
};
use crate::theme::{self, Theme};
use crate::ui::{self, TextStyled};

actions!(
    readwyn_comic,
    [
        TurnLeft,
        TurnRight,
        CloseComic,
        ScrollUp,
        ScrollDown,
        LeaveFullScreen
    ]
);

// Not UI text: a key context.
pub const COMIC_CONTEXT: &str = "Comic";
// Not UI text: a key context.
const PAGE_CONTEXT: &str = "ComicPage";
// Not UI text: a key context.
const FULL_SCREEN_CONTEXT: &str = "Comic full_screen";

const FOCUS_SAYS_ITS_DESCRIPTION: bool = cfg!(all(unix, not(target_os = "macos")));

pub fn bindings() -> Vec<KeyBinding> {
    let c = Some(COMIC_CONTEXT);
    let pages = Some("Comic && !Menu"); // Not UI text: a key context.
    vec![
        crate::keys::binding("right", TurnRight, pages),
        crate::keys::binding("left", TurnLeft, pages),
        crate::keys::binding("space", NextPage, Some(PAGE_CONTEXT)),
        crate::keys::binding("pagedown", NextPage, pages),
        crate::keys::binding("shift-space", PreviousPage, Some(PAGE_CONTEXT)),
        crate::keys::binding("pageup", PreviousPage, pages),
        crate::keys::binding("down", ScrollDown, pages),
        crate::keys::binding("up", ScrollUp, pages),
        crate::keys::binding("escape", CloseComic, c),
        crate::keys::binding("escape", LeaveFullScreen, Some("Comic && full_screen")),
        crate::keys::binding("cmd-d", ToggleBookmark, c),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

const KEEP_IMAGES: usize = 8;
const ARROW_SCROLL: f32 = 80.0;
const SPINE_FADE: f32 = 16.0;

pub enum ComicEvent {
    AddFile(LibraryId),
    Closed(PendingClose),
}

pub struct ComicView {
    backend: Arc<dyn Backend>,
    pub state: ComicState,
    focus: FocusHandle,
    /// The comic leaves the focus in a toast of the window.
    pub(crate) toast_has_focus: bool,
    theme: &'static Theme,
    images: Entity<RecentImages>,
    track_bounds: bar::TrackBounds,
    area_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scrub: Option<f32>,
    drag: Option<gpui::Point<Pixels>>,
    swipe: Swipe,
    pinch_zoom: Option<f32>,
    bookmarks: bookmarks::BookmarkList,
    page_focus: FocusHandle,
    /// The count makes each text a live node of its own.
    said: Option<(usize, String)>,
    pub full_screen: FullScreenUi,
}

impl EventEmitter<ComicEvent> for ComicView {}

impl Focusable for ComicView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.page_focus.clone()
    }
}

impl ComicView {
    pub(crate) fn root_focus(&self) -> FocusHandle {
        self.focus.clone()
    }
}

fn color(value: theme::Rgba) -> Hsla {
    theme::color(value)
}

impl ComicView {
    pub fn new(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        comic: ComicBook,
        settings: ReaderSettings,
        cx: &mut Context<Self>,
    ) -> ComicView {
        Self::new_as(backend, library, comic, settings, false, cx)
    }

    pub fn new_as(
        backend: Arc<dyn Backend>,
        library: LibraryId,
        comic: ComicBook,
        settings: ReaderSettings,
        private: bool,
        cx: &mut Context<Self>,
    ) -> ComicView {
        let state = ComicState::for_library(library, comic, settings, private);
        Self::with_state(backend, state, cx)
    }

    pub fn for_file(
        backend: Arc<dyn Backend>,
        file: OutsideFile,
        comic: ComicBook,
        settings: ReaderSettings,
        cx: &mut Context<Self>,
    ) -> ComicView {
        let state = ComicState::for_file(file, comic, settings);
        Self::with_state(backend, state, cx)
    }

    fn with_state(
        backend: Arc<dyn Backend>,
        state: ComicState,
        cx: &mut Context<Self>,
    ) -> ComicView {
        let mut view = ComicView {
            backend,
            state,
            focus: cx.focus_handle(),
            toast_has_focus: false,
            theme: theme::Theme::default_theme(),
            images: RecentImages::with_keep(cx, KEEP_IMAGES),
            track_bounds: Rc::default(),
            area_bounds: Rc::default(),
            scrub: None,
            drag: None,
            swipe: Swipe::default(),
            pinch_zoom: None,
            bookmarks: bookmarks::BookmarkList::new(cx),
            page_focus: cx.focus_handle().tab_stop(true),
            said: None,
            full_screen: FullScreenUi::default(),
        };
        view.say_keys();
        view
    }

    pub fn say_keys(&mut self) {
        let words = if self.state.comic.direction == ReadingDirection::RightToLeft {
            ryn_text::text!(
                "comic-keys-right-to-left-spoken",
                bookmark = crate::keys::label("⌘D").as_str(),
                toolbar = crate::keys::label("⇧Tab").as_str()
            )
        } else {
            ryn_text::text!(
                "comic-keys-spoken",
                bookmark = crate::keys::label("⌘D").as_str(),
                toolbar = crate::keys::label("⇧Tab").as_str()
            )
        };
        self.say(words);
    }

    fn say(&mut self, words: String) {
        let count = self.said.as_ref().map_or(0, |(count, _)| count + 1);
        self.said = Some((count, words));
    }

    fn call<T: Send + 'static>(
        &mut self,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        background::run(&self.backend, cx, work, |view, result, cx| {
            match result {
                Ok(value) => done(view, value, cx),
                Err(error) => {
                    view.state.notice = Some(Notice::failure(not_done(failed)(error).message));
                }
            }
            cx.notify();
        })
        .detach();
    }

    pub fn pages_ready(&self) -> bool {
        self.state.pages_ready()
    }

    pub fn page_failed(&self, index: usize) -> bool {
        self.state.page_failed(index)
    }

    pub fn spread(&self, width: f32) -> Option<Spread> {
        self.state.spread(width)
    }

    pub fn spread_place(&self) -> usize {
        self.state.page
    }

    pub fn percent(&self) -> f32 {
        self.state.percent()
    }

    fn turn(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(page) = self.state.turn_target(delta) {
            self.go_to(page, cx);
        }
    }

    fn turn_by_key(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.state.turn_target(delta).is_some() {
            self.turn(delta, cx);
            return;
        }
        let words = if delta > 0 {
            ryn_text::text!("comic-end-of-book")
        } else {
            ryn_text::text!("comic-start-of-book")
        };
        self.say(words.to_owned());
        cx.notify();
    }

    fn go_to(&mut self, page: usize, cx: &mut Context<Self>) {
        self.state.go_to(page);
        cx.notify();
    }

    pub fn next_page(&mut self, cx: &mut Context<Self>) {
        self.turn_by_key(1, cx);
    }

    pub fn previous_page(&mut self, cx: &mut Context<Self>) {
        self.turn_by_key(-1, cx);
    }

    fn turn_left(&mut self, cx: &mut Context<Self>) {
        self.turn_by_key(self.state.side_delta(true), cx);
    }

    fn turn_right(&mut self, cx: &mut Context<Self>) {
        self.turn_by_key(self.state.side_delta(false), cx);
    }

    pub fn set_fit(&mut self, fit: Fit, cx: &mut Context<Self>) {
        self.state.set_fit(fit);
        cx.notify();
    }

    pub fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.state.set_zoom(zoom);
        cx.notify();
    }

    pub fn set_settings(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        self.state.settings = settings;
        cx.notify();
    }

    /// On a control of a bar, the page first takes the focus: no other key brings the focus back to
    /// the page.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.escape_target() {
            ComicEscape::FileMenu => {
                if let Some(file) = &mut self.state.file {
                    file.menu = false;
                }
                cx.notify();
            }
            ComicEscape::Bookmarks => self.close_bookmarks(cx),
            ComicEscape::Reader if !self.page_focus.is_focused(window) => {
                window.focus(&self.page_focus);
                cx.notify();
            }
            ComicEscape::Reader => self.close(cx),
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        let close = self.end_book(cx);
        let close = pending_close(&self.backend, close, cx);
        cx.emit(ComicEvent::Closed(close));
    }

    pub(crate) fn close_without_library(&mut self, cx: &mut Context<Self>) {
        let close = self.end_book(cx).without_place();
        pending_close(&self.backend, close, cx);
    }

    fn end_book(&mut self, cx: &mut Context<Self>) -> BookClose {
        self.full_screen.close(cx);
        BookClose {
            note: None,
            save: None,
            close: self.state.close_request(),
            turn: self.state.order.next(),
        }
    }

    fn toggle_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let on = self.full_screen.toggle(window);
        window.focus(&self.page_focus);
        self.say(if on {
            full_screen::spoken_start()
        } else {
            ryn_text::text!("reader-full-screen-left").to_owned()
        });
        cx.notify();
    }

    fn leave_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.escape_target() == ComicEscape::Reader && self.page_focus.is_focused(window) {
            self.full_screen.leave(window);
            self.say(ryn_text::text!("reader-full-screen-left").to_owned());
            cx.notify();
        } else {
            self.escape(window, cx);
        }
    }

    fn full_screen_holds(&self, window: &Window, cx: &App) -> (bool, bool) {
        if !self.full_screen.on() {
            return (false, false);
        }
        let keyboard = window.focus_visible()
            && self.focus.contains_focused(window, cx)
            && !self.page_focus.is_focused(window);
        let add_menu = self.state.file.as_ref().is_some_and(|f| f.menu);
        (
            keyboard || self.bookmarks_open() || add_menu,
            keyboard || self.scrub.is_some(),
        )
    }

    fn save_position(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.begin_save_position() else {
            return;
        };
        let position = request.position.clone();
        let turn = self.state.order.next();
        let stored = turn.clone();
        self.call(
            already_said,
            cx,
            move |backend| {
                turn.store(|| ryn_view::comic::actions::save_position(backend, &request))
            },
            move |view, (), _| {
                if stored.is_newest() {
                    view.state.position_stored(&position);
                }
            },
        );
    }

    fn update_time_left(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.begin_time_left() else {
            return;
        };
        let page = request.page;
        background::run(
            &self.backend,
            cx,
            move |backend| ryn_view::comic::actions::update_time_left(backend, &request),
            move |view, left, cx| {
                view.state.apply_time_left(left, page);
                cx.notify();
            },
        )
        .detach();
    }

    fn load_pages(&mut self, spread: Spread, cx: &mut Context<Self>) {
        for index in self.state.pages_around(spread) {
            self.load_page(index, cx);
        }
    }

    fn load_page(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.state.begin_load_page(index) else {
            return;
        };
        if let Some(Ok(path)) = self.state.files.get(&index) {
            for images in [&self.images, &self.bookmarks.thumbs] {
                images.update(cx, |images, _| images.forget_failed(path));
            }
        }
        background::run(
            &self.backend,
            cx,
            move |backend| ryn_view::comic::actions::load_page(backend, &request),
            move |view, result, cx| {
                view.state.apply_page(index, result);
                cx.notify();
            },
        )
        .detach();
    }

    /// While the page loads again, its old file can be gone, and only an image in `images` draws.
    fn page_to_draw(
        &self,
        index: usize,
        images: &Entity<RecentImages>,
        cx: &App,
    ) -> Option<Result<PathBuf, ()>> {
        if self.state.comic.pages.get(index)?.is_corrupt() {
            return Some(Err(()));
        }
        match self.state.files.get(&index)? {
            Ok(path) => (!self.state.loading.contains(&index) || images.read(cx).contains(path))
                .then(|| Ok(path.clone())),
            Err(_) => Some(Err(())),
        }
    }

    fn scroll(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let scroll = scroll_step(event, cx);
        let (dx, dy) = scroll.pixels();
        match self.state.scroll_pages(dx, dy, event.modifiers.secondary()) {
            Pan::Fits => {}
            Pan::Zoomed => {
                cx.notify();
                return;
            }
            Pan::Moved { swipe } => {
                cx.notify();
                if !swipe {
                    return;
                }
            }
        }
        let turn = self.swipe.add(scroll, self.state.comic.direction);
        if let Some(delta) = turn {
            self.turn(delta, cx);
        }
    }

    pub fn pinch(&mut self, magnification: f32, phase: TouchPhase, cx: &mut Context<Self>) {
        if matches!(phase, TouchPhase::Started) || self.pinch_zoom.is_none() {
            self.pinch_zoom = Some(self.state.zoom);
        }
        let zoom = self.state.zoom * (1.0 + magnification);
        self.set_zoom(zoom, cx);
        if matches!(phase, TouchPhase::Ended) {
            self.pinch_zoom = None;
        }
    }

    fn scroll_by(&mut self, dy: f32, cx: &mut Context<Self>) {
        if self.state.scroll_down_by(dy) {
            cx.notify();
        }
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.state.pans() {
            self.drag = Some(event.position);
            return;
        }
        let Some(bounds) = self.area_bounds.get() else {
            return;
        };
        if let Some(delta) = self.state.side_turn(
            f32::from(event.position.x - bounds.origin.x),
            event.click_count,
        ) {
            self.turn(delta, cx);
        }
    }

    fn drag_to(&mut self, position: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        let Some(last) = self.drag else {
            return;
        };
        self.drag = Some(position);
        if self.state.drag_pages(
            f32::from(position.x - last.x),
            f32::from(position.y - last.y),
        ) {
            cx.notify();
        }
    }

    fn scrub_to(&mut self, position: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        let Some(bounds) = self.track_bounds.get() else {
            return;
        };
        self.scrub = Some(bar::share_under(bounds, position));
        cx.notify();
    }

    fn end_scrub(&mut self, cx: &mut Context<Self>) {
        self.drag = None;
        if let Some(x) = self.scrub.take() {
            let page = self.state.scrub_target(x);
            self.go_to(page, cx);
        }
    }
}

impl ComicView {
    fn render_top_bar(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let width = f32::from(window.viewport_size().width);
        let chrome = crate::chrome::Chrome::of(window, cx);
        let (back_title, back_tip, back_spoken) = if self.state.file.is_some() {
            (
                ryn_text::text!("comic-library").to_owned(),
                ryn_text::text!("comic-back-to-library"),
                ryn_text::text!("comic-back-to-library").to_owned(),
            )
        } else {
            let title = self.state.comic.title.clone();
            let spoken = ryn_text::text!("comic-back-spoken", title = title.as_str());
            (title, ryn_text::text!("comic-back-to-book"), spoken)
        };
        let back_least = if self.state.file.is_none() {
            bar::back_least(t, window, &back_title)
        } else {
            bar::BACK_MIN
        };
        let back = bar::back_button(t, "comic-close", "comic-title", back_title, back_tip)
            .a11y(gpui::A11y::labeled(gpui::Role::Button, back_spoken))
            .on_click(cx.listener(|view, _, _, cx| view.close(cx)));
        let lead = chrome.bar_lead(window.zoom());
        let left = bar::bar_left(crate::chrome::claim(back), lead, back_least);
        let rtl = self.state.comic.direction == ReadingDirection::RightToLeft;
        let wide = width >= bars::TITLE_WIDTH;
        let middle_room = |labels: bool| {
            width
                - 2.0 * bar::TOP_BAR_RIGHT
                - 2.0 * bars::BAR_GAP
                - (lead + back_least)
                - self.top_right_width(window, chrome.end_width(), labels)
        };
        let pills = self.pills_width(window);
        let series = self
            .state
            .series_title()
            .filter(|_| wide && self.state.file.is_none());
        let title_least = if series.is_some() {
            bars::TITLE_LEAST
        } else {
            0.0
        };
        let labels = bars::bar_layout(width).labels
            && (self.state.file.is_some() || middle_room(true) >= title_least + pills);
        let series = series.filter(|_| middle_room(labels) >= bars::TITLE_LEAST + pills);
        let center_room = match &self.state.file {
            Some(file) => {
                let controls = chrome.end_width();
                let (wide, narrow) = source::comic_buttons(controls);
                let labels = bars::bar_layout(width).labels;
                source::center_room(width, if labels { wide } else { narrow }, controls, file)
            }
            None => (width * 0.44).max(0.),
        };
        let file_title = wide && source::title_fits(center_room);
        let title_width = if file_title {
            ui::text_width(
                window,
                &self.state.comic.title,
                t.text.body.family,
                12.5,
                400.,
            )
        } else {
            0.0
        };
        let chip = source::chip_drawn_width(t, window);
        let file_chip = source::chip_fits(center_room, chip, title_width);
        let center_room = if self.state.file.is_some() && !file_title {
            width
        } else {
            center_room
        };
        let title = series;
        let center = (title.is_some() || rtl || self.state.private).then(|| {
            bar::bar_center(center_room)
                .children(title.map(|title| bar::bar_title(t, "comic-series", title)))
                .when(rtl, |d| d.child(self.direction_pill()))
                .when(self.state.private && self.state.file.is_none(), |d| {
                    d.child(self.private_pill())
                })
                .when(self.state.file.is_some(), |d| {
                    d.when(file_title, |d| {
                        d.child(source::title(t, &self.state.comic.title))
                    })
                    .when(file_chip, |d| d.child(source::pill(t)))
                })
        });
        let zoom = (self.state.zoom != 1.0).then(|| {
            ui::button("comic-zoom", ui::Kind::Normal)
                .size(ui::Size::Small)
                .label(layout::zoom_label(self.state.zoom))
                .tooltip(ryn_text::text!(
                    "comic-back-to-fit",
                    shortcut = crate::keys::label("⌘0")
                ))
                .build(t)
                .tnum()
                .debug_selector(|| "comic-zoom".into())
                .on_click(cx.listener(|view, _, _, cx| view.set_zoom(1.0, cx)))
        });
        let add = self.render_add_button(cx);
        let fit = ui::seg(t)
            .flex_nowrap()
            .when(add.is_none(), |seg| seg.ml(px(8.)))
            .child(
                ui::tab(
                    t,
                    "comic-fit-page",
                    ryn_text::text!("comic-fit-page"),
                    None,
                    self.state.fit == Fit::Page,
                )
                .debug_selector(|| "comic-fit-page".into())
                .on_click(cx.listener(|view, _, _, cx| view.set_fit(Fit::Page, cx))),
            )
            .child(
                ui::tab(
                    t,
                    "comic-fit-width",
                    ryn_text::text!("comic-fit-width"),
                    None,
                    self.state.fit == Fit::Width,
                )
                .debug_selector(|| "comic-fit-width".into())
                .on_click(cx.listener(|view, _, _, cx| view.set_fit(Fit::Width, cx))),
            );
        // The measured width: `min_w(Auto)` took the size of an earlier measure of the labels, and
        // in Nirmala UI of Windows the fit control drew over the series title.
        let right = if self.state.file.is_some() {
            bar::bar_right_of_file()
        } else {
            bar::bar_right().min_w(px(self.top_right_width(window, chrome.end_width(), labels)))
        };
        let right = right
            .children(add)
            .children(zoom)
            .child(fit)
            .child(self.render_bookmarks_button(labels, cx))
            .child(self.render_bookmark_button(cx))
            // The bar of a file has no button of full screen: the chip keeps its room. The key
            // still works.
            .children(self.state.file.is_none().then(|| {
                full_screen::button(t, "comic-full-screen", self.full_screen.on()).on_click(
                    cx.listener(|view, _, window, cx| view.toggle_full_screen(window, cx)),
                )
            }))
            .children(crate::chrome::bar_controls_at(
                t,
                chrome,
                crate::chrome::Set::All,
                bar::TOP_BAR_RIGHT,
            ));
        bar::top_bar(t, left, center, right)
    }

    fn top_right_width(&self, window: &Window, controls: f32, labels: bool) -> f32 {
        let t = self.theme;
        let family = t.text.body.family;
        const GAP: f32 = 4.0;
        // As `ui::tab` draws it: 600 for both labels gives about 15 px too much, and the series
        // title is cut.
        let tab = |label: &str, on: bool| {
            let weight = if on { 600. } else { 500. };
            2.0 * 11.0 + ui::text_width(window, label, family, 13.5, weight)
        };
        let fit = 8.0
            + 2.0 * (1.0 + 1.0)
            + tab(
                ryn_text::text!("comic-fit-page"),
                self.state.fit == Fit::Page,
            )
            + 2.0
            + tab(
                ryn_text::text!("comic-fit-width"),
                self.state.fit == Fit::Width,
            );
        let bookmarks = if labels {
            bar::label_width(t, window, ryn_text::text!("comic-bookmarks")) + bar::LABEL_ROOM + 32.0
        } else {
            32.0
        };
        let zoom = if self.state.zoom != 1.0 {
            let label = layout::zoom_label(self.state.zoom);
            GAP + 2.0 * 10.0 + 2.0 + ui::tabular_width(window, &label, family, 12.5, 500.)
        } else {
            0.0
        };
        let end = if controls > 0.0 { GAP + controls } else { 0.0 };
        GAP + zoom + fit + GAP + bookmarks + GAP + 32.0 + full_screen::BUTTON_ROOM + end
    }

    fn pills_width(&self, window: &Window) -> f32 {
        let t = self.theme;
        let pill = |text: &str| 8.0 + bar::pill_width(t, window, text, 13.);
        let rtl = self.state.comic.direction == ReadingDirection::RightToLeft;
        let mut width = 0.0;
        if rtl {
            width += pill(ryn_text::text!("comic-right-to-left"));
        }
        if self.state.private && self.state.file.is_none() {
            width += pill(ryn_text::text!("comic-private"));
        }
        width
    }

    fn pill(
        &self,
        id: &'static str,
        glyph: Icon,
        text: &'static str,
        tip: &'static str,
    ) -> Stateful<Div> {
        bar::pill(
            self.theme,
            bar::Pill {
                id,
                glyph,
                glyph_size: 13.,
                text,
                tip,
            },
        )
    }

    fn direction_pill(&self) -> Stateful<Div> {
        self.pill(
            "comic-direction",
            Icon::ArrowLeft,
            ryn_text::text!("comic-right-to-left"),
            ryn_text::text!("comic-right-to-left-spoken"),
        )
    }

    fn private_pill(&self) -> Stateful<Div> {
        self.pill(
            "comic-private",
            Icon::EyeOff,
            ryn_text::text!("comic-private"),
            ryn_text::text!("comic-private-spoken"),
        )
    }

    fn render_footer(&self, spread: Option<Spread>, live: bool, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let ComicFooter {
            percent,
            percent_text,
            page_line,
            spoken_place: _,
            end,
        } = self.state.footer(spread, self.scrub);
        let spoken = self.spoken_place(spread, self.scrub);
        let right = match end {
            FooterEnd::Text(text) => text,
            FooterEnd::SavedPlace { saved, page } => Some(bars::saved_place_text(saved, page)),
        };
        let line = bar::footer_line(
            t,
            bar::FooterLine {
                line: "comic-footer",
                start: page_line.map(|p| {
                    div()
                        .debug_selector(|| "comic-pages".into())
                        .flex_none()
                        .child(p)
                        .into_any_element()
                }),
                percent: ("comic-percent", percent_text),
                spoken,
                live,
                end: ("comic-time-left", right),
                end_is_address: false,
            },
        );
        let track = self.render_track(percent, cx);
        bar::footer(t, COMIC_FOOTER_HEIGHT, track, line)
    }

    fn spoken_place(&self, spread: Option<Spread>, scrub: Option<f32>) -> String {
        let spoken = self.state.footer(spread, scrub).spoken_place;
        let wide = spread
            .filter(|s| scrub.is_none() && s.first == s.last)
            .and_then(|s| self.state.comic.pages.get(s.first))
            .is_some_and(|page| page.spread);
        if wide {
            ryn_text::text!("comic-place-spread-spoken", place = spoken.as_str())
        } else {
            spoken
        }
    }

    fn render_track(&self, percent: f32, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (fill, thumb) = layout::track_share(percent, self.state.comic.direction);
        let rtl = self.state.comic.direction == ReadingDirection::RightToLeft;
        let mut progress = bar::track_fill(t, fill).debug_selector(|| "comic-track-fill".into());
        progress = if rtl {
            progress.right_0()
        } else {
            progress.left_0()
        };
        bar::track(
            t,
            bar::Track {
                id: "comic-track",
                thumb_selector: "comic-thumb",
                share: fill,
                thumb,
                grows_left: rtl,
                marks: vec![progress.into_any_element()],
                bounds: self.track_bounds.clone(),
                name: ryn_text::text!("comic-track").into(),
            },
            cx.listener(|view, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                view.scrub_to(event.position, cx);
            }),
        )
    }

    fn placeholder(t: &'static Theme, name: String) -> Div {
        div()
            .debug_selector(|| "comic-placeholder".into())
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .bg(color(t.colors.well))
            .border_1()
            .border_color(color(t.colors.ctrl_line))
            .face(t.text.body.family, 13.5, 400.)
            .line_height(px(20.))
            .child(
                div()
                    .mb(px(8.))
                    .child(icon(Icon::BrokenImage, 40., color(t.colors.icon))),
            )
            .child(
                div()
                    .debug_selector(|| "comic-placeholder-text".into())
                    .text_color(color(t.colors.ink))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(ryn_text::text!("comic-page-cant-be-shown")),
            )
            .child(
                ui::sm(t)
                    .debug_selector(|| "comic-placeholder-name".into())
                    .child(name),
            )
    }

    fn render_page(&self, placed: layout::Placed, cx: &App) -> AnyElement {
        let t = self.theme;
        let page = &self.state.comic.pages[placed.page];
        let name = page.file_name().to_owned();
        let body: AnyElement = match self.page_to_draw(placed.page, &self.images, cx) {
            Some(Err(_)) => Self::placeholder(t, name).into_any_element(),
            Some(Ok(path)) => img(path)
                .size_full()
                .object_fit(ObjectFit::Fill)
                .image_cache(&self.images)
                .with_fallback(move || Self::placeholder(t, name.clone()).into_any_element())
                .into_any_element(),
            None => div().size_full().into_any_element(),
        };
        let number = placed.page + 1;
        let spoken = if page.spread {
            ryn_text::text!("comic-page-spread-spoken", page = number)
        } else {
            ryn_text::text!("comic-page-spoken", page = number)
        };
        div()
            .debug_selector(move || format!("comic-page-{}", placed.page))
            .a11y(gpui::A11y::labeled(gpui::Role::Image, spoken))
            .absolute()
            .left(px(placed.x))
            .top(px(placed.y))
            .w(px(placed.width))
            .h(px(placed.height))
            .bg(gpui::white())
            .child(body)
            .children(self.ribbon_of(placed.page))
            .into_any_element()
    }

    /// Drawn invisible, so that the images decode before the turn and the cache keeps them.
    fn render_ahead(&self, spread: Spread, cx: &App) -> Vec<AnyElement> {
        let from = spread.first.saturating_sub(AHEAD);
        let to = spread.last + AHEAD;
        (from..=to)
            .filter(|i| !spread.contains(*i))
            .filter_map(|i| match self.page_to_draw(i, &self.images, cx) {
                Some(Ok(path)) => Some(
                    img(path)
                        .absolute()
                        .size(px(1.))
                        .opacity(0.)
                        .image_cache(&self.images)
                        .into_any_element(),
                ),
                _ => None,
            })
            .collect()
    }

    fn render_turn_buttons(&self, spread: Spread, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let buttons = self.state.turn_buttons(spread);
        let t = self.theme;
        let top = self.state.area.1 / 2.0 - 20.0;
        let button = |id: &'static str, label: &'static str, left: bool| {
            let b = bar::turn_button(t, id, label, left, top);
            if left {
                b.left(px(layout::TURN_INSET))
            } else {
                b.right(px(layout::TURN_INSET))
            }
        };
        let mut out = Vec::new();
        for TurnButton { left, next } in buttons {
            let (id, label) = if next {
                ("comic-next", ryn_text::text!("comic-next-page"))
            } else {
                ("comic-previous", ryn_text::text!("comic-previous-page"))
            };
            out.push(
                button(id, label, left)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |view, _, _, cx| {
                            cx.stop_propagation();
                            if next {
                                view.next_page(cx);
                            } else {
                                view.previous_page(cx);
                            }
                        }),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    fn render_indicators(&self, frame: &layout::Frame) -> Vec<AnyElement> {
        let t = self.theme;
        let (w, h) = self.state.area;
        let bar = || {
            div()
                .absolute()
                .rounded(px(3.))
                .bg(color(t.colors.reader_ink_2))
                .shadow(crate::theme::shadows(&[crate::theme::Shadow::new(
                    0.,
                    0.,
                    0.,
                    1.,
                    t.colors.reader_page,
                )]))
        };
        let mut out = Vec::new();
        if frame.max_scroll.1 > 0.0 {
            let length = (h - 6.0) * (h / frame.content.1);
            let top = 3.0 + (h - 6.0 - length) * (self.state.scroll.1 / frame.max_scroll.1);
            out.push(
                bar()
                    .debug_selector(|| "comic-scroll-y".into())
                    .right(px(3.))
                    .top(px(top))
                    .w(px(6.))
                    .h(px(length))
                    .into_any_element(),
            );
        }
        if frame.max_scroll.0 > 0.0 {
            let length = (w - 6.0) * (w / frame.content.0);
            let left = 3.0 + (w - 6.0 - length) * (self.state.scroll.0 / frame.max_scroll.0);
            out.push(
                bar()
                    .debug_selector(|| "comic-scroll-x".into())
                    .bottom(px(3.))
                    .left(px(left))
                    .h(px(6.))
                    .w(px(length))
                    .into_any_element(),
            );
        }
        out
    }
}

impl ComicView {
    pub fn shows_book(&self, library: &LibraryId, book: BookId) -> bool {
        self.state.shows_book(library, book)
    }

    pub fn shows_file(&self, file: ryn_api::FileId) -> bool {
        self.state.shows_file(file)
    }

    pub fn show_notice(&mut self, notice: Notice, cx: &mut Context<Self>) {
        self.state.notice = Some(notice);
        cx.notify();
    }

    pub fn set_adding(&mut self, adding: bool, cx: &mut Context<Self>) {
        self.state.set_adding(adding);
        cx.notify();
    }

    /// False if the book reads another archive.
    pub fn attach(
        &mut self,
        library: LibraryId,
        comic: ComicBook,
        private: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.state.attach(library, comic, private) {
            return false;
        }
        self.save_position(cx);
        cx.notify();
        true
    }

    fn render_add_button(&self, cx: &mut Context<Self>) -> Option<Div> {
        let file = self.state.file.as_ref()?;
        let weak = cx.entity().downgrade();
        let menu = {
            let (choose, outside) = (weak.clone(), weak.clone());
            source::add_menu(
                self.theme,
                file,
                move |library, _, cx| {
                    let _ = choose.update(cx, |view, cx| view.add_file(library, cx));
                },
                move |_, cx| {
                    let _ = outside.update(cx, |view, cx| {
                        if let Some(file) = &mut view.state.file {
                            file.menu = false;
                        }
                        cx.notify();
                    });
                },
            )
        };
        let add = cx.listener(|view, _: &gpui::ClickEvent, _, cx| {
            let target = view.state.file.as_ref().and_then(|f| f.target());
            if let Some(library) = target.map(|t| t.library.clone()) {
                view.add_file(library, cx);
            }
        });
        let arrow = cx.listener(|view, _: &gpui::ClickEvent, _, cx| {
            if let Some(file) = &mut view.state.file {
                file.menu = !file.menu;
            }
            cx.notify();
        });
        source::add_button(self.theme, file, add, arrow, menu)
    }

    fn add_file(&mut self, library: LibraryId, cx: &mut Context<Self>) {
        if self.state.start_add() {
            cx.notify();
            cx.emit(ComicEvent::AddFile(library));
        }
    }

    fn render_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let weak = cx.entity().downgrade();
        self.state.notice.as_ref().map(|notice| {
            source::toast(source::toast_box(self.theme, notice, None, move |_, cx| {
                let _ = weak.update(cx, |view, cx| {
                    view.state.notice = None;
                    cx.notify();
                });
            }))
        })
    }
}

impl Render for ComicView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (spread, frame) = self.start_frame(window, cx);
        let t = self.theme;
        let top = self.render_top_bar(window, cx);
        // Orca says each change of the description of the focused page area: a live footer would
        // say the place twice. VoiceOver says no change of a description.
        let page_says_place = FOCUS_SAYS_ITS_DESCRIPTION && self.page_focus.is_focused(window);
        let bottom = self.render_footer(spread, !page_says_place, cx);
        // Without the place here, Where Am I and Say All say only the title and the loose texts of
        // the bars.
        let page_spoken = ryn_text::text!(
            "comic-page-area-spoken",
            place = self.spoken_place(spread, None).as_str()
        );
        let said = self.said.clone().map(|(count, words)| {
            div().id(("comic-said", count)).absolute().size_0().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite),
            )
        });
        let mut pages: Vec<AnyElement> = Vec::new();
        let mut extras: Vec<AnyElement> = Vec::new();
        if let (Some(spread), Some(frame)) = (spread, &frame) {
            pages = self.render_spread(t, spread, frame, cx);
            extras.extend(self.render_indicators(frame));
            extras.extend(self.render_turn_buttons(spread, cx));
        }
        let reads = window.a11y_collecting();
        let bars = self.full_screen.place_bars(t, top, bottom, false);
        let pointer_listener = self.full_screen_pointer(cx);
        let context = if self.full_screen.on() {
            FULL_SCREEN_CONTEXT
        } else {
            COMIC_CONTEXT
        };
        let root = div().key_context(context).track_focus(&self.focus);
        self.with_comic_actions(root, reads, cx)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(color(t.colors.reader_ground))
            .text_color(color(t.colors.ink))
            .font_family(t.text.body.family)
            .child(pointer_listener)
            .children(bars.top_room)
            .child(self.render_area(page_spoken, pages, extras, cx))
            .children(bars.bottom_room)
            .children(bars.top)
            .children(bars.bottom)
            .children(said)
            .children(self.render_bookmarks(cx))
            .children(self.render_notice(cx))
            .children(
                self.full_screen
                    .state
                    .pointer_hidden()
                    .then(full_screen::hidden_pointer),
            )
    }
}

impl ComicView {
    fn start_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<Spread>, Option<layout::Frame>) {
        let keeps = self.focus.contains_focused(window, cx) || self.toast_has_focus;
        if !keeps || self.focus.is_focused(window) {
            window.focus(&self.page_focus);
        }
        self.theme = reader_theme(
            crate::a11y::page_colour(&self.state.settings, cx),
            theme::active(cx),
        );
        let held = self.full_screen_holds(window, cx);
        match self
            .full_screen
            .frame(window, held, self.theme.dark, cx, |view| {
                &mut view.full_screen
            }) {
            full_screen::Frame::Started => self.say(full_screen::spoken_start()),
            full_screen::Frame::Ended => {
                self.say(ryn_text::text!("reader-full-screen-left").to_owned())
            }
            full_screen::Frame::Same => {}
        }
        let (top_room, bottom_room) = if self.full_screen.on() {
            (0.0, 0.0)
        } else {
            (TOOLBAR_HEIGHT, COMIC_FOOTER_HEIGHT)
        };
        let viewport = window.viewport_size();
        let spread = self.state.lay_out((
            f32::from(viewport.width),
            (f32::from(viewport.height) - top_room - bottom_room).max(1.0),
        ));
        let frame = self.state.frame(self.state.area);
        if let Some(frame) = &frame {
            self.state.clamp_scroll(frame);
        }
        if let Some(spread) = spread {
            self.load_pages(spread, cx);
            self.save_position(cx);
            self.update_time_left(cx);
        }
        (spread, frame)
    }

    fn render_spread(
        &self,
        t: &Theme,
        spread: Spread,
        frame: &layout::Frame,
        cx: &App,
    ) -> Vec<AnyElement> {
        let mut pages: Vec<AnyElement> = Vec::new();
        if let (Some(first), Some(last)) = (frame.pages.first(), frame.pages.last()) {
            pages.push(
                div()
                    .debug_selector(|| "comic-spread".into())
                    .absolute()
                    .left(px(first.x))
                    .top(px(first.y))
                    .w(px(last.x + last.width - first.x))
                    .h(px(first.height))
                    .shadow(theme::shadows(t.spread_shadow))
                    .into_any_element(),
            );
        }
        pages.extend(frame.pages.iter().map(|p| self.render_page(*p, cx)));
        if frame.pages.len() == 2 {
            let spine = frame.pages[1].x;
            let (top, height) = (frame.pages[0].y, frame.pages[0].height);
            let shade = color(t.colors.spine);
            let clear = Hsla { a: 0.0, ..shade };
            // A gradient of GPUI has two stops, so each side of the fold is a box of its own.
            let sides = [
                ("comic-spine-left", spine - SPINE_FADE, clear, shade),
                ("comic-spine-right", spine, shade, clear),
            ];
            for (selector, left, from, to) in sides {
                pages.push(
                    div()
                        .debug_selector(|| selector.into())
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(SPINE_FADE))
                        .h(px(height))
                        .bg(linear_gradient(
                            90.,
                            linear_color_stop(from, 0.),
                            linear_color_stop(to, 1.),
                        ))
                        .into_any_element(),
                );
            }
        }
        pages.extend(self.render_ahead(spread, cx));
        pages
    }

    fn pinch_listener(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let view = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let view = view.clone();
                window.on_mouse_event(move |event: &gpui::PinchEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Bubble && bounds.contains(&event.position) {
                        let (magnification, touch) = (event.magnification, event.phase);
                        view.update(cx, |view, cx| view.pinch(magnification, touch, cx))
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    fn full_screen_pointer(&self, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let this = cx.entity().downgrade();
        full_screen::pointer_listener(move |y, window, cx| {
            this.update(cx, |view, cx| {
                view.full_screen.pointer(
                    y,
                    window,
                    (TOOLBAR_HEIGHT, COMIC_FOOTER_HEIGHT),
                    cx,
                    |view| &mut view.full_screen,
                )
            })
            .ok();
        })
        .absolute()
        .size_full()
    }

    fn with_comic_actions(&self, root: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        root.on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
            let stroke = &event.keystroke;
            // Not UI text: the name of a key.
            if !stroke.modifiers.modified() && stroke.key == "f1" {
                view.say_keys();
                cx.notify();
                cx.stop_propagation();
            }
        }))
        // On Linux and Windows, F1 opens the window "Keyboard shortcuts". While a screen reader
        // reads the window, F1 says the keys of the page, as on macOS.
        .on_action(
            cx.listener(move |view, _: &crate::shortcuts::OpenShortcuts, _, cx| {
                if reads {
                    view.say_keys();
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }),
        )
        .on_action(cx.listener(|view, _: &NextPage, _, cx| view.next_page(cx)))
        .on_action(cx.listener(|view, _: &PreviousPage, _, cx| view.previous_page(cx)))
        .on_action(cx.listener(|view, _: &TurnLeft, _, cx| view.turn_left(cx)))
        .on_action(cx.listener(|view, _: &TurnRight, _, cx| view.turn_right(cx)))
        .on_action(cx.listener(|view, _: &CloseReader, _, cx| view.close(cx)))
        .on_action(cx.listener(|view, _: &CloseComic, window, cx| view.escape(window, cx)))
        .on_action(
            cx.listener(|view, _: &LeaveFullScreen, window, cx| view.leave_full_screen(window, cx)),
        )
        .on_action(
            cx.listener(|view, _: &crate::menus::ToggleFullScreen, window, cx| {
                view.toggle_full_screen(window, cx)
            }),
        )
        .on_action(cx.listener(|view, _: &ToggleBookmark, _, cx| view.toggle_bookmark(cx)))
        .on_action(cx.listener(|view, _: &crate::menus::ZoomIn, _, cx| {
            let zoom = layout::step_zoom(view.state.zoom, true);
            view.set_zoom(zoom, cx)
        }))
        .on_action(cx.listener(|view, _: &crate::menus::ZoomOut, _, cx| {
            let zoom = layout::step_zoom(view.state.zoom, false);
            view.set_zoom(zoom, cx)
        }))
        .on_action(cx.listener(|view, _: &crate::menus::DefaultSize, _, cx| view.set_zoom(1.0, cx)))
        .on_action(cx.listener(|view, _: &ScrollDown, _, cx| view.scroll_by(ARROW_SCROLL, cx)))
        .on_action(cx.listener(|view, _: &ScrollUp, _, cx| view.scroll_by(-ARROW_SCROLL, cx)))
        .on_mouse_move(cx.listener(|view, event: &gpui::MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left) {
                if view.scrub.is_some() {
                    view.scrub_to(event.position, cx);
                } else if view.drag.is_some() {
                    view.drag_to(event.position, cx);
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|view, _: &gpui::MouseUpEvent, _, cx| view.end_scrub(cx)),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|view, _: &gpui::MouseUpEvent, _, cx| view.end_scrub(cx)),
        )
    }

    fn render_area(
        &self,
        page_spoken: String,
        pages: Vec<AnyElement>,
        extras: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Div {
        let area_bounds = self.area_bounds.clone();
        let pinch_listener = self.pinch_listener(cx);
        div()
            .flex_1()
            .relative()
            .on_children_prepainted(move |children, _, _| {
                area_bounds.set(children.first().copied())
            })
            .child(
                div()
                    .id("comic-area")
                    .debug_selector(|| "comic-area".into())
                    .key_context(PAGE_CONTEXT)
                    // The area draws no focus ring: the page is the place of the reading.
                    .track_focus(&self.page_focus)
                    .focus_visible(|style| style)
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::Group, self.state.comic.title.clone())
                            .description(page_spoken),
                    )
                    .absolute()
                    .size_full()
                    .overflow_hidden()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view, event: &MouseDownEvent, _, cx| {
                            view.mouse_down(event, cx)
                        }),
                    )
                    .on_scroll_wheel(
                        cx.listener(|view, event: &ScrollWheelEvent, _, cx| view.scroll(event, cx)),
                    )
                    .children(pages)
                    .children(extras)
                    .child(pinch_listener),
            )
    }
}

#[cfg(test)]
#[path = "mod_quick_turns_tests.rs"]
mod quick_turns_tests;

#[cfg(test)]
#[path = "mod_page_files_tests.rs"]
mod page_files_tests;
