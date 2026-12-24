use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

use parking_lot::Mutex;

pub(crate) enum Command {
    Start { text: String, voice: Option<String> },
    Stop,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) speaking: AtomicBool,
    /// While a command waits, the end of an older text does not clear `speaking`.
    pub(crate) queued: AtomicUsize,
}

#[derive(Default)]
pub(crate) struct SpeechThread {
    commands: Mutex<Option<Sender<Command>>>,
    state: Arc<State>,
}

impl SpeechThread {
    pub(crate) fn start(
        &self,
        text: &str,
        voice: Option<&str>,
        run: impl FnOnce(Receiver<Command>, &State) + Send + 'static,
    ) {
        self.state.speaking.store(true, Ordering::SeqCst);
        let command = Command::Start {
            text: text.to_owned(),
            voice: voice.map(str::to_owned),
        };
        self.send(command, run);
    }

    pub(crate) fn stop(&self, run: impl FnOnce(Receiver<Command>, &State) + Send + 'static) {
        self.send(Command::Stop, run);
    }

    pub(crate) fn is_speaking(&self) -> bool {
        self.state.speaking.load(Ordering::SeqCst)
    }

    fn send(&self, command: Command, run: impl FnOnce(Receiver<Command>, &State) + Send + 'static) {
        let mut commands = self.commands.lock();
        if commands.is_none() {
            let (sender, receiver) = mpsc::channel();
            let state = self.state.clone();
            let started = std::thread::Builder::new()
                .name("ryn-speech".into())
                .spawn(move || {
                    run(receiver, &state);
                    state.speaking.store(false, Ordering::SeqCst);
                });
            if started.is_err() {
                self.state.speaking.store(false, Ordering::SeqCst);
                return;
            }
            *commands = Some(sender);
        }
        self.state.queued.fetch_add(1, Ordering::SeqCst);
        if let Some(sender) = commands.as_ref()
            && sender.send(command).is_err()
        {
            *commands = None;
            self.state.queued.store(0, Ordering::SeqCst);
            self.state.speaking.store(false, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
