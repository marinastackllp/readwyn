use ryn_view::edit::LanguageRequest;

use super::*;

impl LibraryWindow {
    pub(super) fn load_voice(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(edit)) = (self.library(), &self.edit) else {
            return;
        };
        let request = edit.form.voice_request(library);
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("listen-voices-not-loaded", reason = reason),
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

    pub(super) fn set_language(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        self.desk.menu = None;
        let Some(edit) = self.edit_to_change() else {
            return cx.notify();
        };
        let request = edit.form.set_language(language);
        self.load_language_voices(request, cx);
        cx.notify();
    }

    pub(super) fn load_language_voices(
        &mut self,
        request: LanguageRequest,
        cx: &mut Context<Self>,
    ) {
        let asked = request.clone();
        self.call(
            None,
            |reason| ryn_text::text!("listen-voices-not-loaded", reason = reason),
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
