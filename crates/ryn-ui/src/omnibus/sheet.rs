//! EPUB merge and split (`EpubMergeBar.dc.html`, `EpubMerge.dc.html`,
//! `EpubSplitMenu.dc.html`, `EpubSplit.dc.html`): "Merge into one book…" in the "…"
//! menu of the selection bar opens the merge sheet; "Split into books…" in the "…" menu
//! of the book screen opens the split sheet, and "Merge with other books…" there selects
//! the book in the library (`EpubMergeStart.dc.html`). The backend makes the books
//! (`Backend::merge_books`, `Backend::split_book`).

use std::collections::HashMap;

use crate::window::prelude::*;

use ryn_text::text;
use ryn_view::omnibus::{MergeCover, MergeForm, MergeText, SplitForm, cover_of};

use crate::ui::OptionalChild;

/// The merge sheet is as wide as the sheet for many books.
const MERGE_WIDTH: f32 = 840.0;
const SPLIT_WIDTH: f32 = 720.0;
const SHEET_TOP: f32 = 32.0;
const SHEET_BOTTOM: f32 = 24.0;
const SIDE: f32 = 170.0;
const TOC_HEIGHT: f32 = 392.0;
const TOC_RADIUS: f32 = 10.0;

pub(crate) struct MergeSheet {
    pub form: MergeForm,
    texts: Vec<(MergeText, Entity<TextInput>)>,
    authors: Entity<TextInput>,
    focus: FocusHandle,
    scroll: gpui::ScrollHandle,
    /// The bounds of "Change cover" in the last frame: its menu opens over it when the
    /// window has no room under it.
    cover_button: crate::window::Measured,
    cover_menu_scroll: gpui::ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl MergeSheet {
    fn text(&self, text: MergeText) -> &Entity<TextInput> {
        &self
            .texts
            .iter()
            .find(|(t, _)| *t == text)
            .expect("the sheet makes a field for each `MergeText`")
            .1
    }
}

pub(crate) struct SplitSheet {
    pub form: SplitForm,
    titles: HashMap<usize, Entity<TextInput>>,
    focus: FocusHandle,
    scroll: gpui::ScrollHandle,
    subscriptions: Vec<Subscription>,
}

pub(crate) struct OmnibusState {
    pub merge: Option<MergeSheet>,
    pub split: Option<SplitSheet>,
    /// The open sheet takes the keyboard focus in the next frame.
    focus_sheet: bool,
    /// The control with the focus was in the open sheet in the last frame.
    holds_focus: bool,
}

impl OmnibusState {
    pub fn new() -> OmnibusState {
        OmnibusState {
            merge: None,
            split: None,
            focus_sheet: false,
            holds_focus: false,
        }
    }
}

fn text_input(
    placeholder: &str,
    value: &str,
    cx: &mut Context<LibraryWindow>,
) -> Entity<TextInput> {
    let placeholder = placeholder.to_owned();
    let value = value.to_owned();
    cx.new(|cx| {
        let mut input = TextInput::new(&placeholder, cx).bare();
        input.set_text(&value, cx);
        input
    })
}

impl LibraryWindow {
    pub fn merge_form(&self) -> Option<&MergeForm> {
        self.omnibus.merge.as_ref().map(|s| &s.form)
    }

    pub fn split_form(&self) -> Option<&SplitForm> {
        self.omnibus.split.as_ref().map(|s| &s.form)
    }

    /// A row that changes or closes can take the control with the focus out of the open
    /// sheet: the focus goes to the sheet, so that Escape still reaches it. A sheet over it
    /// (the import) keeps its own lost focus.
    pub(crate) fn omnibus_focus_lost(window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.on_focus_lost(window, |this, window, cx| {
            if !this.omnibus.holds_focus {
                return;
            }
            // GPUI calls this inside the draw, where a new focus asks for no frame.
            cx.defer_in(window, |this, window, cx| {
                let merge = this.omnibus.merge.as_ref().map(|sheet| &sheet.focus);
                let split = this.omnibus.split.as_ref().map(|sheet| &sheet.focus);
                if let Some(focus) = merge.or(split)
                    && !focus.contains_focused(window, cx)
                {
                    window.focus(focus);
                }
            });
        })
    }

    /// Closes both sheets: the books of another library have the same IDs.
    pub(crate) fn close_omnibus(&mut self) {
        self.omnibus.merge = None;
        self.omnibus.split = None;
    }

    pub fn open_merge(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let Some((target, rows)) = self.state.open_merge_request() else {
            return;
        };
        let asked = target.clone();
        self.call(
            Some(text!("omnibus-reading-books")),
            cx,
            move |backend| ryn_view::omnibus::actions::open_merge(backend, &target),
            move |view, pages, cx| {
                if let Some(form) = view.state.apply_open_merge(&asked, rows, pages) {
                    view.open_merge_with(form, cx);
                }
            },
        );
    }

    /// Opens the merge sheet with a form, in a test or a capture, without the backend.
    pub fn open_merge_with(&mut self, form: MergeForm, cx: &mut Context<Self>) {
        let mut subscriptions = Vec::new();
        let mut texts = Vec::new();
        for (text, placeholder, value) in [
            (MergeText::Title, text!("omnibus-title"), form.title.clone()),
            (
                MergeText::Series,
                text!("omnibus-series-none"),
                form.series.clone(),
            ),
            (MergeText::Number, "\u{2013}", form.number.clone()),
        ] {
            let input = text_input(placeholder, &value, cx);
            subscriptions.push(
                cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(value) => {
                        if let Some(sheet) = &mut this.omnibus.merge {
                            sheet.form.set_text(text, value.clone());
                            cx.notify();
                        }
                    }
                    InputEvent::Submitted(_) => this.merge_now(cx),
                }),
            );
            texts.push((text, input));
        }
        let authors = text_input(text!("omnibus-add-author"), "", cx);
        subscriptions.push(cx.subscribe(&authors, |this, _, event: &InputEvent, cx| {
            if let InputEvent::Submitted(_) = event {
                this.add_typed_author(cx);
            }
        }));
        self.omnibus.merge = Some(MergeSheet {
            form,
            texts,
            authors,
            focus: cx.focus_handle(),
            scroll: gpui::ScrollHandle::new(),
            cover_button: Default::default(),
            cover_menu_scroll: gpui::ScrollHandle::new(),
            _subscriptions: subscriptions,
        });
        self.omnibus.focus_sheet = true;
        self.desk.menu = None;
        cx.notify();
    }

    fn add_typed_author(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.omnibus.merge else {
            return;
        };
        let input = sheet.authors.clone();
        sheet.form.add_author(&input.read(cx).text());
        input.update(cx, |input, cx| input.set_text("", cx));
        cx.notify();
    }

    fn merge_form_mut(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut MergeForm)) {
        if let Some(sheet) = &mut self.omnibus.merge {
            let before = sheet.form.title.clone();
            f(&mut sheet.form);
            // A new order gives a new default title.
            if sheet.form.title != before {
                let title = sheet.form.title.clone();
                let input = sheet.text(MergeText::Title).clone();
                input.update(cx, |input, cx| input.set_text(&title, cx));
            }
        }
        cx.notify();
    }

    fn close_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.menu.is_some() {
            self.desk.menu = None;
            cx.notify();
            return;
        }
        self.omnibus.merge = None;
        window.focus(&self.focus.main);
        cx.notify();
    }

    /// "Merge": the merge goes to the library of the form. It can take long, so the sheet
    /// closes while it runs, and shows again with its input if the merge fails
    /// ([`LibraryWindow::has_room_for_sheet`]).
    pub fn merge_now(&mut self, cx: &mut Context<Self>) {
        self.add_typed_author(cx);
        let Some(sheet) = &self.omnibus.merge else {
            return;
        };
        let library = sheet.form.library.clone();
        let request = match sheet.form.request() {
            Ok(request) => request,
            Err(help) => {
                self.error(help, cx);
                return;
            }
        };
        let sheet = self.omnibus.merge.take();
        self.desk.menu = None;
        self.focus.focus_window = true;
        self.state.begin_merge_now(&request);
        let count = request.books.len();
        let title = request.title.clone();
        let asked = library.clone();
        self.call_result(
            Some(text!("omnibus-merging")),
            cx,
            move |backend| ryn_view::omnibus::actions::merge_now(backend, &library, &request),
            move |view, result, cx| match result {
                Ok(_) => {
                    view.state.apply_merge_now(count, &title);
                    view.refresh(cx);
                }
                Err(error) => {
                    if view.has_room_for_sheet(&asked) {
                        view.omnibus.merge = sheet;
                        view.omnibus.focus_sheet = true;
                    }
                    view.error(error.message, cx);
                }
            },
        );
    }

    /// "Merge with other books…" of the "…" menu of a book (`EpubMergeStart.dc.html`): the
    /// library with this book selected, and the hint of the selection bar.
    pub fn merge_with_others(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if self.state.merge_with_others() {
            self.go(Screen::Library, cx);
        }
        cx.notify();
    }

    pub fn open_split(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let Some(request) = self.state.open_split_request() else {
            return;
        };
        let asked = request.clone();
        self.call(
            Some(text!("omnibus-reading-contents")),
            cx,
            move |backend| ryn_view::omnibus::actions::open_split(backend, &request),
            move |view, outline, cx| {
                if let Some(form) = view.state.apply_open_split(outline, &asked) {
                    view.open_split_with(form, cx);
                }
            },
        );
    }

    /// Opens the split sheet with a form, in a test or a capture, without the backend.
    pub fn open_split_with(&mut self, form: SplitForm, cx: &mut Context<Self>) {
        let checked = form.checked_entries();
        self.omnibus.split = Some(SplitSheet {
            form,
            titles: HashMap::new(),
            focus: cx.focus_handle(),
            scroll: gpui::ScrollHandle::new(),
            subscriptions: Vec::new(),
        });
        for entry in checked {
            self.split_title_input(entry, cx);
        }
        self.omnibus.focus_sheet = true;
        self.desk.menu = None;
        cx.notify();
    }

    fn split_title_input(&mut self, entry: usize, cx: &mut Context<Self>) {
        let Some(sheet) = &self.omnibus.split else {
            return;
        };
        if sheet.titles.contains_key(&entry) {
            return;
        }
        let value = sheet.form.titles[entry].clone();
        let input = text_input(text!("omnibus-part-title"), &value, cx);
        let subscription =
            cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
                InputEvent::Changed(value) => {
                    if let Some(sheet) = &mut this.omnibus.split {
                        sheet.form.titles[entry] = value.clone();
                    }
                    cx.notify();
                }
                InputEvent::Submitted(_) => this.split_now(cx),
            });
        if let Some(sheet) = &mut self.omnibus.split {
            sheet.titles.insert(entry, input);
            sheet.subscriptions.push(subscription);
        }
    }

    fn toggle_split_entry(&mut self, entry: usize, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.omnibus.split {
            sheet.form.toggle(entry);
            if sheet.form.checked[entry] {
                self.split_title_input(entry, cx);
            }
        }
        cx.notify();
    }

    /// The label of an entry becomes its title field, which takes the focus of the label.
    fn check_split_label(&mut self, entry: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_split_entry(entry, cx);
        if let Some(sheet) = &self.omnibus.split
            && sheet.form.checked[entry]
            && let Some(input) = sheet.titles.get(&entry)
        {
            window.focus(&input.focus_handle(cx));
        }
    }

    fn close_split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.omnibus.split = None;
        window.focus(&self.focus.main);
        // From a menu over the library or Stats, the book of the menu takes the focus back.
        if std::mem::take(&mut self.book.split_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    /// "Split": the split goes to the library of the form. The sheet closes while the split
    /// runs, and shows again with its input if the split fails, as the merge sheet.
    pub fn split_now(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.omnibus.split else {
            return;
        };
        let library = sheet.form.library.clone();
        let request = match sheet.form.request() {
            Ok(request) => request,
            Err(help) => {
                self.error(help, cx);
                return;
            }
        };
        let title = sheet.form.source_title.clone();
        let sheet = self.omnibus.split.take();
        self.focus.focus_window = true;
        let removed = request.remove_book;
        // From a menu over the library or Stats, the book of the menu takes the focus back,
        // unless the split removes it.
        if std::mem::take(&mut self.book.split_in_place) {
            self.focus_book_of_menu(!removed, cx);
        }
        let asked = library.clone();
        self.call_result(
            Some(text!("omnibus-splitting")),
            cx,
            move |backend| ryn_view::omnibus::actions::split_now(backend, &library, &request),
            move |view, result, cx| match result {
                Ok(report) => {
                    if view.state.apply_split_now(report, &title, removed) {
                        view.go(Screen::Library, cx);
                    }
                    view.refresh(cx);
                }
                Err(error) => {
                    if view.has_room_for_sheet(&asked) {
                        view.omnibus.split = sheet;
                        view.omnibus.focus_sheet = true;
                    }
                    view.error(error.message, cx);
                }
            },
        );
    }

    /// The "…" button of the selection bar and its menu (`EpubMergeBar.dc.html`,
    /// `LibrarySelectFetch.dc.html`).
    pub(crate) fn selection_more(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let open = self.desk.menu == Some(Menu::SelectionMore);
        let button =
            ui::button("selection-more", Kind::Normal)
                .size(Size::Small)
                .icon(Icon::More)
                .tooltip(text!("omnibus-more-actions"))
                .pressed(open)
                .build(t)
                .debug_selector(|| "selection-more".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::SelectionMore, cx)
                }));
        let menu = open.then(|| self.selection_more_menu(t, cx).into_any_element());
        self.anchor_over_bar(button, menu)
    }

    /// The menu of "…" of the selection bar. A right click on a selected book opens it at
    /// the pointer (`crate::library::book_menu`).
    pub(crate) fn selection_more_menu(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let merges = self.state.selection_merges();
        let count = self.state.selected_rows_count();
        // The menu has no heading to take its name from: it says the "…" button.
        ui::menu(t, "selection-more-menu")
            .a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                text!("omnibus-more-actions"),
            ))
            .debug_selector(|| "selection-more-menu".into())
            .min_w(px(270.))
            .child(
                ui::menu_action("merge-books", Icon::Merge, text!("omnibus-merge-menu"))
                    .second_line(ryn_view::omnibus::merge_line(merges, count))
                    .disabled(!merges)
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_merge(cx))),
            )
            .child(self.selection_fetch_item(t, cx))
    }

    #[allow(clippy::too_many_arguments)]
    fn omnibus_dialog(
        &self,
        t: &Theme,
        window: &Window,
        id: &'static str,
        width: f32,
        focus: &FocusHandle,
        head: (String, String),
        body: AnyElement,
        foot: Div,
    ) -> Stateful<Div> {
        let head = sheet::lead_head(
            t,
            ui::sm(t).min_w_0().child(crate::fit::fit_text(head.0, 1)),
            head.1,
        );
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM);
        let width = sheet::width(window, width);
        sheet::panel(t, id, move || id.into(), width)
            .max_h(px(height))
            .key_context(EDIT_CONTEXT)
            .track_focus(focus)
            .type_style(&crate::theme::ty::BODY)
            .child(head)
            .child(body)
            .child(foot)
    }

    fn backdrop(t: &Theme, id: &'static str, dialog: impl IntoElement) -> AnyElement {
        sheet::backdrop(t, id, SHEET_TOP)
            .child(dialog)
            .into_any_element()
    }

    /// An option with a checkbox and a second line (`.opt`).
    fn omnibus_option(
        t: &Theme,
        id: &'static str,
        on: bool,
        label: &str,
        line: String,
    ) -> Stateful<Div> {
        sheet::option_shell(id)
            .debug_selector(move || id.into())
            .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).mt(px(2.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(label.to_owned())
                    .child(ui::sm(t).child(line)),
            )
    }

    /// A text field (`.fld`) with its label.
    fn omnibus_field(
        t: &Theme,
        label: &'static str,
        input: &Entity<TextInput>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .debug_selector(move || format!("omnibus-field {label}"))
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, label, false))
            .child(sheet::input_box(t, input, false, window, cx))
    }

    /// The merge sheet (`EpubMerge.dc.html`).
    pub(crate) fn render_merge(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.omnibus.merge.as_ref()?;
        if std::mem::take(&mut self.omnibus.focus_sheet) {
            window.focus(&sheet.focus);
        }
        let sheet = self.omnibus.merge.as_ref()?;
        self.omnibus.holds_focus = sheet.focus.contains_focused(window, cx);
        let form = &sheet.form;
        let side = self.merge_side(t, sheet, window, cx);
        let fields = self.merge_fields(t, sheet, window, cx);
        let body = sheet::columns_body("merge-body", &sheet.scroll, side, fields);
        let foot = Self::merge_foot(t, form, cx);
        let dialog = self
            .omnibus_dialog(
                t,
                window,
                "merge-sheet",
                MERGE_WIDTH,
                &sheet.focus,
                (form.heading(), text!("omnibus-merge-title").to_owned()),
                body.into_any_element(),
                foot,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.close_merge(window, cx)),
            );
        Some(Self::backdrop(t, "merge-backdrop", dialog))
    }

    /// The column of the cover of the merge sheet: the cover, "Change cover" with its menu,
    /// and the line of the cover.
    fn merge_side(
        &self,
        t: &Theme,
        sheet: &MergeSheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = &sheet.form;
        let colors = &t.colors;
        let cover_book = form.cover_book();
        let cover_open = self.desk.menu == Some(Menu::MergeCover);
        // The box of the cover is `SIDE` wide in a column that can be wider: the words on a
        // cover without an image wrap inside the cover, not across the column.
        let cover = div()
            .debug_selector(|| "merge-cover".into())
            .relative()
            .w(px(SIDE))
            .flex_none()
            .map(|d| match cover_book {
                Some(book) => d
                    .child(ui::cover_in(
                        t,
                        book.cover.as_ref(),
                        SIDE,
                        false,
                        &self.covers,
                    ))
                    .when(book.cover.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, SIDE, &book.title, ""))
                    }),
                None => d.child(ui::blank_cover_words(t, SIDE, &form.title, "")),
            });
        let change = ui::button("merge-change-cover", Kind::Normal)
            .label(text!("omnibus-change-cover"))
            .caret()
            .full_width()
            .pressed(cover_open);
        // The column grows so that "Change cover" keeps its label on one line
        // (`EpubMerge.dc.html`). The cover stays at its left.
        let side_width = SIDE.max(change.one_line_width(window, t));
        let change = change
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_merge_cover_menu(cx)));
        let cover_menu = cover_open.then(|| self.merge_cover_menu(t, window, cx));
        div()
            .w(px(side_width))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(cover)
            .child(
                self.anchor_below_or_over(change, cover_menu, 6., &sheet.cover_button)
                    .w_full(),
            )
            .child(
                div()
                    .type_style(&crate::theme::ty::XS)
                    .text_color(c(colors.ink_2))
                    .child(form.cover_line()),
            )
    }

    /// The books of the merge in their order, each with its buttons that move it up and
    /// down.
    fn merge_books(&self, t: &Theme, sheet: &MergeSheet, cx: &mut Context<Self>) -> Div {
        let form = &sheet.form;
        let colors = &t.colors;
        let count = form.books.len();
        let mut list = div()
            .debug_selector(|| "merge-books".into())
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(c(colors.line))
            .overflow_hidden();
        for (index, book) in form.books.iter().enumerate() {
            let mover = |up: bool| {
                let off = if up { index == 0 } else { index + 1 == count };
                ui::button(
                    SharedString::from(format!("merge-{}-{index}", if up { "up" } else { "down" })),
                    Kind::Ghost,
                )
                .size(Size::Small)
                .icon(if up {
                    Icon::ChevronUp
                } else {
                    Icon::ChevronDown
                })
                .icon_px(14.)
                .tooltip(if up {
                    text!("omnibus-move-up")
                } else {
                    text!("omnibus-move-down")
                })
                .disabled(off)
                .build(t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if !off {
                        this.merge_form_mut(cx, |form| form.move_book(index, up));
                    }
                }))
            };
            let title = book.title.clone();
            list = list.child(
                div()
                    .debug_selector(move || format!("merge-book {title}"))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .py(px(8.))
                    .pl(px(12.))
                    .pr(px(8.))
                    .when(index > 0, |d| d.border_t_1().border_color(c(colors.line)))
                    .child(
                        div()
                            .w(px(16.))
                            .flex_none()
                            .text_right()
                            .tnum()
                            .text_size(px(12.))
                            .text_color(c(colors.ink_2))
                            .child((index + 1).to_string()),
                    )
                    .child(div().flex_none().w(px(28.)).child(ui::cover_in(
                        t,
                        book.cover.as_ref(),
                        28.,
                        true,
                        &self.covers,
                    )))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().min_w_0().font_weight(FontWeight(500.)).child(
                                crate::fit::fit_text(SharedString::from(book.title.clone()), 1),
                            ))
                            .child(ui::sm(t).min_w_0().child(crate::fit::fit_text(
                                SharedString::from(book.line.clone()),
                                1,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .gap(px(2.))
                            .child(mover(true))
                            .child(mover(false)),
                    ),
            );
        }
        list
    }

    /// The field of the authors: the names (`.tok`), each with its remove button, and the
    /// field that adds one.
    fn merge_authors(
        &self,
        t: &Theme,
        sheet: &MergeSheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = &sheet.form;
        // The authors as names (`.tok`) with a field that adds one.
        let authors_focus = sheet.authors.focus_handle(cx);
        let authors_focused = authors_focus.is_focused(window);
        let mut authors = ui::inp(t, false, authors_focused)
            .debug_selector(|| "merge-authors".into())
            .flex_wrap()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.focus(&authors_focus)
            })
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if sheet::is_tab_or_shift_tab(event) {
                    this.add_typed_author(cx);
                }
            }));
        for (index, name) in form.authors.iter().enumerate() {
            let tip = text!("edit-remove-name", name = name.as_str());
            let remove = sheet::name_remove(t, format!("merge-remove-author-{index}"), Some(tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.merge_form_mut(cx, |form| form.remove_author(index));
                    if let Some(sheet) = &this.omnibus.merge {
                        window.focus(&sheet.authors.focus_handle(cx));
                    }
                }));
            authors = authors.child(ui::removable_tok(t, name).child(remove));
        }
        authors.child(sheet::name_input(
            sheet.authors.clone(),
            form.authors.is_empty(),
        ))
    }

    /// The column of the fields of the merge sheet: the books, the title, the authors, the
    /// series and its number, and the two options.
    fn merge_fields(
        &self,
        t: &Theme,
        sheet: &MergeSheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = &sheet.form;
        let cover_pages = form.cover_pages;
        let remove = form.remove_books;
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(ui::lbl(t, text!("omnibus-books-in-order"), false))
                    .child(self.merge_books(t, sheet, cx)),
            )
            .child(Self::omnibus_field(
                t,
                text!("omnibus-title"),
                sheet.text(MergeText::Title),
                window,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(ui::lbl(t, text!("omnibus-authors"), false))
                    .child(self.merge_authors(t, sheet, window, cx)),
            )
            .child(sheet::pair(
                Self::omnibus_field(
                    t,
                    text!("omnibus-series"),
                    sheet.text(MergeText::Series),
                    window,
                    cx,
                ),
                Self::omnibus_field(
                    t,
                    text!("omnibus-number"),
                    sheet.text(MergeText::Number),
                    window,
                    cx,
                ),
            ))
            .child(ui::rule(t))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        Self::omnibus_option(
                            t,
                            "merge-cover-pages",
                            cover_pages,
                            text!("omnibus-cover-pages"),
                            text!("omnibus-cover-pages-line").to_owned(),
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.merge_form_mut(cx, |f| f.cover_pages = !f.cover_pages)
                            },
                        )),
                    )
                    .child(
                        Self::omnibus_option(
                            t,
                            "merge-remove-books",
                            remove,
                            text!("omnibus-remove-books"),
                            form.remove_line(),
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.merge_form_mut(cx, |f| f.remove_books = !f.remove_books)
                            },
                        )),
                    ),
            )
    }

    /// The foot of the merge sheet: the summary, Cancel, and Merge.
    fn merge_foot(t: &Theme, form: &MergeForm, cx: &mut Context<Self>) -> Div {
        sheet::foot(t)
            .child(
                ui::sm(t)
                    .flex_1()
                    .min_w_0()
                    .debug_selector(|| "merge-summary".into())
                    .child(form.summary()),
            )
            .child(
                ui::button("merge-cancel", Kind::Normal)
                    .label(text!("omnibus-cancel"))
                    .build(t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.close_merge(window, cx)
                        }),
                    ),
            )
            .child(
                ui::button("merge-books-now", Kind::Primary)
                    .label(form.merge_label())
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.merge_now(cx))),
            )
    }

    /// Opens the menu of "Change cover" with its choice in view, or closes it.
    fn toggle_merge_cover_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(sheet) = &self.omnibus.merge {
            let books = &sheet.form.books;
            let chosen = sheet.form.cover_book().map(|b| b.id);
            let item = match books.iter().position(|b| Some(b.id) == chosen) {
                Some(book) => book,
                // "No cover" is after the books and the rule.
                None => books.len() + 1,
            };
            sheet.cover_menu_scroll.scroll_to_item(item);
        }
        self.toggle_menu(Menu::MergeCover, cx);
    }

    fn merge_cover_menu(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let sheet = self
            .omnibus
            .merge
            .as_ref()
            .expect("`render_merge` draws the menu only while its sheet is open");
        let form = &sheet.form;
        let chosen = form.cover_book().map(|b| b.id);
        let mut menu = ui::menu(t, "merge-cover-menu")
            .debug_selector(|| "merge-cover-menu".into())
            .min_w(px(260.))
            .max_h(px(Self::room_below_or_over(
                window,
                6.,
                &sheet.cover_button,
            )))
            .overflow_y_scroll()
            .track_scroll(&sheet.cover_menu_scroll);
        for (index, book) in form.books.iter().enumerate() {
            let id = book.id;
            menu = menu.child(
                ui::menu_item(
                    t,
                    ("merge-cover-book", index),
                    &cover_of(&book.title),
                    chosen == Some(id),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.desk.menu = None;
                    this.merge_form_mut(cx, |f| f.cover = MergeCover::Book(id))
                })),
            );
        }
        menu.child(ui::menu_rule(t))
            .child(
                ui::menu_item(
                    t,
                    "merge-cover-none",
                    text!("omnibus-no-cover"),
                    chosen.is_none(),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.desk.menu = None;
                    this.merge_form_mut(cx, |f| f.cover = MergeCover::None)
                })),
            )
            .into_any_element()
    }

    /// The split sheet (`EpubSplit.dc.html`).
    pub(crate) fn render_split(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.omnibus.split.as_ref()?;
        if std::mem::take(&mut self.omnibus.focus_sheet) {
            window.focus(&sheet.focus);
        }
        let sheet = self.omnibus.split.as_ref()?;
        self.omnibus.holds_focus = sheet.focus.contains_focused(window, cx);
        let form = &sheet.form;
        let colors = &t.colors;
        let mut toc = div()
            .id("split-toc")
            .debug_selector(|| "split-toc".into())
            .track_scroll(&sheet.scroll)
            .flex()
            .flex_col()
            .max_h(px(TOC_HEIGHT))
            .overflow_y_scroll()
            .rounded(px(TOC_RADIUS))
            .border_1()
            .border_color(c(colors.line));
        for (n, row) in form.rows().into_iter().enumerate() {
            let entry = row.entry;
            let disclosure = if row.has_children {
                div()
                    .id(("split-open", entry))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(20.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(c(colors.hover)))
                    // The small carets of `.toc .dis` (`EpubSplit.dc.html`), 6 px wide in
                    // a box of 14 px, not the chevrons of 10 px.
                    .child(icon(
                        if row.expanded {
                            Icon::DisclosureOpen
                        } else {
                            Icon::DisclosureClosed
                        },
                        14.,
                        c(colors.icon),
                    ))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(sheet) = &mut this.omnibus.split {
                            sheet.form.toggle_expanded(entry);
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                div().flex_none().w(px(20.)).into_any_element()
            };
            let check = div()
                .id(("split-check", entry))
                .flex_none()
                .when(row.splittable, |d| d.cursor_pointer())
                .when(!row.splittable, |d| d.opacity(0.42))
                .child(ui::check(
                    t,
                    if row.checked {
                        ui::Check::On
                    } else {
                        ui::Check::Off
                    },
                ))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.toggle_split_entry(entry, cx)
                }));
            let label = row.label.clone();
            let body: AnyElement = match (row.checked, sheet.titles.get(&entry)) {
                (true, Some(input)) => {
                    let focus = input.focus_handle(cx);
                    let focused = focus.is_focused(window);
                    let title = row.label.clone();
                    // 32 px high: `.inp { min-height: 32px }` of `quire.css` wins over the
                    // `height: 28px` of `.toc .r .inp` (`EpubSplit.dc.html`).
                    ui::inp(t, false, focused)
                        .debug_selector(move || format!("split-title {title}"))
                        .flex_1()
                        .min_w_0()
                        .cursor_text()
                        .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(input.clone()),
                        )
                        .into_any_element()
                }
                _ => div()
                    .id(("split-label", entry))
                    .flex_1()
                    .min_w_0()
                    .when(row.splittable, |d| d.cursor_pointer())
                    .child(crate::fit::fit_text(
                        SharedString::from(row.label.clone()),
                        1,
                    ))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.check_split_label(entry, window, cx)
                    }))
                    .into_any_element(),
            };
            toc = toc.child(
                div()
                    .debug_selector(move || format!("split-row {label}"))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .min_h(px(40.))
                    .py(px(4.))
                    .pr(px(12.))
                    .pl(px(8. + 16. * row.depth as f32))
                    .when(n > 0, |d| d.border_t_1().border_color(c(colors.line)))
                    .relative()
                    .when(row.checked, |d| {
                        d.child(ui::row_wash(colors.accent_wash, TOC_RADIUS - 1.))
                    })
                    .child(disclosure)
                    .child(check)
                    .child(body)
                    .when_some(row.count, |d, count| {
                        let label = row.label.clone();
                        d.child(
                            div()
                                .tnum()
                                .debug_selector(move || format!("split-count {label}"))
                                .flex_none()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .text_color(c(colors.ink_2))
                                .child(count),
                        )
                    }),
            );
        }
        let remove = form.remove_book;
        let body = div()
            .id("split-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py(px(20.))
            .px(px(24.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(ui::sm(t).child(text!("omnibus-split-help")))
            .child(toc)
            .when_some_child(form.before_line().map(|line| {
                div()
                    .debug_selector(|| "split-before".into())
                    .type_style(&crate::theme::ty::XS)
                    .text_color(c(colors.ink_2))
                    .child(line)
            }))
            .child(
                Self::omnibus_option(
                    t,
                    "split-remove-book",
                    remove,
                    text!("omnibus-remove-source"),
                    form.remove_line(),
                )
                .pb(px(0.))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(sheet) = &mut this.omnibus.split {
                        sheet.form.remove_book = !sheet.form.remove_book;
                    }
                    cx.notify();
                })),
            );
        let foot =
            sheet::foot(t)
                // The note follows the count in one text: a long translation wraps under the
                // count, not in a narrow column beside it (`EpubSplit.dc.html`).
                .child(sheet::summary_with_note(
                    t,
                    form.count_line(),
                    Some(form.note().to_owned()),
                ))
                .child(
                    ui::button("split-cancel", Kind::Normal)
                        .label(text!("omnibus-cancel"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.close_split(window, cx)
                        })),
                )
                .child(
                    ui::button("split-book-now", Kind::Primary)
                        .label(form.split_label())
                        .disabled(form.checked_entries().is_empty())
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.split_now(cx))),
                );
        let dialog = self
            .omnibus_dialog(
                t,
                window,
                "split-sheet",
                SPLIT_WIDTH,
                &sheet.focus,
                (
                    form.heading.clone(),
                    text!("omnibus-split-title").to_owned(),
                ),
                body.into_any_element(),
                foot,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.close_split(window, cx)),
            );
        Some(Self::backdrop(t, "split-backdrop", dialog))
    }
}
