//! The language and the voice of the edit sheet: the Voice field shows the voices of the
//! language that the sheet shows, also after Undo.

use ryn_view::edit::LanguageRequest;

use super::*;

impl LibraryWindow {
    /// Asks the backend for the voice of the book (it detects it if the book has none
    /// yet) and the voices of its language on this Mac, for the Voice field.
    pub(super) fn load_voice(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        let request = edit.form.voice_request(library);
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::load_voice(backend, &request),
            move |view, reply, _| {
                if let Some(edit) = &mut view.edit {
                    edit.form.apply_voice(reply, &asked);
                }
            },
        );
    }

    pub(super) fn set_voice(&mut self, voice: Option<String>, cx: &mut Context<Self>) {
        if let Some(edit) = self.edit_to_change() {
            edit.form.set_voice(voice);
        }
        self.desk.menu = None;
        cx.notify();
    }

    /// Chooses the language. The voice goes back to automatic, and the Voice menu lists
    /// the voices of the new language.
    pub(super) fn set_language(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let Some(edit) = self.edit_to_change() else {
            return cx.notify();
        };
        let request = edit.form.set_language(language);
        self.load_language_voices(request, cx);
        cx.notify();
    }

    /// Asks the backend for the voices of the language that the sheet shows now, for the
    /// Voice field.
    pub(super) fn load_language_voices(
        &mut self,
        request: LanguageRequest,
        cx: &mut Context<Self>,
    ) {
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::set_language(backend, &request),
            move |view, voices, _| {
                if let Some(edit) = &mut view.edit {
                    edit.form.apply_language_voices(&asked, voices);
                }
            },
        );
    }
}
