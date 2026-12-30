use ryn_view::failure::already_said;
use ryn_view::notebook::actions;
use ryn_view::notebook::state::{
    NotebookDetailReply, RemoveWordsRequest, WordSpeech, WordSpeechEnd, WordsApplied,
    WordsFollowUp, WordsReply,
};

use crate::window::prelude::*;

const WORDS_SAID_FOR: Duration = Duration::from_secs(6);

impl LibraryWindow {
    pub fn load_notebook_books(&mut self, cx: &mut Context<Self>) {
        let library = self.library();
        let Some(request) = self.state.notebook.books_request(library) else {
            return;
        };
        self.search_highlights_again(cx);
        let library = request.library.clone();
        self.call_result(
            None,
            cx,
            move |backend| actions::load_notebook_books(backend, &library),
            move |view, rows, cx| match rows {
                Ok(rows) => {
                    if let Some(book) = view.state.notebook.apply_books(&request, rows) {
                        view.show_notebook_book(book, cx);
                    }
                }
                Err(error) => {
                    let notebook = &mut view.state.notebook;
                    notebook.apply_books_failed(&request, &error.message);
                    let reason = error.message.as_str();
                    let list = ryn_text::text!("library-list-not-updated", reason = reason);
                    view.state.notices.error_too(&list);
                }
            },
        );
    }

    pub fn set_notebook_view(&mut self, view: state::NotebookView, cx: &mut Context<Self>) {
        let follow = self.state.notebook.set_view(view);
        self.desk.menu = None;
        self.desk.hovered_word = None;
        self.run_words_follow_up(follow, cx);
        cx.notify();
    }

    pub fn load_words(&mut self, cx: &mut Context<Self>) {
        self.ask_for_words(false, cx);
    }

    /// A reload of the library calls it if My Words is not on the screen, so a new error gives no
    /// toast.
    pub(crate) fn load_failed_words_again(&mut self, cx: &mut Context<Self>) {
        if self.state.notebook.words_failed.is_some() {
            self.ask_for_words(true, cx);
        }
    }

    fn ask_for_words(&mut self, quiet: bool, cx: &mut Context<Self>) {
        let request = self.state.notebook.words_request();
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| actions::load_words(backend, &request),
            move |view, reply: ApiResult<WordsReply>, cx| {
                let reply = match reply {
                    Ok(reply) => reply,
                    Err(error) => {
                        let notebook = &mut view.state.notebook;
                        notebook.apply_words_failed(&asked, &error.message);
                        // The page itself says that the words did not load.
                        let in_page = notebook.words_failed.is_some();
                        if !quiet {
                            view.state.notices.failure(error, |reason| match in_page {
                                true => reason.to_owned(),
                                false => ryn_text::text!(
                                    "notebook-words-not-loaded-reason",
                                    reason = reason
                                ),
                            });
                        }
                        return;
                    }
                };
                let applied = view.state.notebook.apply_words_reply(&asked, reply);
                match applied {
                    WordsApplied::LoadAgain => view.ask_for_words(quiet, cx),
                    WordsApplied::Shown => view.desk.hovered_word = None,
                    WordsApplied::Stale => {}
                }
            },
        );
    }

    pub fn select_words_book(&mut self, book: Option<WordBook>, cx: &mut Context<Self>) {
        let follow = self.state.notebook.select_words_book(book);
        self.desk.menu = None;
        self.run_words_follow_up(follow, cx);
        cx.notify();
    }

    fn run_words_follow_up(&mut self, follow: WordsFollowUp, cx: &mut Context<Self>) {
        if follow.stop_speaking {
            self.send_stop_speaking(cx);
        }
        if follow.load_words {
            self.load_words(cx);
        }
    }

    pub fn toggle_word_group(&mut self, headword: &str, cx: &mut Context<Self>) {
        if self.state.notebook.toggle_word_group(headword) {
            self.send_stop_speaking(cx);
        }
        cx.notify();
    }

    pub fn word_speaks(&self, headword: &str) -> bool {
        self.state.notebook.word_speaks(headword)
    }

    pub fn toggle_word_speech(&mut self, index: usize, cx: &mut Context<Self>) {
        let request = match self.state.notebook.begin_word_speech(index) {
            WordSpeech::NoGroup => return,
            WordSpeech::Stop => {
                self.stop_word_speech(cx);
                return;
            }
            WordSpeech::Speak(request) => request,
        };
        let turn = request.turn;
        // Not through `call`: the speech blocks its thread until it ends, and the window is not
        // busy meanwhile.
        background::run(
            &self.backend,
            cx,
            move |backend| actions::speak(backend, &request),
            move |view, result, cx| {
                match view.state.apply_word_speech_end(result, turn) {
                    WordSpeechEnd::Stale => return,
                    WordSpeechEnd::Failed => view.message_shown(cx),
                    WordSpeechEnd::Done => {}
                }
                cx.notify();
            },
        )
        .detach();
        cx.notify();
    }

    pub fn stop_word_speech(&mut self, cx: &mut Context<Self>) {
        if self.state.notebook.stop_speech() {
            self.send_stop_speaking(cx);
        }
    }

    fn send_stop_speaking(&mut self, cx: &mut Context<Self>) {
        background::send(&self.backend, cx, actions::stop_speaking);
        cx.notify();
    }

    pub fn remove_word_group(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.begin_remove_words(index, cx) else {
            return;
        };
        let store = actions::begin_remove_words(&open_stores(cx), request.terms.clone());
        self.store(None, already_said, cx, store, move |view, (), cx| {
            view.words_removed(&request, cx);
            view.load_words(cx);
        });
    }

    pub fn remove_word_group_in(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refocus = self.desk.focused_word == Some(index);
        let Some(request) = self.begin_remove_words(index, cx) else {
            return;
        };
        let store = actions::begin_remove_words(&open_stores(cx), request.terms.clone());
        self.store_in(
            None,
            already_said,
            window,
            cx,
            store,
            move |view, (), window, cx| {
                view.words_removed(&request, cx);
                if refocus {
                    view.load_words_then_focus(request.index, window, cx);
                } else {
                    view.load_words(cx);
                }
            },
        );
    }

    fn begin_remove_words(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<RemoveWordsRequest> {
        if !self.state.can_save() {
            return None;
        }
        let request = self.state.notebook.remove_words_request(index)?;
        if request.speaks {
            self.stop_word_speech(cx);
        }
        Some(request)
    }

    fn words_removed(&mut self, request: &RemoveWordsRequest, cx: &mut Context<Self>) {
        let turn = self.state.notebook.apply_remove_words(request);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WORDS_SAID_FOR).await;
            let _ = this.update(cx, |view, cx| {
                if view.state.notebook.clear_words_said(turn) {
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn load_words_then_focus(
        &mut self,
        removed: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let request = self.state.notebook.words_request();
        let asked = request.clone();
        self.call_in(
            None,
            |reason| ryn_text::text!("notebook-words-not-loaded-reason", reason = reason),
            window,
            cx,
            move |backend| actions::load_words(backend, &request),
            move |view, reply: WordsReply, window, cx| match view
                .state
                .notebook
                .apply_words_reply(&asked, reply)
            {
                WordsApplied::Stale => {}
                WordsApplied::LoadAgain => view.load_words_then_focus(removed, window, cx),
                WordsApplied::Shown => {
                    view.desk.hovered_word = None;
                    match view.state.notebook.group_after_remove(removed) {
                        Some(index) => {
                            view.notebook.word_target = Some(index);
                            window.focus(&view.notebook.word_focus);
                        }
                        None => {
                            view.notebook.word_target = None;
                            window.focus(&view.notebook.tabs);
                        }
                    }
                    cx.notify();
                }
            },
        );
    }

    pub fn select_notebook_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.desk.menu = None;
        self.show_notebook_book(book, cx);
    }

    /// The open menu stays: a load in the background calls this too.
    pub(crate) fn show_notebook_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(request) = self.state.notebook.begin_select_book(book, self.library()) else {
            return;
        };
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| actions::select_notebook_book(backend, &request),
            move |view, result: ApiResult<BookDetail>, cx| {
                let detail = match result {
                    Ok(detail) => detail,
                    Err(error) => {
                        view.state.notices.failure(error, |reason| {
                            ryn_text::text!("reader-highlights-not-loaded-spoken", reason = reason)
                        });
                        let before = view.state.notebook.apply_select_failed(&asked).cloned();
                        if view.state.screen == Screen::Notebook
                            && let Some(before) = before
                            && view.highlight_book() != Some(before.row.id)
                        {
                            view.build_highlights(&before, cx);
                        }
                        return;
                    }
                };
                let NotebookDetailReply::Show { build_highlights } =
                    view.state.notebook_detail_reply(&asked)
                else {
                    return;
                };
                if build_highlights {
                    view.build_highlights(&detail, cx);
                }
                view.state.notebook.apply_detail(detail);
            },
        );
    }
}
