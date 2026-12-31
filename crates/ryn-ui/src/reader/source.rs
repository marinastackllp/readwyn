use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Div, FontWeight, Stateful, deferred, div, px};
use ryn_api::{BookId, FileId, LibraryId};

use crate::assets::Icon;
use crate::theme::Theme;
use crate::ui::{self, Kind, Size, c};
use crate::window::toast::{TOAST_MARGIN, TOAST_WIDTH};
use ryn_text::text;

pub use ryn_view::reader::source::{
    AddTarget, Notice, OutsideFile, Source, opened_from, other_files,
};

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

/// The width of Contents, Find, Text, and the bookmark with the padding of the bar: with labels,
/// and without.
pub const READER_BUTTONS: (f32, f32) = (312.0, 170.0);
/// The same for the comic reader: its fit control, Bookmarks, and the bookmark.
pub const COMIC_BUTTONS: (f32, f32) = (328.0, 240.0);
/// As the bar draws them, with Listen. A bar with the window controls at its end (Windows, Linux)
/// cannot move its middle into the room of the controls, so it needs the real width.
pub const READER_BUTTONS_DRAWN: (f32, f32) = (435.0, 188.0);

/// The bar centres the title and the chip in the window, so the room is the window less the buttons
/// on both sides.
pub fn center_room(width: f32, buttons: f32, controls: f32, file: &OutsideFile) -> f32 {
    (width - 2.0 * side_room(buttons, controls, file)).max(0.0)
}

fn side_room(buttons: f32, controls: f32, file: &OutsideFile) -> f32 {
    // The add button, the gap after it, and the air before it: "Add to My library" takes 170, 12,
    // and 16 px.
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
            back: lead
                + ui::text_width(window, back, family, 13.5, 500.)
                + 13.0
                + 14.0
                + 7.0
                + 13.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileRoom {
    pub middle: f32,
    /// The least width of the right part when the middle moves left in a bar with window controls
    /// at its end. Without it, the middle pushes the buttons under the controls.
    pub right: Option<f32>,
}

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
    FileRoom {
        middle: left,
        right: (controls > 0.0).then_some(side),
    }
}

const CHIP_GAP: f32 = 8.0;
const BAR_GAP: f32 = 4.0;

pub const COMIC_BUTTONS_DRAWN: (f32, f32) = (373.0, 284.0);

pub fn comic_buttons(controls: f32) -> (f32, f32) {
    if controls > 0.0 {
        COMIC_BUTTONS_DRAWN
    } else {
        COMIC_BUTTONS
    }
}

pub fn reader_buttons(controls: f32) -> (f32, f32) {
    if controls > 0.0 {
        READER_BUTTONS_DRAWN
    } else {
        READER_BUTTONS
    }
}

/// "Not in your library" is 159 px wide.
pub const CHIP: f32 = 160.0;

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

pub fn labels_fit(
    width: f32,
    buttons: (f32, f32),
    controls: f32,
    file: &OutsideFile,
    chip: f32,
) -> bool {
    center_room(width, buttons.0, controls, file) >= chip
}

pub const TITLE_KEPT: f32 = 120.0;

pub fn chip_fits(room: f32, chip: f32, title: f32) -> bool {
    let title = title.min(TITLE_KEPT);
    let gap = if title > 0.0 { CHIP_GAP } else { 0.0 };
    room >= chip + gap + title
}

const TITLE_LEAST: f32 = 38.0;

pub fn title_fits(room: f32) -> bool {
    room >= TITLE_LEAST
}

const ARROW_PART: f32 = 24.0;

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
        .label(text.clone())
        .disabled(file.adding);
    if several {
        button = button.caret_of(12.);
    }
    let button = button
        .build(t)
        .when(several, |b| {
            b.a11y(
                gpui::A11y::labeled(gpui::Role::Button, text)
                    .disabled(file.adding)
                    .expanded(file.menu),
            )
        })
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

type OnHover = Box<dyn Fn(&bool, &mut gpui::Window, &mut gpui::App)>;

pub struct ToastUndo {
    button: Stateful<Div>,
    focus: gpui::FocusHandle,
    on_hover: OnHover,
}

pub fn toast(toast_box: Stateful<Div>) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(76.))
        .px(px(TOAST_MARGIN))
        .flex()
        .justify_center()
        .child(toast_box)
        .into_any_element()
}

/// Without an Undo, it stays until a click, so that the user has the time to read it. With an Undo,
/// only its buttons take a click: a click beside Undo must not lose the Undo.
pub(crate) fn toast_box(
    t: &Theme,
    notice: &Notice,
    undo: Option<ToastUndo>,
    on_dismiss: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let on_dismiss = std::rc::Rc::new(on_dismiss);
    let dismiss = on_dismiss.clone();
    // A screen reader speaks the toast once, by its name. Its parts are not live, or "Dismiss"
    // would be spoken as the toast shows.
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
        .id("reader-toast")
        .debug_selector(|| "reader-toast".into())
        .key_context(super::BAR_CONTEXT)
        .a11y(spoken)
        .no_tab()
        .occlude()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_w_0()
        .max_w(px(TOAST_WIDTH))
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
        .child(
            div()
                .debug_selector(|| "reader-toast-text".into())
                .a11y_hidden()
                .min_w_0()
                .child(notice.text.clone()),
        )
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
        })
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

    fn end_notice(&mut self, cx: &mut gpui::Context<Self>) {
        // The next toast comes under the same pointer.
        let shown = self.model.doc.notices.shown();
        let hovered = shown.is_some_and(|n| n.undo.is_some()) && self.toast.hovered;
        self.model.doc.notices.end();
        self.waiting_notice_shown(cx);
        self.toast.hovered = hovered;
        cx.notify();
    }

    pub(super) fn show_waiting_notice(&mut self, cx: &mut gpui::Context<Self>) {
        if self.model.doc.notices.show_waiting() {
            self.waiting_notice_shown(cx);
            cx.notify();
        }
    }

    fn waiting_notice_shown(&mut self, cx: &mut gpui::Context<Self>) {
        if self.model.doc.notices.shown().is_some_and(|n| !n.error) {
            self.hide_notice_later(cx);
        }
    }

    pub fn set_adding(&mut self, adding: bool, cx: &mut gpui::Context<Self>) {
        self.model.doc.set_adding(adding);
        cx.notify();
    }

    /// False if the book reads another file than the one that shows: the window then opens the book
    /// anew.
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
                |view, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    view.undo_delete(cx);
                    view.note.focus_pages = !window.focus_open_trap();
                },
            )),
            focus: self.toast.focus.clone(),
            on_hover: Box::new(cx.listener(|view, hovered: &bool, _, _| {
                view.toast.hovered = *hovered;
            })),
        });
        let toast_box = toast_box(self.theme, notice, undo, move |window, cx| {
            window.focus_open_trap();
            let _ = weak.update(cx, |view, cx| view.end_notice(cx));
        });
        Some(toast(toast_box.on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|view, _, _, cx| view.leave_cards(cx)),
        )))
    }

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
