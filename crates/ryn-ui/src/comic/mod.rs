//! The page reader of a comic. It shows one page, or two pages side by
//! side, of the images that the backend extracts, in the reading direction of the comic.
//! It holds no business logic: the pages, the direction, the position, and the time left
//! come from the backend.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, Hsla,
    KeyBinding, MouseButton, MouseDownEvent, ObjectFit, Pixels, ScrollDelta, ScrollWheelEvent,
    Stateful, StyledImage, TouchPhase, Window, actions, div, img, linear_color_stop,
    linear_gradient, prelude::*, px,
};
use ryn_api::{ApiResult, Backend, BookId, ComicBook, LibraryId, ReaderSettings, ReadingDirection};
use ryn_view::comic::ComicState;
use ryn_view::comic::layout::{self, Fit, Spread};
use ryn_view::comic::state::{AHEAD, ComicEscape, ComicFooter, FooterEnd, Pan, TurnButton};
use ryn_view::reader::place::BookClose;
use ryn_view::reader::turn::{SWIPE_DISTANCE, Swipe};

mod bookmarks;

use crate::assets::{Icon, icon};
use crate::background;
use crate::images::RecentImages;
use crate::reader::full_screen::{self, FullScreenUi};
use crate::reader::source::{self, Notice, OutsideFile};
use crate::reader::{
    COMIC_FOOTER_HEIGHT, PendingClose, TOOLBAR_HEIGHT, ToggleBookmark, bar, bars, pending_close,
    reader_theme,
};
use crate::theme::{self, Theme};
use crate::ui::{self, TextStyled};

actions!(
    readwyn_comic,
    [
        NextPage,
        PreviousPage,
        TurnLeft,
        TurnRight,
        CloseComic,
        ZoomIn,
        ZoomOut,
        ZoomToFit,
        ScrollUp,
        ScrollDown,
        LeaveFullScreen
    ]
);

// Not UI text: a key context.
pub const COMIC_CONTEXT: &str = "Comic";
/// The key context of the page reader in full screen: Escape leaves full screen.
// Not UI text: a key context.
const FULL_SCREEN_CONTEXT: &str = "Comic full_screen";

/// True on the systems whose screen reader says the description of the focused node when
/// it changes: Orca on AT-SPI does, VoiceOver on macOS does not. The same rule as
/// `crate::reader::bars::FOCUS_SAYS_ITS_DESCRIPTION` of the text reader.
const FOCUS_SAYS_ITS_DESCRIPTION: bool = cfg!(all(unix, not(target_os = "macos")));

/// The key bindings of the page reader. The arrow keys follow the reading direction:
/// in a comic that reads from right to left, the left arrow goes to the next page.
pub fn bindings() -> Vec<KeyBinding> {
    let c = Some(COMIC_CONTEXT);
    // The page keys do not apply while a menu has the focus: there the arrow keys move
    // through the items.
    let pages = Some("Comic && !Menu"); // Not UI text: a key context.
    vec![
        crate::keys::binding("right", TurnRight, pages),
        crate::keys::binding("left", TurnLeft, pages),
        crate::keys::binding("space", NextPage, pages),
        crate::keys::binding("pagedown", NextPage, pages),
        crate::keys::binding("shift-space", PreviousPage, pages),
        crate::keys::binding("pageup", PreviousPage, pages),
        crate::keys::binding("down", ScrollDown, pages),
        crate::keys::binding("up", ScrollUp, pages),
        crate::keys::binding("escape", CloseComic, c),
        // In full screen, Escape on the page leaves full screen; the comic stays open.
        crate::keys::binding("escape", LeaveFullScreen, Some("Comic && full_screen")),
        crate::keys::binding("cmd-=", ZoomIn, c),
        crate::keys::binding("cmd-+", ZoomIn, c),
        crate::keys::binding("cmd--", ZoomOut, c),
        crate::keys::binding("cmd-0", ZoomToFit, c),
        crate::keys::binding("cmd-d", ToggleBookmark, c),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

/// The decoded page images that the reader keeps: the spread, and the spreads before and
/// after it.
const KEEP_IMAGES: usize = 8;
const ARROW_SCROLL: f32 = 80.0;
/// The width of the shade on each side of the fold of two pages.
const SPINE_FADE: f32 = 16.0;

pub enum ComicEvent {
    AddFile(LibraryId),
    Closed(PendingClose),
}

pub struct ComicView {
    backend: Arc<dyn Backend>,
    /// The state that every front end shares.
    pub state: ComicState,
    focus: FocusHandle,
    theme: &'static Theme,
    images: Entity<RecentImages>,
    track_bounds: bar::TrackBounds,
    area_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scrub: Option<f32>,
    drag: Option<gpui::Point<Pixels>>,
    swipe: Swipe,
    pinch_zoom: Option<f32>,
    bookmarks: bookmarks::BookmarkList,
    /// The focus of the page area: a tab stop after the top bar, which a screen reader
    /// finds with the title of the comic and its place. The root of the reader holds
    /// `focus` and is no tab stop.
    page_focus: FocusHandle,
    /// What the reader says without a move of the focus, and its count: each text is a
    /// live node of its own. The keys of the page, at the open and on F1.
    said: Option<(usize, String)>,
    /// Full screen: the bars hide (`crate::reader::full_screen`).
    pub full_screen: FullScreenUi,
}

impl EventEmitter<ComicEvent> for ComicView {}

impl Focusable for ComicView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.page_focus.clone()
    }
}

impl ComicView {
    /// The focus of the whole view: while it holds the focus, the page does not take it.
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

    /// [`Self::new`], that reads privately if `private` is true.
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
        // A screen reader hears the keys of the page once, when the comic opens: the reader
        // learns which key turns forward, also in a comic that reads from right to left.
        view.say_keys();
        view
    }

    /// Says the keys of the page to a screen reader: at the open, and on F1. In a comic
    /// that reads from right to left, the left arrow goes on.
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

    /// Says `words` to a screen reader once, in a live node of its own.
    fn say(&mut self, words: String) {
        let count = self.said.as_ref().map_or(0, |(count, _)| count + 1);
        self.said = Some((count, words));
    }

    fn call<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        background::run(&self.backend, cx, work, |view, result, cx| {
            match result {
                Ok(value) => done(view, value, cx),
                Err(error) => view.state.notice = Some(Notice::failure(error.message)),
            }
            cx.notify();
        })
        .detach();
    }

    pub fn pages_ready(&self) -> bool {
        self.state.pages_ready()
    }

    /// True if the image of page `index` failed to extract. The page shows the
    /// placeholder until the spread changes; then it extracts again.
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

    /// A turn of a key: a turn past the last or the first spread says "End of the book" or
    /// "Start of the book".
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

    /// Escape closes what is open. Else, on a control of a bar, the page takes the focus:
    /// otherwise Escape there closes the comic, and no key brings the focus back to the
    /// page. Only Escape on the page closes the comic.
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
        // The window leaves the full screen that the reader made: the next book opens with
        // its bars.
        self.full_screen.close(cx);
        let close = BookClose {
            note: None,
            save: None,
            close: self.state.close_request(),
        };
        let close = pending_close(&self.backend, close, cx);
        cx.emit(ComicEvent::Closed(close));
    }

    /// The button of full screen and its key: full screen starts or ends.
    fn toggle_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let on = self.full_screen.toggle(window);
        // The page takes the focus: Escape on it leaves full screen.
        window.focus(&self.page_focus);
        self.say(if on {
            full_screen::spoken_start()
        } else {
            ryn_text::text!("reader-full-screen-left").to_owned()
        });
        cx.notify();
    }

    /// Escape in full screen: what Escape closes first closes, and the focus goes back to
    /// the page; Escape on the page ends full screen. The comic stays open.
    fn leave_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.escape_target() == ComicEscape::Reader && self.page_focus.is_focused(window) {
            self.full_screen.leave(window);
            self.say(ryn_text::text!("reader-full-screen-left").to_owned());
            cx.notify();
        } else {
            self.escape(window, cx);
        }
    }

    /// What holds the bars in full screen: the top bar while the list of bookmarks or the
    /// menu of the add is open, the footer while the track moves, and both while the
    /// keyboard focus is in a bar.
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
        self.call(
            cx,
            move |backend| ryn_view::comic::actions::save_position(backend, &request),
            move |view, (), _| view.state.position_stored(&position),
        );
    }

    fn update_time_left(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.begin_time_left() else {
            return;
        };
        let page = request.page;
        self.call(
            cx,
            move |backend| ryn_view::comic::actions::update_time_left(backend, &request),
            move |view, left, _| view.state.apply_time_left(left, page),
        );
    }

    /// Extracts the pages of the spread and of the spreads around it.
    fn load_pages(&mut self, spread: Spread, cx: &mut Context<Self>) {
        for index in self.state.pages_around(spread) {
            self.load_page(index, cx);
        }
    }

    fn load_page(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.state.begin_load_page(index) else {
            return;
        };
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

    fn scroll(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let (dx, dy) = match event.delta {
            ScrollDelta::Pixels(p) => (f32::from(p.x), f32::from(p.y)),
            ScrollDelta::Lines(l) => (l.x * SWIPE_DISTANCE, l.y * SWIPE_DISTANCE),
        };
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
        let turn = self.swipe.add(
            dx,
            dy,
            self.state.comic.direction,
            matches!(event.touch_phase, TouchPhase::Started),
            matches!(event.touch_phase, TouchPhase::Ended)
                || matches!(event.delta, ScrollDelta::Lines(_)),
        );
        if let Some(delta) = turn {
            self.turn(delta, cx);
        }
    }

    /// A pinch on the trackpad zooms: `magnification` is the change since the last event,
    /// and `phase` its phase.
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
        // A screen reader hears what the back button does, with the title that it shows.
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
        // The comic title keeps its least room: Bookmarks drops its label, and the series
        // title gets narrower or goes, first. Beside a file, the arrow alone stays.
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
        // The room of the middle beside the comic title and the buttons, with or without the
        // label of Bookmarks. The fit control has no form without its labels: a translation
        // can make it much wider than English.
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
        // Without the least room of the series title, the middle shows the pills alone.
        let series = series.filter(|_| middle_room(labels) >= bars::TITLE_LEAST + pills);
        // The middle stays in the middle of the window: the bar does not measure the labels
        // of its fit control, so it cannot move the middle left of them (`source::file_room`).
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
        // Without the room, the chip does not show: the bar cannot move its middle into the
        // room of the window controls at its end, and the chip would go under the add button.
        // The title keeps its room first.
        let chip = source::chip_drawn_width(t, window);
        let file_chip = source::chip_fits(center_room, chip, title_width);
        // Without its title, a file has only the chip in the middle, at its own width.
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
        // The add button keeps 8 px after it itself.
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
        // The right part keeps the measured width of its controls: a translation of the fit
        // control can be wider than its share of the bar, and the series title in the middle
        // then gets narrower or moves left, and never goes under the controls. The least
        // width of the layout (`min_w(Auto)`) took the size of an earlier measure of the
        // labels: in Nirmala UI of Windows the fit control drew over the series title and
        // the pills.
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

    /// The width of the right part of the top bar of a library comic as it draws, with the
    /// window controls (`controls` wide) and with or without the label of Bookmarks: the
    /// gaps of the bar, the zoom, the fit control with its margin, Bookmarks, the bookmark,
    /// and the button of full screen. The labels are measured: a translation of the fit
    /// control can be wider than English.
    fn top_right_width(&self, window: &Window, controls: f32, labels: bool) -> f32 {
        let t = self.theme;
        let family = t.text.body.family;
        const GAP: f32 = 4.0;
        // A tab of `ui::seg`: its padding and its label, 600 when it is on and 500 when it is
        // off, as `ui::tab` draws it. Both labels at 600 took about 15 px that the bar never
        // drew, and the series title of a Tamil manga lost "· #1" to "…".
        let tab = |label: &str, on: bool| {
            let weight = if on { 600. } else { 500. };
            2.0 * 11.0 + ui::text_width(window, label, family, 13.5, weight)
        };
        // The margin, the edges and the padding of the control, and the gap between the tabs.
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
        // The zoom button (`Size::Small`): its padding, its edges, and its label.
        let zoom = if self.state.zoom != 1.0 {
            let label = layout::zoom_label(self.state.zoom);
            GAP + 2.0 * 10.0 + 2.0 + ui::tabular_width(window, &label, family, 12.5, 500.)
        } else {
            0.0
        };
        let end = if controls > 0.0 { GAP + controls } else { 0.0 };
        GAP + zoom + fit + GAP + bookmarks + GAP + 32.0 + full_screen::BUTTON_ROOM + end
    }

    /// The width of the pills of the middle of the top bar of a library comic, each with
    /// the gap before it.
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

    /// A pill of the middle of the top bar (`.pill`).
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

    /// The footer (`.rfoot`): the track without ticks, then the pages, the percent, and
    /// the time left. `live`: the place of the footer is news for a screen reader.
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

    /// The place of `spread` for a screen reader, as the footer says it: "Page 5 of 12,
    /// 33%". `scrub` is the share of the track under the pointer while the user drags.
    fn spoken_place(&self, spread: Option<Spread>, scrub: Option<f32>) -> String {
        let spoken = self.state.footer(spread, scrub).spoken_place;
        // A page that is one picture across two pages shows alone: a screen reader hears
        // that it is a double-page spread, not only its number.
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

    /// The progress track (`.track`): it fills from the left, or from the right in a
    /// comic that reads from right to left. A press or a drag goes to that page.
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
                thumb,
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

    fn render_page(&self, placed: layout::Placed) -> AnyElement {
        let t = self.theme;
        let page = &self.state.comic.pages[placed.page];
        let name = page.file_name().to_owned();
        let body: AnyElement = match self.state.files.get(&placed.page) {
            _ if page.is_corrupt() => Self::placeholder(t, name).into_any_element(),
            Some(Err(_)) => Self::placeholder(t, name).into_any_element(),
            Some(Ok(path)) => img(path.clone())
                .size_full()
                .object_fit(ObjectFit::Fill)
                .image_cache(&self.images)
                .with_fallback(move || Self::placeholder(t, name.clone()).into_any_element())
                .into_any_element(),
            None => div().size_full().into_any_element(),
        };
        // A screen reader finds each page as a picture with its number, and a page that is
        // one picture across two pages says so.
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

    /// The pages of the spreads around the current one, drawn without size, so their
    /// images decode before the turn and the cache keeps them.
    fn render_ahead(&self, spread: Spread) -> Vec<AnyElement> {
        let from = spread.first.saturating_sub(AHEAD);
        let to = spread.last + AHEAD;
        (from..=to)
            .filter(|i| !spread.contains(*i))
            .filter_map(|i| match self.state.files.get(&i) {
                Some(Ok(path)) => Some(
                    img(path.clone())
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

    /// The turn buttons (`.turn`) that [`ComicState::turn_buttons`] gives.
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
        // The dark edge stands round the 6 px of the mark (`.sbar`: `box-shadow: 0 0 0 1px`).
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

    /// The file is now `comic` of `library`: the bar becomes the bar of a book of a
    /// library, the place stays, and it is saved from now on. False if the book reads
    /// another archive: the window then opens the book anew.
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
            source::toast(self.theme, notice, None, move |_, cx| {
                let _ = weak.update(cx, |view, cx| {
                    view.state.notice = None;
                    cx.notify();
                });
            })
        })
    }
}

impl Render for ComicView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (spread, frame) = self.start_frame(window, cx);
        let t = self.theme;
        let top = self.render_top_bar(window, cx);
        // While the page area has the focus, its description says the place, and Orca says
        // each change of it: the footer is then no news. Otherwise each turn says the place
        // twice, from the footer and from the page.
        // VoiceOver says no change of a description: on macOS the footer stays live.
        let page_says_place = FOCUS_SAYS_ITS_DESCRIPTION && self.page_focus.is_focused(window);
        let bottom = self.render_footer(spread, !page_says_place, cx);
        // The page area says the title and the place: otherwise Where Am I and Say All say
        // only the title, then the loose texts of the bars, and never the page that shows.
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
            pages = self.render_spread(t, spread, frame);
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
            // The chrome of the comic reader is in the UI face, as in the reader of text: a
            // text without a face of its own would take the face of the system.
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
    /// The work of a frame before it draws: the focus, the theme, the start and the end of
    /// full screen, the size of the page area, and the pages of the spread that shows.
    fn start_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<Spread>, Option<layout::Frame>) {
        // The page holds the focus while nothing in the reader has it: the root itself
        // is no tab stop.
        if !self.focus.contains_focused(window, cx) || self.focus.is_focused(window) {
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
        // In full screen the pages take the whole window (`ComicReaderFullScreen.dc.html`).
        let (top_room, bottom_room) = if self.full_screen.on() {
            (0.0, 0.0)
        } else {
            (TOOLBAR_HEIGHT, COMIC_FOOTER_HEIGHT)
        };
        let viewport = window.viewport_size();
        self.state.area = (
            f32::from(viewport.width),
            (f32::from(viewport.height) - top_room - bottom_room).max(1.0),
        );
        let spread = self.spread(self.state.area.0);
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

    /// The pages of the spread that shows: its shadow, the pages, the shade of the spine of
    /// two pages, and the pages ahead.
    fn render_spread(&self, t: &Theme, spread: Spread, frame: &layout::Frame) -> Vec<AnyElement> {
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
        pages.extend(frame.pages.iter().map(|p| self.render_page(*p)));
        if frame.pages.len() == 2 {
            let spine = frame.pages[1].x;
            let (top, height) = (frame.pages[0].y, frame.pages[0].height);
            let shade = color(t.colors.spine);
            let clear = Hsla { a: 0.0, ..shade };
            // `.cpair .spine`: the shade fades over 16 px on each side of the fold. A
            // gradient of GPUI has two stops, so each side is a box of its own that ends at
            // the fold: after its last stop a gradient keeps the last colour.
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
        pages.extend(self.render_ahead(spread));
        pages
    }

    /// A pinch on the trackpad zooms (the GPUI patch `PinchEvent`).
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

    /// The listener of the pointer of full screen: a bar shows when the pointer comes near
    /// its edge.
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

    /// The keys, the actions, and the drags of the comic reader on its root.
    fn with_comic_actions(&self, root: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        root
            // F1 says the keys of the page. It is a key of the reader alone, not a command
            // of a menu.
            .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                let stroke = &event.keystroke;
                // Not UI text: the name of a key.
                if !stroke.modifiers.modified() && stroke.key == "f1" {
                    view.say_keys();
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            // On Linux and Windows, F1 opens the window "Keyboard shortcuts"
            // (`crate::shortcuts`): while a screen reader reads the window, it says the keys
            // of the page in its place, as on macOS.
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
            .on_action(cx.listener(|view, _: &CloseComic, window, cx| view.escape(window, cx)))
            .on_action(cx.listener(|view, _: &LeaveFullScreen, window, cx| {
                view.leave_full_screen(window, cx)
            }))
            .on_action(
                cx.listener(|view, _: &crate::menus::ToggleFullScreen, window, cx| {
                    view.toggle_full_screen(window, cx)
                }),
            )
            .on_action(cx.listener(|view, _: &ToggleBookmark, _, cx| view.toggle_bookmark(cx)))
            .on_action(cx.listener(|view, _: &ZoomIn, _, cx| {
                let zoom = layout::step_zoom(view.state.zoom, true);
                view.set_zoom(zoom, cx)
            }))
            .on_action(cx.listener(|view, _: &ZoomOut, _, cx| {
                let zoom = layout::step_zoom(view.state.zoom, false);
                view.set_zoom(zoom, cx)
            }))
            .on_action(cx.listener(|view, _: &ZoomToFit, _, cx| view.set_zoom(1.0, cx)))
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

    /// The page area: the focus of the page reader, its pages, its indicators and turn
    /// buttons, and the pinch.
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
                    // The focus of the page reader, a tab stop after the top bar: it
                    // was the root, which Tab never reached again once it left. The
                    // area draws no ring: the page is the place of the reading.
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
