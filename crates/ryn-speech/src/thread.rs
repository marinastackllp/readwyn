use std::sync::Arc;
#[cfg(any(target_os = "macos", test))]
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::{self, Receiver, Sender};
#[cfg(any(target_os = "macos", test))]
use std::time::{Duration, Instant};

use parking_lot::Mutex;

pub(crate) enum Command {
    Start { text: String, voice: Option<String> },
    Stop,
}

#[derive(Default)]
struct Now {
    speaking: bool,
    queued: usize,
}

#[derive(Default)]
pub(crate) struct State(Mutex<Now>);

impl State {
    fn queue(&self, speaking: bool) {
        let mut now = self.0.lock();
        now.queued += 1;
        now.speaking = speaking;
    }

    pub(crate) fn take(&self) {
        self.0.lock().queued -= 1;
    }

    /// While a command waits, the end of an older text does not clear `speaking`.
    pub(crate) fn ended(&self) {
        let mut now = self.0.lock();
        if now.queued == 0 {
            now.speaking = false;
        }
    }

    fn is_speaking(&self) -> bool {
        self.0.lock().speaking
    }
}

/// Each thread has its own state: a thread that failed can end after the next one started.
struct Link {
    commands: Sender<Command>,
    state: Arc<State>,
}

#[derive(Default)]
pub(crate) struct SpeechThread {
    link: Mutex<Option<Link>>,
}

impl SpeechThread {
    pub(crate) fn start(
        &self,
        text: &str,
        voice: Option<&str>,
        run: impl FnOnce(Receiver<Command>, &State) + Send + 'static,
    ) {
        let mut link = self.link.lock();
        if link.is_none() {
            let (commands, receiver) = mpsc::channel();
            let state = Arc::new(State::default());
            let of_thread = state.clone();
            let started = std::thread::Builder::new()
                .name("ryn-speech".into())
                .spawn(move || {
                    run(receiver, &of_thread);
                    of_thread.0.lock().speaking = false;
                });
            if started.is_err() {
                return;
            }
            *link = Some(Link { commands, state });
        }
        let command = Command::Start {
            text: text.to_owned(),
            voice: voice.map(str::to_owned),
        };
        send(&mut link, command, true);
    }

    pub(crate) fn stop(&self) {
        send(&mut self.link.lock(), Command::Stop, false);
    }

    pub(crate) fn is_speaking(&self) -> bool {
        self.link
            .lock()
            .as_ref()
            .is_some_and(|link| link.state.is_speaking())
    }
}

fn send(link: &mut Option<Link>, command: Command, speaking: bool) {
    let Some(Link { commands, state }) = link else {
        return;
    };
    state.queue(speaking);
    if commands.send(command).is_err() {
        *link = None;
    }
}

#[cfg(any(target_os = "macos", test))]
pub(crate) trait Sound {
    fn start(&mut self, text: &str, voice: Option<&str>);

    fn stop(&mut self);

    fn sounds(&mut self) -> bool;
}

#[cfg(any(target_os = "macos", test))]
const POLL: Duration = Duration::from_millis(20);
#[cfg(any(target_os = "macos", test))]
const START_LIMIT: Duration = Duration::from_secs(3);

#[cfg(any(target_os = "macos", test))]
pub(crate) fn serve(commands: &Receiver<Command>, state: &State, sound: &mut impl Sound) {
    let mut starting: Option<Instant> = None;
    loop {
        let command = if state.is_speaking() {
            commands.recv_timeout(POLL)
        } else {
            commands.recv().map_err(RecvTimeoutError::from)
        };
        match command {
            Ok(Command::Start { text, voice }) => {
                state.take();
                sound.stop();
                sound.start(&text, voice.as_deref());
                starting = Some(Instant::now());
            }
            Ok(Command::Stop) => {
                state.take();
                sound.stop();
                starting = None;
            }
            Err(RecvTimeoutError::Timeout) => {
                if sound.sounds() {
                    starting = None;
                } else if starting.is_none_or(|at| at.elapsed() > START_LIMIT) {
                    state.ended();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
