use std::time::{Duration, Instant};

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use futures::future::{Either, select};
use ryn_api::{ApiResult, WaitingNote};
use ryn_text::text;
use ryn_view::book::FieldChangeRequest;
use ryn_view::book::actions::send_field_changes;
use ryn_view::edit::typed::KeptDetails;
use ryn_view::import::{QuitStep, quit};
use ryn_view::long_tasks::RunningTask;
use ryn_view::many::open_changes::{SelectionChange, send_selection_changes};
use ryn_view::open_stores::{Awaited, OpenStore, OpenStores, StoreAtEnd, Touched};
use ryn_view::reader::place::LastPlace;
use ryn_view::reader::unsaved::{Checked, TypedTexts, UnsavedNotes};

use crate::shared::Change;
use crate::window::prelude::*;

pub(crate) fn close_window(window: &mut Window, cx: &mut App) {
    match window.root::<LibraryWindow>().flatten() {
        Some(view) => view.update(cx, |view, cx| view.request_close(window, cx)),
        None => window.remove_window(),
    }
}

pub(crate) fn close_front(window: &mut Window, cx: &mut App) {
    match window.root::<LibraryWindow>().flatten() {
        Some(view) => view.update(cx, |view, cx| view.close_front(window, cx)),
        None => window.remove_window(),
    }
}

/// How often a quit that waits only for the start of a job looks for a change.
const JOB_POLL: Duration = Duration::from_secs(1);

/// How often a quit looks if the store of a typed text, or a long task, ended.
const TEXT_POLL: Duration = Duration::from_millis(50);

type Ended<T> = Vec<(T, ApiResult<()>)>;

type TakeReply = Box<dyn FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>)>;

struct AwaitedStore {
    of: Awaited,
    take_reply: TakeReply,
}

/// Its own call can be in a pool whose threads all hang, so each store gets a thread.
fn begin_stores(
    begin: Vec<u64>,
    stores: &OpenStores,
    backend: &Arc<dyn Backend>,
    executor: &gpui::BackgroundExecutor,
) {
    for store in begin {
        let (store, backend) = (stores.at_end(store), backend.clone());
        let run = move || store.run(backend.as_ref());
        executor.run_on_own_thread(Duration::ZERO, run).detach();
    }
}

async fn end_or_pass(
    backend: Arc<dyn Backend>,
    stores: OpenStores,
    awaited: Vec<Awaited>,
    mut changes: UnboundedReceiver<()>,
    executor: gpui::BackgroundExecutor,
) {
    let mut now = Instant::now();
    let mut timer: Option<(Instant, Task<()>)> = None;
    loop {
        now = now.max(Instant::now());
        let look = stores.quit_looks(&awaited, now);
        if look.goes_on {
            return;
        }
        begin_stores(look.begin, &stores, &backend, &executor);
        if let Some(again) = look.again
            && timer.as_ref().is_none_or(|(at, _)| again < *at)
        {
            timer = Some((again, executor.run_on_own_thread(again - now, || ())));
        }
        let Some((at, wakes)) = &mut timer else {
            changes.next().await;
            continue;
        };
        if let Either::Left(_) = select(wakes, changes.next()).await {
            // The clock of a timer can be before the one of the system.
            now = *at;
            timer = None;
        }
    }
}

#[derive(Default)]
pub(crate) struct QuitCheck {
    /// The check of the typed texts that did not end in time. The quit waits for it.
    late: Option<Task<()>>,
    /// The same for the changes that the library can refuse.
    late_changes: Option<Task<()>>,
    /// The same for the stores of typed texts that run.
    late_texts: Option<Task<()>>,
    /// The library hung at the end of the app, and the texts wait for the next start.
    leaves_texts: bool,
    awaited: Vec<AwaitedStore>,
    /// The stores of the long tasks that the user stops: their failure stops no quit.
    stopped: Vec<StoreAtEnd>,
    /// The failures with a change that the library refused at a quit: a book shows them too.
    refusal: Option<u64>,
    /// The changes that were open at the refusal: their messages must not hide it.
    beside_refusal: Vec<StoreAtEnd>,
    /// The last refusal that stopped a quit was of a change of the library window itself.
    is_refused_here: bool,
    /// A closed view had a refusal, and the `Change` with its message did not come yet.
    refusal_comes: bool,
    /// The user still wants the quit that waits for a late check.
    is_wanted: bool,
    /// Asks the user if the wait for the late checks is long.
    asks_later: Option<Task<()>>,
    /// The user chose "Quit anyway": the quit waits for no change.
    is_anyway: bool,
    answer: Option<Checked>,
    /// The texts that the disk was asked to take. If it refuses, a change of a text asks again.
    tried: Option<Vec<WaitingNote>>,
    /// The writes of typed texts that did not end. The disk can get a text that the user cancels
    /// meanwhile.
    writes: usize,
    clears_disk: bool,
    /// The typed texts that "Quit Anyway" loses: the quit does not ask about them again.
    given_up: Vec<WaitingNote>,
    pub(crate) details: KeptDetails,
}

impl LibraryWindow {
    /// No call can wait for its reply at the end: each store runs at once.
    pub(super) fn store_at_end(&mut self, cx: &mut Context<Self>) {
        let release = cx.on_release(|this, cx| this.store_now(cx));
        let quit = cx.on_app_quit(|this, cx| {
            this.store_now(cx);
            async {}
        });
        self.watches._subscriptions.push(release);
        self.watches._subscriptions.push(quit);
    }

    fn store_now(&mut self, cx: &mut App) {
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.end_note_at_end(cx));
        }
        self.end_typed_notes_at_end(cx);
        self.end_reviews_at_end(cx);
        let unsaved = crate::shared::unsaved_notes(cx);
        let stores = crate::shared::open_stores(cx);
        let is_anyway = self.quit_check.is_anyway;
        stores.end_within(is_anyway.then_some(quit::ANYWAY_WAIT));
        if is_anyway {
            stores.begin_change(Touched::default(), move |backend| {
                unsaved.leave_to_next_start(backend)
            });
        } else {
            self.store_texts_at_end(unsaved, &stores);
        }
        if let Some(place) = self.place_at_end(cx) {
            place.begin(&stores);
        }
        self.store_typed_details_at_end(&stores, cx);
        self.begin_held_at_end(&stores);
        background::end_stores(&stores, &self.backend);
    }

    fn store_texts_at_end(&mut self, unsaved: UnsavedNotes, stores: &OpenStores) {
        // A quit ends the window two times.
        if self.quit_check.leaves_texts {
            return;
        }
        let of_store = unsaved.clone();
        // The texts go to the disk first, so the next start has them if the library hangs.
        let has_texts = background::wait_at_end(&self.backend, stores.limit(), move |backend| {
            let waiting = of_store.stop_at_end(backend);
            of_store.store_at_end(backend, &waiting);
            !waiting.is_empty()
        });
        match has_texts {
            Some(true) => {}
            Some(false) => self.clear_disk_at_end(unsaved, stores),
            None => self.quit_check.leaves_texts = true,
        }
    }

    /// A cancelled text that stays on the disk replaces the stored note at the next start.
    fn clear_disk_at_end(&mut self, unsaved: UnsavedNotes, stores: &OpenStores) {
        // A quit ends the window two times, and the store of the first end can still run.
        if self.quit_check.clears_disk || !unsaved.disk_can_have_old_texts() {
            return;
        }
        self.quit_check.clears_disk = true;
        stores.begin_change(Touched::default(), move |backend| {
            unsaved.keep_typed_on_disk(backend)
        });
    }

    fn place_at_end(&self, cx: &mut App) -> Option<LastPlace> {
        let book = self.reader.as_ref();
        let place = book.and_then(|book| book.update(cx, |book, _| book.model.place_at_end()));
        place.or_else(|| {
            let comic = self.comic.as_ref()?;
            comic.update(cx, |comic, _| comic.state.place_at_end())
        })
    }

    pub fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            cx.quit();
        }
    }

    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            window.remove_window();
        }
    }

    pub fn close_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.quit_step(false, window, cx) == QuitStep::Now
    }

    pub(crate) fn restart_may_go_on(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.quit_step(true, window, cx) == QuitStep::Now
    }

    /// The jobs of now decide: a logout can come while the app is hidden, and then the jobs of the
    /// window are old.
    fn quit_step(
        &mut self,
        restart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> QuitStep {
        crate::shared::open_stores(cx).wait_again();
        self.quit_check.is_anyway = false;
        self.next_quit_step(restart, window, cx)
    }

    fn next_quit_step(
        &mut self,
        restart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> QuitStep {
        // Before the question of the import: its "Stop and Quit" ends the app.
        if self.unsaved_details(cx) {
            self.write_before_question(cx);
            self.ask_discard(window, cx);
            return QuitStep::Ask;
        }
        if self.state.quit_needs_jobs()
            && let Some(found) =
                background::wait_for(&self.backend, cx, quit::JOBS_WAIT, quit::jobs_for_quit)
        {
            self.jobs_found(found, false, cx);
        }
        let tasks = if self.state.quit.stopping {
            Vec::new()
        } else {
            self.tasks_to_ask(cx)
        };
        let step = if restart {
            self.state.ask_restart(tasks)
        } else {
            self.state.ask_quit(tasks)
        };
        match step {
            QuitStep::Now => {
                let step = self.lost_step(window, cx);
                if step == QuitStep::Now {
                    // The system can refuse a restart, and then the app goes on without a question.
                    self.quit_check.asks_later = None;
                    self.state.quit.saving = false;
                }
                step
            }
            QuitStep::Ask => {
                self.write_before_question(cx);
                self.show_quit_alert(window, cx);
                step
            }
            QuitStep::Wait => step,
        }
    }

    /// True if a task began since the question of the quit, and the quit asks about it now.
    fn asks_about_new_tasks(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let tasks = self.tasks_to_ask(cx);
        let asks = self.state.ask_about_new_tasks(tasks) == QuitStep::Ask;
        if asks {
            self.write_before_question(cx);
            self.show_quit_alert(window, cx);
        }
        asks
    }

    /// A task that is about to end needs no question.
    fn tasks_to_ask(&self, cx: &mut App) -> Vec<RunningTask> {
        let tasks = crate::shared::long_tasks(cx);
        let running = || self.state.tasks_to_ask(&tasks);
        if running().is_empty() {
            return Vec::new();
        }
        let (stores, awaited) = (crate::shared::open_stores(cx), self.awaited_stores());
        let executor = cx.background_executor();
        let ends = async {
            while !running().is_empty() {
                // A merge can wait for its thread, or for an older change.
                let look = stores.quit_looks(&awaited, Instant::now());
                begin_stores(look.begin, &stores, &self.backend, executor);
                executor.run_on_own_thread(TEXT_POLL, || ()).await;
            }
        };
        let _ = executor.block_with_timeout(quit::TASKS_WAIT, ends);
        running()
    }

    fn show_quit_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit_check.asks_later = None;
        window.focus(&self.focus.quit_alert);
        if let Some(view) = &self.library3d {
            view.update(cx, |view, cx| view.release_input(cx));
        }
        cx.notify();
    }

    /// The last question of a quit: after it, nothing can keep a typed text that no place takes.
    fn lost_step(&mut self, window: &mut Window, cx: &mut Context<Self>) -> QuitStep {
        if self.quit_check.is_anyway {
            // The end of the app begins the held changes.
            return self.ask_about_lost_texts(window, cx);
        }
        if !self.changes_are_stored(window, cx) {
            return QuitStep::Wait;
        }
        match self.ask_about_lost_texts(window, cx) {
            QuitStep::Now
                if !self.held_changes_are_stored(window, cx)
                    || !self.stores_of_texts_ended(window, cx) =>
            {
                QuitStep::Wait
            }
            step => step,
        }
    }

    /// The end of the app waits for these stores, and then no window can ask the user.
    fn stores_of_texts_ended(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.quit_check.late_texts.is_some() {
            self.wait_for_late_check(window, cx);
            return false;
        }
        let unsaved = crate::shared::unsaved_notes(cx);
        if !unsaved.is_storing() {
            return true;
        }
        let executor = cx.background_executor().clone();
        let of_wait = executor.clone();
        let ends = async move {
            while unsaved.is_storing() {
                of_wait.run_on_own_thread(TEXT_POLL, || ()).await;
            }
        };
        let Err(late) = executor.block_with_timeout(quit::TEXTS_WAIT, ends) else {
            return true;
        };
        self.wait_for_late_check(window, cx);
        self.quit_check.late_texts = Some(cx.spawn_in(window, async move |this, cx| {
            late.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.quit_check.late_texts = None;
                view.quit_after_late_check(None, window, cx);
            });
        }));
        false
    }

    /// The quit goes on at the end of the late check.
    fn wait_for_late_check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit_check.is_wanted = true;
        if self.quit_check.asks_later.is_none() && !self.state.quit.saving {
            self.ask_later(window, cx);
        }
    }

    fn ask_later(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit_check.asks_later = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(quit::SAVING_WAIT).await;
            // The quit goes on without the start of a job: it is no change to ask about.
            while let Ok(false) = this.update(cx, |view, cx| view.quit_waits_for_change(cx)) {
                cx.background_executor().timer(JOB_POLL).await;
            }
            let _ = this.update_in(cx, |view, window, cx| {
                // Each other end of the wait drops this task.
                view.state.quit.saving = true;
                view.show_quit_alert(window, cx);
                window.activate_window();
                cx.activate(true);
            });
        }));
    }

    fn quit_waits_for_change(&self, cx: &mut App) -> bool {
        self.quit_check.late.is_some()
            || self.quit_check.late_texts.is_some()
            || !self.state.open_field_changes().is_empty()
            || !self.state.open_selection_changes().is_empty()
            || crate::shared::open_stores(cx).quit_waits_for_end(&self.awaited_stores())
    }

    fn keep_waiting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.quit.saving = false;
        window.focus(&self.focus.main);
        self.ask_later(window, cx);
        cx.notify();
    }

    fn quit_without_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_alert(window, cx);
        self.quit_check.is_anyway = true;
        self.quit_check.is_wanted = true;
        self.quit_after_late_check(None, window, cx);
    }

    fn ask_about_lost_texts(&mut self, window: &mut Window, cx: &mut Context<Self>) -> QuitStep {
        if self.quit_check.late.is_some() {
            if self.quit_check.is_anyway {
                return QuitStep::Now;
            }
            self.wait_for_late_check(window, cx);
            return QuitStep::Wait;
        }
        self.quit_check.tried = None;
        let texts = self.typed_texts(cx);
        let unsaved = crate::shared::unsaved_notes(cx);
        let given_up = &self.quit_check.given_up;
        let is_given_up = |text: &WaitingNote| given_up.iter().any(|one| one.has_text_of(text));
        if !given_up.is_empty() && unsaved.typed().iter().all(is_given_up) {
            return QuitStep::Now;
        }
        let answer = self.quit_check.answer.take();
        if let Some(lost) = answer.and_then(|answer| answer.lost(&unsaved.typed())) {
            return self.lost_found(lost, window, cx);
        }
        if texts.is_empty() {
            return self.lost_found(Vec::new(), window, cx);
        }
        let check =
            background::wait_or_go_on(&self.backend, cx, quit::TEXTS_WAIT, move |backend| {
                unsaved.check_at_end(backend, texts)
            });
        match check {
            Ok(checked) => {
                self.end_check(&checked, window, cx);
                let lost = checked.lost(&checked.asked).unwrap_or_default();
                self.lost_found(lost, window, cx)
            }
            Err(_) if self.quit_check.is_anyway => QuitStep::Now,
            Err(late) => {
                self.begin_check(cx);
                self.wait_for_late_check(window, cx);
                self.quit_check.late = Some(cx.spawn_in(window, async move |this, cx| {
                    let checked = late.await;
                    let _ = this.update_in(cx, |view, window, cx| {
                        view.late_check_ended(checked, window, cx);
                    });
                }));
                QuitStep::Wait
            }
        }
    }

    /// One by one and after each question: if the quit stops, the other ones keep "Undo".
    fn held_changes_are_stored(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        while self.end_oldest_held(cx) {
            if !self.changes_are_stored(window, cx) {
                return false;
            }
        }
        true
    }

    /// The library can refuse a change, and only an open app can tell the user.
    fn changes_are_stored(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.quit_check.late_changes.is_some() {
            self.wait_for_late_check(window, cx);
            return false;
        }
        let awaited = self.awaited_stores();
        let fields = self.state.open_field_changes();
        let of_many = self.state.open_selection_changes();
        if fields.is_empty() && of_many.is_empty() && awaited.is_empty() {
            return true;
        }
        self.quit_check.is_wanted = true;
        let stores = crate::shared::open_stores(cx);
        let (changed, changes) = unbounded();
        stores.begin_quit(move || {
            let _ = changed.unbounded_send(());
        });
        let executor = cx.background_executor().clone();
        let backend = self.backend.clone();
        let of_stores = end_or_pass(
            backend.clone(),
            stores.clone(),
            awaited.clone(),
            changes,
            executor.clone(),
        );
        let of_library = executor.clone();
        let check = async move {
            of_stores.await;
            let send = move || {
                (
                    send_field_changes(backend.as_ref(), fields),
                    send_selection_changes(backend.as_ref(), of_many),
                )
            };
            of_library.run_on_own_thread(Duration::ZERO, send).await
        };
        match executor.block_with_timeout(quit::TEXTS_WAIT, check) {
            Ok(ended) => {
                stores.end_quit();
                self.changes_ended(awaited, ended, cx);
                let goes_on = std::mem::take(&mut self.quit_check.is_wanted);
                // A choice that waited for an older one begins when the older one ends.
                let has_next = !self.awaited_stores().is_empty();
                goes_on && (!has_next || self.changes_are_stored(window, cx))
            }
            Err(late) => {
                self.wait_for_late_check(window, cx);
                self.write_before_question(cx);
                self.quit_check.late_changes = Some(cx.spawn_in(window, async move |this, cx| {
                    let ended = late.await;
                    let _ = this.update_in(cx, |view, window, cx| {
                        view.quit_check.late_changes = None;
                        stores.end_quit();
                        view.changes_ended(awaited, ended, cx);
                        if view.quit_check.is_wanted {
                            view.quit_after_late_check(None, window, cx);
                        } else if view.quit_check.is_refused_here && view.shows_refusal_of_quit() {
                            window.activate_window();
                            cx.activate(true);
                        }
                    });
                }));
                false
            }
        }
    }

    fn awaited_stores(&self) -> Vec<Awaited> {
        let awaited = self.quit_check.awaited.iter().map(|one| &one.of);
        let awaited = awaited.filter(|one| !one.store.is_passed());
        awaited.cloned().collect()
    }

    fn changes_ended(
        &mut self,
        awaited: Vec<Awaited>,
        (fields, of_many): (Ended<FieldChangeRequest>, Ended<SelectionChange>),
        cx: &mut Context<Self>,
    ) {
        for one in awaited.iter().filter(|one| !one.store.is_open()) {
            self.awaited_store_ended(&one.store, cx);
        }
        for (asked, result) in fields {
            self.field_change_ended(asked, result, cx);
        }
        for (change, result) in of_many {
            self.selection_change_ended(&change, &result, cx);
        }
    }

    /// An error that `done` gives is a refusal. The refusal of a choice that a newer one replaced
    /// gives none.
    pub(crate) fn quit_waits_for<T: Send + 'static>(
        &mut self,
        store: OpenStore<T>,
        step: Option<Step>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) -> StoreAtEnd {
        let awaited = store.without_reply();
        let of = Awaited {
            store: awaited.clone(),
            has_limit: false,
        };
        let asked = awaited.clone();
        self.quit_check.awaited.push(AwaitedStore {
            of,
            take_reply: Box::new(move |view, cx| {
                let Some(reply) = store.take_reply() else {
                    return;
                };
                let shows_refusal = view.shows_refusal_of_quit();
                if let Some(step) = step {
                    view.state.notices.reply_of(step);
                }
                let given = view.state.notices.given;
                done(view, reply, cx);
                let notices = &view.state.notices;
                let is_stopped = view.quit_check.stopped.contains(&asked);
                if notices.is_error && notices.given != given && !is_stopped {
                    view.change_refused(shows_refusal, cx);
                }
            }),
        });
        awaited
    }

    /// For the start of a job: a computer that does not answer must not keep the app open.
    pub(crate) fn limit_last_awaited(&mut self) {
        if let Some(last) = self.quit_check.awaited.last_mut() {
            last.of.has_limit = true;
        }
    }

    pub(super) fn quit_waits_for_view(
        &mut self,
        store: StoreAtEnd,
        has_limit: bool,
        take_reply: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        self.quit_check.awaited.push(AwaitedStore {
            of: Awaited { store, has_limit },
            take_reply: Box::new(take_reply),
        });
    }

    /// The call of the window and the check of a quit both come here: the first one takes the reply.
    pub(crate) fn awaited_store_ended(&mut self, store: &StoreAtEnd, cx: &mut Context<Self>) {
        let awaited = &mut self.quit_check.awaited;
        if let Some(at) = awaited.iter().position(|one| one.of.store == *store) {
            let ended = awaited.remove(at);
            self.end_change(store, cx, ended.take_reply);
        }
    }

    /// Each change that a quit waits for ends here, from its call and from the check of the quit.
    pub(crate) fn end_change(
        &mut self,
        store: &StoreAtEnd,
        cx: &mut Context<Self>,
        end: impl FnOnce(&mut Self, &mut Context<Self>),
    ) {
        let beside = &mut self.quit_check.beside_refusal;
        let at = beside.iter().position(|one| one == store);
        let is_beside = at.map(|at| beside.remove(at)).is_some();
        let keeps_refusal = is_beside && self.shows_refusal_of_quit();
        self.take_reply(cx, |view, cx| {
            end(view, cx);
            if keeps_refusal && !view.shows_refusal_of_quit() && view.state.notices.show_failures()
            {
                view.message_shown(cx);
            }
        });
    }

    fn open_changes(&self) -> Vec<StoreAtEnd> {
        let awaited = self.quit_check.awaited.iter();
        let fields = self.state.open_field_changes().into_iter();
        let of_many = self.state.open_selection_changes().into_iter();
        awaited
            .map(|one| one.of.store.clone())
            .chain(fields.map(|one| one.store_at_end()))
            .chain(of_many.map(|one| one.store_at_end()))
            .collect()
    }

    pub(super) fn refusal_comes(&mut self) {
        self.quit_check.refusal_comes = true;
    }

    pub(super) fn change_came(&mut self, change: &Change) {
        if change.is_refusal() && std::mem::take(&mut self.quit_check.refusal_comes) {
            self.keep_refusal();
        }
    }

    fn keep_refusal(&mut self) {
        self.quit_check.refusal = self.state.notices.failures_shown_since();
        self.quit_check.beside_refusal = self.open_changes();
    }

    pub(crate) fn quits(&self) -> bool {
        self.state.quit_alert().is_some() || self.state.quit.stopping || self.quit_check.is_wanted
    }

    /// A refusal ends the quit in each of its steps, also while the imports stop.
    pub(crate) fn change_refused(&mut self, shows_refusal: bool, cx: &mut Context<Self>) {
        let stops_quit = self.stop_quit(cx);
        self.quit_check.is_refused_here |= stops_quit;
        if stops_quit || shows_refusal {
            self.keep_refusal();
        }
    }

    /// True: a quit ran.
    pub(super) fn stop_quit(&mut self, cx: &mut Context<Self>) -> bool {
        let asks = self.state.quit_alert().is_some();
        let quits = self.quits();
        if quits {
            self.quit_check.is_refused_here = false;
            self.focus.focus_window |= asks;
            self.state.quit.stopping = false;
            self.leave_quit();
            self.write_before_question(cx);
        }
        quits
    }

    pub(crate) fn shows_refusal_of_quit(&self) -> bool {
        let refusal = self.quit_check.refusal;
        refusal.is_some() && refusal == self.state.notices.failures_shown_since()
    }

    fn late_check_ended(&mut self, checked: Checked, window: &mut Window, cx: &mut Context<Self>) {
        self.quit_check.late = None;
        self.end_check(&checked, window, cx);
        self.quit_after_late_check(Some(checked), window, cx);
    }

    /// The user could act while the check ran, so the quit asks each question again.
    fn quit_after_late_check(
        &mut self,
        answer: Option<Checked>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !std::mem::take(&mut self.quit_check.is_wanted) {
            return;
        }
        self.quit_check.answer = answer;
        self.state.quit.stopping = false;
        let step = self.next_quit_step(self.state.quit.restart, window, cx);
        self.quit_check.answer = None;
        cx.notify();
        match step {
            QuitStep::Now => self.end_app(cx),
            QuitStep::Ask => {
                window.activate_window();
                cx.activate(true);
            }
            QuitStep::Wait => {}
        }
    }

    fn typed_texts(&self, cx: &mut App) -> TypedTexts {
        crate::shared::unsaved_notes(cx).typed_texts(|texts| {
            if let Some(reader) = &self.reader {
                reader.read(cx).add_typed_note(texts, cx);
            }
            self.add_typed_notes(texts, cx);
            self.add_typed_reviews(texts, cx)
        })
    }

    /// The system can end the app while the question shows. The question does not wait for the disk.
    fn write_before_question(&mut self, cx: &mut Context<Self>) {
        self.quit_check.tried = None;
        self.write_typed_texts(cx);
        self.write_typed_details(cx);
    }

    /// The app can go on after a write, and the user can type while the imports stop. Each frame calls
    /// it, because any change of a field draws one.
    pub(super) fn keep_disk_as_typed(&mut self, cx: &mut Context<Self>) {
        let check = &self.quit_check;
        let is_late =
            check.late.is_some() || check.late_changes.is_some() || check.late_texts.is_some();
        if is_late || self.state.quit.stopping || self.disk_can_have_texts(cx) {
            self.write_typed_texts(cx);
        }
    }

    fn disk_can_have_texts(&self, cx: &mut App) -> bool {
        self.quit_check.writes > 0 || crate::shared::unsaved_notes(cx).has_texts_on_disk()
    }

    fn write_typed_texts(&mut self, cx: &mut Context<Self>) {
        self.typed_texts(cx);
        let unsaved = crate::shared::unsaved_notes(cx);
        let typed = unsaved.typed();
        let has_work = !typed.is_empty() || self.disk_can_have_texts(cx);
        let is_tried = self.quit_check.tried.as_ref() == Some(&typed);
        // A late check writes the texts itself.
        if self.quit_check.late.is_some() || !has_work || is_tried {
            return;
        }
        self.quit_check.tried = Some(typed);
        self.quit_check.writes += 1;
        background::run(
            &self.backend,
            cx,
            move |backend| unsaved.keep_typed_on_disk(backend),
            |this, _, _| this.quit_check.writes -= 1,
        )
        .detach();
    }

    fn lost_found(
        &mut self,
        lost: Vec<WaitingNote>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> QuitStep {
        let step = self.state.ask_about_lost(lost);
        if step == QuitStep::Ask {
            self.show_quit_alert(window, cx);
        }
        step
    }

    /// The user could type while the imports stopped. No question about an import: the app also
    /// quits if a stop fails.
    fn may_end_after_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // A change that the library refused meanwhile ended the quit.
        if !self.state.quit.stopping {
            return false;
        }
        if self.unsaved_details(cx) {
            // The user can go on, and a later quit must not wait for a stop that has ended.
            self.state.quit.stopping = false;
            self.write_typed_details(cx);
            self.ask_discard(window, cx);
            return false;
        }
        !self.asks_about_new_tasks(window, cx) && self.lost_step(window, cx) == QuitStep::Now
    }

    /// A sheet whose save runs counts too: the save can fail, and then only the sheet has the
    /// changes.
    fn unsaved_details(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_names(cx);
        self.add_typed_many_names(cx);
        self.unsaved_edit(cx)
            || self
                .many_form()
                .is_some_and(|form| form.needs_discard_confirm())
    }

    pub(crate) fn asks_before_switch(&mut self, cx: &mut Context<Self>) -> bool {
        let asks = self.unsaved_details(cx);
        if asks {
            cx.defer(|cx| {
                if let Some(window) = crate::library_window(cx) {
                    let _ = window.update(cx, |view, window, cx| view.ask_discard(window, cx));
                }
            });
        }
        asks
    }

    pub(crate) fn switch_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let asks = self.unsaved_details(cx);
        if asks {
            self.ask_discard(window, cx);
        }
        !asks
    }

    fn ask_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_quit();
        self.close_open_reader(cx);
        if self.state.screen == Screen::Library3d {
            self.leave_library_3d(cx);
        }
        // The window takes the close of the reader after this call, and gives the focus to the page
        // below: the alert takes the focus after that.
        cx.defer_in(window, |this, window, cx| {
            this.focus.focus_window = false;
            this.book.focus_action = false;
            // "Cancel" of many books closes only the menu while a menu is open.
            this.desk.menu = None;
            if this.unsaved_edit(cx) {
                this.cancel_edit(window, cx);
            } else {
                this.cancel_many(window, cx);
            }
        });
    }

    pub(crate) fn render_quit_alert(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (title, text) = self.state.quit_alert()?;
        let cancel = cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_quit(window, cx));
        let is_saving = self.state.quit.saving;
        let buttons = if is_saving {
            let keep = text!("window-quit-saving-keep");
            let quit = text!("window-quit-saving-quit");
            [
                sheet::alert_button(t, "quit-alert-wait", Kind::Primary, keep).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.keep_waiting(window, cx)),
                ),
                sheet::alert_button(t, "quit-alert-anyway", Kind::Danger, quit).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.quit_without_changes(window, cx)
                    }),
                ),
            ]
        } else if self.state.quit.lost.is_empty() {
            let (keep, quit) = if self.state.quit.asks_only_about_imports() {
                (
                    text!("window-quit-importing-keep"),
                    text!("window-quit-importing-quit"),
                )
            } else {
                (
                    text!("window-quit-tasks-keep"),
                    text!("window-quit-tasks-quit"),
                )
            };
            [
                sheet::alert_button(t, "quit-alert-keep", Kind::Primary, keep).on_click(cancel),
                sheet::alert_button(t, "quit-alert-quit", Kind::Normal, quit).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.confirm_quit(window, cx)),
                ),
            ]
        } else {
            let lose = text!("window-quit-lost-quit");
            let stay = text!("window-quit-lost-cancel");
            [
                sheet::alert_button(t, "quit-alert-lose", Kind::Danger, lose).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.quit_anyway(window, cx)),
                ),
                sheet::alert_button(t, "quit-alert-cancel", Kind::Normal, stay).on_click(cancel),
            ]
        };
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "quit-scrim",
                    id: "quit-alert",
                    title: &title,
                    text: &text,
                    buttons: buttons.map(|b| b.into_any_element()).into(),
                },
                &self.focus.quit_alert,
            )
            .on_action(cx.listener(move |this, _: &CloseDialog, window, cx| {
                if is_saving {
                    this.keep_waiting(window, cx)
                } else {
                    this.cancel_quit(window, cx)
                }
            }))
            // A book and a comic give the alert no text style.
            .type_style(&t.text.body)
            .into_any_element(),
        )
    }

    fn confirm_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let only_imports = self.state.quit.asks_only_about_imports();
        if !self.state.confirm_quit() {
            return;
        }
        let tasks = crate::shared::long_tasks(cx);
        let stopped = self.state.quit.stopped.clone();
        self.quit_check.stopped = tasks.let_go(&stopped);
        // The end of the stop asks again about each text that the user typed.
        self.quit_check.is_wanted = false;
        window.focus(&self.focus.main);
        let busy = if only_imports {
            text!("window-quit-stopping-import")
        } else {
            text!("window-quit-stopping-tasks")
        };
        let busy = Some(Step::only(busy, Place::App).with_line(busy));
        self.state.begin_call(busy.clone());
        cx.notify();
        let (backend, executor) = (self.backend.clone(), cx.background_executor().clone());
        let stop =
            move || quit::stop_for_quit(backend.as_ref(), &tasks, &stopped, &std::thread::sleep);
        // The tasks that stop can hold each thread of the pool.
        let stop = executor.run_on_own_thread(Duration::ZERO, stop);
        cx.spawn(async move |this, cx| {
            let _ = stop.await;
            let _ = this.update(cx, |view, cx| {
                view.take_reply(cx, |view, _| view.state.end_call(busy));
            });
            let _ = cx.update(|cx| {
                if crate::may_go_on(LibraryWindow::may_end_after_stop, cx)
                    && let Some(window) = crate::library_window(cx)
                {
                    let _ = window.update(cx, |view, _, cx| view.end_app(cx));
                }
            });
        })
        .detach();
    }

    fn end_app(&mut self, cx: &mut Context<Self>) {
        self.quit_check.given_up.clear();
        if self.state.quit.restart {
            self.state.restart_asked();
            self.quit_check.stopped.clear();
            crate::start_again(cx);
        } else {
            cx.quit();
        }
    }

    fn quit_anyway(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_anyway = self.quit_check.is_anyway;
        self.cancel_alert(window, cx);
        self.quit_check.is_anyway = is_anyway;
        self.quit_check.given_up = crate::shared::unsaved_notes(cx).typed();
        if !self.asks_about_new_tasks(window, cx) && self.lost_step(window, cx) == QuitStep::Now {
            self.end_app(cx);
        }
    }

    /// The quit goes on after its alert: it still stops the tasks that the user chose to stop.
    fn cancel_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tasks = std::mem::take(&mut self.state.quit.stopped);
        let stores = std::mem::take(&mut self.quit_check.stopped);
        self.cancel_quit(window, cx);
        self.state.quit.stopped = tasks;
        self.quit_check.stopped = stores;
    }

    /// The late check goes on, because the library can have a text of it already.
    fn leave_quit(&mut self) {
        self.state.cancel_quit();
        self.quit_check.stopped.clear();
        self.quit_check.is_wanted = false;
        self.quit_check.asks_later = None;
        self.quit_check.is_anyway = false;
        self.quit_check.given_up.clear();
    }

    fn cancel_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_quit();
        window.focus(&self.focus.main);
        cx.notify();
    }
}

#[cfg(test)]
#[path = "quit_with_a_busy_pool_tests.rs"]
mod busy_pool_tests;

#[cfg(test)]
#[path = "quit_while_a_save_hangs_tests.rs"]
mod save_hangs_tests;

#[cfg(test)]
#[path = "quit_while_a_task_runs_tests.rs"]
mod task_runs_tests;
