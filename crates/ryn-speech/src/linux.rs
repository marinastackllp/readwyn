use std::io::{self, BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::{Speaker, Voice, has_region, normalize_tag, same_language};

const REPLY_LIMIT: Duration = Duration::from_secs(3);
const SPAWN_LIMIT: Duration = Duration::from_secs(5);
const START_LIMIT: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(10);
const EARLY_ENDS: usize = 8;

pub struct SpeechDispatcher {
    socket: Option<PathBuf>,
    spawn: Option<PathBuf>,
    muted: bool,
    limit: Duration,
    link: Mutex<Link>,
    track: Arc<Mutex<Track>>,
}

#[derive(Default)]
struct Link {
    connection: Option<Connection>,
    number: u64,
    failed: Option<Instant>,
}

struct Track {
    speaking: bool,
    message: Option<u64>,
    begun: bool,
    since: Instant,
    /// The service can send the end of a short message before the reply that queued it.
    ended: Vec<u64>,
    connection: u64,
}

impl Default for Track {
    fn default() -> Track {
        Track {
            speaking: false,
            message: None,
            begun: false,
            since: Instant::now(),
            ended: Vec::new(),
            connection: 0,
        }
    }
}

impl Track {
    fn queued(&mut self, id: u64) {
        self.message = Some(id);
        if self.ended.contains(&id) {
            self.speaking = false;
        }
    }

    fn event(&mut self, code: u16, lines: &[String]) {
        let Some(id) = lines.first().and_then(|l| l.trim().parse::<u64>().ok()) else {
            return;
        };
        let mine = self.message == Some(id);
        match code {
            BEGIN if mine => self.begun = true,
            END | CANCELLED if mine => self.speaking = false,
            END | CANCELLED if self.message.is_none() => {
                if self.ended.len() == EARLY_ENDS {
                    self.ended.remove(0);
                }
                self.ended.push(id);
            }
            _ => {}
        }
    }
}

const BEGIN: u16 = 701;
const END: u16 = 702;
const CANCELLED: u16 = 703;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Reply {
    code: u16,
    lines: Vec<String>,
}

impl Reply {
    fn ok(&self) -> bool {
        (200..300).contains(&self.code)
    }
}

struct Lost;

struct Connection {
    stream: UnixStream,
    replies: Receiver<Reply>,
    limit: Duration,
    voices: Option<Vec<Voice>>,
    language: Option<Option<String>>,
    voice: bool,
}

impl Connection {
    fn open(
        path: &Path,
        limit: Duration,
        track: &Arc<Mutex<Track>>,
        number: u64,
    ) -> io::Result<Connection> {
        let stream = UnixStream::connect(path)?;
        stream.set_write_timeout(Some(limit))?;
        let reading = stream.try_clone()?;
        let (sender, replies) = mpsc::channel();
        let track = track.clone();
        std::thread::Builder::new()
            .name("speech-dispatcher".into())
            .spawn(move || read(reading, &sender, &track, number))?;
        Ok(Connection {
            stream,
            replies,
            limit,
            voices: None,
            language: None,
            voice: false,
        })
    }

    fn alive(&self) -> bool {
        !matches!(self.replies.try_recv(), Err(TryRecvError::Disconnected))
    }

    fn ask(&mut self, command: &str) -> Result<Reply, Lost> {
        self.send(&format!("{command}\r\n"))
    }

    fn send(&mut self, text: &str) -> Result<Reply, Lost> {
        while self.replies.try_recv().is_ok() {}
        self.stream.write_all(text.as_bytes()).map_err(|_| Lost)?;
        self.replies.recv_timeout(self.limit).map_err(|_| Lost)
    }

    fn greet(&mut self, muted: bool) -> Result<(), Lost> {
        let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
        let user: String = user.chars().filter(|c| c.is_alphanumeric()).collect();
        let mut commands = vec![
            // Not UI text: a command of the protocol of Speech Dispatcher.
            format!("SET self CLIENT_NAME {user}:readwyn:speech"),
            // Not UI text: a command of the protocol of Speech Dispatcher.
            "SET self NOTIFICATION BEGIN on".to_owned(),
            // Not UI text: a command of the protocol of Speech Dispatcher.
            "SET self NOTIFICATION END on".to_owned(),
            // Not UI text: a command of the protocol of Speech Dispatcher.
            "SET self NOTIFICATION CANCEL on".to_owned(),
        ];
        if muted {
            // Not UI text: a command of the protocol of Speech Dispatcher.
            commands.push("SET self VOLUME -100".to_owned());
        }
        for command in commands {
            if !self.ask(&command)?.ok() {
                return Err(Lost);
            }
        }
        Ok(())
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // It ends the thread that reads the socket.
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

fn read(stream: UnixStream, replies: &Sender<Reply>, track: &Mutex<Track>, number: u64) {
    let mut lines = Vec::new();
    for line in BufReader::new(stream).split(b'\n') {
        let Ok(line) = line else { break };
        let line = String::from_utf8_lossy(&line);
        let Some((code, last, text)) = parse_line(&line) else {
            continue;
        };
        lines.push(text.to_owned());
        if !last {
            continue;
        }
        let reply = Reply {
            code,
            lines: std::mem::take(&mut lines),
        };
        if (700..800).contains(&code) {
            track.lock().event(code, &reply.lines);
            continue;
        }
        if code == QUEUED
            && let Some(id) = reply.lines.first().and_then(|l| l.trim().parse().ok())
        {
            track.lock().queued(id);
        }
        if replies.send(reply).is_err() {
            break;
        }
    }
    let mut track = track.lock();
    if track.connection == number {
        track.speaking = false;
    }
}

const QUEUED: u16 = 225;

fn parse_line(line: &str) -> Option<(u16, bool, &str)> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let code = line.get(..3)?;
    if !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let code = code.parse().ok()?;
    match line.as_bytes().get(3) {
        None => Some((code, true, "")),
        Some(b' ') => Some((code, true, &line[4..])),
        Some(b'-') => Some((code, false, &line[4..])),
        Some(_) => None,
    }
}

/// A variant ("Afrikaans+Adam") is another timbre of a voice, not a voice of its own.
fn parse_voice(line: &str) -> Option<Voice> {
    let mut fields = line.split('\t');
    let name = fields.next()?.trim();
    let language = fields.next()?.trim();
    let variant = fields.next().map(str::trim).unwrap_or("none");
    if name.is_empty()
        || language.is_empty()
        || language.eq_ignore_ascii_case("none")
        || !variant.eq_ignore_ascii_case("none")
    {
        return None;
    }
    Some(Voice {
        id: name.to_owned(),
        language: language_tag(language),
    })
}

fn language_tag(tag: &str) -> String {
    let mut parts = tag.split(['-', '_']);
    let primary = parts.next().unwrap_or_default();
    let region = parts
        .take_while(|p| !p.eq_ignore_ascii_case("x"))
        .find(|p| {
            (p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()))
                || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()))
        });
    match region {
        Some(region) => normalize_tag(&format!("{primary}-{region}")),
        None => normalize_tag(primary),
    }
}

fn plain_tag(tag: &str) -> bool {
    tag.split(['-', '_']).count() <= 2
}

fn speak_data(text: &str) -> String {
    let mut data = String::with_capacity(text.len() + 8);
    for line in text.lines() {
        if line.starts_with('.') {
            data.push('.');
        }
        data.push_str(line);
        data.push_str("\r\n");
    }
    data.push_str(".\r\n");
    data
}

fn socket(address: Option<&str>, runtime: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let default = || {
        let folder = match (runtime.filter(|r| !r.is_empty()), home) {
            (Some(runtime), _) => PathBuf::from(runtime),
            (None, Some(home)) => Path::new(home).join(".cache"),
            (None, None) => return None,
        };
        Some(folder.join("speech-dispatcher").join("speechd.sock"))
    };
    match address.map(str::trim).filter(|a| !a.is_empty()) {
        None => default(),
        Some(address) => {
            let (method, rest) = address.split_once(':').unwrap_or((address, ""));
            match method {
                "unix_socket" if rest.is_empty() => default(),
                "unix_socket" => Some(PathBuf::from(rest)),
                _ => None,
            }
        }
    }
}

fn locale_language(values: &[Option<String>]) -> Option<String> {
    let locale = values.iter().flatten().find(|v| !v.trim().is_empty())?;
    let locale = locale.split(['.', '@']).next()?.trim();
    if locale.is_empty() || locale == "C" || locale == "POSIX" {
        return None;
    }
    Some(normalize_tag(locale))
}

impl Default for SpeechDispatcher {
    fn default() -> SpeechDispatcher {
        let env = |name| std::env::var(name).ok();
        SpeechDispatcher {
            socket: socket(
                env("SPEECHD_ADDRESS").as_deref(),
                env("XDG_RUNTIME_DIR").as_deref(),
                env("HOME").as_deref(),
            ),
            spawn: Some(PathBuf::from("speech-dispatcher")),
            muted: false,
            limit: REPLY_LIMIT,
            link: Mutex::default(),
            track: Arc::default(),
        }
    }
}

impl SpeechDispatcher {
    pub fn at(socket: impl Into<PathBuf>) -> SpeechDispatcher {
        SpeechDispatcher {
            socket: Some(socket.into()),
            spawn: None,
            ..SpeechDispatcher::default()
        }
    }

    pub fn muted() -> SpeechDispatcher {
        SpeechDispatcher {
            muted: true,
            ..SpeechDispatcher::default()
        }
    }

    fn with<T>(&self, work: impl FnOnce(&mut Connection) -> Result<T, Lost>) -> Option<T> {
        let mut link = self.link.lock();
        if link.connection.as_ref().is_some_and(|c| !c.alive()) {
            link.connection = None;
        }
        if link.connection.is_none() {
            if link.failed.is_some_and(|at| at.elapsed() < RETRY) {
                return None;
            }
            link.number += 1;
            match self.open(link.number) {
                Some(connection) => {
                    link.connection = Some(connection);
                    link.failed = None;
                    self.track.lock().connection = link.number;
                }
                None => {
                    link.failed = Some(Instant::now());
                    return None;
                }
            }
        }
        let result = work(link.connection.as_mut()?);
        if result.is_err() {
            link.connection = None;
            link.failed = Some(Instant::now());
        }
        result.ok()
    }

    fn open(&self, number: u64) -> Option<Connection> {
        let path = self.socket.as_deref()?;
        let connect = || Connection::open(path, self.limit, &self.track, number).ok();
        let mut connection = match connect() {
            Some(connection) => connection,
            None => {
                spawn(self.spawn.as_deref()?)?;
                let deadline = Instant::now() + SPAWN_LIMIT;
                loop {
                    if let Some(connection) = connect() {
                        break connection;
                    }
                    if Instant::now() > deadline {
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        };
        connection.greet(self.muted).ok()?;
        Some(connection)
    }
}

fn spawn(command: &Path) -> Option<()> {
    let mut child = Command::new(command)
        .arg("--spawn")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + SPAWN_LIMIT;
    loop {
        match child.try_wait() {
            // A start through an emulator, such as Rosetta, reports a missing command with 126 or
            // 127.
            // Another code can mean that the service runs or starts already.
            Ok(Some(status)) if matches!(status.code(), Some(126 | 127)) => return None,
            Ok(Some(_)) => return Some(()),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                // Without the wait, the command stays a zombie.
                std::thread::spawn(move || child.wait());
                return Some(());
            }
            Err(_) => return None,
        }
    }
}

impl Speaker for SpeechDispatcher {
    fn voices(&self) -> Vec<Voice> {
        self.with(|connection| {
            if let Some(voices) = &connection.voices {
                return Ok(voices.clone());
            }
            // Not UI text: a command of the protocol of Speech Dispatcher.
            let reply = connection.ask("LIST SYNTHESIS_VOICES")?;
            let mut voices: Vec<(bool, Voice)> = Vec::new();
            if reply.ok() {
                for line in &reply.lines {
                    let plain = line.split('\t').nth(1).is_some_and(plain_tag);
                    voices.extend(parse_voice(line).map(|v| (plain, v)));
                }
            }
            voices.sort_by_key(|(plain, _)| !plain);
            let voices: Vec<Voice> = voices.into_iter().map(|(_, v)| v).collect();
            connection.voices = Some(voices.clone());
            Ok(voices)
        })
        .unwrap_or_default()
    }

    fn voice_for(&self, language: &str) -> Option<Voice> {
        let voices = self.voices();
        let tag = normalize_tag(language);
        voices
            .iter()
            .find(|v| v.language == tag)
            .or_else(|| {
                voices
                    .iter()
                    .find(|v| !has_region(&v.language) && same_language(&v.language, &tag))
            })
            .or_else(|| voices.iter().find(|v| same_language(&v.language, &tag)))
            .cloned()
    }

    fn default_language(&self) -> Option<String> {
        let reply = self.with(|connection| {
            if let Some(language) = &connection.language {
                return Ok(language.clone());
            }
            // Not UI text: a command of the protocol of Speech Dispatcher.
            let reply = connection.ask("GET LANGUAGE")?;
            let language = reply
                .lines
                .first()
                .filter(|_| reply.ok())
                .map(|l| normalize_tag(l))
                .filter(|l| !l.is_empty());
            connection.language = Some(language.clone());
            Ok(language)
        })?;
        reply.or_else(|| {
            let env = |name| std::env::var(name).ok();
            locale_language(&[env("LC_ALL"), env("LC_MESSAGES"), env("LANG")])
        })
    }

    fn start(&self, text: &str, voice: Option<&str>) {
        {
            let mut track = self.track.lock();
            *track = Track {
                speaking: true,
                connection: track.connection,
                ..Track::default()
            };
        }
        if voice.is_none() {
            // SSIP has no command that sets the default voice again: a new connection has it.
            let mut link = self.link.lock();
            if let Some(connection) = link.connection.as_mut()
                && connection.voice
            {
                // Not UI text: a command of the protocol of Speech Dispatcher.
                let _ = connection.ask("CANCEL self");
                // The end of the old connection must not end the new speech.
                self.track.lock().connection = 0;
                link.connection = None;
            }
        }
        let queued = self.with(|connection| {
            // Not UI text: a command of the protocol of Speech Dispatcher.
            connection.ask("CANCEL self")?;
            if let Some(id) = voice {
                connection.voice |= connection
                    // Not UI text: a command of the protocol of Speech Dispatcher.
                    .ask(&format!("SET self SYNTHESIS_VOICE {id}"))?
                    .ok();
            }
            if connection.ask("SPEAK")?.code != 230 {
                return Ok(false);
            }
            Ok(connection.send(&speak_data(text))?.code == QUEUED)
        });
        if queued != Some(true) {
            self.track.lock().speaking = false;
        }
    }

    fn stop(&self) {
        self.track.lock().speaking = false;
        let mut link = self.link.lock();
        if let Some(connection) = link.connection.as_mut()
            // Not UI text: a command of the protocol of Speech Dispatcher.
            && connection.ask("CANCEL self").is_err()
        {
            link.connection = None;
        }
    }

    fn is_speaking(&self) -> bool {
        let track = self.track.lock();
        track.speaking && (track.begun || track.since.elapsed() < START_LIMIT)
    }
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
