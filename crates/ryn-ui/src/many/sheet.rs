use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::Modifiers;
use ryn_api::ReadingStatus;
use ryn_text::text;
use ryn_view::edit::writes::Written;
use ryn_view::edit::{AuthorChoice, AuthorField, AuthorPicked, SectionItem};
use ryn_view::many::open_changes::SelectionChange;
use ryn_view::many::state::{ManyDraft, SelectionTarget};
use ryn_view::many::{
    ManyField, ManyForm, ManyText, Mode, Selection, SelectionShelf, ShelfCheck, Was,
};

use crate::edit::sheet::AuthorMenu;
use crate::ui::OptionalChild;
use crate::window::late::AskedAt;
use crate::window::prelude::*;

actions!(readwyn_many, [ClearSelection]);

pub const WINDOW_CONTEXT: &str = "LibraryWindow";

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        crate::keys::binding("cmd-a", crate::input::SelectAll, Some(WINDOW_CONTEXT)),
        crate::keys::binding("escape", ClearSelection, Some(WINDOW_CONTEXT)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

const SHEET_WIDTH: f32 = 840.0;
const SHEET_HEIGHT: f32 = 700.0;
const SHEET_TOP: f32 = 32.0;
const SHEET_BOTTOM: f32 = 24.0;
const SIDE: f32 = 170.0;
const STACK_COVER: f32 = 146.0;
const STACK_STEP: (f32, f32) = (12.0, 10.0);
pub(crate) const BAR_BOTTOM: f32 = 24.0;
pub(crate) const BAR_HEIGHT: f32 = 44.0;
pub(crate) const BAR_MENU_ABOVE: f32 = 16.0;

pub(crate) struct ManySheet {
    pub form: ManyForm,
    texts: Vec<(ManyText, Entity<TextInput>)>,
    names: Vec<(ManyField, Entity<TextInput>)>,
    focus: FocusHandle,
    scroll: gpui::ScrollHandle,
    discard: bool,
    discard_focus: FocusHandle,
    saving: bool,
    _subscriptions: Vec<Subscription>,
}

impl ManySheet {
    fn text(&self, text: ManyText) -> &Entity<TextInput> {
        &self
            .texts
            .iter()
            .find(|(t, _)| *t == text)
            .expect("the sheet makes a field for each `ManyText`")
            .1
    }

    fn names(&self, field: ManyField) -> &Entity<TextInput> {
        &self
            .names
            .iter()
            .find(|(f, _)| *f == field)
            .expect("the sheet makes a field for each list of names")
            .1
    }

    pub(crate) fn typed(&self, cx: &App) -> Option<ryn_api::TypedDetails> {
        let mut form = self.form.clone();
        for (field, input) in self.names.iter().filter(|_| !self.saving) {
            form.add_name(*field, &input.read(cx).text());
        }
        form.typed()
    }

    fn first_focus(&self, cx: &App) -> FocusHandle {
        self.names(ManyField::Authors).focus_handle(cx)
    }
}

pub(crate) struct ManyState {
    pub sheet: Option<ManySheet>,
    pub remove: bool,
    focus_sheet: bool,
    alert_focus: FocusHandle,
    pub(crate) bar_focus: FocusHandle,
    shelves_focus: FocusHandle,
    /// A number, so that each drop is a status of its own.
    cleared: Option<usize>,
    cleared_count: usize,
    cleared_timer: Task<()>,
    status_said: Option<(usize, String)>,
    status_said_count: usize,
    status_said_timer: Task<()>,
    pub(crate) clear_focus: FocusHandle,
    pub(crate) bar: super::bar::BarBounds,
}

/// A screen reader has read the status by then.
const CLEARED_FOR: Duration = Duration::from_secs(5);

impl ManyState {
    pub fn new(cx: &mut App) -> ManyState {
        ManyState {
            sheet: None,
            remove: false,
            focus_sheet: false,
            alert_focus: cx.focus_handle(),
            bar_focus: cx.focus_handle().tab_stop(true),
            shelves_focus: cx.focus_handle(),
            cleared: None,
            cleared_count: 0,
            cleared_timer: Task::ready(()),
            bar: Default::default(),
            status_said: None,
            status_said_count: 0,
            status_said_timer: Task::ready(()),
            clear_focus: cx.focus_handle().tab_stop(true),
        }
    }
}

impl LibraryWindow {
    fn many_sheet(&self) -> &ManySheet {
        self.many
            .sheet
            .as_ref()
            .expect("`render_many` draws its parts only while its sheet is set")
    }

    pub fn selection(&self) -> &Selection {
        &self.state.selection
    }

    pub fn many_form(&self) -> Option<&ManyForm> {
        self.many.sheet.as_ref().map(|s| &s.form)
    }

    pub fn many_form_mut(&mut self) -> Option<&mut ManyForm> {
        self.many.sheet.as_mut().map(|s| &mut s.form)
    }

    pub fn many_changed(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.many.sheet else {
            return;
        };
        let form = sheet.form.clone();
        for (text, input) in &sheet.texts {
            let value = form.text(*text).to_owned();
            if input.read(cx).text() != value {
                input.update(cx, |input, cx| input.set_text(&value, cx));
            }
        }
        for (field, input) in &sheet.names {
            let placeholder = form.placeholder(*field);
            input.update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        }
        cx.notify();
    }

    pub fn many_remove_open(&self) -> bool {
        self.many.remove
    }

    /// The books of another library or another server have the same IDs.
    pub(crate) fn clear_many_books(&mut self) {
        self.state.selection.clear();
        self.many.sheet = None;
        self.many.remove = false;
        self.many.status_said = None;
        self.close_omnibus();
    }

    pub fn click_book(&mut self, book: BookId, modifiers: Modifiers, cx: &mut Context<Self>) {
        if modifiers.secondary() {
            self.state.selection.toggle(book);
            self.many.cleared = None;
            self.desk.menu = None;
            cx.notify();
        } else if modifiers.shift {
            self.state.extend_selection_to(book);
            self.many.cleared = None;
            self.desk.menu = None;
            cx.notify();
        } else {
            match self.state.plain_click_book(book) {
                state::BookOpen::Away => self.book_not_available(book, cx),
                state::BookOpen::Open => self.select_book(book, cx),
            }
        }
    }

    pub fn select_all_books(&mut self, cx: &mut Context<Self>) {
        if self.state.screen == Screen::BookSources {
            self.select_all_source_books(cx);
            return;
        }
        if self.state.screen != Screen::Library || self.many.sheet.is_some() {
            return;
        }
        let order = self.state.shown_order();
        self.state.selection.select_all(&order);
        self.many.cleared = None;
        cx.notify();
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if self.desk.menu.is_some() {
            self.desk.menu = None;
        } else if self.state.screen == Screen::Book {
            self.leave_book_page(cx);
        } else if self.state.screen == Screen::BookSources {
            self.escape_from_source(cx);
        } else {
            self.drop_selection(cx);
        }
        cx.notify();
    }

    fn drop_selection(&mut self, cx: &mut Context<Self>) {
        if self.state.selection.is_empty() {
            return;
        }
        self.state.selection.clear();
        self.many.cleared_count += 1;
        self.many.cleared = Some(self.many.cleared_count);
        self.many.cleared_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CLEARED_FOR).await;
            this.update(cx, |view, cx| {
                view.many.cleared = None;
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn drop_selection_from_bar(&mut self, cx: &mut Context<Self>) {
        if self.desk.menu.is_some() {
            self.clear_selection(cx);
            return;
        }
        let selected = !self.state.selection.is_empty();
        self.drop_selection(cx);
        if selected && self.state.screen == Screen::Library {
            self.book.focus_books = true;
        }
        cx.notify();
    }

    pub(crate) fn render_selection_cleared(&self) -> Option<Stateful<Div>> {
        let drop = self
            .many
            .cleared
            .filter(|_| self.state.selection.is_empty());
        let status = self.many.status_said.as_ref();
        if drop.is_none() && status.is_none() {
            return None;
        }
        let words = |words: &str| {
            gpui::A11y::new(gpui::Role::Status)
                .label(words.to_owned())
                .live(gpui::Live::Polite)
        };
        Some(
            div()
                .id("selection-said")
                .absolute()
                .size_0()
                .children(drop.map(|drop| {
                    div()
                        .id(("selection-cleared", drop))
                        .debug_selector(|| "selection-cleared".into())
                        .absolute()
                        .size_0()
                        .a11y(words(text!("many-selection-cleared")))
                }))
                .children(status.map(|(said, status)| {
                    div()
                        .id(("selection-status-said", *said))
                        .absolute()
                        .size_0()
                        .a11y(words(status))
                })),
        )
    }

    pub(crate) fn leave_book_page(&mut self, cx: &mut Context<Self>) {
        let book = self.state.book.selected;
        self.back_to_library(cx);
        if self.state.screen == Screen::Library && book.is_some() {
            self.desk.book_cursor = book;
            self.book.focus_books = true;
        }
    }

    pub fn open_edit_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.an_edit_sheet_is_open() {
            return;
        }
        let Some(request) = self.state.open_edit_many_request() else {
            return;
        };
        let asked = self.state.book.detail_writes.ask();
        let at = self.ask_late_edit(window, cx);
        self.load_edit_many(request, (asked, at), window, cx);
    }

    fn load_edit_many(
        &mut self,
        (target, draft): (SelectionTarget, ManyDraft),
        (asked, at): (u64, Rc<AskedAt>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.after_the_writes(target.books.clone(), window, cx, move |view, window, cx| {
            if !view.waits_for_late_edit(&at) {
                return;
            }
            let writes = view.state.book.detail_writes.clone();
            let began = writes.now();
            let to_load = (target.clone(), draft.clone());
            view.call_in(
                Some(Step::of(
                    text!("many-reading"),
                    view.state.place_of(&target.library),
                    target.sorted_books(),
                )),
                |reason| ryn_text::text!("many-details-not-loaded", reason = reason),
                window,
                cx,
                move |backend| {
                    let (target, draft) = to_load;
                    ryn_view::many::actions::open_edit_many(backend, &target, draft)
                },
                move |view, (loaded, shared), _, cx| {
                    let request = (asked, at.clone());
                    let open =
                        move |view: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                            let mut books = target.books.iter();
                            if books.any(|book| writes.is_old(*book, began, asked)) {
                                view.load_edit_many((target, draft), request, window, cx);
                                return;
                            }
                            view.drop_late_edits();
                            if let Some(form) = view.state.apply_open_edit_many(loaded, shared) {
                                view_open_sheet(view, form, cx);
                            }
                        };
                    view.open_late_edit(&at, open, cx);
                },
            );
        });
    }

    fn many_input(
        &mut self,
        placeholder: &str,
        value: &str,
        cx: &mut Context<Self>,
    ) -> Entity<TextInput> {
        let placeholder = placeholder.to_owned();
        let value = value.to_owned();
        cx.new(|cx| {
            let mut input = TextInput::new(&placeholder, cx).bare();
            input.set_text(&value, cx);
            input
        })
    }

    fn build_many_sheet(&mut self, form: ManyForm, cx: &mut Context<Self>) -> ManySheet {
        let mut subscriptions = Vec::new();
        let mut texts = Vec::new();
        for text in ManyText::ALL {
            let value = form.text(text).to_owned();
            let input = self.many_input(form.text_placeholder(text), &value, cx);
            subscriptions.push(
                cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(value) => {
                        let Some(sheet) = this.many_to_change() else {
                            return this.put_back_many_typing(cx);
                        };
                        sheet.form.set_text(text, value.clone());
                        cx.notify();
                    }
                    InputEvent::Submitted(_) => {
                        this.save_many_now(cx);
                    }
                }),
            );
            texts.push((text, input));
        }
        let mut names = Vec::new();
        for field in [ManyField::Authors, ManyField::Genres, ManyField::Tags] {
            let input = cx.new(|cx| {
                let input = TextInput::new(form.placeholder(field), cx).bare();
                if field == ManyField::Authors {
                    input.passes_arrows()
                } else {
                    input
                }
            });
            subscriptions.push(
                cx.subscribe(&input, move |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(_) => {
                        let Some(sheet) = this.many_to_change() else {
                            return this.put_back_many_typing(cx);
                        };
                        sheet.form.reset_author_choice();
                        cx.notify();
                    }
                    InputEvent::Submitted(typed) => match field {
                        ManyField::Authors => this.pick_many_author(None, cx),
                        _ => this.add_many_name(field, typed.clone(), cx),
                    },
                }),
            );
            names.push((field, input));
        }
        ManySheet {
            form,
            texts,
            names,
            focus: cx.focus_handle(),
            scroll: gpui::ScrollHandle::new(),
            discard: false,
            discard_focus: cx.focus_handle(),
            saving: false,
            _subscriptions: subscriptions,
        }
    }

    pub fn open_many_with(&mut self, form: ManyForm, cx: &mut Context<Self>) {
        view_open_sheet(self, form, cx);
    }

    fn many_to_change(&mut self) -> Option<&mut ManySheet> {
        self.many.sheet.as_mut().filter(|sheet| !sheet.saving)
    }

    fn put_back_many_typing(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.many.sheet else {
            return;
        };
        for (_, input) in &sheet.names {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        self.many_changed(cx);
    }

    fn add_many_name(&mut self, field: ManyField, typed: String, cx: &mut Context<Self>) {
        if typed.trim().is_empty() {
            self.save_many_now(cx);
            return;
        }
        let Some(sheet) = self.many_to_change() else {
            return;
        };
        let input = sheet.names(field).clone();
        sheet.form.add_name(field, &typed);
        input.update(cx, |input, cx| input.set_text("", cx));
        self.many_changed(cx);
    }

    fn many_author_choices(&self, cx: &App) -> Vec<AuthorChoice> {
        let Some(sheet) = &self.many.sheet else {
            return Vec::new();
        };
        let typed = sheet.names(ManyField::Authors).read(cx).text();
        sheet
            .form
            .author_choices(&self.state.library.facets.authors, &typed)
    }

    fn pick_many_author(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        // The filter of `many_to_change`: the call borrows the authors of the library too.
        let Some(sheet) = self.many.sheet.as_mut().filter(|sheet| !sheet.saving) else {
            return;
        };
        let input = sheet.names(ManyField::Authors).clone();
        let typed = input.read(cx).text();
        match sheet
            .form
            .pick_author(&self.state.library.facets.authors, &typed, index)
        {
            AuthorPicked::Nothing => {}
            AuthorPicked::Save => {
                self.save_many_now(cx);
            }
            AuthorPicked::Added => {
                input.update(cx, |input, cx| input.set_text("", cx));
                self.many_changed(cx);
            }
        }
    }

    fn move_many_author_choice(&mut self, step: isize, cx: &mut Context<Self>) {
        let count = self.many_author_choices(cx).len();
        if let Some(sheet) = &mut self.many.sheet
            && sheet.form.move_author_choice(step, count)
        {
            cx.notify();
        }
    }

    pub(crate) fn add_typed_many_names(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.many.sheet else {
            return;
        };
        let typed: Vec<(ManyField, String)> = sheet
            .names
            .iter()
            .map(|(field, input)| (*field, input.read(cx).text()))
            .filter(|(_, name)| !name.trim().is_empty())
            .collect();
        for (field, name) in typed {
            self.add_many_name(field, name, cx);
        }
    }

    fn remove_many_name(&mut self, field: ManyField, index: usize, cx: &mut Context<Self>) {
        if let Some(sheet) = self.many_to_change() {
            sheet.form.remove_name(field, index);
        }
        self.many_changed(cx);
    }

    fn set_many_mode(&mut self, field: ManyField, mode: Mode, cx: &mut Context<Self>) {
        if let Some(sheet) = self.many_to_change() {
            sheet.form.set_mode(field, mode);
        }
        self.many_changed(cx);
    }

    fn undo_many(&mut self, field: ManyField, cx: &mut Context<Self>) {
        if let Some(sheet) = self.many_to_change() {
            sheet.form.undo(field);
        }
        self.many_changed(cx);
    }

    pub fn cancel_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.menu.is_some() {
            self.desk.menu = None;
            cx.notify();
            return;
        }
        self.add_typed_many_names(cx);
        let Some(sheet) = self.many_to_change() else {
            return;
        };
        if sheet.form.needs_discard_confirm() {
            sheet.discard = true;
            window.focus(&sheet.discard_focus);
            cx.notify();
        } else {
            self.close_many(window, cx);
        }
    }

    fn keep_editing_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.many.sheet {
            sheet.discard = false;
            let first = sheet.first_focus(cx);
            window.focus(&first);
        }
        cx.notify();
    }

    fn close_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.many.sheet = None;
        self.desk.menu = None;
        window.focus(&self.focus.main);
        cx.notify();
    }

    pub fn save_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save_many_now(cx) {
            window.focus(&self.focus.main);
        }
    }

    fn save_many_now(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_many_names(cx);
        let Some(sheet) = self.many_to_change() else {
            return false;
        };
        let request = match sheet.form.save() {
            Ok(Some(request)) => request,
            Ok(None) => {
                self.many_saved(cx);
                return true;
            }
            Err(help) => {
                self.error(help, cx);
                return false;
            }
        };
        sheet.saving = true;
        let asked = sheet.focus.clone();
        self.desk.menu = None;
        // The user can open a sheet for these books again before the call begins.
        let writing = Written::Books(request.books.clone());
        let writing = self.state.book.detail_writes.begin(writing);
        let step = Step::of(
            text!("many-saving"),
            self.state.place_of(&request.library),
            request.books.iter().copied().collect::<BTreeSet<_>>(),
        );
        self.call_result(
            Some(step),
            cx,
            move |backend| {
                let _writing = writing;
                ryn_view::many::actions::save_many_now(backend, &request)
            },
            move |view, result, cx| {
                let sheet = view.many.sheet.as_mut().filter(|s| s.focus == asked);
                let shows = sheet.is_some();
                if let Some(sheet) = sheet {
                    sheet.saving = false;
                }
                match result {
                    Ok(report) => {
                        if shows {
                            view.many_saved(cx);
                        }
                        view.state.apply_save_many(report);
                        view.refresh(cx);
                    }
                    Err(error) => view.error(error.message, cx),
                }
            },
        );
        false
    }

    fn many_saved(&mut self, cx: &mut Context<Self>) {
        self.many.sheet = None;
        self.desk.menu = None;
        self.focus.focus_window = true;
        cx.notify();
    }

    pub fn set_selection_status(&mut self, status: Option<ReadingStatus>, cx: &mut Context<Self>) {
        let stores = crate::shared::open_stores(cx);
        let Some(change) = self.state.change_selection_status(&stores, status) else {
            return;
        };
        let count = change.count();
        self.desk.menu = None;
        self.send_selection_change(change, cx, move |view, cx| {
            view.say_selection(ryn_view::many::status_set(count, status), cx);
            view.refresh_then(cx, move |view, cx| {
                if view.state.selection_left_the_list(count) {
                    view.book.focus_books = true;
                    cx.notify();
                }
            });
        });
    }

    fn send_selection_change(
        &mut self,
        change: SelectionChange,
        cx: &mut Context<Self>,
        stored: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let sent = change.clone();
        self.call_result(
            None,
            cx,
            move |backend| sent.send(backend),
            move |view, result, cx| {
                view.selection_change_ended(&change, &result, cx);
                if result.is_ok() {
                    stored(view, cx);
                }
            },
        );
    }

    pub(crate) fn selection_change_ended(
        &mut self,
        change: &SelectionChange,
        result: &ApiResult<()>,
        cx: &mut Context<Self>,
    ) {
        self.end_change(&change.store_at_end(), cx, |view, cx| {
            let shows_refusal = view.shows_refusal_of_quit();
            if view.state.end_selection_change(change, result) {
                view.change_refused(shows_refusal, cx);
            }
        });
    }

    fn say_selection(&mut self, words: String, cx: &mut Context<Self>) {
        self.many.status_said_count += 1;
        let said = self.many.status_said_count;
        self.many.status_said = Some((said, words));
        self.many.status_said_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CLEARED_FOR).await;
            this.update(cx, |view, cx| {
                if view
                    .many
                    .status_said
                    .as_ref()
                    .is_some_and(|(n, _)| *n == said)
                {
                    view.many.status_said = None;
                    cx.notify();
                }
            })
            .ok();
        });
        cx.notify();
    }

    pub fn set_selection_shelf(
        &mut self,
        shelf: String,
        on: bool,
        said: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let stores = crate::shared::open_stores(cx);
        let Some(change) = self.state.change_selection_shelf(&stores, shelf, on) else {
            return;
        };
        self.send_selection_change(change, cx, move |view, cx| {
            if let Some(said) = said {
                view.say_selection(said, cx);
            }
            view.refresh(cx);
        });
    }

    pub fn ask_remove_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.can_remove_selection() {
            return;
        }
        self.desk.menu = None;
        self.many.remove = true;
        window.focus(&self.many.alert_focus);
        cx.notify();
    }

    fn cancel_remove_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.many.remove = false;
        window.focus(&self.focus.main);
        cx.notify();
    }

    fn remove_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.many.remove = false;
        window.focus(&self.focus.main);
        let Some(target) = self.state.remove_selection_request() else {
            return;
        };
        let text = ryn_view::many::removed(target.books.len());
        let key = self
            .state
            .pend_removal(target.library.clone(), target.books.clone());
        let (library, books) = (target.library.clone(), target.books.clone());
        self.hold_removal(library, books, key, text, cx, move |backend| {
            ryn_view::many::actions::remove_selection(backend, &target)
        });
    }

    pub(crate) fn focus_selection_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.menu = None;
        window.focus(&self.many.bar_focus);
        window.set_focus_visible(true);
        cx.notify();
    }

    fn bar_last(&self, admin: bool, reads: bool) -> &FocusHandle {
        if admin || reads {
            &self.many.clear_focus
        } else {
            &self.many.bar_focus
        }
    }

    fn selection_bar_key(&self, event: &gpui::KeyDownEvent, window: &mut Window) -> bool {
        if self.desk.menu.is_some() || event.keystroke.modifiers.modified() {
            return false;
        }
        let last = self.bar_last(self.state.is_admin(), self.state.can_save());
        super::bar::bar_key(event, &self.many.bar_focus, last, window)
    }

    pub(crate) fn render_selection_bar(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let count = self.state.selection_bar_count()?;
        let colors = &t.colors;
        let hint = self
            .state
            .selection_shows_merge_hint()
            .then(|| ryn_view::many::merge_hint(ryn_api::system::MAC));
        let admin = self.state.is_admin() && hint.is_none();
        let reads = self.state.can_save() && hint.is_none();
        let menu = self.desk.menu;
        let mut bar = super::bar::shell(t, count, ryn_view::many::bar_label(count))
            .on_action(
                cx.listener(|this, _: &ClearSelection, _, cx| this.drop_selection_from_bar(cx)),
            )
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if this.selection_bar_key(event, window) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }));
        if let Some(hint) = hint {
            bar = bar.child(
                div()
                    .debug_selector(|| "selection-merge-hint".into())
                    .whitespace_nowrap()
                    .text_color(c(colors.ink_2))
                    .child(hint),
            );
        }
        if admin {
            bar = bar.child(
                ui::button("selection-edit", Kind::Normal)
                    .size(Size::Small)
                    .label(text!("many-bar-edit"))
                    .build(t)
                    .track_focus(&self.many.bar_focus)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_edit_many(window, cx)
                    })),
            );
        }
        if reads {
            let shelves_open = menu == Some(Menu::SelectionShelves);
            let shelves = ui::button("selection-shelf", Kind::Normal)
                .size(Size::Small)
                .label(text!("many-bar-shelf"))
                .caret()
                .pressed(shelves_open)
                .build(t)
                .when(!admin, |d| d.track_focus(&self.many.bar_focus))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::SelectionShelves, cx)
                }));
            let shelves_menu = shelves_open.then(|| self.selection_shelves_menu(t, cx));
            bar = bar.child(self.anchor_over_bar(shelves, shelves_menu));
            let status_open = menu == Some(Menu::SelectionStatus);
            let status = ui::button("selection-status", Kind::Normal)
                .size(Size::Small)
                .label(text!("many-bar-status"))
                .caret()
                .pressed(status_open)
                .build(t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_menu(Menu::SelectionStatus, cx)
                }));
            let status_menu = status_open.then(|| self.selection_status_menu(t, cx));
            bar = bar.child(self.anchor_over_bar(status, status_menu));
        }
        if admin {
            let blocked = self.state.find_covers_target().is_none();
            let mut covers = ui::button("selection-covers", Kind::Normal)
                .size(Size::Small)
                .label(ryn_view::covers::button())
                .disabled(blocked);
            if let Some(tip) = self.state.bulk_blocked_tip() {
                covers = covers.tooltip(tip);
            }
            bar = bar.child(covers.build(t).when(!blocked, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.start_find_covers(window, cx)
                }))
            }));
            bar = bar.child(self.selection_more(t, cx));
            bar = bar.child(
                ui::button("selection-remove", Kind::Danger)
                    .size(Size::Small)
                    .label(text!("many-bar-remove"))
                    .build(t)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.ask_remove_selection(window, cx)
                    })),
            );
        }
        bar = bar.child(self.many.bar.clear(
            t,
            super::bar::clear_button(t, self.bar_last(admin, reads)).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.desk.menu = None;
                    this.drop_selection_from_bar(cx);
                },
            )),
        ));
        Some(super::bar::over_books(bar.child(self.many.bar.keeper())))
    }

    fn selection_status_menu(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let colors = &t.colors;
        let count = self.state.selected_rows().len();
        let heading = ryn_view::many::status_heading(count);
        let mut menu = named_menu(t, "selection-status-menu", &heading)
            .debug_selector(|| "selection-status-menu".into())
            .min_w(px(270.))
            .child(ui::menu_heading(t, &heading).a11y_hidden());
        let choices = self.state.selection_status_choices();
        let mut none_chosen = false;
        for (index, choice) in choices.into_iter().enumerate() {
            let Some(status) = choice.status else {
                none_chosen = choice.chosen;
                continue;
            };
            let dot = match status {
                ReadingStatus::CurrentlyReading => colors.accent,
                ReadingStatus::Read => colors.positive,
                ReadingStatus::DidNotFinish => colors.negative,
                ReadingStatus::ToRead | ReadingStatus::NextUp => colors.ctrl_line,
            };
            let lead = div()
                .flex_none()
                .size(px(8.))
                .mx(px(4.))
                .rounded_full()
                .bg(c(dot));
            menu = menu.child(
                ui::menu_row_lines(
                    t,
                    ("selection-status", index),
                    lead,
                    state::status_label(Some(status)),
                    choice.sub,
                    choice.chosen,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_selection_status(Some(status), cx)
                })),
            );
        }
        menu.child(ui::menu_rule(t))
            .child(
                ui::menu_row_lines(
                    t,
                    "selection-status-none",
                    div().flex_none().w(px(16.)),
                    text!("many-no-status"),
                    Some(text!("many-no-status-line")),
                    none_chosen,
                )
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.set_selection_status(None, cx)),
                ),
            )
            .into_any_element()
    }

    fn selection_shelves_menu(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let count = self.state.selected_rows().len();
        let heading = ryn_view::many::shelves_heading(count);
        let mut menu = named_menu(t, "selection-shelves-menu", &heading)
            .debug_selector(|| "selection-shelves-menu".into())
            .min_w(px(260.))
            .max_h(px(400.))
            .overflow_y_scroll()
            .child(ui::menu_heading(t, &heading).a11y_hidden());
        for (index, row) in self.state.selection_shelves().into_iter().enumerate() {
            let check = match row.check(count) {
                ShelfCheck::Off => ui::Check::Off,
                ShelfCheck::On => ui::Check::On,
                ShelfCheck::Mixed => ui::Check::Mixed,
            };
            let sub = row.share_line(count);
            let spoken = if index == 0 {
                Some(row.first_spoken(count))
            } else {
                sub.clone()
            };
            let sets = row.click_sets(count);
            let SelectionShelf { name, .. } = row;
            let shelf = name.clone();
            let a11y = gpui::A11y::labeled(gpui::Role::MenuItemCheckBox, name.clone());
            let a11y = match check {
                ui::Check::Off => a11y.toggled(false),
                ui::Check::On => a11y.toggled(true),
                ui::Check::Mixed => a11y.mixed(),
            };
            let a11y = match spoken {
                Some(spoken) => a11y.description(spoken),
                None => a11y,
            };
            let item = ui::menu_option(
                t,
                ("selection-shelf", index),
                &name,
                sub.as_deref(),
                false,
                false,
            )
            .a11y(a11y)
            .child(ui::check(t, check).a11y_hidden().ml_auto())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_selection_shelf(shelf.clone(), sets, None, cx)
            }));
            menu = menu.child(if index == 0 {
                item.track_focus(&self.many.shelves_focus)
            } else {
                item
            });
        }
        menu.child(ui::menu_rule(t))
            .child(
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
                        ui::button("selection-add-shelf", Kind::Normal)
                            .size(Size::Small)
                            .label(text!("many-shelf-add"))
                            .build(t)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                let name = this.inputs.shelf_name.read(cx).text();
                                this.add_shelf(name, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn render_remove_selection(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.many.remove {
            return None;
        }
        let (title, text, label) = self.state.remove_selection_alert();
        let remove = sheet::alert_button(t, "selection-remove-books", Kind::Danger, label)
            .on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.remove_selection(window, cx)),
            );
        let cancel =
            sheet::alert_button(
                t,
                "selection-remove-cancel",
                Kind::Normal,
                text!("many-cancel"),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.cancel_remove_selection(window, cx)
            }));
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "selection-remove-scrim",
                    id: "selection-remove-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![remove.into_any_element(), cancel.into_any_element()],
                },
                &self.many.alert_focus,
            )
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.cancel_remove_selection(window, cx)
            }))
            .into_any_element(),
        )
    }

    pub(crate) fn render_many(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.many.sheet.as_ref()?;
        if std::mem::take(&mut self.many.focus_sheet) {
            let first = sheet.first_focus(cx);
            window.focus(&first);
        }
        let sheet = self.many.sheet.as_ref()?;
        let form = &sheet.form;
        let head = sheet::lead_head(
            t,
            ui::sm(t).truncate().child(form.heading.clone()),
            form.title(),
        )
        .a11y_hidden();
        let body = sheet::columns_body(
            "many-body",
            &sheet.scroll,
            self.render_many_side(t),
            self.render_many_form(t, window, cx),
        )
        .debug_selector(|| "many-body".into());
        let (count, note) = form.summary_parts();
        let summary = sheet::summary_with_note(t, count, note);
        let foot =
            sheet::foot(t)
                .child(summary)
                .child(
                    ui::button("many-cancel", Kind::Normal)
                        .label(text!("many-cancel"))
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.cancel_many(window, cx)
                        })),
                )
                .child(
                    ui::button("many-save", Kind::Primary)
                        .label(form.save_label())
                        .build(t)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.save_many(window, cx)
                        })),
                );
        let width = sheet::width(window, SHEET_WIDTH);
        let height = sheet::height(window, SHEET_TOP, SHEET_BOTTOM).min(SHEET_HEIGHT);
        let dialog = sheet::panel(t, "many-dialog", || "many-sheet".into(), width)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, form.title())
                    .modal()
                    .description(titles_spoken(form)),
            )
            .max_h(px(height))
            .key_context(EDIT_CONTEXT)
            .track_focus(&sheet.focus)
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.cancel_many(window, cx)),
            )
            .type_style(&crate::theme::ty::BODY)
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "many-backdrop", SHEET_TOP)
                .child(dialog)
                .into_any_element(),
        )
    }

    pub(crate) fn render_many_discard(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.many.sheet.as_ref().filter(|sheet| sheet.discard)?;
        let keep = sheet::alert_button(
            t,
            "many-discard-keep",
            Kind::Primary,
            text!("many-keep-editing"),
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.keep_editing_many(window, cx)),
        );
        let discard = sheet::alert_button(t, "many-discard", Kind::Normal, text!("many-discard"))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_many(window, cx)));
        let alert = sheet::alert_over_sheet(
            t,
            sheet::AlertText {
                scrim: "many-discard-scrim",
                id: "many-discard-alert",
                title: &sheet.form.discard_title(),
                text: &sheet.form.discard_text(),
                buttons: vec![keep.into_any_element(), discard.into_any_element()],
            },
            &sheet.discard_focus,
        )
        .on_action(
            cx.listener(|this, _: &CloseDialog, window, cx| this.keep_editing_many(window, cx)),
        );
        Some(alert.into_any_element())
    }

    fn render_many_side(&self, t: &Theme) -> Div {
        let form = &self.many_sheet().form;
        let colors = &t.colors;
        let covers = form.covers.len().max(1);
        let stack_h = STACK_COVER * 1.5 + STACK_STEP.1 * (covers - 1) as f32;
        let mut stack = div()
            .debug_selector(|| "many-stack".into())
            .relative()
            .w(px(SIDE))
            .h(px(stack_h))
            .mb(px(4.));
        for (index, (path, title)) in form.covers.iter().zip(&form.titles).enumerate() {
            stack = stack.child(
                div()
                    .absolute()
                    .left(px(STACK_STEP.0 * index as f32))
                    .top(px(STACK_STEP.1 * index as f32))
                    .child(ui::cover_in(
                        t,
                        path.as_ref(),
                        STACK_COVER,
                        false,
                        &self.covers,
                    ))
                    .when(path.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, STACK_COVER, title, ""))
                    }),
            );
        }
        let mut titles = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .text_size(px(12.5))
            .line_height(px(17.));
        // `truncate` clips a long title in this flex column without "…".
        for title in &form.titles {
            titles = titles.child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .child(crate::fit::fit_text(title.clone(), 1)),
            );
        }
        if let Some(more) = form.more_line() {
            titles = titles.child(div().text_color(c(colors.ink_2)).child(more));
        }
        div()
            .w(px(SIDE))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(12.))
            .a11y_hidden()
            .child(stack)
            .child(
                ui::lbl(
                    t,
                    &ryn_view::format::books_text(form.books.len() as u64),
                    false,
                )
                .mb(px(0.)),
            )
            .child(titles)
    }

    fn render_many_form(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.many_names_field(t, ManyField::Authors, window, cx))
            .child(sheet::pair(
                self.many_text_field(t, ManyText::Series, text!("many-series"), window, cx),
                self.many_number_field(t, window, cx),
            ))
            .child(ui::rule(t))
            .child(sheet::pair(
                self.many_text_field(t, ManyText::Publisher, text!("many-publisher"), window, cx),
                self.many_text_field(t, ManyText::Published, text!("many-published"), window, cx),
            ))
            .child(sheet::pair(
                self.many_language_field(t, cx),
                self.many_section_field(t, cx),
            ))
            .child(self.many_names_field(t, ManyField::Genres, window, cx))
            .child(self.many_names_field(t, ManyField::Tags, window, cx))
    }

    fn many_was(&self, t: &Theme, field: ManyField, cx: &mut Context<Self>) -> Option<Div> {
        let form = &self.many.sheet.as_ref()?.form;
        let was = form.was(field)?;
        let back = match &was {
            Was::Was(old) => text!("edit-was-spoken", old = old.as_str()),
            Was::Note(note) => note.clone(),
        };
        // Not UI text: a selector of the tests.
        let undo_selector = format!("many-undo {field:?}");
        let undo = div()
            .id(SharedString::from(format!("many-undo-{field:?}")))
            .debug_selector(move || undo_selector.clone())
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!("many-undo-spoken", field = field_label(field)),
                )
                .description(back),
            )
            .flex_none()
            .cursor_pointer()
            .font_weight(FontWeight(500.))
            .text_color(c(t.colors.accent_ink))
            .child(text!("many-undo"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.undo_many(field, cx)));
        // Not UI text: a selector of the tests.
        let selector = format!("many-was {field:?}");
        let line = crate::edit::sheet::was_row(t).debug_selector(move || selector.clone());
        Some(match was {
            Was::Was(old) => line
                .child(div().flex_none().a11y_hidden().child(text!("many-was")))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .a11y_hidden()
                        .line_through()
                        .text_decoration_color(c(t.colors.ink_2))
                        .child(old),
                )
                .child(undo),
            Was::Note(note) => line
                .child(div().flex_initial().min_w_0().a11y_hidden().child(note))
                .child(undo),
        })
    }

    fn many_text_field(
        &self,
        t: &Theme,
        text: ManyText,
        label: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sheet = self.many_sheet();
        let field = text.field();
        let changed = sheet.form.changed(field);
        let input = sheet.text(text);
        let spoken = if sheet.form.text(text).is_empty() && shows_mixed(&sheet.form, field) {
            text!("many-field-mixed-spoken", label = label)
        } else {
            label.to_owned()
        };
        input.update(cx, |input, _| {
            input.set_a11y_label(spoken);
            input.set_a11y_placeholder(None);
        });
        let boxed = sheet::input_box(t, input, changed, window, cx);
        div()
            .debug_selector(move || format!("many-field {label}"))
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, label, changed).a11y_hidden())
            .child(boxed)
            .when_some_child(self.many_was(t, field, cx))
    }

    fn many_number_field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let sheet = self.many_sheet();
        let on = sheet.form.number_in_order;
        let input = sheet.text(ManyText::From);
        input.update(cx, |input, _| {
            input.set_a11y_label(text!("many-from-spoken"));
            input.set_a11y_placeholder(None);
        });
        let focus = input.focus_handle(cx);
        let focused = focus.is_focused(window);
        let from = ui::inp(t, false, focused)
            .w(px(64.))
            .flex_none()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(input.clone()),
            );
        let note = sheet.form.number_note();
        let check = div()
            .id("many-number-in-order")
            .debug_selector(|| "many-number-in-order".into())
            .a11y(
                gpui::A11y::labeled(gpui::Role::CheckBox, text!("many-number-in-order"))
                    .toggled(on)
                    .description(note.clone()),
            )
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .child(ui::check(t, if on { ui::Check::On } else { ui::Check::Off }).a11y_hidden())
            .child(div().a11y_hidden().child(text!("many-number-in-order")))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(sheet) = this.many_to_change() {
                    sheet.form.number_in_order = !sheet.form.number_in_order;
                }
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, text!("many-number"), on).a11y_hidden())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .min_h(px(32.))
                    .child(check)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .a11y_hidden()
                                    .text_color(c(t.colors.ink_2))
                                    .child(text!("many-number-from")),
                            )
                            .child(from),
                    ),
            )
            .child(self.many_was(t, ManyField::Number, cx).unwrap_or_else(|| {
                crate::edit::sheet::was_row(t)
                    .debug_selector(|| "many-number-note".into())
                    .child(div().a11y_hidden().flex_1().min_w_0().child(note))
            }))
    }

    fn many_modes(&self, t: &Theme, field: ManyField, cx: &mut Context<Self>) -> Div {
        let mode = self.many_sheet().form.names(field).mode;
        let mut seg = ui::seg_mini(t);
        for option in Mode::ALL {
            // Not UI text: a selector of the tests.
            let selector = format!("many-mode {field:?} {}", option.label());
            seg = seg.child(
                ui::tab_mini(
                    t,
                    SharedString::from(format!("many-mode-{field:?}-{option:?}")),
                    option.label(),
                    option == mode,
                )
                .debug_selector(move || selector.clone())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_many_mode(field, option, cx)
                })),
            );
        }
        seg
    }

    fn many_names_field(
        &self,
        t: &Theme,
        field: ManyField,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sheet = self.many_sheet();
        let form = &sheet.form;
        let changed = form.changed(field);
        let input = sheet.names(field).clone();
        let focus = input.focus_handle(cx);
        let focused = focus.is_focused(window);
        let label = match field {
            ManyField::Authors => text!("many-authors"),
            ManyField::Genres => text!("many-genres"),
            _ => text!("many-tags"),
        };
        let adds = match field {
            ManyField::Authors => text!("many-add-author"),
            ManyField::Genres => text!("many-add-genre"),
            _ => text!("many-add-tag"),
        };
        let mixed = shows_mixed(form, field);
        let spoken = if mixed {
            text!("many-field-mixed-spoken", label = adds)
        } else {
            adds.to_owned()
        };
        let placeholder = (!mixed).then(|| SharedString::from(form.placeholder(field)));
        input.update(cx, |input, _| {
            input.set_a11y_label(spoken);
            input.set_a11y_placeholder(placeholder);
        });
        let edit_field = match field {
            ManyField::Authors => ryn_view::edit::Field::Authors,
            ManyField::Genres => ryn_view::edit::Field::Genres,
            _ => ryn_view::edit::Field::Tags,
        };
        let count = form.names(field).names.len();
        let mut well = ui::inp(t, changed, focused)
            .debug_selector(move || format!("many-well {label}"))
            .flex_wrap()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, {
                let focus = focus.clone();
                move |_, window, _| window.focus(&focus)
            });
        for (index, name) in form.names(field).names.iter().enumerate() {
            let tip = text!("edit-remove-name", name = name.as_str());
            let place = ryn_view::edit::name_place_spoken(&edit_field, index + 1, count);
            let remove = sheet::name_remove(
                t,
                sheet::name_remove_id(&format!("{field:?}"), &form.names(field).names, index),
                Some(tip.clone()),
            )
            .a11y(gpui::A11y::labeled(gpui::Role::Button, tip).description(place))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.remove_many_name(field, index, cx)
            }));
            let chip = name.clone();
            well = well.child(
                ui::removable_tok(t, name)
                    .debug_selector(move || format!("many-chip {chip}"))
                    .child(remove),
            );
        }
        well = well.child(sheet::name_input(input.clone(), count == 0));
        if field == ManyField::Authors {
            let choices = if focused {
                self.many_author_choices(cx)
            } else {
                Vec::new()
            };
            let menu = AuthorMenu {
                hovered: form.author_hovered(choices.len()),
                choices,
                pick: LibraryWindow::pick_many_author,
                step: LibraryWindow::move_many_author_choice,
            };
            well = self.with_author_menu(t, well, input, menu, cx);
        }
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(24.))
                    .mb(px(6.))
                    .child(ui::lbl(t, label, changed).mb(px(0.)))
                    .child(div().flex_1())
                    .child(self.many_modes(t, field, cx)),
            )
            .child(well)
            .when_some_child(self.many_was(t, field, cx))
    }

    fn many_language_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let form = &self.many_sheet().form;
        let changed = form.changed(ManyField::Language);
        let open = self.desk.menu == Some(Menu::Language);
        let shown = form.language_shown();
        let (text, set) = form.language_text();
        let ink = if set { t.colors.ink } else { t.colors.ink_2 };
        let label = text!("many-language");
        let spoken = text!("edit-choice-spoken", label = label, value = text.as_str());
        let choice = ui::inp(t, changed, open)
            .id("many-language")
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).expanded(open))
            .cursor_pointer()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .a11y_hidden()
                    .text_color(c(ink))
                    .child(text),
            )
            .child(icon(Icon::Caret, 11., c(t.colors.icon)))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Language, cx)),
            );
        let menu = open.then(|| {
            let current = shown.clone().flatten();
            let mut menu = named_menu(t, "many-language-menu", label)
                .w(px(220.))
                .max_h(px(320.))
                .overflow_y_scroll();
            for code in ryn_view::edit::language_choices(current.as_deref()) {
                let owned = code.clone();
                menu = menu.child(
                    ui::menu_item(
                        t,
                        SharedString::from(format!("many-language-{code}")),
                        state::language_name(&code),
                        current.as_deref() == Some(code.as_str()),
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            if let Some(sheet) = this.many_to_change() {
                                sheet.form.language = Some(Some(owned.clone()));
                            }
                            this.desk.menu = None;
                            cx.notify();
                        },
                    )),
                );
            }
            menu.into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, label, changed).a11y_hidden())
            .child(self.anchor(choice, menu, 36., false).w_full())
            .when_some_child(self.many_was(t, ManyField::Language, cx))
    }

    fn many_section_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let form = &self.many_sheet().form;
        let changed = form.changed(ManyField::Section);
        let open = self.desk.menu == Some(Menu::Section);
        let shown = form.section_shown();
        let ink = if shown.is_none() {
            t.colors.ink_2
        } else {
            t.colors.ink
        };
        let label = text!("many-section");
        let shown_text = form.section_text();
        let spoken = text!(
            "edit-choice-spoken",
            label = label,
            value = shown_text.as_str()
        );
        let choice = ui::inp(t, changed, open)
            .id("many-section")
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).expanded(open))
            .cursor_pointer()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .a11y_hidden()
                    .text_color(c(ink))
                    .child(shown_text),
            )
            .child(icon(Icon::Caret, 11., c(t.colors.icon)))
            .on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(Menu::Section, cx)),
            );
        let menu = open.then(|| {
            let mut menu = named_menu(t, "many-section-menu", label)
                .w(px(300.))
                .max_h(px(372.))
                .overflow_y_scroll();
            let pick = |genre: Option<ryn_api::Genre>| {
                cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                    if let Some(sheet) = this.many_to_change() {
                        sheet.form.section = Some(genre);
                    }
                    this.desk.menu = None;
                    cx.notify();
                })
            };
            for item in form.section_menu() {
                menu = match item {
                    SectionItem::Automatic { label, chosen } => menu.child(
                        ui::menu_option(
                            t,
                            "many-section-automatic",
                            &label,
                            Some(text!("many-automatic-line")),
                            chosen,
                            false,
                        )
                        .on_click(pick(None)),
                    ),
                    SectionItem::Rule => menu.child(ui::menu_rule(t)),
                    SectionItem::Family(name) => menu.child(ui::menu_heading(t, name)),
                    SectionItem::Genre { genre, chosen } => menu.child(
                        ui::menu_option(
                            t,
                            SharedString::from(format!("many-section-{}", genre.id())),
                            genre.label(),
                            None,
                            chosen,
                            false,
                        )
                        .on_click(pick(Some(genre))),
                    ),
                };
            }
            menu.into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, label, changed).a11y_hidden())
            .child(self.anchor(choice, menu, 36., false).w_full())
            .when_some_child(self.many_was(t, ManyField::Section, cx))
    }
}

fn named_menu(t: &Theme, id: &'static str, name: &str) -> Stateful<Div> {
    ui::menu(t, id).a11y(gpui::A11y::labeled(gpui::Role::Menu, name.to_owned()))
}

fn field_label(field: ManyField) -> &'static str {
    match field {
        ManyField::Authors => text!("many-authors"),
        ManyField::Series => text!("many-series"),
        ManyField::Number => text!("many-number"),
        ManyField::Publisher => text!("many-publisher"),
        ManyField::Published => text!("many-published"),
        ManyField::Language => text!("many-language"),
        ManyField::Genres => text!("many-genres"),
        ManyField::Tags => text!("many-tags"),
        ManyField::Section => text!("many-section"),
    }
}

fn shows_mixed(form: &ManyForm, field: ManyField) -> bool {
    form.placeholder(field) == text!("many-mixed")
}

fn titles_spoken(form: &ManyForm) -> String {
    let mut titles = form.titles.iter();
    let Some(first) = titles.next() else {
        return String::new();
    };
    let all = titles.fold(first.clone(), |all, title| {
        text!("many-titles-and", all = all, title = title.as_str())
    });
    match form.more_line() {
        Some(more) => text!("many-titles-more", all = all, more = more),
        None => all,
    }
}

fn view_open_sheet(view: &mut LibraryWindow, mut form: ManyForm, cx: &mut Context<LibraryWindow>) {
    view.quit_check
        .details
        .show_in_many(&form.sheet(), &mut form);
    let sheet = view.build_many_sheet(form, cx);
    view.many.sheet = Some(sheet);
    view.many.focus_sheet = true;
    view.desk.menu = None;
    cx.notify();
}
