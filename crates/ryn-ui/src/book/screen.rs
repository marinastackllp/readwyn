//! The book (`Book.dc.html` and its tabs): the toolbar, the cover, the title, the
//! actions, the reading well, then the tabs Overview, Highlights, Review, and Details.
//! A Guest Mac sees the book without the well, the Highlights tab, and the Review tab
//! (`BookGuest.dc.html`). The Details tab is in `super::details`.

use ryn_api::{BookRow, DeviceFile, ReadOutcome};
use ryn_text::text;
use ryn_view::book as view;
use ryn_view::book::ReviewField;
use ryn_view::state::{PrimaryAction, Star};

use super::loading;
use super::submenus::{MoreGeometry, MoreSub};
use crate::book::held::Held;
use crate::ui::OptionalChild;
use crate::window::prelude::*;

/// The cover width (`flex: 0 1 240px; min-width: 180px`).
const COVER: f32 = 240.0;
const COVER_MIN: f32 = 180.0;
/// The column beside the cover: 480 px wide at least before the cover shrinks, 720 px
/// at most.
const MAIN_MIN: f32 = 480.0;
const MAIN_MAX: f32 = 720.0;
const GAP: f32 = 44.0;
/// The padding of the page (`padding: 20px 40px 48px`).
const PAD_X: f32 = 40.0;
const PAD_TOP: f32 = 20.0;
const PAD_BOTTOM: f32 = 48.0;
const SEARCH_WIDTH: f32 = 300.0;
pub(super) const REVIEW_DELAY: Duration = Duration::from_millis(1000);
/// The time between a save of a review that failed and the next try: the time after which
/// the app checks again if the other Mac can be reached.
pub(super) const REVIEW_RETRY: Duration = Duration::from_secs(ryn_api::server::RETRY_SECONDS);
/// The time between the Review tab that the rating of the well shows and the focus on its
/// slider: Orca handles the new tab first (`BookScreen::rating_timer`).
const RATING_FOCUS_AFTER: Duration = Duration::from_millis(400);

/// The layout of the book screen: the sides, the gap, and the two columns. A stacked
/// page has the cover beside the title, and the column under them takes the room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookLayout {
    pub pad: f32,
    pub gap: f32,
    pub columns: (f32, f32),
    pub stacked: bool,
}

/// The size of a star of the reading well, and the smallest gap before the rating.
const WELL_STAR: f32 = 18.;
const WELL_GAP: f32 = 16.;

/// Whether the figures of the reading well and the rating fit in one row of the column of
/// a window `width` wide: each figure takes the wider of its value and its label, with the
/// gaps of the row and the padding of the well. If they do not fit, the rating goes under
/// the figures, at the right: without Larger text too, for example "about 13 h" of a long
/// book in the narrowest window. With Larger text the gaps of the figures are 28 px, and
/// the gap before the rating is 16 px or more.
fn well_fits(window: &Window, t: &Theme, detail: &BookDetail, width: f32, cx: &App) -> bool {
    const PADDING: f32 = 2. * 20.;
    let larger = crate::a11y::larger_text(cx).is_on();
    let gap = if larger { 28. } else { WELL_GAP };
    let family = t.text.body.family;
    let main = book_layout(width, larger).columns.1;
    let stats = view::stats(detail);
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

/// The lines of a description that the Overview tab shows before "More"
/// (`BookLongDescription.dc.html`): a longer description would push the shelves and "Add
/// to shelf" below the window.
const DESCRIPTION_LINES: usize = 6;

/// What the window measured for the body of the book page.
#[derive(Debug, Clone, Copy)]
struct Measured {
    /// The figures of the well and the rating do not fit in one row.
    rating_under: bool,
    /// The description takes more than `DESCRIPTION_LINES` lines.
    long_description: bool,
    /// A row of a copy on a device has no room for its value and "Remove from device"
    /// side by side: the button goes under the value.
    device_action_under: bool,
}

/// Whether a row of a copy of `files` on a device has no room for its value whole and
/// "Remove from device" beside it, in a column `width` wide (`ui::dl_row`): the format, the
/// name of the device, and the note of the send. The note keeps its width, so the name
/// took the cut ("K…").
fn device_action_under(window: &Window, t: &Theme, files: &[DeviceFile], width: f32) -> bool {
    // The gap of the row before the value and before the action.
    const ROW_GAPS: f32 = 2. * 12.;
    // The badge of the format (`ui::format_badge`): 6 px of padding and the 1 px edge at
    // each side, and the 8 px after it. The note stands 4 px after the name.
    const BADGE_CHROME: f32 = 2. * 6. + 2. + 8.;
    const NOTE_GAP: f32 = 4.;
    // A small button: 10 px of padding and the 1 px edge at each side.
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

/// Whether the description of `detail` takes more than `DESCRIPTION_LINES` lines in a
/// column `width` wide. Each paragraph starts a line, and an empty line between two
/// paragraphs counts too.
fn description_is_long(window: &Window, detail: &BookDetail, width: f32) -> bool {
    let Some(description) = &detail.description else {
        return false;
    };
    let text = plain_text(description);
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

/// The layout at `width`. With Larger text (`BookLarger.dc.html`) the sides and the gap
/// are 32 px and the cover is 168 px, so that the actions keep one row. If the column
/// beside that cover would be narrower than `MAIN_MIN` (480 px; from 150 %), the page
/// stacks: a cover of 120 px beside the title, the authors, and the facts, and the
/// actions, the reading card, and the tabs under them at the whole width
/// (`BookLarger150.dc.html`).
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

/// What the page of a book opens once its first action has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AfterFocus {
    MoreMenu,
    EditDetails,
    /// "Set progress…" of the menu of a book over the library: the Details tab, with the
    /// focus in the progress field.
    Progress,
    /// "Highlights" of the menu of a book over the library: the Highlights tab, with the
    /// focus on its first highlight.
    Highlights,
}

/// Where the Menu key opened "More actions" of a book over its screen, without the page of
/// the book: a tile of the grid (`LibraryBookMenuKey.dc.html`), a row of the List view
/// (`LibraryListBookMenu.dc.html`), or the tile `n` of Books finished of Stats
/// (`StatsBookMenu.dc.html`). A right click opens the menu of a book at the pointer over
/// the library or the page of a series (`crate::library::book_menu`): its actions run over
/// that screen too, and `Series` is the page of a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InPlace {
    Grid,
    List,
    Stats(usize),
    Series,
}

/// The width of "More actions" (`BookMenu.dc.html`). A longer item (a translation) makes
/// the menu wider: each item shows whole.
const MORE_MENU_WIDTH: f32 = 280.;
/// The room that "More actions" leaves above and below it in the window.
pub(super) const MENU_MARGIN: f32 = 8.;
/// The width of the status menu with the second lines of a finished book
/// (`BookStatusReread.dc.html`), and without them (`BookStatus.dc.html`).
pub(crate) const STATUS_MENU_WIDE: f32 = 290.;
const STATUS_MENU: f32 = 250.;

pub(crate) struct BookScreen {
    pub(crate) review_timer: Task<()>,
    /// The wait after a save of a review that failed, until the reviews that are not saved
    /// go to the library again.
    pub(crate) review_retry: Task<()>,
    pub(crate) alert_focus: FocusHandle,
    /// The focus of the first action of the page ("Read", "Continue reading", "Read again",
    /// or "Open"). A page that a book opens takes the focus there at its first frame with the
    /// detail (`focus_action`), and again when the reader closes back to it: the control
    /// that opened the page (a book of the grid, a search result) is gone.
    pub(crate) action_focus: FocusHandle,
    pub(crate) focus_action: bool,
    /// What the page does in the frame after its first action took the focus: open "More
    /// actions" (the key of the menu of a book of the library), or the sheet "Edit details"
    /// (⌘E in the reader).
    pub(crate) after_focus: Option<AfterFocus>,
    /// ⌘E on a book of the library: the book whose page shows with the sheet "Edit
    /// details" once its detail is loaded (`LibraryWindow::open_held_edit`). Until then the
    /// library shows, and the book keeps the focus.
    pub(crate) edit_waiting: Option<BookId>,
    /// The typed notes that the library did not store (`crate::book::typed_notes`).
    pub(crate) unstored_notes: ryn_view::book::UnstoredNotes,
    /// The page holds a menu or a sheet for a book of the library ([`Held`]).
    pub(crate) held: Held,
    /// The books of the library take the focus at the next frame: Escape left the page of
    /// a book, and the cursor is on that book.
    pub(crate) focus_books: bool,
    /// The next question for the state of an audiobook that is being created.
    pub(crate) audiobook_poll: Task<()>,
    /// The voice whose sample plays in the sheet "Create audiobook".
    pub(crate) audiobook_sample: ryn_view::listen::sample::VoiceSample,
    /// The focus of the tabs of the page (Overview, Highlights, Review, Details,
    /// Accessibility): the shown tab holds it, and the tabs are one tab stop.
    pub(crate) tabs_focus: FocusHandle,
    /// The focus of the first shelf of the menu "Add to shelf": the menu opens on its
    /// shelves, so that the arrow keys go through them.
    pub(crate) shelves_focus: FocusHandle,
    /// What a screen reader hears after a change of the page that nothing else says: a
    /// new status, a shelf. Each change is a node of its own, numbered by `said_count`.
    pub(crate) said: Option<String>,
    pub(crate) said_count: usize,
    /// The words that the page said of its book as it opened: they stay while the page
    /// shows. Otherwise a new status or progress changes them, and a screen reader says the
    /// book again after each change (`docs/ui/accessibility.md`, "The robots").
    pub(crate) spoken: Option<(BookId, String)>,
    /// The focus of the slider "Your rating" of the Review tab: the rating of the well
    /// gives the focus to it.
    pub(crate) rating_focus: FocusHandle,
    /// The rating under the pointer on the stars of the Review tab: the stars show its fill
    /// until the pointer leaves them (`BookReviewHover.dc.html`).
    pub(crate) rating_hover: Option<u8>,
    /// The rating of the well shows the Review tab, and the slider of the tab takes the
    /// focus a moment later ([`RATING_FOCUS_AFTER`]). Orca handles a focus before a new tab
    /// that came with it or just before it: it takes the new tab after the focus on the
    /// slider, and the arrow keys then change the slider in silence
    /// (`docs/ui/accessibility.md`, "The robots").
    pub(crate) rating_timer: Task<()>,
    /// The shown tab takes the focus at the next frame of the Details tab: "Remove from
    /// device" takes its button away, and otherwise the focus falls to the window
    /// (`docs/ui/accessibility.md`, "The robots").
    pub(crate) focus_tabs: bool,
    /// The end of the status "Kept on this computer" of "Available offline".
    pub(crate) offline_said: Task<()>,
    /// The focus of the body of the page, under the toolbar: "Read", the tabs, and "More
    /// actions". It is no tab stop. The menu key opens "More actions" only while the focus
    /// is in the body, not from a button of the sidebar (`docs/ui/accessibility.md`, "The
    /// robots").
    pub(crate) page_focus: FocusHandle,
    /// The focus of "Change…" of the section in the 3D library, on the Details tab: Escape
    /// on the section menu that it opened gives the focus back to it.
    pub(crate) section_change_focus: FocusHandle,
    /// The open submenu of "More actions", and how the pointer opens and closes it
    /// (`crate::book::submenus`).
    pub(crate) more_sub: ui::SubmenuPointer<MoreSub>,
    /// The rest of the pointer that runs on "More actions" ([`ui::SubmenuPointer::moved`]).
    pub(crate) more_rest: Task<()>,
    /// The book whose "More actions" the Menu key opened over the library or Stats, and
    /// where ([`InPlace`]). The menu shows once the detail of the book is loaded.
    pub(crate) in_place: Option<(BookId, InPlace)>,
    /// The alert of "Remove from library…" came from a menu over the library or Stats: it
    /// shows over that screen.
    pub(crate) alert_in_place: bool,
    /// The sheet "Create audiobook" came from a menu over the library or Stats: it shows
    /// over that screen, and the book takes the focus back when it closes.
    pub(crate) voice_in_place: bool,
    /// The sheet "Split into books" came from a menu over the library or Stats: the book
    /// takes the focus back when it closes.
    pub(crate) split_in_place: bool,
    /// The screen on which `said` is said: the library and Stats say what their menu of a
    /// book changed, and a page that shows again does not say it again.
    pub(crate) said_on: Option<Screen>,
    /// Where the last frame drew "More actions" ([`MoreGeometry`]).
    pub(crate) more_geometry: std::rc::Rc<std::cell::Cell<MoreGeometry>>,
    /// The height of the layout of the window in this frame: "More actions" is never
    /// higher than the window less 8 px above and below it, and its items scroll.
    pub(crate) window_height: f32,
    /// The book whose long description shows in full ("More" of the Overview tab).
    pub(crate) description_open: Option<BookId>,
    /// The book whose skeleton shows: its detail did not come within `skeleton_delay`
    /// (`BookLoadingSkeleton.dc.html`, `crate::book::loading`).
    pub(crate) skeleton: Option<BookId>,
    /// The wait of `skeleton_delay` after the last load of a detail.
    pub(crate) skeleton_timer: Task<()>,
    /// The wait before the skeleton: [`ui::SKELETON_DELAY`]. A capture of the page before
    /// the threshold holds it longer (`LibraryWindow::set_skeleton_delay`).
    pub(crate) skeleton_delay: Duration,
    /// The open sheet "Share your review" (`crate::book::share`).
    pub(crate) share: Option<crate::book::share::ShareSheet>,
    /// The image cache of the cover of the last book that the page showed
    /// (`LibraryWindow::cover_cache`). It stays when the page goes: the page shows again
    /// after the reader closes, and a cover that went with the page was decoded again. On
    /// 2026-12-15 in the macOS VM, at 10,000 books, these decodes raised the resident memory
    /// of the app by 3 to 4 MB in the second visit of the screens
    /// (`docs/engine/performance.md`, "Growth from the first to the third visit").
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
            unstored_notes: Default::default(),
            held: Held::No,
            focus_books: false,
            audiobook_poll: Task::ready(()),
            audiobook_sample: Default::default(),
            tabs_focus: cx.focus_handle(),
            shelves_focus: cx.focus_handle(),
            said: None,
            said_count: 0,
            spoken: None,
            rating_focus: cx.focus_handle().tab_stop(true),
            rating_hover: None,
            rating_timer: Task::ready(()),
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
        // "Library" alone is the name of the place of the sidebar too: a screen reader hears
        // what the button does, and its key.
        let back = ui::button("back-to-library", Kind::Ghost)
            .icon(Icon::Back)
            .label(text!("book-back-library"))
            .build(t)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    if self.state.back_target() == Screen::Stats {
                        text!("book-back-stats-spoken")
                    } else {
                        text!("book-back-library-spoken")
                    },
                )
                .shortcut(crate::keys::label("⌘[")),
            )
            // The library shows again with the focus on the book of the page, not on the
            // search at the top (`docs/ui/accessibility.md`, "The robots").
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.leave_book_page(cx);
                cx.notify();
            }));
        // The search searches the library: a press in it goes there.
        let search = div()
            .flex_shrink()
            .min_w_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.go(Screen::Library, cx);
                    this.focus_search(window, cx);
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
        // A page that only holds a menu or a sheet for a book of the library says nothing:
        // otherwise the menu is heard with the words of the page, and the reader cannot
        // tell the page from the menu (`docs/ui/accessibility.md`, "The robots"). Read before
        // `watch_held`, so that the frame in which the page lets go says nothing either.
        let held = self.book.held != Held::No;
        let body = match self.state.book.detail.clone() {
            Some(detail) if Some(detail.row.id) == self.state.book.selected => {
                if std::mem::take(&mut self.book.focus_action) {
                    // The page opens, or the reader closed: it says its book again.
                    self.book.spoken = None;
                    window.focus(&self.book.action_focus);
                    // A menu or a sheet opens after this frame, so that it gives the
                    // focus back to the action when it closes.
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
                let measured = Measured {
                    rating_under: !well_fits(window, t, &detail, width, cx),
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
        // The page says that it opened, and which book it shows: the focus goes to its
        // first action, whose name alone does not say the book (`docs/ui/accessibility.md`,
        // "The robots"). Each book is a node of its own, so the next book is spoken too.
        // The words stay those of the opening: a new status or progress is said once, by
        // its button or by the status of the page, and not again in the words of the book.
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
        let spoken = shown.map(|(book, now)| {
            let words = match &self.book.spoken {
                Some((opened, words)) if *opened == book => words.clone(),
                _ => {
                    self.book.spoken = Some((book, now.clone()));
                    now
                }
            };
            div()
                .id(("book-spoken", book.0 as usize))
                .absolute()
                .size_0()
                .a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(words)
                        .live(gpui::Live::Polite),
                )
        });
        // A change that nothing else on the page says: a new status, a shelf. Each change
        // is a node of its own, so a screen reader speaks it once.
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

    /// What the page of a book, or the menu of a book over the library or Stats, said last
    /// to a screen reader (`say_on_page`), on `screen`: a live status, a node of its own for
    /// each change, so that a screen reader speaks it once. A page that shows again does not
    /// say what the library said, nor the library what the page said.
    pub(crate) fn book_said(&self, screen: Screen) -> Option<Stateful<Div>> {
        if self.book.said_on.is_some_and(|on| on != screen) {
            return None;
        }
        let words = self.book.said.clone()?;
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
        let can_save = self.state.can_save();
        let on_device = view::on_device_line(self.state.book.device_files_of(row.id));
        let side = loading::cover_column(cover_width)
            .child(loading::book_cover(
                t,
                row,
                cover_width,
                &self.cover_cache(row.id, cx),
            ))
            // "On Kobo Clara 2E" opens the Details tab: its file on the device, with
            // "Remove from device".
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
        // The title, the authors, and the facts: beside the cover of a stacked page.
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
        if can_save {
            main = main.child(self.render_well(t, detail, measured.rating_under, cx));
        }
        main = main
            .child(self.render_book_tabs(t, detail, tab, cx))
            .child(match tab {
                BookTab::Overview => self
                    .render_overview(t, detail, measured.long_description, cx)
                    .into_any_element(),
                // The colour chips keep their own 18 px under the tabs
                // (`BookHighlights.dc.html`).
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
            cx,
            {
                let request = request.clone();
                move |backend| ryn_view::book::actions::load_device_files(backend, &request)
            },
            move |view, files, _| view.state.apply_device_files(&request, files),
        );
    }

    /// Loads the pages that the reader kept for `book` in an earlier session: the
    /// Highlights tab gives the page of the reader from them. The pages of a layout of this
    /// session go to the backend first, so that a later session has them; a private reading
    /// keeps nothing.
    fn load_page_starts(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(target) = self.state.page_starts_request(book) else {
            return;
        };
        let session = ryn_view::book::highlights::session_page_starts(&target.library, book);
        if let Some(starts) = session.filter(|_| !self.state.book.private_reading) {
            if self.state.book.page_starts_of(&target) != Some(&starts) {
                self.state
                    .apply_page_starts(target.clone(), Some(starts.clone()));
                self.call(
                    None,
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
            cx,
            {
                let target = target.clone();
                move |backend| ryn_view::book::actions::load_page_starts(backend, &target)
            },
            move |view, starts, _| view.state.apply_page_starts(target, starts),
        );
    }

    /// The authors line of the page of `row`: the loaded page and the loading page draw it
    /// from the row (`BookLoading.dc.html`).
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
        // A book without an author: muted words, not a link to an author "Unknown".
        if authors.is_empty() {
            return line
                .font_weight(FontWeight(400.))
                .text_color(c(t.colors.ink_2))
                .child(text!("book-unknown-author"));
        }
        let count = authors.len();
        for (index, name) in authors.iter().enumerate() {
            // The list separator of the language (`ryn_text::list_separator`) after a link is
            // in ink (`ComicBook.dc.html`). It wraps with its name: no-break space.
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
                // A screen reader hears what the name does: it shows the books of the author
                // in the library.
                .when(can_save, |d| {
                    d.a11y(
                        gpui::A11y::labeled(gpui::Role::Button, name.clone())
                            .description(text!("book-author-description")),
                    )
                })
                // A target of 24 px without a change of the line (`docs/ui/accessibility.md`).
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

    /// An author or a shelf of the page: the library shows its books. The books take the
    /// focus, and the line of the filter says how many show: the button that had the focus
    /// goes with the page (`docs/ui/accessibility.md`, "The robots").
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
        // The action names its book: "Read" alone sounds like the status Read of the button
        // after it (`docs/ui/accessibility.md`, "The robots"). It says the title without its
        // subtitle: the page has just said the whole title.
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
            // "Set status" alone does not say that the book has no status
            // (`docs/ui/accessibility.md`, "The robots").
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
                        // The voice of the book is chosen in Edit details: the button says
                        // so (`docs/ui/accessibility.md`, "The robots").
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

    /// The status menu (`BookStatus.dc.html`, `BookStatusFinished.dc.html`): each status with
    /// its dot, then "No status". A finished book says the day of its finish under Read, and
    /// what Reading does under Reading (`BookStatusReread.dc.html`). `sub` is true for the Status submenu
    /// of "More actions": a choice closes both menus and says the new status, because the
    /// focus goes back to the control that opened "More actions", which does not say it.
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
            // The choice says its status as its name, and what it does as its description.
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
                // One status at a time: a screen reader hears which is on.
                .a11y(a11y)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_more(cx);
                    // A new read is said by its toast.
                    if sub && this.reread_said(status).is_none() {
                        this.say_on_page(view::status_said(status));
                    }
                    this.set_status(status, cx)
                })),
            );
        }
        menu
    }

    /// The other actions (`BookMenu.dc.html`; at the Read level on another Mac,
    /// `BookMenuRemote.dc.html`). `in_place` is true for the menu that the Menu key opened
    /// over the library or Stats (`LibraryBookMenuKey.dc.html`): its heading names the book,
    /// and its actions run over that screen, but for the actions that need the page or the
    /// reader.
    pub(crate) fn more_menu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = view::short_title(&detail.row.title);
        // The menu has no heading to take its name from: it says its book. The Menu key on
        // a book of the library opens it too (`docs/ui/accessibility.md`, "The robots").
        let mut m = ui::menu(t, "more-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("book-more-menu-spoken", title = title),
            ))
            .debug_selector(|| "more-menu".into())
            // Left and Right stay in the menu: over Books finished of Stats, they moved the
            // focus to the next tile behind the menu.
            .on_key_down(|event: &gpui::KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                }
            })
            .min_w(px(MORE_MENU_WIDTH))
            // Escape in the menu of a page that only holds it ([`Held`]): the library shows
            // again in the frame in which the menu closes. Otherwise the menu gives the
            // focus back to the first action of the page for a frame first, and Orca says
            // "Read X" in place of the book (`docs/ui/accessibility.md`, "The robots").
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| {
                this.book.more_sub.close();
                if !this.leave_held_page(cx) {
                    cx.propagate();
                }
            }));
        // Over the library, nothing names the book of the menu: its heading does
        // (`LibraryBookMenuKey.dc.html`).
        if in_place {
            m = m.child(ui::menu_heading(t, title).a11y_hidden());
        }
        self.more_items(t, detail, m, self.state.book_more_actions(detail), cx)
            .into_any_element()
    }

    /// Where the menu of a book runs if it does not show on the page of the book: the place
    /// that the Menu key gave it ([`InPlace`]), or the library or the page of a series under
    /// the menu that a right click opened (`crate::library::book_menu`).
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

    /// True while the menu of a book that a right click opened shows
    /// (`crate::library::book_menu`).
    pub(super) fn pointer_menu(&self) -> bool {
        matches!(self.desk.menu, Some(Menu::Library(..)))
    }

    /// "Set progress…" or "Highlights" of a menu over the library or Stats: the page of the
    /// book opens, then `after` gives the focus to the tab. Back goes back to Stats from a
    /// tile of Stats. False for the menu of the page: the page shows the tab itself.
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

    /// The Menu key on a book of the library or of Stats: its "More actions" opens over
    /// that screen, without the page of the book. The menu shows once the detail of the
    /// book is loaded, and Escape gives the focus back to the book.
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

    /// "More actions" of `book` over the library, at its tile or its row, as the Menu key
    /// opens it (`LibraryBookMenuKey.dc.html`, `LibraryListBookMenu.dc.html`).
    pub fn open_book_menu_over_library(&mut self, book: BookId, cx: &mut Context<Self>) {
        let place = match self.state.library.layout {
            Layout::List => InPlace::List,
            Layout::Grid => InPlace::Grid,
        };
        self.open_book_menu_in_place(book, place, cx);
    }

    /// "More actions" of `book`, the tile `tile` of Books finished, over Stats
    /// (`StatsBookMenu.dc.html`).
    pub fn open_book_menu_over_stats(&mut self, book: BookId, tile: usize, cx: &mut Context<Self>) {
        self.open_book_menu_in_place(book, InPlace::Stats(tile), cx);
    }

    /// The Status submenu of the open "More actions" (`StatsBookMenu.dc.html`).
    pub fn open_more_status(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Status);
        cx.notify();
    }

    /// The shelf submenu of the open "More actions" (`BookMenuShelf.dc.html`).
    pub fn open_more_shelves(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Shelves);
        cx.notify();
    }

    /// The rating submenu of the open "More actions" (`BookMenuRating.dc.html`).
    pub fn open_more_rating(&mut self, cx: &mut Context<Self>) {
        self.book.more_sub.press(MoreSub::Rating);
        cx.notify();
    }

    /// A sheet or an alert of a menu over the library or Stats closed ("Create audiobook",
    /// "Remove from library", "Send progress", "Split into books"): the book of the menu
    /// takes the focus back, as after Escape on the menu: its tile or its row on the
    /// library, its tile of Books finished on Stats. Otherwise the focus goes to the
    /// window, and Tab starts again at the top of the sidebar (`docs/ui/accessibility.md`,
    /// "The robots"). `kept` is false if the book is gone: the books of the library take
    /// the focus, and on Stats the tile at its place.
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

    /// The book whose menu shows over the library or Stats now, if any.
    pub(crate) fn book_menu_in_place(&self) -> Option<(BookId, InPlace)> {
        let (book, place) = self.book.in_place?;
        let screen = match place {
            InPlace::Stats(_) => Screen::Stats,
            InPlace::Grid | InPlace::List => Screen::Library,
            InPlace::Series => Screen::Series,
        };
        (self.desk.menu == Some(Menu::More) && self.state.screen == screen).then_some((book, place))
    }

    /// `element`, the tile or the row of `book`, with "More actions" of the book over it if
    /// the Menu key opened it there (`LibraryBookMenuKey.dc.html`,
    /// `LibraryListBookMenu.dc.html`, `StatsBookMenu.dc.html`). The menu starts `left` px
    /// right of the left edge of the element and `top` px under its top; with `at_left`
    /// it ends 8 px left of the element. It covers what is beside the element.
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

    pub(super) fn reveal_book_file(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::book::actions::reveal_book_file(backend, &target),
            |_, path, cx| cx.reveal_path(&path),
        );
    }

    /// The reading card. While the figures and the rating do not fit in one row
    /// (`rating_under`, [`well_fits`]), the rating goes under the figures, at the right.
    fn render_well(
        &self,
        t: &Theme,
        detail: &BookDetail,
        rating_under: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &detail.row;
        let larger = crate::a11y::larger_text(cx).is_on();
        // With Larger text the figures pack at the left, 28 px apart, and wrap
        // (`BookLarger.dc.html`: `flex-wrap: wrap; gap: 16px 28px`). Else they share the
        // row as the four equal columns of `Book.dc.html`.
        let mut figures = div()
            .debug_selector(|| "book-stats".into())
            .flex()
            .items_end()
            .when(larger, |d| d.gap_x(px(28.)).gap_y(px(16.)))
            .when(larger && rating_under, |d| d.flex_wrap())
            .when(!larger, |d| d.gap(px(WELL_GAP)));
        for (index, stat) in view::stats(detail).into_iter().enumerate() {
            // A figure is one text for a screen reader, its value and its label: otherwise
            // flat review reads the labels on one line and the values on another
            // (`docs/ui/accessibility.md`, "The robots"). The drawn texts are hidden.
            let spoken = stat.spoken();
            let tip = stat.tip;
            // The share read is a button ([`BookTab::Details`]); the other figures are not.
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
                // A figure keeps the width of its text, as `flex: 1` does in CSS: the
                // others give it their room.
                .when(!larger, |d| d.flex_1().min_w(gpui::Length::Auto))
                .when(larger, |d| d.flex_none())
                .flex()
                .flex_col()
                .items_start()
                .child(
                    // The box of the value is as wide as its text (`items_start`).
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
            // The share read opens the Details tab on its progress field, as the rating
            // opens the Review tab: it is a stop of Tab, and it says where the progress is
            // set (`docs/ui/accessibility.md`, "The robots").
            figures = if index == 0 {
                figures.child(
                    figure
                        .a11y(
                            gpui::A11y::labeled(gpui::Role::Button, spoken)
                                .description(text!("book-well-progress-description")),
                        )
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.set_book_tab(BookTab::Details, window, cx);
                            this.focus_progress_later(window, cx);
                        })),
                )
            } else {
                figures.child(figure.a11y(gpui::A11y::labeled(gpui::Role::Label, spoken).plain()))
            };
        }
        // The rating of the well opens the Review tab on its slider, and its name puts the
        // label before the value (`docs/ui/accessibility.md`, "The robots").
        let rating = div()
            .id("well-rating")
            .debug_selector(|| "book-rating".into())
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!(
                        "book-well-rating-spoken",
                        rating = ryn_view::format::rating_words(row.rating)
                    ),
                )
                .description(text!("book-well-rating-description")),
            )
            .flex()
            .flex_none()
            .flex_col()
            .items_end()
            .cursor_pointer()
            .child(ui::stars_text(t, row.rating, WELL_STAR).h(px(26.)))
            .child(ui::sm(t).child(text!("book-your-rating-small")))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.set_book_tab(BookTab::Review, window, cx);
                this.focus_rating_later(window, cx);
            }));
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
            // The figures say the share read: the bar is hidden from a screen reader.
            // Otherwise a new status Read makes Orca say a bare "100 percent"
            // (`docs/ui/accessibility.md`, "The robots").
            .child(ui::meter_hidden(t, row.percent_read.unwrap_or(0.), 6.));
        // Where the figures and the rating do not fit in one row (Larger text, or a long book
        // in the narrowest window), the rating goes under the figures, at the right, so that
        // the figures keep their room (`BookLarger.dc.html`).
        if rating_under {
            well.child(figures)
                .child(div().flex().justify_end().child(rating))
        } else if larger {
            well.child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(figures)
                    .child(rating),
            )
        } else {
            well.child(figures.child(rating))
        }
    }

    /// The progress field of the Details tab takes the focus once a screen reader has had
    /// the new tab (`BookScreen::rating_timer`), if the page still shows the tab.
    pub(super) fn focus_progress_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.book.rating_timer = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(RATING_FOCUS_AFTER).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.state.screen == Screen::Book
                    && this.state.shown_book_tab() == BookTab::Details
                {
                    let field = this.inputs.progress.focus_handle(cx);
                    window.focus(&field);
                    cx.notify();
                }
            });
        });
    }

    /// The slider of the Review tab takes the focus once a screen reader has had the new
    /// tab (`BookScreen::rating_timer`), if the page still shows the tab.
    fn focus_rating_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.book.rating_timer = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(RATING_FOCUS_AFTER).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.state.screen == Screen::Book
                    && this.state.shown_book_tab() == BookTab::Review
                {
                    window.focus(&this.book.rating_focus);
                    cx.notify();
                }
            });
        });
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
        // The tabs are one tab stop, on the shown tab: the arrow keys show the tab after or
        // before, and the focus goes with them (`docs/ui/accessibility.md`, "The robots"). The
        // hairline of the bar is its first child, not its border (`ui::tab_bar`).
        let mut bar = ui::tab_bar(t)
            .debug_selector(|| "book-tabs".into())
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                text!("book-tabs-spoken"),
            ))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    // Home and End show the first and the last tab
                    // (`docs/ui/accessibility.md`, "The robots").
                    let now = order.iter().position(|tab| *tab == shown).unwrap_or(0);
                    let Some(next) = ui::choice_move(event, now, order.len()) else {
                        return;
                    };
                    this.show_book_tab(order[next], false, window, cx);
                    // The Highlights tab gives the focus to its list: the arrow keys keep it
                    // on the tabs.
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

    /// The Overview tab: the description, the shelves, and the reading history. A long
    /// description shows `DESCRIPTION_LINES` lines with "More" (`BookLongDescription.dc.html`),
    /// so that the shelves stay near the top of the page.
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
            let shown = div()
                .debug_selector(|| "book-description".into())
                .mt(px(20.))
                .font_family(crate::theme::BOOK_FACE)
                .text_size(px(16.5))
                .line_height(px(28.));
            d = d.child(if long_description && !open {
                shown.child(crate::fit::fit_text(text, DESCRIPTION_LINES))
            } else {
                shown.child(text)
            });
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
            // The chips are a group that says whose shelves they are: a screen reader hears
            // a shelf button with the shelves around it (`docs/ui/accessibility.md`, "The
            // robots").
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
                // The book is on the shelf: the chip is not a toggle that is off, it shows
                // the books of the shelf.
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
                        // "New read" after a finish (`BookReread.dc.html`).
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

    /// The menu of "Add to shelf" of the Overview tab, and of a book of the library
    /// (`crate::library::book_menu`).
    pub(crate) fn shelves_menu(
        &self,
        t: &Theme,
        detail: &BookDetail,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.shelves_list(t, detail, false, cx).into_any_element()
    }

    /// The shelves of the book as check boxes, then the field of a new shelf and Add: the
    /// menu of "Add to shelf" of the Overview tab, or with `sub` the shelf submenu of "More
    /// actions" (`BookMenuShelf.dc.html`), which stays open while shelves change.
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
            // A book can be on many shelves: each shelf is a check box, not a choice of one.
            let mut a11y = gpui::A11y::new(gpui::Role::MenuItemCheckBox).toggled(on);
            // The menu opens on its first shelf, which says that the field of a new shelf
            // and Add come after the shelves (`docs/ui/accessibility.md`, "The robots"). Orca
            // says the name of a menu as the focus goes into it, not its description.
            if index == 0 {
                a11y = a11y.description(text!("book-shelves-menu-after"));
            }
            // Each shelf has its check box, filled or empty (`BookMenuShelf.dc.html`).
            let item = ui::menu_check(t, SharedString::from(format!("shelf-{name}")), &name, on)
                .a11y(a11y)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_shelf(shelf.clone(), !on, cx)
                }));
            // The menu opens on its first shelf, not in the field of a new shelf: the arrow
            // keys go through the shelves (`docs/ui/accessibility.md`, "The robots").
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

    /// Gives the review and the progress fields the values of a loaded book
    /// ([`ryn_view::book::BookState::apply_detail_fields`]).
    pub(crate) fn detail_loaded(&mut self, detail: &BookDetail, cx: &mut Context<Self>) {
        let book = detail.row.id;
        let field = self.inputs.review.read(cx).text();
        let library = self.library();
        let fields = self.state.book.apply_detail_fields(library, detail, &field);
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
        // The field says what it holds: its placeholder "0" is not its name
        // (`docs/ui/accessibility.md`, "The robots").
        self.inputs.progress.update(cx, |input, cx| {
            input.set_a11y_label(text!("book-progress-spoken"));
            input.sync_text(&fields.progress, cx)
        });
        self.load_device_files(book, cx);
        self.load_page_starts(book, cx);
        self.load_audiobook(book, cx);
        if self.state.shown_book_tab() == BookTab::Accessibility {
            self.load_accessibility(cx);
        }
    }

    /// The alert of "Remove from library…" (`Alerts.dc.html`), the alert of "Send progress
    /// to …" (`BookSendProgress.dc.html`), the alert of "Remove from device"
    /// (`BookRemoveFromDevice.dc.html`), or the alert of "Send to device again"
    /// (`BookSendAgain.dc.html`), over the window.
    pub(crate) fn render_book_alert(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // Over the page of the book, over the library while the menu of a book acts on its
        // book (`ViewState::acts_on_book`), and over the screen of a menu of the Menu key: the
        // alert of a menu over the library or Stats shows over that screen.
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
                    // The remove alert is the confirmation: `remove_book` hides the book at
                    // once and holds its removal in a held toast with Undo.
                    this.remove_book(cx);
                    // Over the library or Stats, that screen stays.
                    let in_place = std::mem::take(&mut this.book.alert_in_place);
                    if !in_place {
                        let next = this.state.screen_after_removal();
                        this.go(next, cx);
                    }
                    window.focus(&this.focus.main);
                    // Over Stats, the tile at the place of the book takes the focus.
                    if in_place {
                        this.focus_book_of_menu(false, cx);
                    }
                    // The books take the focus: otherwise it falls to the window, and Tab
                    // starts again at the top of the sidebar (`docs/ui/accessibility.md`, "The
                    // robots").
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

    /// The alert of "Send progress to …" (`BookSendProgress.dc.html`): the send, or Cancel.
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

/// The dot of a status in the status menu (`BookStatus.dc.html`).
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
    // The glyph is about 24 px wide in the middle of the 32 px box: a star in part is on
    // for its share of the glyph, from the left edge of the glyph.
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
