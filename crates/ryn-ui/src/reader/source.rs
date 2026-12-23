//! What a reader reads: a book of a library, or a book file outside every library
//! (`docs/reading/reader.md`, "A book file from the desktop").
//!
//! A file is no library. The reader asks [`Source`] for what it reads; a change of
//! reading data needs a library ([`Source::library`]), so that no such call exists for a
//! file. The bar of a file (`ReaderOpenedFile.dc.html`) and the toast of the reader
//! (`ReaderOpenedOtherLibrary.dc.html`) are here too: the reader and the page reader of a
//! comic draw the same ones.

use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Div, FontWeight, Stateful, deferred, div, px};
use ryn_api::{BookId, FileId, LibraryId};

use crate::assets::Icon;
use crate::theme::Theme;
use crate::ui::{self, Kind, Size, c};
use ryn_text::text;

pub use ryn_view::reader::source::{
    AddTarget, Notice, OutsideFile, Source, opened_from, other_files,
};

/// The chip of a file (`.pill`).
pub fn pill(t: &Theme) -> Stateful<Div> {
    div()
        .id("reader-not-in-library")
        .debug_selector(|| "reader-not-in-library".into())
        .flex_none()
        .flex()
        .items_center()
        .h(px(24.))
        .px(px(10.))
        .rounded(px(12.))
        .bg(c(t.colors.well))
        .border_1()
        .border_color(c(t.colors.line))
        .text_size(px(12.))
        .font_weight(FontWeight(500.))
        .text_color(c(t.colors.ink_2))
        .child(text!("reader-file-not-in-library"))
        .tooltip(|_, cx| {
            cx.new(|_| ui::Tooltip(text!("reader-file-not-in-library-tip").into()))
                .into()
        })
}

/// The title of a file in the middle of the bar, in `.sm .muted`.
pub fn title(t: &Theme, text: &str) -> Div {
    div()
        .debug_selector(|| "reader-file-title".into())
        .min_w_0()
        .overflow_hidden()
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(c(t.colors.ink_2))
        .child(crate::fit::fit_text(text.to_owned(), 1))
}

/// The width of the buttons at the right of the top bar without the add button, with the
/// padding of the bar: Contents, Find, Text, and the bookmark. The bar of a file has no button
/// of full screen: the chip keeps its room (`ryn_view::reader::full_screen`).
pub const READER_BUTTONS: (f32, f32) = (312.0, 170.0);
/// The same for the comic reader: its fit control, Bookmarks, and the bookmark.
pub const COMIC_BUTTONS: (f32, f32) = (328.0, 240.0);
/// The width of the buttons of the reader as the bar draws them, with Listen and the padding
/// of the bar (measured in `crates/ryn-ui-layout/tests/checks/reader_opened_file.rs`). A bar with
/// the window controls at its end (Windows, Linux) cannot move its middle into the room of
/// the controls, so it needs the room that the buttons really take. macOS keeps
/// [`READER_BUTTONS`]: its middle moves left, clear of the add button, as its board shows.
/// The right part of the top bar of a library book takes it as its least width on every
/// system, so the find bar never goes over the buttons. If the chip "Not in your library"
/// of a book file outside the libraries would not fit between the buttons and the controls,
/// Contents, Find, and Text lose their labels; in a narrower window the chip goes too.
pub const READER_BUTTONS_DRAWN: (f32, f32) = (435.0, 188.0);

/// The most that the title and the chip of a file take. The bar centres them in the window,
/// so the room is the window less the buttons on both sides: a long title must not push
/// the chip under the add button.
pub fn center_room(width: f32, buttons: f32, controls: f32, file: &OutsideFile) -> f32 {
    (width - 2.0 * side_room(buttons, controls, file)).max(0.0)
}

/// The room of the right part of the bar of a file in [`center_room`]: the buttons, the add
/// button, and the window controls.
fn side_room(buttons: f32, controls: f32, file: &OutsideFile) -> f32 {
    // The add button with the gap after it and 16 px of air before it (8 px between the chip
    // and the button, and the gaps of the bar): "Add to My library" is 170, 12, and 16 px.
    // The bars without end controls keep the room of their boards.
    let (per_char, rest) = if controls > 0.0 {
        (7.0, 79.0)
    } else {
        (6.0, 46.0)
    };
    let add = file
        .button_text()
        .map_or(0.0, |text| text.chars().count() as f32 * per_char + rest);
    let arrow = if file.targets.len() > 1 { 18.0 } else { 0.0 };
    buttons + add + arrow + controls
}

/// What the middle of the bar of a file holds, as it draws: the chip
/// ([`chip_drawn_width`]), the title of the file on one line, and the back button at the
/// left with the room before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileMiddle {
    pub chip: f32,
    pub title: f32,
    pub back: f32,
}

impl FileMiddle {
    pub fn of(t: &Theme, window: &gpui::Window, title: &str, back: &str, lead: f32) -> Self {
        let family = t.text.body.family;
        FileMiddle {
            chip: chip_drawn_width(t, window),
            title: ui::text_width(window, title, family, 12.5, 400.),
            // The back button: its padding, its arrow, and the gap after the arrow.
            back: lead
                + ui::text_width(window, back, family, 13.5, 500.)
                + 13.0
                + 14.0
                + 7.0
                + 13.0,
        }
    }
}

/// The room of the middle of the bar of a file ([`file_room`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileRoom {
    /// The most that the title and the chip take.
    pub middle: f32,
    /// The least width of the right part, if the middle moves left of the middle of the
    /// window in a bar with window controls at its end: the right part then holds its
    /// buttons, the add button, and the window controls, and the middle cannot push them
    /// under the window controls.
    pub right: Option<f32>,
}

/// The room of the title and the chip of a file. The bar centres them in the window
/// ([`center_room`]) if that room holds the chip and the room of the title beside it
/// ([`chip_fits`]). Else (a translation of the chip or of the add button is wider, or the
/// window is narrow) they take the room that the back button leaves, and the middle moves
/// left of the middle of the window as far as it needs. If that room does not hold both
/// either, the chip goes ([`chip_fits`]). The buttons at the right keep their width: in a
/// narrow window, the chip moves left of the middle and stays 8 px or more from the add
/// button (`side_room`).
pub fn file_room(
    width: f32,
    buttons: f32,
    controls: f32,
    file: &OutsideFile,
    middle: FileMiddle,
) -> FileRoom {
    let centred = center_room(width, buttons, controls, file);
    let centre = FileRoom {
        middle: centred,
        right: None,
    };
    if chip_fits(centred, middle.chip, middle.title) {
        return centre;
    }
    let side = side_room(buttons, controls, file);
    let left = width - 2.0 * (super::bar::TOP_BAR_RIGHT + BAR_GAP) - middle.back - side;
    if left <= centred {
        return centre;
    }
    // Without window controls at its end, the right part keeps the width of its content
    // ([`super::bar::bar_right_of_file`]). The window controls do not count in that width.
    FileRoom {
        middle: left,
        right: (controls > 0.0).then_some(side),
    }
}

/// The gap between the title of a file and its chip (`bar_center`), and the gap of the top
/// bar between its parts (`bar::top_bar`).
const CHIP_GAP: f32 = 8.0;
const BAR_GAP: f32 = 4.0;

/// The width of the buttons of the comic reader as the bar draws them, from the end of the
/// add button to the window controls (measured with the caption buttons of Windows in
/// `crates/ryn-ui-layout/tests/checks/comic.rs`): the fit control, Bookmarks with and without
/// its label, and the bookmark. A bar with the window controls at its end needs this room,
/// as [`READER_BUTTONS_DRAWN`]. Without the room, the chip of a comic file outside the
/// libraries does not show.
pub const COMIC_BUTTONS_DRAWN: (f32, f32) = (373.0, 284.0);

/// The widths of the buttons of the comic reader for a bar whose window controls take
/// `controls` at its end.
pub fn comic_buttons(controls: f32) -> (f32, f32) {
    if controls > 0.0 {
        COMIC_BUTTONS_DRAWN
    } else {
        COMIC_BUTTONS
    }
}

/// The widths of the buttons of the reader for a bar whose window controls take `controls`
/// at its end.
pub fn reader_buttons(controls: f32) -> (f32, f32) {
    if controls > 0.0 {
        READER_BUTTONS_DRAWN
    } else {
        READER_BUTTONS
    }
}

/// The width of the chip of a file ("Not in your library" is 159 px wide). The air beside it
/// is in the room of the add button.
pub const CHIP: f32 = 160.0;

/// The width of the chip of a file as it draws: its text (12 px, medium), its padding, and
/// its edge. The labels of the buttons keep at least [`CHIP`] for it ([`labels_fit`]); a
/// translation can be wider.
pub fn chip_drawn_width(t: &Theme, window: &gpui::Window) -> f32 {
    let text = ui::text_width(
        window,
        text!("reader-file-not-in-library"),
        t.text.body.family,
        12.0,
        500.,
    );
    (text + 2.0 * 10.0 + 2.0).ceil()
}

/// The buttons of a reader (`buttons`: [`READER_BUTTONS`] or [`COMIC_BUTTONS`]) keep
/// their labels beside a file only while the chip (`chip`, at least [`CHIP`]) fits between
/// them: else they become icon buttons.
pub fn labels_fit(
    width: f32,
    buttons: (f32, f32),
    controls: f32,
    file: &OutsideFile,
    chip: f32,
) -> bool {
    center_room(width, buttons.0, controls, file) >= chip
}

/// The room of the title of a file that the chip leaves it: a title up to this width stays
/// whole beside the chip, and a longer title keeps this much. With less room, the chip goes.
pub const TITLE_KEPT: f32 = 120.0;

/// The chip of a file (`chip` wide) shows if `room` of [`file_room`] holds it and the room
/// that the title of the file (`title` wide on one line, 0 if the title does not show)
/// keeps beside it ([`TITLE_KEPT`]). The title of the open book says more than the chip:
/// a longer translation of the chip or of the add button drops the chip first. Without the
/// chip, the footer still says that the place is not saved.
pub fn chip_fits(room: f32, chip: f32, title: f32) -> bool {
    let title = title.min(TITLE_KEPT);
    let gap = if title > 0.0 { CHIP_GAP } else { 0.0 };
    room >= chip + gap + title
}

/// The least room of a title of a file.
const TITLE_LEAST: f32 = 38.0;

/// The title of a file shows if `room` of [`file_room`] holds enough of it to read. The
/// chip goes before the title ([`chip_fits`]).
pub fn title_fits(room: f32) -> bool {
    room >= TITLE_LEAST
}

const ARROW_PART: f32 = 24.0;

/// The add button (`.btn-sm.btn-primary`), with its arrow if several libraries can take
/// the book, and its menu "Add to". `None` if no library can take it.
pub fn add_button(
    t: &Theme,
    file: &OutsideFile,
    on_add: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    on_arrow: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    menu: Option<AnyElement>,
) -> Option<Div> {
    let text = file.button_text()?;
    let several = file.targets.len() > 1;
    let mut button = ui::button("reader-add", Kind::Primary)
        .size(Size::Small)
        .icon(Icon::Plus)
        .label(text)
        .disabled(file.adding);
    if several {
        button = button.caret_of(12.);
    }
    let button = button
        .build(t)
        .debug_selector(|| "reader-add".into())
        .on_click(on_add);
    let arrow = several.then(|| {
        div()
            .id("reader-add-arrow")
            .debug_selector(|| "reader-add-arrow".into())
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(ARROW_PART))
            .cursor_pointer()
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                on_arrow(event, window, cx)
            })
    });
    Some(
        div()
            .relative()
            .flex_none()
            .mr(px(8.))
            .child(button)
            .children(arrow)
            .children(menu),
    )
}

/// The menu "Add to" (`.menu`, `ReaderOpenedFileLibraries.dc.html`): each library with
/// its book count, and a check on the current library. `on_choose` adds to a library.
pub fn add_menu(
    t: &Theme,
    file: &OutsideFile,
    on_choose: impl Fn(LibraryId, &mut gpui::Window, &mut gpui::App) + 'static,
    on_outside: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> Option<AnyElement> {
    if !file.menu || file.targets.len() < 2 {
        return None;
    }
    let on_choose = std::rc::Rc::new(on_choose);
    let mut menu = ui::menu(t, "reader-add-menu")
        .debug_selector(|| "reader-add-menu".into())
        .w(px(220.))
        .on_mouse_down_out(move |_, window, cx| on_outside(window, cx))
        .child(ui::menu_heading(t, text!("reader-add-menu-heading")));
    for (index, target) in file.targets.iter().enumerate() {
        let library = target.library.clone();
        let on_choose = on_choose.clone();
        let books = target.ungrouped_books_text();
        menu = menu.child(
            ui::menu_row(
                t,
                ("reader-add-to", index),
                div().hidden(),
                &target.name,
                Some(&books),
                None,
                target.current,
            )
            .on_click(move |_, window, cx| on_choose(library.clone(), window, cx)),
        );
    }
    Some(
        deferred(div().absolute().right_0().top(px(34.)).child(menu))
            .with_priority(1)
            .into_any_element(),
    )
}

/// What runs when the pointer comes to an element (true) or leaves it.
type OnHover = Box<dyn Fn(&bool, &mut gpui::Window, &mut gpui::App)>;

/// The part of the toast after a delete of a highlight (`ReaderHighlightDeleted.dc.html`):
/// its Undo, and what holds the toast on the screen.
pub struct ToastUndo {
    button: Stateful<Div>,
    focus: gpui::FocusHandle,
    on_hover: OnHover,
}

/// The toast of the reader (`.toast-at`, `.toast`): 76 px over the bottom, over the
/// footer. A click on it or on "Dismiss" takes it away. It stays until then, because the
/// user must have the time to read where the book came from. The toast after a delete of a
/// highlight goes by itself (`ReaderView::hide_notice_later`), and only its buttons take a
/// click: a click beside Undo does not lose the Undo.
pub fn toast(
    t: &Theme,
    notice: &Notice,
    undo: Option<ToastUndo>,
    on_dismiss: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let on_dismiss = std::rc::Rc::new(on_dismiss);
    let dismiss = on_dismiss.clone();
    // A screen reader speaks the toast as it shows, an error at once: otherwise "Added to
    // My library." comes in silence (`docs/ui/accessibility.md`, "The robots"). The toast says
    // its message once, as its name: the parts in it are not live, or "Dismiss" would be
    // spoken as it shows, and its drawn text is not a second node.
    let (role, live) = if notice.error {
        (gpui::Role::Alert, gpui::Live::Assertive)
    } else {
        (gpui::Role::Status, gpui::Live::Polite)
    };
    let spoken = gpui::A11y::new(role).label(notice.text.clone()).live(live);
    let quiet = || gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off);
    let (undo, held) = match undo {
        Some(undo) => (Some(undo.button), Some((undo.focus, undo.on_hover))),
        None => (None, None),
    };
    let closes = held.is_none();
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(76.))
        .flex()
        .justify_center()
        .child(
            div()
                .id("reader-toast")
                .debug_selector(|| "reader-toast".into())
                .a11y(spoken)
                // A click on the toast takes it away; "Dismiss" is the tab stop.
                .no_tab()
                .occlude()
                .flex()
                .items_center()
                .gap(px(12.))
                .max_w(px(640.))
                .pl(px(14.))
                .pr(px(8.))
                .py(px(8.))
                .rounded(px(12.))
                .bg(c(t.colors.panel))
                .shadow(crate::theme::shadows(t.shadow.pop))
                .text_size(px(13.5))
                .line_height(px(20.))
                .text_color(c(if notice.error {
                    t.colors.negative
                } else {
                    t.colors.ink
                }))
                .child(div().a11y_hidden().min_w_0().child(notice.text.clone()))
                .children(undo.map(|undo| div().flex_none().a11y(quiet()).child(undo)))
                .child(
                    div().flex_none().a11y(quiet()).child(
                        ui::button("reader-toast-dismiss", Kind::Ghost)
                            .size(Size::Small)
                            .label(text!("reader-notice-dismiss"))
                            .build(t)
                            .debug_selector(|| "reader-toast-dismiss".into())
                            .flex_none()
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                dismiss(window, cx)
                            }),
                    ),
                )
                .when_some(held, |d, (focus, on_hover)| {
                    d.track_focus(&focus).no_tab().on_hover(on_hover)
                })
                .when(closes, |d| {
                    d.on_click(move |_, window, cx| on_dismiss(window, cx))
                }),
        )
        .into_any_element()
}

impl super::ReaderView {
    pub fn shows_book(&self, library: &LibraryId, book: BookId) -> bool {
        self.model.shows_book(library, book)
    }

    pub fn shows_file(&self, file: FileId) -> bool {
        self.model.shows_file(file)
    }

    pub fn show_notice(&mut self, notice: Notice, cx: &mut gpui::Context<Self>) {
        self.model.doc.notices.show(notice);
        cx.notify();
    }

    /// The toast that shows ends: by its time, by Dismiss, or by a click on it. A toast whose
    /// Undo waited for this end shows now.
    fn end_notice(&mut self, cx: &mut gpui::Context<Self>) {
        // The next toast comes under the same pointer. Only a toast with an Undo follows it.
        let shown = self.model.doc.notices.shown();
        let hovered = shown.is_some_and(|n| n.undo.is_some()) && self.toast.hovered;
        self.model.doc.notices.end();
        self.waiting_notice_shown(cx);
        self.toast.hovered = hovered;
        cx.notify();
    }

    /// If no toast shows, the newest toast whose Undo waits shows.
    pub(super) fn show_waiting_notice(&mut self, cx: &mut gpui::Context<Self>) {
        if self.model.doc.notices.show_waiting() {
            self.waiting_notice_shown(cx);
            cx.notify();
        }
    }

    /// The message of a delete goes by itself again; the error of a failed Undo stays.
    fn waiting_notice_shown(&mut self, cx: &mut gpui::Context<Self>) {
        if self.model.doc.notices.shown().is_some_and(|n| !n.error) {
            self.hide_notice_later(cx);
        }
    }

    /// The reader stays open while the review of matching books or an add runs.
    pub fn set_adding(&mut self, adding: bool, cx: &mut gpui::Context<Self>) {
        self.model.doc.set_adding(adding);
        cx.notify();
    }

    /// The file is now `book` of `library` (`ReaderModel::attach`), and its place is saved
    /// from now on. False if the book reads another file than the file that shows: the
    /// window then opens the book anew.
    pub fn attach(
        &mut self,
        library: LibraryId,
        book: ryn_api::ReaderBook,
        private: bool,
        cx: &mut gpui::Context<Self>,
    ) -> bool {
        if !self.model.attach(library, book, private) {
            return false;
        }
        self.save_position(cx);
        cx.notify();
        true
    }

    pub(super) fn render_add_button(&self, cx: &mut gpui::Context<Self>) -> Option<Div> {
        let file = self.model.doc.file.as_ref()?;
        let weak = cx.entity().downgrade();
        let t = self.theme;
        let menu = {
            let (choose, outside) = (weak.clone(), weak.clone());
            add_menu(
                t,
                file,
                move |library, _, cx| {
                    let _ = choose.update(cx, |view, cx| view.add_file(library, cx));
                },
                move |_, cx| {
                    let _ = outside.update(cx, |view, cx| {
                        view.close_add_menu(cx);
                    });
                },
            )
        };
        let add = cx.listener(|view, _: &ClickEvent, _, cx| {
            let target = view.model.doc.file.as_ref().and_then(|f| f.target());
            if let Some(library) = target.map(|t| t.library.clone()) {
                view.add_file(library, cx);
            }
        });
        let arrow = cx.listener(|view, _: &ClickEvent, _, cx| {
            if let Some(file) = &mut view.model.doc.file {
                file.menu = !file.menu;
            }
            cx.notify();
        });
        add_button(t, file, add, arrow, menu)
    }

    pub(super) fn close_add_menu(&mut self, cx: &mut gpui::Context<Self>) -> bool {
        let open = self.model.doc.file.as_ref().is_some_and(|f| f.menu);
        if let Some(file) = &mut self.model.doc.file {
            file.menu = false;
        }
        cx.notify();
        open
    }

    fn add_file(&mut self, library: LibraryId, cx: &mut gpui::Context<Self>) {
        if self.model.doc.start_add() {
            cx.notify();
            cx.emit(super::ReaderEvent::AddFile(library));
        }
    }

    pub(super) fn render_notice(
        &mut self,
        window: &gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> Option<AnyElement> {
        self.toast.focused = self.toast.focus.contains_focused(window, cx);
        let weak = cx.entity().downgrade();
        let notice = self.model.doc.notices.shown()?;
        let undo = notice.undo.is_some().then(|| ToastUndo {
            button: crate::book::highlights::undo_button(self.theme).on_click(cx.listener(
                |view, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    view.undo_delete(cx)
                },
            )),
            focus: self.toast.focus.clone(),
            on_hover: Box::new(cx.listener(|view, hovered: &bool, _, _| {
                view.toast.hovered = *hovered;
            })),
        });
        Some(toast(self.theme, notice, undo, move |_, cx| {
            let _ = weak.update(cx, |view, cx| view.end_notice(cx));
        }))
    }

    /// Takes the notice that shows away after the time of a message of the window, or later
    /// while the pointer or the focus is on it. A newer notice stays.
    pub(super) fn hide_notice_later(&mut self, cx: &mut gpui::Context<Self>) {
        let shown = self.model.doc.notices.shown().cloned();
        self.toast.hovered = false;
        self.toast.hide = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(crate::window::toast::MESSAGE_SHOWN_FOR)
                    .await;
                let held = this.update(cx, |view, cx| {
                    if view.model.doc.notices.shown() != shown.as_ref() {
                        return false;
                    }
                    if view.toast.hovered || view.toast.focused {
                        return true;
                    }
                    view.end_notice(cx);
                    false
                });
                if !held.unwrap_or(false) {
                    return;
                }
            }
        }));
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;
