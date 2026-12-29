use std::os::unix::net::UnixListener;
use std::thread;

use super::*;

const LIMIT: Duration = Duration::from_secs(10);

struct FakeService {
    _folder: tempfile::TempDir,
    path: PathBuf,
    received: Arc<Mutex<Vec<String>>>,
    client: Arc<Mutex<Option<UnixStream>>>,
    limit: Duration,
}

impl FakeService {
    fn new(voices: &[&str], answers: bool) -> FakeService {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("speechd.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let received = Arc::new(Mutex::new(Vec::new()));
        let client = Arc::new(Mutex::new(None));
        let voices: Vec<String> = voices.iter().map(|v| (*v).to_owned()).collect();
        let (r, c) = (received.clone(), client.clone());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                *c.lock() = Some(stream.try_clone().unwrap());
                let (r, voices) = (r.clone(), voices.clone());
                thread::spawn(move || serve(stream, &r, &voices, answers));
            }
        });
        FakeService {
            _folder: folder,
            path,
            received,
            client,
            limit: if answers {
                LIMIT
            } else {
                Duration::from_millis(20)
            },
        }
    }

    fn speaker(&self) -> SpeechDispatcher {
        SpeechDispatcher {
            limit: self.limit,
            ..SpeechDispatcher::at(&self.path)
        }
    }

    fn received(&self) -> Vec<String> {
        self.received.lock().clone()
    }

    fn send(&self, text: &str) {
        let mut client = self.client.lock();
        client.as_mut().unwrap().write_all(text.as_bytes()).unwrap();
    }

    /// The client reads the events before the reply that follows them.
    fn send_and_wait(&self, events: &str, speaker: &SpeechDispatcher) {
        self.send(events);
        assert!(!speaker.voices().is_empty());
        assert_eq!(self.received().last().unwrap(), "LIST SYNTHESIS_VOICES");
    }

    /// On macOS, the shutdown alone did not always reach the client (1 run in 100): the last handle
    /// must close too.
    fn quit(&self) {
        let client = self.client.lock().take().unwrap();
        client.shutdown(Shutdown::Both).unwrap();
    }
}

fn serve(stream: UnixStream, received: &Mutex<Vec<String>>, voices: &[String], answers: bool) {
    let mut writer = stream.try_clone().unwrap();
    let mut data = false;
    let mut message = 0;
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let line = line.trim_end_matches('\r').to_owned();
        received.lock().push(line.clone());
        if !answers {
            continue;
        }
        let reply = if data {
            if line != "." {
                continue;
            }
            data = false;
            message += 1;
            format!(
                "225-{message}\r\n225 OK MESSAGE QUEUED\r\n701-{message}\r\n701-1\r\n701 BEGIN\r\n"
            )
        } else if line == "SPEAK" {
            data = true;
            "230 OK RECEIVING DATA\r\n".to_owned()
        } else if line == "LIST SYNTHESIS_VOICES" {
            let mut reply: String = voices.iter().map(|v| format!("249-{v}\r\n")).collect();
            reply.push_str("249 OK VOICE LIST SENT\r\n");
            reply
        } else if line == "GET LANGUAGE" {
            "251-en-GB\r\n251 OK GET RETURNED\r\n".to_owned()
        } else if line == "CANCEL self" {
            "213 OK CANCELED\r\n".to_owned()
        } else if line.starts_with("SET self SYNTHESIS_VOICE") {
            "209 OK VOICE SET\r\n".to_owned()
        } else if line.starts_with("SET self ") {
            "200 OK SET\r\n".to_owned()
        } else {
            "300 ERR UNKNOWN COMMAND\r\n".to_owned()
        };
        if writer.write_all(reply.as_bytes()).is_err() {
            break;
        }
    }
}

const VOICES: &[&str] = &[
    "French (France)\tfr-fr\tnone",
    "French (France)+Adam\tfr-fr\tAdam",
    "English (Scotland)\ten-GB-SCOTLAND\tnone",
    "English (Great Britain)\ten-gb\tnone",
    "English (America)\ten-us\tnone",
    "German\tde\tnone",
    "Unnamed\tnone\tnone",
];

fn waits_until(what: &str, condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < LIMIT, "{what}");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_line_of_ssip_has_a_code_and_tells_if_the_reply_goes_on() {
    assert_eq!(
        parse_line("249-espeak\ten\tnone\r"),
        Some((249, false, "espeak\ten\tnone"))
    );
    assert_eq!(
        parse_line("249 OK VOICE LIST SENT"),
        Some((249, true, "OK VOICE LIST SENT"))
    );
    assert_eq!(parse_line("702"), Some((702, true, "")));
    assert_eq!(parse_line("hello"), None);
    assert_eq!(parse_line("24"), None);
    assert_eq!(parse_line("249x"), None);
}

#[test]
fn a_voice_line_gives_the_name_and_a_bcp_47_language() {
    assert_eq!(
        parse_voice("English (Great Britain)\ten-gb\tnone"),
        Some(Voice {
            id: "English (Great Britain)".into(),
            language: "en-GB".into()
        })
    );
    assert_eq!(
        parse_voice("German\tDE\tnone").map(|v| v.language),
        Some("de".into())
    );
    assert_eq!(parse_voice("Unnamed\tnone\tnone"), None);
    assert_eq!(parse_voice("Afrikaans+Adam\taf\tAdam"), None);
    assert_eq!(parse_voice("broken"), None);
}

#[test]
fn a_tag_of_the_service_gives_its_language_and_region() {
    assert_eq!(language_tag("en-GB-X-RP"), "en-GB");
    assert_eq!(language_tag("en-GB-SCOTLAND"), "en-GB");
    assert_eq!(language_tag("cmn-LATN-PINYIN"), "cmn");
    assert_eq!(language_tag("fa-LATN"), "fa");
    assert_eq!(language_tag("vi-VN-X-CENTRAL"), "vi-VN");
    assert_eq!(language_tag("chr-US-QAAA-X-WEST"), "chr-US");
    assert_eq!(language_tag("en-029"), "en-029");
    assert_eq!(language_tag("pt-br"), "pt-BR");
    assert_eq!(language_tag("de"), "de");
}

#[test]
fn the_text_of_a_speech_ends_with_a_dot_and_its_dots_are_doubled() {
    assert_eq!(speak_data("forlorn"), "forlorn\r\n.\r\n");
    assert_eq!(speak_data("a\n.b\r\n."), "a\r\n..b\r\n..\r\n.\r\n");
}

#[test]
fn the_socket_comes_from_the_address_or_the_runtime_folder() {
    let runtime = Some("/run/user/1000");
    let home = Some("/home/ann");
    assert_eq!(
        socket(None, runtime, home),
        Some(PathBuf::from(
            "/run/user/1000/speech-dispatcher/speechd.sock"
        ))
    );
    assert_eq!(
        socket(None, None, home),
        Some(PathBuf::from(
            "/home/ann/.cache/speech-dispatcher/speechd.sock"
        ))
    );
    assert_eq!(
        socket(Some("unix_socket:/tmp/s.sock"), runtime, home),
        Some(PathBuf::from("/tmp/s.sock"))
    );
    assert_eq!(
        socket(Some("unix_socket"), runtime, home),
        socket(None, runtime, home)
    );
    assert_eq!(
        socket(Some("inet_socket:127.0.0.1:6560"), runtime, home),
        None
    );
}

#[test]
fn the_locale_gives_a_language() {
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(locale_language(&[None, some("en_IN.UTF-8")]), some("en-IN"));
    assert_eq!(
        locale_language(&[some(""), some("de_DE@euro")]),
        some("de-DE")
    );
    assert_eq!(locale_language(&[some("C.UTF-8")]), None);
    assert_eq!(locale_language(&[None]), None);
}

#[test]
fn the_voices_of_the_service_have_their_languages() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    let voices = speaker.voices();
    assert_eq!(
        voices
            .iter()
            .map(|v| v.language.as_str())
            .collect::<Vec<_>>(),
        ["fr-FR", "en-GB", "en-US", "de", "en-GB"]
    );
    assert_eq!(
        speaker.voice_for("en-GB").map(|v| v.id),
        Some("English (Great Britain)".into())
    );
    assert_eq!(
        speaker.voice_for("fr").map(|v| v.id),
        Some("French (France)".into())
    );
    assert_eq!(
        speaker.voice_for("en_us").map(|v| v.id),
        Some("English (America)".into())
    );
    assert_eq!(
        speaker.voice_for("de-AT").map(|v| v.id),
        Some("German".into())
    );
    assert_eq!(speaker.voice_for("xx"), None);
    assert_eq!(speaker.default_language(), Some("en-GB".into()));
}

#[test]
fn the_service_gets_the_name_of_the_app_first_and_one_question_for_the_voices() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    assert!(!speaker.voices().is_empty());
    assert!(speaker.voice_for("fr").is_some());
    let received = service.received();
    assert!(
        received[0].starts_with("SET self CLIENT_NAME "),
        "{received:?}"
    );
    assert!(received.contains(&"SET self NOTIFICATION END on".to_owned()));
    assert_eq!(
        received
            .iter()
            .filter(|c| *c == "LIST SYNTHESIS_VOICES")
            .count(),
        1
    );
}

#[test]
fn a_language_without_a_region_speaks_in_the_voice_of_its_main_country() {
    let service = FakeService::new(
        &[
            "English (Caribbean)\ten-029\tnone",
            "English (Great Britain)\ten-gb\tnone",
            "English (America)\ten-us\tnone",
            "French (Belgium)\tfr-be\tnone",
            "French (Switzerland)\tfr-ch\tnone",
            "French (France)\tfr-fr\tnone",
            "Portuguese (Brazil)\tpt-br\tnone",
        ],
        true,
    );
    let speaker = service.speaker();
    let voice = |language| speaker.voice_for(language).map(|v| v.id);
    assert_eq!(voice("en"), Some("English (America)".into()));
    assert_eq!(voice("fr"), Some("French (France)".into()));
    assert_eq!(voice("pt"), Some("Portuguese (Brazil)".into()));
}

#[test]
fn a_speech_speaks_until_its_end_event() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.start("forlorn\n.dot", Some("French (France)"));
    assert!(speaker.is_speaking());
    let received = service.received();
    let speak = received.iter().position(|c| c == "SPEAK").unwrap();
    assert_eq!(
        received[speak - 1],
        "SET self SYNTHESIS_VOICE French (France)"
    );
    assert_eq!(received[speak + 1..], ["forlorn", "..dot", "."]);
    service.send_and_wait("702-9\r\n702-1\r\n702 END\r\n", &speaker);
    assert!(speaker.is_speaking());
    service.send("702-1\r\n702-1\r\n702 END\r\n");
    waits_until("the speech ends", || !speaker.is_speaking());
}

#[test]
fn the_default_voice_after_a_chosen_voice_speaks_on_a_new_connection() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.start("forlorn", Some("German"));
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    speaker.start("forlorn", None);
    let counts = || {
        let received = service.received();
        let greetings = received
            .iter()
            .filter(|c| c.starts_with("SET self CLIENT_NAME"))
            .count();
        let speaks = received.iter().filter(|c| *c == "SPEAK").count();
        (greetings, speaks)
    };
    waits_until("three speeches on two connections", || counts() == (2, 3));
    assert_eq!(counts(), (2, 3), "{:?}", service.received());
    service.send_and_wait("703-1\r\n703-1\r\n703 CANCELLED\r\n", &speaker);
    assert!(speaker.is_speaking());
    service.send("702-2\r\n702-1\r\n702 END\r\n");
    waits_until("the speech ends", || !speaker.is_speaking());
}

#[test]
fn a_cancel_event_ends_the_speech() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    service.send("703-1\r\n703-1\r\n703 CANCELLED\r\n");
    waits_until("the speech ends", || !speaker.is_speaking());
}

#[test]
fn a_stop_cancels_the_speech() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.stop();
    assert!(
        service.received().is_empty(),
        "a stop without speech connects not"
    );
    speaker.start("forlorn", None);
    speaker.stop();
    assert!(!speaker.is_speaking());
    assert_eq!(service.received().last().unwrap(), "CANCEL self");
}

#[test]
fn a_new_speech_cancels_the_one_that_goes_on() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.start("gave up", None);
    speaker.start("gave", None);
    service.send_and_wait("703-1\r\n703-1\r\n703 CANCELLED\r\n", &speaker);
    assert!(speaker.is_speaking());
    let received = service.received();
    let speaks: Vec<usize> = (0..received.len())
        .filter(|&i| received[i] == "SPEAK")
        .collect();
    assert_eq!(speaks.len(), 2);
    assert!(received[speaks[0]..speaks[1]].contains(&"CANCEL self".to_owned()));
}

#[test]
fn a_speech_ends_when_the_service_quits() {
    let service = FakeService::new(VOICES, true);
    let speaker = service.speaker();
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    service.quit();
    waits_until("the speech ends", || !speaker.is_speaking());
}

#[test]
fn a_missing_service_has_no_voices_and_says_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let speaker = SpeechDispatcher {
        spawn: Some(folder.path().join("no-speech-dispatcher")),
        ..SpeechDispatcher::at(folder.path().join("speechd.sock"))
    };
    let start = Instant::now();
    assert!(speaker.voices().is_empty());
    assert_eq!(speaker.voice_for("en"), None);
    speaker.start("forlorn", None);
    assert!(!speaker.is_speaking());
    speaker.stop();
    assert!(
        start.elapsed() < SPAWN_LIMIT,
        "it waited for a service that cannot start: {:?}",
        start.elapsed()
    );
}

#[test]
fn a_service_that_does_not_answer_has_no_voices_and_says_nothing() {
    let service = FakeService::new(VOICES, false);
    let speaker = service.speaker();
    assert!(speaker.voices().is_empty());
    speaker.start("forlorn", None);
    assert!(!speaker.is_speaking());
    waits_until("the service reads the first line", || {
        !service.received().is_empty()
    });
    let received = service.received();
    assert_eq!(received.len(), 1, "one try and no more: {received:?}");
}
