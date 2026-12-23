//! "Save" of the edit sheet. The sheet stays open with its input until the library has the
//! changes: if the save fails, the user reads the error over the sheet and tries again.
//! While the save runs, the sheet takes no input: a change in that time would be in the
//! sheet and not in the library, or the other way round, and nothing would say so.

use ryn_view::edit::EditSave;

use super::*;

impl LibraryWindow {
    /// The sheet to change its input: `None` while its save runs. Each change of the form by
    /// the user, and each reply that fills the form, takes the sheet from here.
    pub(super) fn edit_to_change(&mut self) -> Option<&mut EditSheet> {
        self.edit.as_mut().filter(|edit| !edit.saving)
    }

    /// The sheet for a reply to a request of the sheet whose focus is `asked`: `None` if that
    /// sheet closed, also if another one is open.
    pub(super) fn edit_that_asked(&mut self, asked: &FocusHandle) -> Option<&mut EditSheet> {
        self.edit_to_change().filter(|edit| edit.focus == *asked)
    }

    /// Typing while a save runs changes nothing: the fields show again what the save sends.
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

    /// Saves the changed fields, with each typed name. Returns true if the sheet closed: no
    /// field changed. Else the sheet closes when the save worked. While a save runs, a second
    /// one does nothing.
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
        // A switch of the library can close this sheet before the reply, and the user can open
        // another one: the reply is for the sheet that asked.
        let asked = edit.focus.clone();
        self.desk.menu = None;
        let count = request.count;
        let default_number = request.default_number.clone();
        self.call_result(
            Some(text!("edit-saving")),
            cx,
            move |backend| actions::save_edit_now(backend, &request),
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
                    .apply_saved_edit(&report, count, default_number.as_deref());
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

    /// The sheet goes after its save. The focused field goes with it: the window takes the
    /// focus back.
    fn edit_saved(&mut self, cx: &mut Context<Self>) {
        self.edit = None;
        self.desk.menu = None;
        self.focus.focus_window = true;
        cx.notify();
    }
}
