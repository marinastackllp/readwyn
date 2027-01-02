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

    fn title(self) -> &'static str {
        match self {
            LongTask::Merge => text!("window-quit-merge-title"),
            LongTask::Split => text!("window-quit-split-title"),
            LongTask::AddBooks => text!("window-quit-add-title"),
            LongTask::FetchDetails => text!("window-quit-fetch-title"),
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
            _ if self.uses_device() => text!("window-quit-device-text"),
            _ => text!("window-quit-parts-text"),
        }
    }

    /// The title and the text of the question about these tasks. `None`: there is none.
    pub(crate) fn question(tasks: &[LongTask]) -> Option<(String, String)> {
        let (title, text) = match tasks {
            [] => return None,
            [one] => (one.title(), one.text()),
            _ if tasks.iter().any(|task| task.uses_device()) => (
                text!("window-quit-tasks-title"),
                text!("window-quit-tasks-device-text"),
            ),
            _ => (
                text!("window-quit-tasks-title"),
                text!("window-quit-parts-text"),
            ),
        };
        Some((title.to_owned(), text.to_owned()))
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
}

#[derive(Default)]
struct List {
    running: Vec<Running>,
    last_id: u64,
}

impl List {
    fn add(&mut self, task: LongTask, store: Option<StoreAtEnd>) -> TaskId {
        self.last_id += 1;
        let id = TaskId(self.last_id);
        let of = RunningTask { id, task };
        self.running.push(Running { of, store });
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

    /// The task runs until the store ends.
    pub fn of_store(&self, task: LongTask, store: StoreAtEnd) {
        self.0.lock().add(task, Some(store));
    }

    /// `with_library`: the libraries are in this process, so its end stops their tasks too.
    pub fn stopped_by_quit(&self, with_library: bool) -> Vec<RunningTask> {
        let mut list = self.0.lock();
        let is_open = |one: &Running| one.store.as_ref().is_none_or(StoreAtEnd::is_open);
        list.running.retain(is_open);
        let running = list.running.iter().map(|one| one.of);
        let running = running.filter(|one| with_library || one.task.needs_app());
        running.collect()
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
