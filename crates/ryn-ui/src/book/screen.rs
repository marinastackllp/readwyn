use ryn_api::{BookRow, DeviceFile, ReadOutcome};
use ryn_text::text;
use ryn_view::book as view;
use ryn_view::book::{BookTarget, ReviewField};
use ryn_view::state::{PrimaryAction, Star};

use super::loading;
use super::submenus::{MoreGeometry, MoreSub};
use crate::book::held::Held;
use crate::ui::OptionalChild;
use crate::window::prelude::*;

const COVER: f32 = 240.0;
const COVER_MIN: f32 = 180.0;
const MAIN_MIN: f32 = 480.0;
const MAIN_MAX: f32 = 720.0;
const GAP: f32 = 44.0;
const PAD_X: f32 = 40.0;
pub(crate) const PAD_TOP: f32 = 20.0;
pub(crate) const PAD_BOTTOM: f32 = 48.0;
const SEARCH_WIDTH: f32 = 300.0;
pub(super) const REVIEW_DELAY: Duration = Duration::from_millis(1000);
pub(super) const REVIEW_RETRY: Duration = Duration::from_secs(ryn_api::server::RETRY_SECONDS);
/// Orca handles a focus before a new tab that came with it or just before it. The arrow keys then
/// change the slider in silence.
const RATING_FOCUS_AFTER: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy)]
pub(crate) enum PageField {
    Progress,
    Rating,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookLayout {
    pub pad: f32,
    pub gap: f32,
    pub columns: (f32, f32),
    pub stacked: bool,
}

const WELL_STAR: f32 = 18.;
const WELL_GAP: f32 = 16.;

fn well_fits(window: &Window, t: &Theme, stats: &[view::Stat], width: f32, cx: &App) -> bool {
    const PADDING: f32 = 2. * 20.;
    let larger = crate::a11y::larger_text(cx).is_on();
    let gap = if larger { 28. } else { WELL_GAP };
    let family = t.text.body.family;
    let main = book_layout(width, larger).columns.1;
    let figures: f32 = stats
        .iter()
        .map(|stat| {
            let value = ui::tabular_width(window, &stat.value, family, 20., 600.);
            let label = ui::text_width(window, &stat.label, family, 12.5, 400.);
            value.max(label)
        })
        .sum();
    let rating = ui::stars_width(WELL_STAR).max(ui::text_width(
        window,
        text!("book-your-rating-small"),
        family,
        12.5,
        400.,
    ));
    let gaps = gap * stats.len().saturating_sub(1) as f32 + WELL_GAP;
    PADDING + figures + gaps + rating <= main
}

/// A longer description would push the shelves and "Add to shelf" below the window.
const DESCRIPTION_LINES: usize = 6;

#[derive(Debug, Clone, Copy)]
struct Measured {
    rating_under: bool,
    long_description: bool,
    device_action_under: bool,
}

fn device_action_under(window: &Window, t: &Theme, files: &[DeviceFile], width: f32) -> bool {
    const ROW_GAPS: f32 = 2. * 12.;
    const BADGE_CHROME: f32 = 2. * 6. + 2. + 8.;
    const NOTE_GAP: f32 = 4.;
    const BUTTON_CHROME: f32 = 2. * 10. + 2.;
    let family = t.text.body.family;
    let room = width - ui::DL_LABEL - ROW_GAPS;
    let button = BUTTON_CHROME
        + ui::text_width(window, text!("book-remove-from-device"), family, 12.5, 500.);
    files.iter().any(|file| {
        let line = view::device_line(file);
        let value = BADGE_CHROME
            + ui::text_width(window, &line.format, family, 11., 600.)
            + ui::text_width(window, &line.name, family, 13.5, 400.)
            + NOTE_GAP
            + ui::text_width(window, &line.note, family, 12.5, 400.);
        value + button > room
    })
}

pub(crate) fn menu_beside(
    element: impl IntoElement,
    menu: impl IntoElement,
    left: f32,
    top: f32,
    at_left: bool,
) -> AnyElement {
    let spot = div().absolute().top(px(top)).size_0();
    let spot = if at_left {
        spot.left(px(-8.))
    } else {
        spot.left(px(left))
    };
    div()
        .relative()
        .flex_none()
        .child(element)
        .child(
            spot.child(
                deferred(
                    anchored()
                        .anchor(if at_left {
                            Corner::TopRight
                        } else {
                            Corner::TopLeft
                        })
                        .snap_to_window_with_margin(px(8.))
                        .child(menu),
                )
                .with_priority(2),
            ),
        )
        .into_any_element()
}

fn description_is_long(window: &Window, detail: &BookDetail, width: f32) -> bool {
    detail
        .description
        .as_ref()
        .is_some_and(|description| text_is_long(window, &plain_text(description), width))
}

pub(crate) fn description_text(text: String, whole: bool) -> Div {
    let shown = div()
        .debug_selector(|| "book-description".into())
        .font_family(crate::theme::BOOK_FACE)
        .text_size(px(16.5))
        .line_height(px(28.));
    if whole {
        shown.child(text)
    } else {
        shown.child(crate::fit::fit_text(text, DESCRIPTION_LINES))
    }
}

pub(crate) fn text_is_long(window: &Window, text: &str, width: f32) -> bool {
    let mut measure =
        |line: &str| ui::text_width(window, line, crate::theme::BOOK_FACE, 16.5, 400.);
    let mut lines = 0;
    for paragraph in text.lines() {
        lines += if paragraph.trim().is_empty() {
            1
        } else {
            crate::fit::fit_lines(paragraph, width, DESCRIPTION_LINES + 1, &mut measure).len()
        };
        if lines > DESCRIPTION_LINES {
            return true;
        }
    }
    false
}

pub fn book_layout(width: f32, larger: bool) -> BookLayout {
    if !larger {
        return BookLayout {
            pad: PAD_X,
            gap: GAP,
            columns: book_columns(width),
            stacked: false,
        };
    }
    const LARGER_PAD: f32 = 32.0;
    const LARGER_COVER: f32 = 168.0;
    const STACKED_COVER: f32 = 120.0;
    const STACKED_GAP: f32 = 24.0;
    let room = (width - crate::window::sidebar_width(width) - 2. * LARGER_PAD).max(0.);
    let main = room - LARGER_PAD - LARGER_COVER;
    if main < MAIN_MIN {
        return BookLayout {
            pad: LARGER_PAD,
            gap: STACKED_GAP,
            columns: (STACKED_COVER, room.min(MAIN_MAX).floor()),
            stacked: true,
        };
    }
    BookLayout {
        pad: LARGER_PAD,
        gap: LARGER_PAD,
        columns: (LARGER_COVER, main.clamp(0., MAIN_MAX).floor()),
        stacked: false,
    }
}

pub fn book_columns(width: f32) -> (f32, f32) {
    let room = (width - SIDEBAR_WIDTH - 2. * PAD_X).max(0.);
    let cover = (room - GAP - MAIN_MIN).clamp(COVER_MIN, COVER);
    let main = (room - GAP - cover).clamp(0., MAIN_MAX);
    (cover.floor(), main.floor())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AfterFocus {
    MoreMenu,
    EditDetails,
    Progress,
    Highlights,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InPlace {
    Grid,
    List,
    Stats(usize),
    Series,
}

const MORE_MENU_WIDTH: f32 = 280.;
pub(super) const MENU_MARGIN: f32 = 8.;
pub(crate) const STATUS_MENU_WIDE: f32 = 290.;
const STATUS_MENU: f32 = 250.;

pub(crate) struct BookScreen {
    pub(crate) review_timer: Task<()>,
    pub(crate) review_retry: Task<()>,
    pub(crate) alert_focus: FocusHandle,
    pub(crate) action_focus: FocusHandle,
    pub(crate) focus_action: bool,
    pub(crate) after_focus: Option<AfterFocus>,
    pub(crate) edit_waiting: Option<crate::edit::sheet::EditWait>,
    pub(crate) edit_waits_for_write: Option<(BookId, Task<()>)>,
    pub(crate) held: Held,
    pub(crate) focus_books: bool,
    pub(crate) audiobook_poll: Task<()>,
    pub(crate) audiobook_sample: ryn_view::listen::sample::VoiceSample,
    pub(crate) tabs_focus: FocusHandle,
    pub(crate) shelves_focus: FocusHandle,
    /// Each change is a node of its own, numbered by `said_count`, so that a screen reader says it.
    pub(crate) said: Option<String>,
    pub(crate) said_count: usize,
    pub(crate) said_drawn: std::cell::Cell<Option<usize>>,
    /// The words of the opening of the page. With a new status or progress in them, a screen reader
    /// would say the book again after each change.
    pub(crate) spoken: Option<(BookId, String)>,
    /// The close of a book stores its last place: a detail from before that has the old progress.
    pub(crate) close_runs: bool,
    pub(crate) rating_focus: FocusHandle,
    pub(crate) rating_hover: Option<u8>,
    pub(crate) rating_timer: Task<()>,
    /// Only for the next frame.
    pub(crate) focus_field: Option<PageField>,
    pub(crate) focus_tabs: bool,
    pub(crate) offline_said: Task<()>,
    pub(crate) page_focus: FocusHandle,
    pub(crate) section_change_focus: FocusHandle,
    pub(crate) more_sub: ui::SubmenuPointer<MoreSub>,
    pub(crate) more_rest: Task<()>,
    pub(crate) in_place: Option<(BookId, InPlace)>,
    pub(crate) alert_in_place: bool,
    pub(crate) voice_in_place: bool,
    pub(crate) split_in_place: bool,
    pub(crate) said_on: Option<Screen>,
    pub(crate) more_geometry: std::rc::Rc<std::cell::Cell<MoreGeometry>>,
    pub(crate) window_height: f32,
    pub(crate) description_open: Option<BookId>,
    pub(crate) skeleton: Option<BookId>,
    pub(crate) skeleton_timer: Task<()>,
    pub(crate) skeleton_delay: Duration,
    pub(crate) share: Option<crate::book::share::ShareSheet>,
    /// It stays when the page goes. Otherwise the cover is decoded again after the reader closes,
    /// and the resident memory grows by 3 to 4 MB.
    pub(crate) cover_cache: Option<(BookId, Entity<crate::images::RecentImages>)>,
}

impl BookScreen {
    pub(crate) fn new(cx: &mut Context<LibraryWindow>) -> BookScreen {
        BookScreen {
            share: None,
            cover_cache: None,
            review_timer: Task::ready(()),
            review_retry: Task::ready(()),
            alert_focus: cx.focus_handle(),
            action_focus: cx.focus_handle().tab_stop(true),
            focus_action: false,
            after_focus: None,
            edit_waiting: None,
            edit_waits_for_write: None,
            held: Held::No,
            focus_books: false,
            audiobook_poll: Task::ready(()),
            audiobook_sample: Default::default(),
            tabs_focus: cx.focus_handle(),
            shelves_focus: cx.focus_handle(),
            said: None,
            said_count: 0,
            said_drawn: Default::default(),
            spoken: None,
            close_runs: false,
            rating_focus: cx.focus_handle().tab_stop(true),
            rating_hover: None,
            rating_timer: Task::ready(()),
            focus_field: None,
            focus_tabs: false,
            offline_said: Task::ready(()),
            page_focus: cx.focus_handle(),
            section_change_focus: cx.focus_handle().tab_stop(true),
            more_sub: ui::SubmenuPointer::default(),
            more_rest: Task::ready(()),
            in_place: None,
            alert_in_place: false,
            voice_in_place: false,
            split_in_place: false,
            said_on: None,
            more_geometry: std::rc::Rc::default(),
            window_height: f32::MAX,
            description_open: None,
            skeleton: None,
            skeleton_timer: Task::ready(()),
            skeleton_delay: ui::SKELETON_DELAY,
        }
    }
}

impl LibraryWindow {
    pub(crate) fn render_book(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.open_unstored_notes(window, cx);
        let focused = self.inputs.search.focus_handle(cx).is_focused(window);
        let back = ui::button("back-to-library", Kind::Ghost)
            .icon(Icon::Back)
            .label(text!("book-back-library"))
            .build(t)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    match self.back_screen() {
                        Screen::Stats => text!("book-back-stats-spoken"),
                        Screen::Series => text!("book-back-series-spoken"),
                        Screen::Library3d => text!("book-back-library3d-spoken"),
                        _ => text!("book-back-library-spoken"),
                    },
                )
                .shortcut(crate::keys::label("⌘[")),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.leave_book_page(cx);
                cx.notify();
            }));
        let search = div()
            .flex_shrink()
            .min_w_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.go(Screen::Library, cx);
                    this.focus_search(window, cx);
                    window.prevent_default();
                }),
            )
            .child(self.search_box(t, SEARCH_WIDTH, focused));
        let toolbar = ui::toolbar(t, false)
            .pl(px(20.))
            .child(back)
            .child(div().flex_1())
            .child(search)
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ));
        let width = f32::from(window.viewport_size().width);
        let review_focused = self.inputs.review.focus_handle(cx).is_focused(window);
        // Read before `watch_held`: a page that only holds a menu or a sheet says nothing, also in
        // the frame in which it lets go.
        let held = self.book.held != Held::No;
        let body = match self.state.book.detail.clone() {
            Some(detail) if Some(detail.row.id) == self.state.book.selected => {
                if std::mem::take(&mut self.book.focus_action) {
                    self.book.spoken = None;
                    window.focus(&self.book.action_focus);
                    // After this frame, so that the menu or the sheet gives the focus back to the
                    // action when it closes.
                    if let Some(after) = self.book.after_focus.take() {
                        cx.defer_in(window, move |this, window, cx| match after {
                            AfterFocus::MoreMenu => {
                                this.book.more_sub.close();
                                this.book.in_place = None;
                                this.desk.menu = Some(Menu::More);
                                cx.notify();
                            }
                            AfterFocus::EditDetails => this.open_edit(window, cx),
                            AfterFocus::Progress => {
                                this.set_book_tab(BookTab::Details, window, cx);
                                this.focus_progress_later(window, cx);
                            }
                            AfterFocus::Highlights => {
                                this.set_book_tab(BookTab::Highlights, window, cx)
                            }
                        });
                    }
                }
                self.watch_held(window, cx);
                if std::mem::take(&mut self.book.focus_tabs)
                    && self.state.shown_book_tab() == BookTab::Details
                {
                    window.focus(&self.book.tabs_focus);
                }
                let main = book_layout(width, crate::a11y::larger_text(cx).is_on())
                    .columns
                    .1;
                let stats = self.well_stats(&detail);
                let measured = Measured {
                    rating_under: !well_fits(window, t, &stats, width, cx),
                    long_description: description_is_long(window, &detail, main),
                    device_action_under: device_action_under(
                        window,
                        t,
                        self.state.book.device_files_of(detail.row.id),
                        main,
                    ),
                };
                self.render_book_body(t, &detail, width, review_focused, measured, cx)
                    .into_any_element()
            }
            _ => self.render_book_loading(t, width, cx),
        };
        let shown = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|d| Some(d.row.id) == self.state.book.selected && !held)
            .map(|d| {
                let row = &d.row;
                (row.id, view::page_spoken(row))
            });
        let spoken = shown.and_then(|(book, now)| {
            let words = match &self.book.spoken {
                Some((opened, words)) if *opened == book => words.clone(),
                _ if self.book.close_runs || self.state.book.detail_loads(book) => return None,
                _ => {
                    self.book.spoken = Some((book, now.clone()));
                    now
                }
            };
            Some(
                div()
                    .id(("book-spoken", book.0 as usize))
                    .absolute()
                    .size_0()
                    .a11y(
                        gpui::A11y::new(gpui::Role::Status)
                            .label(words)
                            .live(gpui::Live::Polite),
                    ),
            )
        });
        let said = self.book_said(Screen::Book);
        self.page(t)
            .children(spoken)
            .children(said)
            .child(toolbar)
            .child(
                div()
                    .id("book-page")
                    .debug_selector(|| "book-page".into())
                    .track_focus(&self.book.page_focus)
                    .track_scroll(&self.lists.book_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(book_layout(0., crate::a11y::larger_text(cx).is_on()).pad))
                    .pt(px(PAD_TOP))
                    .pb(px(PAD_BOTTOM))
                    .child(body),
            )
            .into_any_element()
    }

    pub(crate) fn book_said(&self, screen: Screen) -> Option<Stateful<Div>> {
        if self.book.said_on.is_some_and(|on| on != screen) {
            return None;
        }
        let words = self.book.said.clone()?;
        self.book.said_drawn.set(Some(self.book.said_count));
        Some(
            div()
                .id(("book-said", self.book.said_count))
                .absolute()
                .size_0()
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(words)
                        .live(gpui::Live::Polite),
                ),
        )
    }

    fn render_book_body(
        &mut self,
        t: &Theme,
        detail: &BookDetail,
        width: f32,
        review_focused: bool,
        measured: Measured,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &detail.row;
        let layout = book_layout(width, crate::a11y::larger_text(cx).is_on());
        let cover_width = layout.columns.0;
        let on_device = view::on_device_line(self.state.book.device_files_of(row.id));
        let side = loading::cover_column(cover_width)
            .child(loading::book_cover(
                t,
                row,
                cover_width,
                &self.cover_cache(row.id, cx),
            ))
            .when_some(on_device, |d, line| {
                d.child(
                    div()
                        .id("book-on-device")
                        .debug_selector(|| "book-on-device".into())
                        .cursor_pointer()
                        .child(ui::live(t, &line, 12.5).line_height(px(17.)))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.set_book_tab(BookTab::Details, window, cx)
                        })),
                )
            })
            .when_some(self.render_audiobook(t, row.id, cx), |d, block| {
                d.child(block)
            });
        let tab = self.state.shown_book_tab();
        let head = loading::book_head(t, row)
            .child(self.render_authors(t, row, cx))
            .child(
                ui::sm(t)
                    .debug_selector(|| "book-facts".into())
                    .mt(px(6.))
                    .tnum()
                    .child(view::facts_line(detail)),
            );
        let (head_beside, head_in_main) = if layout.stacked {
            (Some(head), None)
        } else {
            (None, Some(head))
        };
        let mut main = loading::main_column(layout)
            .debug_selector(|| "book-main".into())
            .children(head_in_main)
            .child(self.render_book_actions(t, detail, cx));
        main = main
            .children(self.render_well(t, detail, measured.rating_under, cx))
            .child(self.render_book_tabs(t, detail, tab, cx))
            .child(match tab {
                BookTab::Overview => self
                    .render_overview(t, detail, measured.long_description, cx)
                    .into_any_element(),
                BookTab::Highlights => self.render_highlights(t, cx),
                BookTab::Review => self
                    .render_review_tab(t, detail, review_focused, cx)
                    .into_any_element(),
                BookTab::Details => self
                    .render_details(t, detail, measured.device_action_under, cx)
                    .into_any_element(),
                BookTab::Accessibility => self.render_accessibility(t).into_any_element(),
            });
        loading::book_page(layout, side, head_beside, main)
    }

    pub(crate) fn load_device_files(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(request) = self.state.device_files_request(book) else {
            return;
        };
        self.call(
            None,
            |reason| ryn_text::text!("book-details-not-loaded", reason = reason),
            cx,
            {
                let request = request.clone();
                move |backend| ryn_view::book::actions::load_device_files(backend, &request)
            },
            move |view, files, _| view.state.apply_device_files(&request, files),
        );
    }

    fn load_page_starts(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(target) = self.state.page_starts_request(book) else {
            return;
        };
        let session = ryn_view::book::highlights::session_page_starts(&target.library, book);
        if let Some(starts) = session {
            if self.state.book.page_starts_of(&target) != Some(&starts) {
                self.state
                    .apply_page_starts(target.clone(), Some(starts.clone()));
                self.call(
                    None,
                    |reason| ryn_text::text!("book-details-not-loaded", reason = reason),
                    cx,
                    move |backend| {
                        ryn_view::book::actions::keep_page_starts(backend, &target, &starts)
                    },
                    |_, (), _| {},
                );
            }
            return;
        }
        self.call(
            None,
            |reason| ryn_text::text!("book-details-not-loaded", reason = reason),
            cx,
            {
                let target = target.clone();
                move |backend| ryn_view::book::actions::load_page_starts(backend, &target)
            },
            move |view, starts, _| view.state.apply_page_starts(target, starts),
        );
    }

    pub(super) fn render_authors(&self, t: &Theme, row: &BookRow, cx: &mut Context<Self>) -> Div {
        let can_save = self.state.can_save();
        let mut line = div()
            .flex()
            .flex_wrap()
            .mt(px(6.))
            .text_size(px(16.))
            .line_height(px(22.))
            .font_weight(FontWeight(500.))
            .text_color(c(t.colors.accent_ink));
        let authors = ryn_api::details::named_authors(&row.authors);
        if authors.is_empty() {
            return line
                .font_weight(FontWeight(400.))
                .text_color(c(t.colors.ink_2))
                .child(text!("book-unknown-author"));
        }
        let count = authors.len();
        for (index, name) in authors.iter().enumerate() {
            let comma = (index + 1 < count).then(|| {
                div()
                    .debug_selector(move || format!("book-author-comma-{index}"))
                    .a11y_hidden()
                    .text_color(c(t.colors.ink))
                    .child(ryn_text::list_separator().replace(' ', "\u{a0}"))
            });
            let author = name.clone();
            let link = div()
                .id(("book-author", index))
                .debug_selector(move || format!("book-author-{index}"))
                .when(can_save, |d| {
                    d.a11y(
                        gpui::A11y::labeled(gpui::Role::Button, name.clone())
                            .description(text!("book-author-description")),
                    )
                })
                // A target of 24 px without a change of the line.
                .py(px(1.))
                .my(px(-1.))
                .child(name.clone())
                .when(can_save, |d| {
                    d.cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.show_in_library(FacetKind::Author, &author, cx)
                        }))
                });
            line = line.child(div().flex().child(link).children(comma));
        }
        line
    }

    fn show_in_library(&mut self, kind: FacetKind, value: &str, cx: &mut Context<Self>) {
        self.state.show_in_library(kind, value);
        self.go(Screen::Library, cx);
        if self.state.screen == Screen::Library {
            self.desk.book_cursor = None;
            self.book.focus_books = true;
        }
        self.refresh(cx);
    }

    fn render_book_actions(
        &mut self,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &detail.row;
        let menu = self.desk.menu;
        let level = self.state.level();
        let action = PrimaryAction::of(row.readable, level.can_save(), row.percent_read);
        let primary = match action {
            PrimaryAction::ReadPrivately => ui::button("read", Kind::Primary)
                .size(Size::Large)
                .icon(Icon::EyeOff)
                .label(action.label())
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_reader_as(true, cx))),
            PrimaryAction::Read | PrimaryAction::ContinueReading | PrimaryAction::ReadAgain => {
                ui::button("read", Kind::Primary)
                    .size(Size::Large)
                    .icon(Icon::Play)
                    .label(action.label())
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.open_reader(window, cx)
                        }),
                    )
            }
            PrimaryAction::Open => ui::button("open", Kind::Primary)
                .size(Size::Large)
                .icon(Icon::OpenExternal)
                .label(action.label())
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_book(cx))),
        };
        let title = view::short_title(&row.title);
        let spoken = match action {
            PrimaryAction::Read => text!("book-action-read-spoken", title = title),
            PrimaryAction::ContinueReading => text!("book-action-continue-spoken", title = title),
            PrimaryAction::ReadPrivately => {
                text!("book-action-read-privately-spoken", title = title)
            }
            PrimaryAction::Open => text!("book-action-open-spoken", title = title),
            PrimaryAction::ReadAgain => text!("book-action-read-again-spoken", title = title),
        };
        let actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .mt(px(24.))
            .child(
                primary
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
                    .track_focus(&self.book.action_focus),
            );
        if !level.can_save() {
            return actions;
        }
        let status = ui::button("status", Kind::Normal)
            .size(Size::Large)
            .label(view::status_button(row.status))
            .caret()
            .pressed(menu == Some(Menu::Status))
            .build(t)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, view::status_button_spoken(row.status))
                    .expanded(menu == Some(Menu::Status)),
            )
            .text_size(px(13.5))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Status, cx)),
            );
        let status_menu = (menu == Some(Menu::Status)).then(|| {
            self.status_menu(t, detail, "status-menu", false, cx)
                .into_any_element()
        });
        let more = ui::button("more", Kind::Normal)
            .size(Size::Large)
            .icon(Icon::More)
            .tooltip(text!("book-more-actions"))
            .pressed(menu == Some(Menu::More))
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.book.more_sub.close();
                this.book.in_place = None;
                this.toggle_menu(Menu::More, cx)
            }));
        let more_menu = (menu == Some(Menu::More)).then(|| self.more_menu(t, detail, false, cx));
        actions
            .child(self.anchor(status, status_menu, 46., false))
            .when(level.is_admin(), |d| {
                d.child(
                    ui::button("edit-details", Kind::Normal)
                        .size(Size::Large)
                        .label(text!("book-edit-details"))
                        .build(t)
                        .a11y(
                            gpui::A11y::labeled(gpui::Role::Button, text!("book-edit-details"))
                                .description(text!("book-edit-details-spoken-tip")),
                        )
                        .text_size(px(13.5))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.open_edit(window, cx)
                        })),
                )
            })
            .child(self.anchor(more, more_menu, 46., true))
    }

    /// With `sub`, a choice says the new status: the focus goes back to the control that opened
    /// "More actions", which does not say it.
    pub(super) fn status_menu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        id: &'static str,
        sub: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let today = ryn_api::Timestamp::now();
        let finished = view::last_finish(detail);
        let choices = view::book_status_choices_after(&detail.row, finished, today);
        let wide = choices
            .iter()
            .any(|c| c.status == Some(ReadingStatus::CurrentlyReading) && c.sub.is_some());
        let menu = if sub {
            ui::submenu(
                t,
                id,
                &text!(
                    "book-menu-status-spoken",
                    title = view::short_title(&detail.row.title)
                ),
                self.book.more_sub.focused(),
            )
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| this.close_more_sub(cx)))
        } else {
            ui::menu(t, id)
        };
        let mut menu = menu
            .debug_selector(move || id.into())
            .min_w(px(if wide { STATUS_MENU_WIDE } else { STATUS_MENU }))
            .child(ui::menu_heading(t, text!("book-status-heading")));
        for (index, choice) in choices.into_iter().enumerate() {
            let mut a11y =
                gpui::A11y::labeled(gpui::Role::MenuItemRadio, choice.label).toggled(choice.chosen);
            if let Some(does) = view::status_choice_description(&choice, today) {
                a11y = a11y.description(does);
            }
            let lead = match choice.status {
                Some(status) => div()
                    .flex_none()
                    .size(px(8.))
                    .mx(px(4.))
                    .rounded_full()
                    .bg(c(status_dot(t, status))),
                None => div().flex_none().w(px(16.)),
            };
            if choice.status.is_none() {
                menu = menu.child(ui::menu_rule(t));
            }
            let status = choice.status;
            menu = menu.child(
                ui::menu_row_lines(
                    t,
                    (id, index),
                    lead,
                    choice.label,
                    choice.sub.as_deref(),
                    choice.chosen,
                )
                .a11y(a11y)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_more(cx);
                    if sub && this.state.reread_said(status).is_none() {
                        this.say_on_page(view::status_said(status));
                    }
                    this.set_status(status, cx)
                })),
            );
        }
        menu
    }

    pub(crate) fn more_menu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = view::short_title(&detail.row.title);
        let mut m = ui::menu(t, "more-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("book-more-menu-spoken", title = title),
            ))
            .debug_selector(|| "more-menu".into())
            // Otherwise, over Books finished of Stats, Left and Right move the focus to the next
            // tile behind the menu.
            .on_key_down(|event: &gpui::KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                }
            })
            .min_w(px(MORE_MENU_WIDTH))
            // A page that only holds the menu ([`Held`]) goes in the frame in which the menu
            // closes. Otherwise its first action has the focus for a frame, and Orca says "Read X"
            // in place of the book.
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| {
                this.book.more_sub.close();
                if !this.leave_held_page(cx) {
                    cx.propagate();
                }
            }));
        if in_place {
            m = m.child(ui::menu_heading(t, title).a11y_hidden());
        }
        self.more_items(t, detail, m, self.state.book_more_actions(detail), cx)
            .into_any_element()
    }

    pub(super) fn menu_place(&self) -> Option<InPlace> {
        if self.state.screen == Screen::Book {
            return None;
        }
        if !self.pointer_menu() {
            return self.book.in_place.map(|(_, place)| place);
        }
        match self.state.screen {
            Screen::Library => Some(match self.state.library.layout {
                Layout::List => InPlace::List,
                Layout::Grid => InPlace::Grid,
            }),
            Screen::Series => Some(InPlace::Series),
            _ => None,
        }
    }

    pub(super) fn pointer_menu(&self) -> bool {
        matches!(self.desk.menu, Some(Menu::Library(..)))
    }

    pub(super) fn open_page_of_menu(&mut self, after: AfterFocus, cx: &mut Context<Self>) -> bool {
        let Some((book, place)) = self.book.in_place.take() else {
            return false;
        };
        if self.state.screen == Screen::Book {
            return false;
        }
        match place {
            InPlace::Stats(tile) => {
                self.select_book_by(book, |s| s.open_book_from_stats(book, tile), cx)
            }
            InPlace::Grid | InPlace::List | InPlace::Series => self.select_book(book, cx),
        }
        self.book.after_focus = Some(after);
        cx.notify();
        true
    }

    pub(crate) fn open_book_menu_in_place(
        &mut self,
        book: BookId,
        place: InPlace,
        cx: &mut Context<Self>,
    ) {
        self.state.hold_book_menu(book);
        self.leave_highlights_of_other(book, cx);
        self.book.in_place = Some((book, place));
        self.book.more_sub.close();
        self.book.after_focus = None;
        self.book.held = Held::No;
        self.desk.menu = Some(Menu::More);
        self.load_detail(book, cx);
        cx.notify();
    }

    pub fn open_book_menu_over_library(&mut self, book: BookId, cx: &mut Context<Self>) {
        if self.state.book_away(book) {
            self.book_not_available(book, cx);
            return;
        }
        let place = match self.state.library.layout {
            Layout::List => InPlace::List,
            Layout::Grid => InPlace::Grid,
        };
        self.open_book_menu_in_place(book, place, cx);
    }

    pub fn open_book_menu_over_stats(&mut self, book: BookId, tile: usize, cx: &mut Context<Self>) {
        self.open_book_menu_in_place(book, InPlace::Stats(tile), cx);
    }

    pub fn open_more_status(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Status);
        cx.notify();
    }

    pub fn open_more_shelves(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Shelves);
        cx.notify();
    }

    pub fn open_more_rating(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Rating);
        cx.notify();
    }

    pub(crate) fn focus_book_of_menu(&mut self, kept: bool, cx: &mut Context<Self>) {
        let Some((book, place)) = self.book.in_place.take() else {
            return;
        };
        match place {
            InPlace::Stats(tile) if self.state.screen == Screen::Stats => {
                self.state.stats.back_tile = Some(tile);
            }
            InPlace::Grid | InPlace::List if self.state.screen == Screen::Library => {
                self.desk.book_cursor = kept.then_some(book);
                self.book.focus_books = true;
            }
            _ => {}
        }
        cx.notify();
    }

    pub(crate) fn book_menu_in_place(&self) -> Option<(BookId, InPlace)> {
        let (book, place) = self.book.in_place?;
        let screen = match place {
            InPlace::Stats(_) => Screen::Stats,
            InPlace::Grid | InPlace::List => Screen::Library,
            InPlace::Series => Screen::Series,
        };
        (self.desk.menu == Some(Menu::More) && self.state.screen == screen).then_some((book, place))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn with_book_menu(
        &self,
        t: &Theme,
        element: impl IntoElement,
        book: BookId,
        left: f32,
        top: f32,
        at_left: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let detail = match self.book_menu_in_place() {
            Some((held, _)) if held == book => self.state.held_menu_detail(book).cloned(),
            _ => None,
        };
        let Some(detail) = detail else {
            return element.into_any_element();
        };
        let menu = self.more_menu(t, &detail, true, cx);
        menu_beside(element, menu, left, top, at_left)
    }

    pub(super) fn reveal_book_file(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        self.call(
            None,
            |reason| ryn_text::text!("book-file-not-shown", reason = reason),
            cx,
            move |backend| ryn_view::book::actions::reveal_book_file(backend, &target),
            |_, path, cx| cx.reveal_path(&path),
        );
    }

    fn well_stats(&self, detail: &BookDetail) -> Vec<view::Stat> {
        if self.state.can_save() {
            view::stats(detail)
        } else {
            view::guest_stats(detail, self.state.sees())
        }
    }

    fn render_well(
        &self,
        t: &Theme,
        detail: &BookDetail,
        rating_under: bool,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let row = &detail.row;
        let can_save = self.state.can_save();
        let sees = self.state.sees();
        let stats = self.well_stats(detail);
        if stats.is_empty() && !sees.rating {
            return None;
        }
        let larger = crate::a11y::larger_text(cx).is_on();
        let mut figures = div()
            .debug_selector(|| "book-stats".into())
            .flex()
            .items_end()
            .when(larger, |d| d.gap_x(px(28.)).gap_y(px(16.)))
            .when(larger && rating_under, |d| d.flex_wrap())
            .when(!larger, |d| d.gap(px(WELL_GAP)));
        for (index, stat) in stats.into_iter().enumerate() {
            let spoken = stat.spoken();
            let tip = stat.tip;
            let id: gpui::ElementId = if index == 0 {
                "well-progress".into()
            } else {
                ("book-stat", index).into()
            };
            let figure = div()
                .id(id)
                .debug_selector(move || format!("book-stat-{index}"))
                .when_some(tip, |d, tip| {
                    d.tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.into())).into())
                })
                // A figure keeps the width of its text, as `flex: 1` does in CSS.
                .when(!larger, |d| d.flex_1().min_w(gpui::Length::Auto))
                .when(larger, |d| d.flex_none())
                .flex()
                .flex_col()
                .items_start()
                .child(
                    div()
                        .debug_selector(move || format!("book-stat-value-{index}"))
                        .text_size(px(20.))
                        .line_height(px(26.))
                        .font_weight(FontWeight(600.))
                        .tnum()
                        .whitespace_nowrap()
                        .a11y_hidden()
                        .child(stat.value),
                )
                .child(
                    ui::sm(t)
                        .whitespace_nowrap()
                        .a11y_hidden()
                        .child(stat.label),
                );
            figures = if index == 0 && can_save {
                figures.child(
                    figure
                        .a11y(
                            gpui::A11y::labeled(gpui::Role::Button, spoken)
                                .description(text!("book-well-progress-description")),
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            crate::input::count_field_act(window, cx);
                            this.set_book_tab(BookTab::Details, window, cx);
                            this.focus_progress_later(window, cx);
                        })),
                )
            } else {
                figures.child(figure.a11y(gpui::A11y::labeled(gpui::Role::Label, spoken).plain()))
            };
        }
        let label = if can_save {
            text!("book-your-rating-small")
        } else {
            text!("book-stat-rating")
        };
        let rating = div()
            .id("well-rating")
            .debug_selector(|| "book-rating".into())
            .flex()
            .flex_none()
            .flex_col()
            .items_end()
            .child(ui::stars_text(t, row.rating, WELL_STAR).h(px(26.)))
            .child(ui::sm(t).child(label))
            .when(can_save, |d| {
                d.a11y(
                    gpui::A11y::labeled(
                        gpui::Role::Button,
                        text!(
                            "book-well-rating-spoken",
                            rating = ryn_view::format::rating_words(row.rating)
                        ),
                    )
                    .description(text!("book-well-rating-description")),
                )
                .cursor_pointer()
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.set_book_tab(BookTab::Review, window, cx);
                    this.focus_rating_later(window, cx);
                }))
            });
        let rating = sees.rating.then_some(rating);
        let well = div()
            .debug_selector(|| "book-well".into())
            .mt(px(24.))
            .px(px(20.))
            .py(px(18.))
            .rounded(px(12.))
            .bg(c(t.colors.well))
            .flex()
            .flex_col()
            .gap(px(16.))
            .when(sees.progress, |d| {
                // Hidden: otherwise a new status Read makes Orca say a bare "100 percent".
                d.child(ui::meter_hidden(t, row.percent_read.unwrap_or(0.), 6.))
            });
        Some(if rating_under {
            well.child(figures)
                .children(rating.map(|rating| div().flex().justify_end().child(rating)))
        } else if larger {
            well.child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(figures)
                    .children(rating),
            )
        } else {
            well.child(figures.children(rating))
        })
    }

    pub(super) fn focus_progress_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_later(PageField::Progress, window, cx);
    }

    fn focus_rating_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_later(PageField::Rating, window, cx);
    }

    fn focus_later(&mut self, field: PageField, window: &mut Window, cx: &mut Context<Self>) {
        self.book.rating_timer = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(RATING_FOCUS_AFTER).await;
            let _ = this.update(cx, |this, cx| {
                this.book.focus_field = Some(field);
                cx.notify();
            });
        });
    }

    /// `covered`: this frame shows a sheet or an alert, which keeps the focus.
    pub(crate) fn focus_field_of_page(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = self.book.focus_field.take() else {
            return;
        };
        let covered = covered || self.desk.menu.is_some() || self.desk.sidebar_open;
        if covered || self.state.screen != Screen::Book {
            return;
        }
        let (tab, focus) = match field {
            PageField::Progress => (BookTab::Details, self.inputs.progress.focus_handle(cx)),
            PageField::Rating => (BookTab::Review, self.book.rating_focus.clone()),
        };
        if self.state.shown_book_tab() == tab {
            // A change in a frame asks for no new frame.
            cx.defer_in(window, move |_, window, cx| {
                window.focus(&focus);
                cx.notify();
            });
        }
    }

    fn render_book_tabs(
        &self,
        t: &Theme,
        detail: &BookDetail,
        shown: BookTab,
        cx: &mut Context<Self>,
    ) -> Div {
        let tabs = view::tabs(detail, self.state.can_save());
        let order: Vec<BookTab> = tabs.iter().map(|(tab, _, _)| *tab).collect();
        let mut bar = ui::tab_bar(t)
            .debug_selector(|| "book-tabs".into())
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                text!("book-tabs-spoken"),
            ))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    let now = order.iter().position(|tab| *tab == shown).unwrap_or(0);
                    let Some(next) = ui::choice_move(event, now, order.len()) else {
                        return;
                    };
                    this.show_book_tab(order[next], false, window, cx);
                    // The Highlights tab gives the focus to its list: the arrow keys keep it on the
                    // tabs.
                    window.focus(&this.book.tabs_focus);
                    cx.stop_propagation();
                }),
            )
            .mt(px(28.));
        for (index, (tab, label, count)) in tabs.into_iter().enumerate() {
            bar = bar.child(ui::roving(
                ui::underline_tab(t, ("book-tab", index), label, count, tab == shown)
                    .debug_selector(move || format!("book-tab-{index}"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.set_book_tab(tab, window, cx)
                    })),
                tab == shown,
                &self.book.tabs_focus,
            ));
        }
        bar
    }

    fn render_overview(
        &mut self,
        t: &Theme,
        detail: &BookDetail,
        long_description: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &detail.row;
        let can_save = self.state.can_save();
        let mut d = div()
            .debug_selector(|| "book-overview".into())
            .flex()
            .flex_col();
        if let Some(description) = &detail.description {
            let text = plain_text(description);
            let open = self.book.description_open == Some(row.id);
            d = d.child(description_text(text, open || !long_description).mt(px(20.)));
            if long_description {
                let book = row.id;
                let more = ui::button("book-description-more", Kind::Link)
                    .size(Size::Small)
                    .label(if open {
                        text!("book-description-less")
                    } else {
                        text!("book-description-more")
                    })
                    .build(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.book.description_open = (!open).then_some(book);
                        cx.notify();
                    }));
                d = d.child(div().flex().mt(px(4.)).ml(px(-6.)).child(more));
            }
        }
        if can_save || !row.shelves.is_empty() {
            let mut chips = div()
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Group,
                    text!("book-shelves-of-book"),
                ))
                .flex()
                .flex_wrap()
                .gap(px(8.));
            for (index, shelf) in row.shelves.iter().enumerate() {
                let name = shelf.clone();
                chips = chips.child(
                    ui::round_chip(t, ("book-shelf", index), shelf, None, false)
                        .a11y(
                            gpui::A11y::labeled(gpui::Role::Button, shelf.clone())
                                .description(text!("book-shelf-chip-description")),
                        )
                        .when(can_save, |d| {
                            d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.show_in_library(FacetKind::Shelf, &name, cx)
                            }))
                        }),
                );
            }
            if can_save {
                let add = ui::add_chip(t, "add-to-shelf", text!("book-add-to-shelf")).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Shelves, cx)),
                );
                let menu = (self.desk.menu == Some(Menu::Shelves))
                    .then(|| self.shelves_menu(t, detail, cx));
                chips = chips.child(self.anchor(add, menu, 34., false));
            }
            d = d.child(
                div()
                    .debug_selector(|| "book-shelves".into())
                    .mt(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(ui::h3(t, text!("book-shelves")))
                    .child(chips),
            );
        }
        let history = view::history(&detail.reads);
        if self.state.shows_reading_history() && !history.is_empty() {
            let count = history.len();
            let mut list = div()
                .debug_selector(|| "book-history".into())
                .mt(px(24.))
                .flex()
                .flex_col()
                .child(ui::h3(t, text!("book-reading-history")).pb(px(8.)));
            for (index, line) in history.into_iter().enumerate() {
                let dot = match line.outcome {
                    ReadOutcome::InProgress => t.colors.accent,
                    ReadOutcome::Finished | ReadOutcome::Abandoned => t.colors.ctrl_line,
                };
                let stars = line.rating.map(|rating| {
                    div()
                        .text_color(c(t.colors.star))
                        .child(view::rating_stars(rating))
                });
                let dates = ui::sm(t)
                    .flex()
                    .gap(px(4.))
                    .tnum()
                    .child(line.dates.clone())
                    .when(stars.is_some() && !line.dates.is_empty(), |d| d.child("·"))
                    .when_some_child(stars);
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .py(px(11.))
                        .border_t_1()
                        .border_color(c(t.colors.line))
                        .when(index + 1 == count, |d| d.border_b_1())
                        .child(div().flex_none().size(px(8.)).rounded_full().bg(c(dot)))
                        .child(line.label)
                        .when_some(line.note, |d, note| {
                            d.child(ui::sm(t).text_color(c(t.colors.ink_2)).child(note))
                        })
                        .child(div().flex_1())
                        .child(dates),
                );
            }
            d = d.child(list);
        }
        d
    }

    pub(crate) fn shelves_menu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.shelves_list(t, detail, false, cx).into_any_element()
    }

    pub(super) fn shelves_list(
        &self,
        t: &Theme,
        detail: &BookDetail,
        sub: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let menu = if sub {
            ui::submenu(
                t,
                "more-shelves-menu",
                &text!(
                    "book-menu-shelves-spoken",
                    title = view::short_title(&detail.row.title)
                ),
                self.book.more_sub.focused(),
            )
            .debug_selector(|| "more-shelves-menu".into())
            .min_w(px(MoreSub::Shelves.width()))
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| this.close_more_sub(cx)))
        } else {
            ui::menu(t, "shelves-menu")
                .debug_selector(|| "shelves-menu".into())
                .min_w(px(260.))
        };
        let mut menu = menu
            .max_h(px(400.))
            .overflow_y_scroll()
            .child(ui::menu_heading(t, text!("book-shelves-menu")));
        for (index, (name, on)) in self
            .state
            .book_shelf_choices(detail)
            .into_iter()
            .enumerate()
        {
            let shelf = name.clone();
            let mut a11y = gpui::A11y::new(gpui::Role::MenuItemCheckBox).toggled(on);
            // On the first shelf: Orca says the name of a menu as the focus goes into it, not its
            // description.
            if index == 0 {
                a11y = a11y.description(text!("book-shelves-menu-after"));
            }
            let item = ui::menu_check(t, SharedString::from(format!("shelf-{name}")), &name, on)
                .a11y(a11y)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_shelf(shelf.clone(), !on, cx)
                }));
            menu = menu.child(if index == 0 {
                item.track_focus(&self.book.shelves_focus)
            } else {
                item
            });
        }
        menu.child(ui::menu_rule(t)).child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .p(px(6.))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .child(self.inputs.shelf_name.clone()),
                )
                .child(
                    ui::button("add-shelf", Kind::Normal)
                        .size(Size::Small)
                        .label(text!("book-shelf-add"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            let name = this.inputs.shelf_name.read(cx).text();
                            this.add_shelf(name, cx);
                        })),
                ),
        )
    }

    fn load_voice_name(&mut self, detail: &BookDetail, cx: &mut Context<Self>) {
        let Some(request) = self.state.book.voice_name_request(detail) else {
            return;
        };
        let voice = request.voice.clone();
        self.call(
            None,
            |reason| ryn_text::text!("book-details-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::book::actions::load_voice_name(backend, &request),
            move |view, name, _| {
                if let Some(name) = name {
                    view.state.book.voice_names.insert(voice, name);
                }
            },
        );
    }

    pub(crate) fn detail_loaded(&mut self, detail: &BookDetail, cx: &mut Context<Self>) {
        let book = detail.row.id;
        let field = self.inputs.review.read(cx).text();
        let library = self.library();
        let fields = self
            .state
            .book
            .apply_detail_fields(library.clone(), detail, &field);
        if fields.flush {
            self.book.review_timer = Task::ready(());
        }
        if let Some(save) = fields.save {
            self.send_review(save, false, cx);
        }
        if let Some(review) = fields.review {
            self.inputs.review.update(cx, |input, cx| match review {
                ReviewField::Sync(text) => input.sync_text(&text, cx),
                ReviewField::Set(text) => input.set_text(&text, cx),
            });
        }
        if let Some(library) = library.clone() {
            let target = BookTarget { library, book };
            crate::shared::unsaved_notes(cx).open_review(&target, &self.state.book.review);
        }
        if !self.state.book.review.unstored().is_empty() {
            self.retry_reviews_later(cx);
        }
        self.fill_progress(library, &detail.row, cx);
        self.load_device_files(book, cx);
        self.load_page_starts(book, cx);
        self.load_audiobook(book, cx);
        self.load_voice_name(detail, cx);
        if self.state.shown_book_tab() == BookTab::Accessibility {
            self.load_accessibility(cx);
        }
    }

    pub(crate) fn render_book_alert(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.book.share.is_some() {
            return self.render_share_sheet(t, cx);
        }
        let shown = self.state.acts_on_book() || self.book.alert_in_place;
        if self.state.book.send_progress.is_some() && shown {
            return self.render_send_progress_alert(t, cx);
        }
        if self.state.book.confirm_device_removal.is_some() && shown {
            return self.render_remove_device_alert(t, window, cx);
        }
        if self.state.book.confirm_send_again.is_some() && shown {
            return self.render_send_again_alert(t, window, cx);
        }
        if !self.state.book.confirm_remove || !shown {
            return None;
        }
        let (title, text) = self.state.book_remove_alert()?;
        let remove =
            sheet::alert_button(t, "alert-remove", Kind::Danger, text!("book-remove-button"))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.remove_book(cx);
                    let in_place = std::mem::take(&mut this.book.alert_in_place);
                    if !in_place {
                        let next = this.state.screen_after_removal();
                        this.go(next, cx);
                    }
                    window.focus(&this.focus.main);
                    if in_place {
                        this.focus_book_of_menu(false, cx);
                    }
                    if this.state.screen == Screen::Library {
                        this.desk.book_cursor = None;
                        this.book.focus_books = true;
                    }
                }));
        let cancel = sheet::alert_button(t, "alert-cancel", Kind::Normal, text!("book-cancel"))
            .on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_book_alert(window, cx)),
            );
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "remove-scrim",
                    id: "remove-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![remove.into_any_element(), cancel.into_any_element()],
                },
                &self.book.alert_focus,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.cancel_book_alert(window, cx)),
            )
            .into_any_element(),
        )
    }

    fn render_send_progress_alert(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (title, text, button) = self.state.send_progress_alert()?;
        let send = sheet::alert_button(t, "alert-send-progress", Kind::Primary, button).on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.focus.main);
                if std::mem::take(&mut this.book.alert_in_place) {
                    this.focus_book_of_menu(true, cx);
                }
                this.send_progress(cx);
            }),
        );
        let cancel = sheet::alert_button(t, "alert-cancel", Kind::Normal, text!("book-cancel"))
            .on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_book_alert(window, cx)),
            );
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "send-progress-scrim",
                    id: "send-progress-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![send.into_any_element(), cancel.into_any_element()],
                },
                &self.book.alert_focus,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.cancel_book_alert(window, cx)),
            )
            .into_any_element(),
        )
    }

    fn cancel_book_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.cancel_removal();
        self.state.cancel_send_progress();
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }
}

pub(super) fn status_dot(t: &Theme, status: ReadingStatus) -> crate::theme::Rgba {
    match status {
        ReadingStatus::CurrentlyReading => t.colors.accent,
        ReadingStatus::Read => t.colors.positive,
        ReadingStatus::DidNotFinish => t.colors.negative,
        ReadingStatus::ToRead | ReadingStatus::NextUp => t.colors.ctrl_line,
    }
}

pub(super) fn big_star(t: &Theme, fill: Star) -> Div {
    let glyph = |colour: crate::theme::Rgba| {
        div()
            .flex()
            .justify_center()
            .w(px(32.))
            .h(px(32.))
            .text_size(px(24.))
            .line_height(px(32.))
            .text_color(c(colour))
            .child("★")
    };
    let base = if fill.is_full() {
        t.colors.star
    } else {
        t.colors.ctrl_line
    };
    // The glyph is about 24 px wide in the middle of the 32 px box.
    let (glyph_width, margin) = (24., 4.);
    div()
        .relative()
        .size(px(32.))
        .child(glyph(base))
        .when(fill.is_part(), |d| {
            d.child(
                div()
                    .debug_selector(|| "big-star-part".into())
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(margin + glyph_width * fill.share()))
                    .h(px(32.))
                    .overflow_hidden()
                    .child(glyph(t.colors.star)),
            )
        })
}

#[cfg(test)]
#[path = "screen_tests.rs"]
mod tests;
