use ryn_view::edit::EditSave;
use ryn_view::edit::writes::Written;

use super::*;

impl LibraryWindow {
    /// `None` while a save runs. Each change of the form by the user, and each reply that fills the
    /// form, takes the sheet from here.
    pub(super) fn edit_to_change(&mut self) -> Option<&mut EditSheet> {
        self.edit.as_mut().filter(|edit| !edit.saving)
    }

    pub(in crate::edit) fn edit_that_asked(
        &mut self,
        asked: &FocusHandle,
    ) -> Option<&mut EditSheet> {
        self.edit_to_change().filter(|edit| edit.focus == *asked)
    }

    pub(super) fn put_back_typing(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &self.edit else { return };
        for (_, input) in &edit.names {
            input.update(cx, |input, cx| input.set_text("", cx));
        }
        self.sync_inputs(cx);
    }

    pub fn save_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save_edit_now(cx) {
            window.focus(&self.focus.main);
        }
    }

    /// True if the sheet closed because no field changed. Else the sheet closes when the save
    /// worked.
    pub(super) fn save_edit_now(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_names(cx);
        let Some(edit) = self.edit_to_change() else {
            return false;
        };
        let request = match edit.form.save() {
            Ok(EditSave::Save(request)) => *request,
            Ok(EditSave::Close) => {
                self.edit_saved(cx);
                self.edit_closed(cx);
                return true;
            }
            Err(help) => {
                self.error(help, cx);
                return false;
            }
        };
        edit.saving = true;
        // The reply is for the sheet that asked: a switch of the library can close it, and the user
        // can open another one.
        let asked = edit.focus.clone();
        self.desk.menu = None;
        // The user can close the sheet and open it again before the call begins.
        let writing = Written::Books(vec![request.book]);
        let writing = self.state.book.detail_writes.begin(writing);
        let fields = request.fields.clone();
        let default_number = request.default_number.clone();
        self.call_result(
            Some(Step::of(
                text!("edit-saving"),
                self.state.place_of(&request.library),
                request.book,
            )),
            cx,
            move |backend| {
                let _writing = writing;
                actions::save_edit_now(backend, &request)
            },
            move |view, result, cx| {
                let sheet = view.edit.as_mut().filter(|edit| edit.focus == asked);
                let shows = sheet.is_some();
                if let Some(edit) = sheet {
                    edit.saving = false;
                }
                let report = match result {
                    Ok(report) => report,
                    Err(error) => {
                        view.error(error.message, cx);
                        return;
                    }
                };
                if shows {
                    view.edit_saved(cx);
                    view.leave_held_page(cx);
                }
                let then = view
                    .state
                    .apply_saved_edit(&report, &fields, default_number.as_deref());
                if then.refresh {
                    view.refresh(cx);
                }
                if then.load_health {
                    view.load_health(cx);
                }
            },
        );
        false
    }

    fn edit_saved(&mut self, cx: &mut Context<Self>) {
        self.edit = None;
        self.desk.menu = None;
        self.focus.focus_window = true;
        cx.notify();
    }
}
