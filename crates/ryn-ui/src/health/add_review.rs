use std::collections::BTreeSet;

use ryn_api::health::{AddAction, AddChoice};
use ryn_view::health::AddReviewStep;
use ryn_view::opened::RunningAdd;
use ryn_view::opened::actions::AddedFile;

use crate::window::prelude::*;

impl LibraryWindow {
    pub fn open_add_review(&mut self, report: &ryn_api::AddReport, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        if self.state.health.open_add_review(report, library, false) {
            cx.notify();
        }
    }

    pub fn choose_add_action(&mut self, index: usize, action: AddAction, cx: &mut Context<Self>) {
        if self.state.health.choose_add_action(index, action) {
            cx.notify();
        }
    }

    pub fn skip_all(&mut self, cx: &mut Context<Self>) {
        if let Some(library) = self.state.skip_add_review()
            && let Some(file) = self.shown_file(cx)
        {
            self.reader_review_done(file, library, None, cx);
        }
        cx.notify();
    }

    fn apply_file_review(
        &mut self,
        library: LibraryId,
        choices: Vec<AddChoice>,
        cx: &mut Context<Self>,
    ) {
        let Some(RunningAdd { file, place, .. }) = self.begin_file_add(cx) else {
            return;
        };
        let (file, target) = (file.id, library.clone());
        let stores = open_stores(cx);
        let work = long_tasks(cx).during(
            LongTask::AddBooks,
            self.state.server.computer(),
            move |backend| {
                ryn_view::health::actions::apply_file_review(
                    backend, &target, &choices, &stores, &place,
                )
            },
        );
        self.call(
            None,
            |reason| ryn_text::text!("opened-add-failed", reason = reason),
            cx,
            work,
            move |view, added, cx| match added {
                Ok(AddedFile { report, place }) => {
                    view.reader_review_done(file, library, Some(&report), cx);
                    view.say_place_not_stored(place, cx);
                }
                Err(message) => view.add_failed(file, &message, cx),
            },
        );
    }

    pub fn apply_add_review(&mut self, cx: &mut Context<Self>) {
        let (library, choices) = match self.state.add_review_step() {
            AddReviewStep::Nothing => return,
            AddReviewStep::Skipped { file } => {
                if let Some(library) = file
                    && let Some(file) = self.shown_file(cx)
                {
                    self.reader_review_done(file, library, None, cx);
                }
                cx.notify();
                return;
            }
            AddReviewStep::File { library, choices } => {
                self.apply_file_review(library, choices, cx);
                return;
            }
            AddReviewStep::Books { library, choices } => (library, choices),
        };
        let target = library.clone();
        let asked = library.clone();
        let files: BTreeSet<_> = choices.iter().map(|choice| &choice.path).collect();
        let step = Step::of(
            ryn_text::text!("health-screen-adding-books"),
            self.state.place_of(&library),
            files,
        );
        self.add_call(
            &target,
            step,
            cx,
            move |backend| ryn_view::health::actions::apply_add_review(backend, &library, &choices),
            move |view, report, cx| {
                let applied = view.state.apply_add_review(&report, &asked);
                if applied.clear_search {
                    view.inputs
                        .search
                        .update(cx, |input, cx| input.set_text("", cx));
                }
                if applied.refresh {
                    view.refresh(cx);
                }
            },
        );
    }
}
