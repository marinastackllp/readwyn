use ryn_api::{LibraryId, TypedDetails};
use ryn_view::edit::actions::TypedSheet;
use ryn_view::edit::typed::{Opens, TypedWrites};
use ryn_view::open_stores::OpenStores;

use super::*;

impl EditSheet {
    fn typed(&self, cx: &App) -> Option<TypedDetails> {
        let mut form = self.form.clone();
        for (kind, input) in self.names.iter().filter(|_| !self.saving) {
            let name = input.read(cx).text();
            if !name.trim().is_empty() {
                form.add_name(&kind.field(), &name);
            }
        }
        form.typed()
    }
}

impl LibraryWindow {
    /// The changes of the open sheet, with the names in the fields that no list has yet.
    fn typed_details(&self, cx: &App) -> Option<TypedDetails> {
        match &self.edit {
            Some(edit) => edit.typed(cx),
            None => self.many.sheet.as_ref()?.typed(cx),
        }
    }

    pub(crate) fn write_typed_details(&mut self, cx: &mut Context<Self>) {
        self.quit_check.details.keep(self.typed_details(cx));
        let writes = self.quit_check.details.open_writes();
        self.run_typed_writes(writes, cx);
    }

    fn run_typed_writes(&self, writes: Option<TypedWrites>, cx: &mut Context<Self>) {
        if let Some(writes) = writes {
            background::send(&self.backend, cx, move |backend| writes.store(backend));
        }
    }

    pub(crate) fn store_typed_details_at_end(&mut self, stores: &OpenStores, cx: &App) {
        self.quit_check.details.keep(self.typed_details(cx));
        if let Some(writes) = self.quit_check.details.open_writes() {
            stores.begin_change(Touched::default(), move |backend| writes.store(backend));
        }
    }

    /// The library of the sheet is away. The sheet comes back with the library.
    pub(crate) fn typed_sheet_went(&mut self, cx: &App) {
        let typed = self.typed_details(cx);
        if self.quit_check.details.follows() && typed.is_some() {
            self.quit_check.details.keep(typed);
            self.quit_check.details.sheet_went();
        }
    }

    pub(crate) fn load_typed_details(&mut self, cx: &mut Context<Self>) {
        background::run(
            &self.backend,
            cx,
            |backend| backend.typed_details(),
            |view, typed, cx| match typed {
                Ok(typed) => {
                    view.quit_check.details.came(typed);
                    cx.notify();
                }
                Err(error) => log::warn!("the typed details do not read: {}", error.message),
            },
        )
        .detach();
    }

    pub(crate) fn follow_typed_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_check.details.follows() {
            self.quit_check.details.keep(self.typed_details(cx));
        }
        let writes = self.quit_check.details.take_new_writes();
        self.run_typed_writes(writes, cx);
        if self.next_typed_sheet(window, cx).is_some() {
            cx.defer_in(window, |this, window, cx| this.open_typed_sheet(window, cx));
        }
    }

    /// The sheet must not open over another act of the user.
    fn next_typed_sheet(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<TypedDetails> {
        let current = self.state.library.current.as_ref()?;
        let libraries = &self.state.library.libraries;
        let is_listed = |library: &LibraryId| libraries.iter().any(|one| one.id == *library);
        let typed = self.quit_check.details.next(current, is_listed)?;
        let is_free = self.state.screen == Screen::Library
            && self.state.library.loaded
            && self.state.is_admin()
            && self.desk.menu.is_none()
            && !self.desk.sidebar_open
            && self.desk.drag.is_none()
            && self.state.selection.is_empty()
            && !self.state.sync.eject_alert
            && !self.state.quit.stopping
            && self.state.quit_alert().is_none()
            && self.has_room_for_sheet(current);
        let typed = is_free.then(|| typed.clone())?;
        self.user_is_quiet(window, cx).then_some(typed)
    }

    fn open_typed_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(typed) = self.next_typed_sheet(window, cx) else {
            return;
        };
        let is_here = self.library().as_ref() == Some(&typed.sheet.library);
        let if_it_fails = match is_here {
            true => Opens::OnlyByHand,
            false => Opens::InItsLibrary,
        };
        self.quit_check.details.set_opens(&typed.sheet, if_it_fails);
        let books = typed.sheet.books.clone();
        self.after_the_writes(books, window, cx, move |view, window, cx| {
            let began = view.state.book.detail_writes.now();
            let to_load = typed.clone();
            view.call_in(
                None,
                |reason| text!("book-details-not-loaded", reason = reason),
                window,
                cx,
                move |backend| actions::load_typed_sheet(backend, &to_load),
                move |view, loaded, window, cx| {
                    let details = &mut view.quit_check.details;
                    let Some(loaded) = loaded else {
                        details.set_opens(&typed.sheet, Opens::OnlyByHand);
                        return log::warn!("the books of the typed details are gone");
                    };
                    if !is_here {
                        details.set_opens(&typed.sheet, Opens::FromAnyLibrary);
                        // Else a later frame loads them again.
                        if view.next_typed_sheet(window, cx).as_ref() == Some(&typed) {
                            let details = &mut view.quit_check.details;
                            details.set_opens(&typed.sheet, Opens::InItsLibrary);
                            view.select_library(typed.sheet.library, cx);
                        }
                        return;
                    }
                    let writes = &view.state.book.detail_writes;
                    let mut books = typed.sheet.books.iter();
                    let is_old = books.any(|book| writes.is_old(*book, began, began));
                    let details = &mut view.quit_check.details;
                    details.set_opens(&typed.sheet, Opens::InItsLibrary);
                    let is_next = view.next_typed_sheet(window, cx).as_ref() == Some(&typed)
                        && view.library().as_ref() == Some(&typed.sheet.library);
                    if is_next && !is_old {
                        view.open_loaded_typed_sheet(&typed, loaded, window, cx);
                    }
                },
            );
        });
    }

    fn open_loaded_typed_sheet(
        &mut self,
        typed: &TypedDetails,
        loaded: TypedSheet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let has_changes = match loaded {
            TypedSheet::One(detail) => {
                let Some(mut form) = self.state.edit_form(&detail) else {
                    return;
                };
                self.quit_check.details.show_in(&mut form);
                let has_changes = form.changes() > 0;
                if has_changes {
                    self.open_edit_form(form, window, cx);
                }
                has_changes
            }
            TypedSheet::Many(rows, shared) => {
                let ryn_api::TypedChanges::Many(of_many) = &typed.changes else {
                    return;
                };
                let (library, rows) =
                    (typed.sheet.library.clone(), rows.iter().collect::<Vec<_>>());
                let draft = self.state.many_draft(library, &rows, of_many.order.clone());
                let mut form = draft.apply_open_edit_many(*shared);
                self.quit_check
                    .details
                    .show_in_many(&typed.sheet, &mut form);
                let has_changes = form.changes() > 0;
                if has_changes {
                    self.open_many_with(form, cx);
                }
                has_changes
            }
        };
        if !has_changes {
            // The save ended before the app did.
            self.write_typed_details(cx);
        }
    }
}
