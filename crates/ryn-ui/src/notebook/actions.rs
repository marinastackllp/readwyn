//! The desktop adapters of the Notebook and My Words: `impl LibraryWindow` methods.

use ryn_view::notebook::actions;
use ryn_view::notebook::state::{
    NotebookDetailReply, RemoveWordsRequest, WordSpeech, WordSpeechEnd, WordsApplied,
    WordsFollowUp, WordsReply,
};

use crate::window::prelude::*;

/// How long the live status of the Words view says a remove, as a toast stays.
const WORDS_SAID_FOR: Duration = Duration::from_secs(6);

impl LibraryWindow {
    /// Loads the books with highlights, the highlights of the book that shows, and the hits
    /// of the search.
    pub fn load_notebook_books(&mut self, cx: &mut Context<Self>) {
        let library = self.library();
        let Some(request) = self.state.notebook.books_request(library) else {
            return;
        };
        self.search_highlights_again(cx);
        let library = request.library.clone();
        self.call(
            None,
            cx,
            move |backend| actions::load_notebook_books(backend, &library),
            move |view, rows, cx| {
                // The books of an earlier load, or of another library, change nothing.
                if let Some(book) = view.state.notebook.apply_books(&request, rows) {
                    view.show_notebook_book(book, cx);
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
        let request = self.state.notebook.words_request();
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::load_words(backend, &request),
            move |view, reply: WordsReply, cx| {
                let applied = view.state.notebook.apply_words_reply(&asked, reply);
                match applied {
                    WordsApplied::LoadAgain => view.load_words(cx),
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

    /// Speaks the headword of word group `index` in the language of the book of its
    /// newest term, or stops it if it speaks. A term without a book speaks in the system
    /// default voice. The speech of another group stops.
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
        // Not through `call`: the speech blocks its thread until it ends or stops, and
        // the window is not busy meanwhile.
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

    /// Removes word group `index` from My Words, and loads the words again. The focus does
    /// not move: [`Self::remove_word_group_in`] is the remove of "Remove".
    pub fn remove_word_group(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(request) = self.begin_remove_words(index, cx) else {
            return;
        };
        let terms = request.terms.clone();
        self.call(
            None,
            cx,
            move |backend| actions::remove_word_group(backend, &terms),
            move |view, (), cx| {
                view.words_removed(&request, cx);
                view.load_words(cx);
            },
        );
    }

    /// The remove of "Remove" of word group `index`. If the focus was in the group, it goes
    /// to the group that takes its place once the words load again, or to the tab "My
    /// Words" if no group stays: it does not fall to the window.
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
        let terms = request.terms.clone();
        self.call_in(
            None,
            window,
            cx,
            move |backend| actions::remove_word_group(backend, &terms),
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
        let request = self.state.notebook.remove_words_request(index)?;
        if request.speaks {
            self.stop_word_speech(cx);
        }
        Some(request)
    }

    /// A screen reader hears which word went: the live status of the Words view says it for
    /// a few seconds (`words.rs`).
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

    /// Loads the words again after the remove of the group at `removed`, then gives the
    /// focus to the group in its place, else to the tab "My Words".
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
            window,
            cx,
            move |backend| actions::load_words(backend, &request),
            move |view, reply: WordsReply, window, cx| match view
                .state
                .notebook
                .apply_words_reply(&asked, reply)
            {
                // A newer load of the words gives the focus when it comes.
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

    /// The user chooses `book` in the Notebook: the open menu closes, and the Notebook
    /// shows the book ([`Self::show_notebook_book`]).
    pub fn select_notebook_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.desk.menu = None;
        self.show_notebook_book(book, cx);
    }

    /// The Notebook shows `book` and loads its highlights. The open menu stays: a load in
    /// the background calls this too, for example the books of the Notebook after a switch
    /// of the library, and it must not close the "More actions" menu that the Menu key on a
    /// finished book of another library just opened over Stats.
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
                        view.state.notices.error(error.message);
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
