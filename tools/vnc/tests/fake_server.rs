#![cfg(unix)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_vnc::actions;
use ryn_vnc::framebuffer::PixelFormat;
use ryn_vnc::keys::{COMMAND, SHIFT};
use ryn_vnc::rfb::Client;

#[path = "fake_server/scripts.rs"]
mod scripts;

const PASSWORD: &str = "secret";
const CHALLENGE: [u8; 16] = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5, 8, 9, 7, 9, 3];

#[derive(Debug, PartialEq)]
enum Message {
    Version(String),
    SecurityType(u8),
    AuthResponse([u8; 16]),
    Shared(u8),
    SetPixelFormat(PixelFormat),
    SetEncodings(Vec<i32>),
    UpdateRequest {
        incremental: u8,
        width: u16,
        height: u16,
    },
    Key {
        down: bool,
        keysym: u32,
    },
    Pointer {
        buttons: u8,
        x: u16,
        y: u16,
    },
}

#[derive(Clone)]
struct Setup {
    version: &'static [u8; 12],
    size: (u16, u16),
    resize_to: Option<(u16, u16)>,
    noise: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            version: b"RFB 003.008\n",
            size: (4, 3),
            resize_to: None,
            noise: false,
        }
    }
}

fn colour(x: u16, y: u16, generation: u8) -> [u8; 3] {
    [(x * 40) as u8, (y * 50) as u8, 200 - generation]
}

fn read_exact<const N: usize>(stream: &mut TcpStream) -> Option<[u8; N]> {
    let mut b = [0u8; N];
    stream.read_exact(&mut b).ok()?;
    Some(b)
}

fn start(setup: Setup) -> (String, mpsc::Receiver<Message>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let _ = serve(&mut s, &setup, &tx);
    });
    (address, rx)
}

fn serve(s: &mut TcpStream, setup: &Setup, tx: &mpsc::Sender<Message>) -> Option<()> {
    s.write_all(setup.version).ok()?;
    let version: [u8; 12] = read_exact(s)?;
    tx.send(Message::Version(
        String::from_utf8_lossy(&version).into_owned(),
    ))
    .ok()?;
    let old = setup.version == b"RFB 003.003\n";
    if old {
        s.write_all(&2u32.to_be_bytes()).ok()?;
    } else {
        s.write_all(&[2, 1, 2]).ok()?;
        let [chosen] = read_exact::<1>(s)?;
        tx.send(Message::SecurityType(chosen)).ok()?;
    }
    s.write_all(&CHALLENGE).ok()?;
    let response: [u8; 16] = read_exact(s)?;
    tx.send(Message::AuthResponse(response)).ok()?;
    if response != ryn_vnc::auth::response(PASSWORD, &CHALLENGE) {
        s.write_all(&1u32.to_be_bytes()).ok()?;
        if !old {
            let reason = b"wrong password";
            s.write_all(&(reason.len() as u32).to_be_bytes()).ok()?;
            s.write_all(reason).ok()?;
        }
        return None;
    }
    s.write_all(&0u32.to_be_bytes()).ok()?;
    let [shared] = read_exact::<1>(s)?;
    tx.send(Message::Shared(shared)).ok()?;

    let native = PixelFormat {
        bits_per_pixel: 32,
        depth: 24,
        big_endian: true,
        true_colour: true,
        red_max: 255,
        green_max: 255,
        blue_max: 255,
        red_shift: 0,
        green_shift: 8,
        blue_shift: 16,
    };
    let (width, height) = setup.size;
    s.write_all(&width.to_be_bytes()).ok()?;
    s.write_all(&height.to_be_bytes()).ok()?;
    s.write_all(&native.to_bytes()).ok()?;
    s.write_all(&4u32.to_be_bytes()).ok()?;
    s.write_all(b"fake").ok()?;

    let mut format = native;
    let mut resize = setup.resize_to;
    let mut screen = Screen {
        width,
        height,
        generation: 0,
    };
    let mut open = false;
    let mut changed = true;
    loop {
        let [kind] = read_exact::<1>(s)?;
        match kind {
            0 => {
                let _: [u8; 3] = read_exact(s)?;
                let bytes: [u8; 16] = read_exact(s)?;
                format = PixelFormat::from_bytes(&bytes);
                tx.send(Message::SetPixelFormat(format)).ok()?;
            }
            2 => {
                let _: [u8; 1] = read_exact(s)?;
                let count = u16::from_be_bytes(read_exact(s)?);
                let mut encodings = Vec::new();
                for _ in 0..count {
                    encodings.push(i32::from_be_bytes(read_exact(s)?));
                }
                tx.send(Message::SetEncodings(encodings)).ok()?;
            }
            3 => {
                let b: [u8; 9] = read_exact(s)?;
                tx.send(Message::UpdateRequest {
                    incremental: b[0],
                    width: u16::from_be_bytes([b[5], b[6]]),
                    height: u16::from_be_bytes([b[7], b[8]]),
                })
                .ok()?;
                open = true;
            }
            4 => {
                let b: [u8; 7] = read_exact(s)?;
                tx.send(Message::Key {
                    down: b[0] != 0,
                    keysym: u32::from_be_bytes([b[3], b[4], b[5], b[6]]),
                })
                .ok()?;
                screen.generation += 1;
                changed = true;
            }
            5 => {
                let b: [u8; 5] = read_exact(s)?;
                tx.send(Message::Pointer {
                    buttons: b[0],
                    x: u16::from_be_bytes([b[1], b[2]]),
                    y: u16::from_be_bytes([b[3], b[4]]),
                })
                .ok()?;
                screen.generation += 1;
                changed = true;
            }
            _ => return None,
        }
        if open && changed {
            if setup.noise {
                s.write_all(&[2]).ok()?;
                let text = b"clipboard";
                s.write_all(&[3, 0, 0, 0]).ok()?;
                s.write_all(&(text.len() as u32).to_be_bytes()).ok()?;
                s.write_all(text).ok()?;
            }
            s.write_all(&screen.update(format, resize.take())).ok()?;
            open = false;
            changed = false;
        }
    }
}

struct Screen {
    width: u16,
    height: u16,
    generation: u8,
}

impl Screen {
    fn update(&mut self, format: PixelFormat, resize: Option<(u16, u16)>) -> Vec<u8> {
        let mut rects: Vec<Vec<u8>> = Vec::new();
        if let Some((w, h)) = resize {
            self.width = w;
            self.height = h;
            let mut r = Vec::new();
            for v in [0u16, 0, w, h] {
                r.extend_from_slice(&v.to_be_bytes());
            }
            r.extend_from_slice(&(-223i32).to_be_bytes());
            rects.push(r);
        }
        for (y0, rows) in [(0, 1), (1, self.height - 1)] {
            let mut r = Vec::new();
            for v in [0u16, y0, self.width, rows] {
                r.extend_from_slice(&v.to_be_bytes());
            }
            r.extend_from_slice(&0i32.to_be_bytes());
            for y in y0..y0 + rows {
                for x in 0..self.width {
                    let [red, green, blue] = colour(x, y, self.generation);
                    let value = (u32::from(red) << format.red_shift)
                        | (u32::from(green) << format.green_shift)
                        | (u32::from(blue) << format.blue_shift);
                    if format.big_endian {
                        r.extend_from_slice(&value.to_be_bytes());
                    } else {
                        r.extend_from_slice(&value.to_le_bytes());
                    }
                }
            }
            rects.push(r);
        }
        let mut update = vec![0u8, 0];
        update.extend_from_slice(&(rects.len() as u16).to_be_bytes());
        for r in rects {
            update.extend_from_slice(&r);
        }
        update
    }
}

fn connect(address: &str, password: &str) -> std::io::Result<Client> {
    let mut client = Client::connect(address, Some(password), Duration::from_secs(5))?;
    client.event_delay = Duration::ZERO;
    client.quiet = Duration::from_millis(100);
    Ok(client)
}

fn messages_until(rx: &mpsc::Receiver<Message>, last: impl Fn(&Message) -> bool) -> Vec<Message> {
    let mut messages = Vec::new();
    loop {
        let message = rx
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|e| panic!("{e} after {messages:?}"));
        let ends = last(&message);
        messages.push(message);
        if ends {
            return messages;
        }
    }
}

fn handshake(rx: &mpsc::Receiver<Message>) -> Vec<Message> {
    messages_until(rx, |m| matches!(m, Message::SetEncodings(_)))
}

fn sent(client: Client, rx: &mpsc::Receiver<Message>) -> Vec<Message> {
    drop(client);
    rx.iter().collect()
}

struct Held {
    socket: PathBuf,
    rx: mpsc::Receiver<Message>,
    server: thread::JoinHandle<std::io::Result<()>>,
}

impl Held {
    fn new(dir: &Path) -> Held {
        let (address, rx) = start(Setup::default());
        let client = connect(&address, PASSWORD).unwrap();
        handshake(&rx);
        let socket = dir.join("vnc.sock");
        let of_the_server = socket.clone();
        let server = thread::spawn(move || ryn_vnc::hold::serve(client, &of_the_server));
        while !socket.exists() {
            assert!(!server.is_finished(), "the held connection ended");
            thread::sleep(Duration::from_millis(2));
        }
        Held { socket, rx, server }
    }

    fn send(&self, words: &[&str]) -> String {
        ryn_vnc::hold::send(&self.socket, words).unwrap()
    }

    fn sent(&self) -> Vec<Message> {
        assert_eq!(self.send(&["move", "1", "1"]), "ok");
        let end = Message::Pointer {
            buttons: 0,
            x: 1,
            y: 1,
        };
        let mut messages = messages_until(&self.rx, |m| *m == end);
        messages.pop();
        messages
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-vnc-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_handshake_answers_the_challenge_and_asks_for_the_format_and_the_encodings() {
    let (address, rx) = start(Setup::default());
    let client = connect(&address, PASSWORD).unwrap();
    assert_eq!(client.name(), "fake");
    assert_eq!(
        sent(client, &rx),
        [
            Message::Version("RFB 003.008\n".into()),
            Message::SecurityType(2),
            Message::AuthResponse(ryn_vnc::auth::response(PASSWORD, &CHALLENGE)),
            Message::Shared(1),
            Message::SetPixelFormat(PixelFormat::BGRX),
            Message::SetEncodings(vec![0, 1, -223]),
        ]
    );
}

#[test]
fn a_wrong_password_fails_with_the_reason_of_the_server() {
    let (address, _rx) = start(Setup::default());
    let error = connect(&address, "wrong").err().unwrap();
    assert!(error.to_string().contains("wrong password"), "{error}");
}

#[test]
fn an_rfb_3_3_server_gets_the_old_handshake() {
    let (address, rx) = start(Setup {
        version: b"RFB 003.003\n",
        ..Setup::default()
    });
    let mut client = connect(&address, PASSWORD).unwrap();
    client.refresh().unwrap();
    let messages = sent(client, &rx);
    assert_eq!(messages[0], Message::Version("RFB 003.003\n".into()));
    assert!(matches!(messages[1], Message::AuthResponse(_)));
}

#[test]
fn a_capture_asks_for_a_full_update_and_writes_the_screen_to_a_png() {
    let (address, rx) = start(Setup {
        noise: true,
        ..Setup::default()
    });
    let mut client = connect(&address, PASSWORD).unwrap();
    let path = temp_dir("capture").join("shot.png");
    let words = ["capture".to_string(), path.display().to_string()];
    actions::run(&mut client, &actions::parse(&words).unwrap()).unwrap();
    let image = image::open(&path).unwrap().to_rgb8();
    assert_eq!(image.dimensions(), (4, 3));
    for y in 0..3u16 {
        for x in 0..4u16 {
            assert_eq!(
                image.get_pixel(x.into(), y.into()).0,
                colour(x, y, 0),
                "({x}, {y})"
            );
        }
    }
    let requests: Vec<Message> = sent(client, &rx)
        .into_iter()
        .filter(|m| matches!(m, Message::UpdateRequest { .. }))
        .collect();
    assert_eq!(
        requests,
        [
            Message::UpdateRequest {
                incremental: 0,
                width: 4,
                height: 3
            },
            Message::UpdateRequest {
                incremental: 1,
                width: 4,
                height: 3
            }
        ]
    );
}

#[test]
fn a_new_desktop_size_resizes_the_capture() {
    let (address, _rx) = start(Setup {
        resize_to: Some((6, 5)),
        ..Setup::default()
    });
    let mut client = connect(&address, PASSWORD).unwrap();
    let screen = client.refresh().unwrap();
    assert_eq!((screen.width(), screen.height()), (6, 5));
    assert_eq!(screen.image().get_pixel(5, 4).0, colour(5, 4, 0));
}

#[test]
fn the_actions_send_pointer_and_key_events_with_shift_where_needed() {
    let (address, rx) = start(Setup::default());
    let mut client = connect(&address, PASSWORD).unwrap();
    handshake(&rx);
    let words: Vec<String> =
        "move 10 20 click 1 mousedown 3 move 30 40 mouseup 3 key cmd-, type a: pause 0"
            .split(' ')
            .map(String::from)
            .collect();
    actions::run(&mut client, &actions::parse(&words).unwrap()).unwrap();
    let key = |down, keysym| Message::Key { down, keysym };
    let pointer = |buttons, x, y| Message::Pointer { buttons, x, y };
    assert_eq!(
        sent(client, &rx),
        [
            pointer(0, 10, 20),
            pointer(1, 10, 20),
            pointer(0, 10, 20),
            pointer(4, 10, 20),
            pointer(4, 30, 40),
            pointer(0, 30, 40),
            key(true, COMMAND),
            key(true, 0x2c),
            key(false, 0x2c),
            key(false, COMMAND),
            key(true, 0x61),
            key(false, 0x61),
            key(true, SHIFT),
            key(true, 0x3a),
            key(false, 0x3a),
            key(false, SHIFT),
        ]
    );
}

#[test]
fn the_held_connection_runs_the_actions_of_each_sender_and_nothing_of_a_wrong_line() {
    let dir = temp_dir("hold");
    let held = Held::new(&dir);
    let shot = dir.join("held.png");
    let shot_text = shot.display().to_string();
    assert_eq!(held.send(&["move", "5", "6"]), "ok");
    assert_eq!(held.send(&["capture", shot_text.as_str()]), "ok");
    let answer = held.send(&["move", "9", "9", "key", "entr"]);
    assert!(answer.starts_with("error: unknown key"), "{answer}");
    assert_eq!(held.send(&["click", "1"]), "ok");
    assert!(shot.exists());
    let pointer: Vec<Message> = held
        .sent()
        .into_iter()
        .filter(|m| matches!(m, Message::Pointer { .. }))
        .collect();
    assert_eq!(
        pointer,
        [
            Message::Pointer {
                buttons: 0,
                x: 5,
                y: 6
            },
            Message::Pointer {
                buttons: 1,
                x: 5,
                y: 6
            },
            Message::Pointer {
                buttons: 0,
                x: 5,
                y: 6
            },
        ]
    );
    assert!(!held.server.is_finished());
}

#[test]
fn the_held_connection_types_a_text_as_it_is_and_runs_the_actions_after_it() {
    let held = Held::new(&temp_dir("hold-text"));
    let words = ["type", "a\nb\n", "type", "", "type", "\u{1f}", "key", "tab"];
    assert_eq!(held.send(&words), "ok");
    let pressed: Vec<u32> = held
        .sent()
        .into_iter()
        .filter_map(|m| match m {
            Message::Key { down: true, keysym } => Some(keysym),
            _ => None,
        })
        .collect();
    let keysym = |c| ryn_vnc::keys::character(c).keysym;
    assert_eq!(
        pressed,
        [
            keysym('a'),
            0xff0d,
            keysym('b'),
            0xff0d,
            keysym('\u{1f}'),
            0xff09
        ]
    );
}

#[test]
fn a_read_capture_whose_binary_stops_before_the_end_fails() {
    let (address, _rx) = start(Setup::default());
    let mut client = connect(&address, PASSWORD).unwrap();
    let out = temp_dir("read-capture");
    let started = std::time::SystemTime::UNIX_EPOCH;
    let page = out.join("book-15.png");
    let _ = std::fs::remove_file(&page);
    let mut pages = |log: &str| {
        let guest = |_: &str| Ok(log.to_owned());
        ryn_vnc::read_capture::capture_pages(&guest, &mut client, &out, started, Duration::ZERO)
    };
    let log = "DISPLAY 4 3\nREADY 1 book@15 0 0 4 3\n";
    let error = pages(&format!("{log}thread 'main' panicked\n")).unwrap_err();
    assert!(error.to_string().contains("panicked"), "{error}");
    assert!(page.exists());
    pages(&format!("{log}DONE\n")).unwrap();
}

#[test]
fn a_capture_after_an_event_shows_the_new_screen() {
    let (address, _rx) = start(Setup::default());
    let mut client = connect(&address, PASSWORD).unwrap();
    assert_eq!(
        client.refresh().unwrap().image().get_pixel(0, 0).0,
        colour(0, 0, 0)
    );
    client.click(1).unwrap();
    assert_eq!(
        client.refresh().unwrap().image().get_pixel(0, 0).0,
        colour(0, 0, 2)
    );
}

#[test]
fn a_capture_of_a_screen_without_change_returns_after_the_quiet_time() {
    let (address, _rx) = start(Setup::default());
    let mut client = connect(&address, PASSWORD).unwrap();
    client.refresh().unwrap();
    let start = std::time::Instant::now();
    client.refresh().unwrap();
    let waited = start.elapsed();
    assert!(waited >= Duration::from_millis(100), "{waited:?}");
    assert!(waited < Duration::from_secs(2), "{waited:?}");
}

#[test]
fn the_monkey_sends_the_steps_of_its_seed_over_the_held_connection_and_logs_each() {
    use ryn_vnc::monkey::{self, Area, Options, Steps};

    let dir = temp_dir("monkey");
    let held = Held::new(&dir);
    let area = Area::parse("10,20,30,40").unwrap();
    let log = dir.join("monkey.log");
    let options = Options {
        seed: 77,
        round: 2,
        area,
        seconds: 60.0,
        limit: Some(6),
        skip: 3,
        vm: None,
    };
    assert_eq!(monkey::run(&held.socket, &log, &options).unwrap(), 3);
    let text = std::fs::read_to_string(&log).unwrap();
    let steps: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    let expected: Vec<String> = Steps::new(77, 2, area)
        .skip(3)
        .take(3)
        .map(|(words, _)| monkey::log_line(&words))
        .collect();
    assert_eq!(steps.len(), 3, "{text}");
    for (line, words) in steps.iter().zip(&expected) {
        let fields: Vec<&str> = line.splitn(5, '\t').collect();
        assert_eq!(fields[2], "2");
        assert_eq!(fields[4], words);
    }
    assert!(text.starts_with("# "), "{text}");
    assert!(text.trim_end().ends_with("end: 3 steps"), "{text}");
    for message in held.sent() {
        if let Message::Pointer { x, y, .. } = message {
            assert!(area.contains(x, y), "{x},{y}");
        }
    }
}
