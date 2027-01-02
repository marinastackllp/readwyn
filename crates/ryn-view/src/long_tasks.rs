//! The long tasks of the user that run now. A quit asks before it stops one.

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::Backend;
use ryn_text::text;

use crate::open_stores::StoreAtEnd;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LongTask {
    Merge,
    Split,
    AddBooks,
    FetchDetails,
    FindDetails,
    FindCovers,
    CountWords,
    ConvertBooks,
    CheckFiles,
    SyncDevice,
    SendToDevice,
    RemoveFromDevice,
    EjectDevice,
    RestoreBackup,
    SyncService,
    ImportGoodreads,
    KeepOffline,
}

impl LongTask {
    fn uses_device(self) -> bool {
        matches!(
            self,
            LongTask::SyncDevice
                | LongTask::SendToDevice
                | LongTask::RemoveFromDevice
                | LongTask::EjectDevice
                | LongTask::RestoreBackup
        )
    }

    /// Without the app, a server cannot go on with it: the files or the device are here.
    fn needs_app(self) -> bool {
        self.uses_device() || matches!(self, LongTask::AddBooks | LongTask::KeepOffline)
    }

    /// A stop in the middle leaves a device, or the other side of a sync, without the rest until the
    /// next run. Each other task keeps the library whole if the app ends at any time.
    fn ends_before_quit(self) -> bool {
        self.uses_device() || matches!(self, LongTask::SyncService | LongTask::ImportGoodreads)
    }

    /// What it finds goes into the books only when the user applies it, and the next start of the app
    /// does not show it.
    fn only_finds(self) -> bool {
        matches!(self, LongTask::FindDetails | LongTask::FindCovers)
    }

    fn title(self) -> &'static str {
        match self {
            LongTask::Merge => text!("window-quit-merge-title"),
            LongTask::Split => text!("window-quit-split-title"),
            LongTask::AddBooks => text!("window-quit-add-title"),
            LongTask::FetchDetails | LongTask::FindDetails => text!("window-quit-fetch-title"),
            LongTask::FindCovers => text!("window-quit-covers-title"),
            LongTask::CountWords => text!("window-quit-count-title"),
            LongTask::ConvertBooks => text!("window-quit-convert-title"),
            LongTask::CheckFiles => text!("window-quit-check-title"),
            LongTask::SyncDevice | LongTask::SyncService => text!("window-quit-sync-title"),
            LongTask::SendToDevice => text!("window-quit-send-title"),
            LongTask::RemoveFromDevice => text!("window-quit-remove-title"),
            LongTask::EjectDevice => text!("window-quit-eject-title"),
            LongTask::RestoreBackup => text!("window-quit-restore-title"),
            LongTask::ImportGoodreads => text!("window-quit-goodreads-title"),
            LongTask::KeepOffline => text!("window-quit-offline-title"),
        }
    }

    fn text(self) -> &'static str {
        match self {
            LongTask::Merge | LongTask::Split => text!("window-quit-whole-text"),
            LongTask::FindDetails | LongTask::FindCovers => text!("window-quit-search-text"),
            _ if self.uses_device() => text!("window-quit-device-text"),
            _ => text!("window-quit-parts-text"),
        }
    }

    pub(crate) fn question(tasks: &[LongTask]) -> Option<(String, String)> {
        match tasks {
            [] => None,
            [one] => Some((one.title().to_owned(), one.text().to_owned())),
            _ => Some((
                text!("window-quit-tasks-title").to_owned(),
                LongTask::text_of_several(tasks),
            )),
        }
    }

    fn text_of_several(tasks: &[LongTask]) -> String {
        let of_parts = if tasks.iter().any(|task| task.uses_device()) {
            Some(text!("window-quit-tasks-device-text"))
        } else if tasks.iter().all(|task| task.only_finds()) {
            None
        } else {
            Some(text!("window-quit-parts-text"))
        };
        let searches = tasks.iter().any(|task| task.only_finds());
        let of_search = searches.then(|| text!("window-quit-search-text"));
        ryn_text::join_sentences(of_parts.into_iter().chain(of_search))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunningTask {
    pub id: TaskId,
    pub task: LongTask,
}

struct Running {
    of: RunningTask,
    /// The task is a store that a quit waits for. `None`: the end of its work takes it off the list.
    store: Option<StoreAtEnd>,
    /// It began in the libraries of this computer, and goes on there after a switch to another one.
    is_here: bool,
}

#[derive(Default)]
struct List {
    shows_another_computer: bool,
    running: Vec<Running>,
    last_id: u64,
}

impl List {
    fn add(&mut self, task: LongTask, store: Option<StoreAtEnd>) -> TaskId {
        self.last_id += 1;
        let id = TaskId(self.last_id);
        let of = RunningTask { id, task };
        let is_here = !self.shows_another_computer;
        self.running.push(Running { of, store, is_here });
        id
    }
}

#[derive(Clone, Default)]
pub struct LongTasks(Arc<Mutex<List>>);

struct Ends {
    id: TaskId,
    tasks: LongTasks,
}

impl Drop for Ends {
    fn drop(&mut self) {
        let mut list = self.tasks.0.lock();
        list.running.retain(|one| one.of.id != self.id);
    }
}

impl LongTasks {
    /// The task runs from now to the end of `work`, or until `work` is dropped.
    pub fn during<T>(
        &self,
        task: LongTask,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> impl FnOnce(&dyn Backend) -> T + Send + 'static {
        let ends = Ends {
            id: self.0.lock().add(task, None),
            tasks: self.clone(),
        };
        move |backend: &dyn Backend| {
            let _ends = ends;
            work(backend)
        }
    }

    pub fn of_store(&self, task: LongTask, store: StoreAtEnd) {
        self.0.lock().add(task, Some(store));
    }

    /// For the tasks that begin from now on.
    pub fn show_another_computer(&self, shows: bool) {
        self.0.lock().shows_another_computer = shows;
    }

    /// `with_library`: the libraries of this computer are in this process, so its end stops their
    /// tasks too.
    pub fn stopped_by_quit(&self, with_library: bool) -> Vec<RunningTask> {
        let mut list = self.0.lock();
        let is_open = |one: &Running| one.store.as_ref().is_none_or(StoreAtEnd::is_open);
        list.running.retain(is_open);
        let stops = |one: &&Running| (with_library && one.is_here) || one.of.task.needs_app();
        let running = list.running.iter().filter(stops);
        running.map(|one| one.of).collect()
    }

    /// The user stops them: no quit waits for their stores now. Gives these stores.
    pub fn let_go(&self, asked: &[TaskId]) -> Vec<StoreAtEnd> {
        let list = self.0.lock();
        let asked = list.running.iter().filter(|one| asked.contains(&one.of.id));
        let stores: Vec<StoreAtEnd> = asked.filter_map(|one| one.store.clone()).collect();
        stores.iter().for_each(StoreAtEnd::let_go);
        stores
    }

    /// True if a quit that stops them must still wait for one.
    pub fn must_end(&self, asked: &[TaskId]) -> bool {
        let list = self.0.lock();
        let mut asked = list.running.iter().filter(|one| asked.contains(&one.of.id));
        asked.any(|one| one.of.task.ends_before_quit())
    }
}

#[cfg(test)]
#[path = "long_tasks_tests.rs"]
mod tests;
