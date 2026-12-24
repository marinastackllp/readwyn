//! Each new VNC connection can stop the VM, so one connection captures every screen.
//! On Linux, the requests and the markers in the log are those of
//! `crates/ryn-ui/tests/capture_parts/serve.rs`.
//! After the exit status 1 or 2 the caller starts again for the pairs that are left.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use image::RgbImage;

use crate::guest::{self, Bounds};
use crate::rfb::Client;

/// After some hundred windows GNOME Shell fails ("Oh no! Something has gone wrong"), and every
/// later capture shows its failure screen.
const LINUX_SESSION_SCREENS: usize = 40;

/// The text caret and the mouse pointer can differ between two shots of one screen.
const STEADY_PIXELS: usize = 600;

const FRESH_LIMIT: Duration = Duration::from_secs(15);

const STOP_BINARY: &str = "pkill -x ryn-capture; \
     for i in $(seq 50); do pgrep -x ryn-capture >/dev/null || break; sleep 0.1; done; \
     pkill -9 -x ryn-capture; rm -f /tmp/capture.log; true";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shot {
    Stale,
    Moving,
    Ready,
}

pub(crate) fn differing_pixels(a: &RgbImage, b: &RgbImage) -> usize {
    if a.dimensions() != b.dimensions() {
        return usize::MAX;
    }
    a.pixels().zip(b.pixels()).filter(|(p, q)| p != q).count()
}

/// x11vnc runs with `-noxdamage` and can send a frame seconds late: a shot can still show the
/// screen before.
pub(crate) fn judge(before: &RgbImage, last: Option<&RgbImage>, shot: &RgbImage) -> Shot {
    if differing_pixels(before, shot) <= STEADY_PIXELS {
        Shot::Stale
    } else if last.is_none_or(|last| differing_pixels(last, shot) > STEADY_PIXELS) {
        Shot::Moving
    } else {
        Shot::Ready
    }
}

enum Stop {
    Exit(i32),
    Error(io::Error),
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Stop::Error(error)
    }
}

pub fn run(vm: &str, server: &str, password: &str, out: &Path, pairs: &[(String, String)]) -> i32 {
    let linux = std::env::var("RYN_CAPTURE_SYSTEM").as_deref() == Ok("linux");
    let mut client = match Client::connect(server, Some(password), Duration::from_secs(60))
        .and_then(|mut client| {
            // The first frame of a new VNC session can be black.
            client.refresh()?;
            Ok(client)
        }) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("no VNC connection: {error}");
            return 1;
        }
    };
    let result = capture_all(vm, &mut client, out, pairs, linux);
    let _ = guest::exec(vm, "pkill -x ryn-capture; true", Duration::from_secs(60));
    match result {
        Ok(()) => 0,
        Err(Stop::Exit(status)) => status,
        Err(Stop::Error(error)) => {
            eprintln!("the VNC connection failed: {error}");
            1
        }
    }
}

pub(crate) fn parked_pointer(width: u16, height: u16) -> (u16, u16) {
    (width.saturating_sub(1), height.saturating_sub(1))
}

fn guest(vm: &str, command: &str) -> io::Result<String> {
    Ok(guest::exec(vm, command, Duration::from_secs(60))?.stdout)
}

fn capture_all(
    vm: &str,
    client: &mut Client,
    out: &Path,
    pairs: &[(String, String)],
    linux: bool,
) -> Result<(), Stop> {
    if linux {
        capture_served(vm, client, out, pairs)
    } else {
        capture_each(vm, client, out, pairs)
    }
}

fn capture_each(
    vm: &str,
    client: &mut Client,
    out: &Path,
    pairs: &[(String, String)],
) -> Result<(), Stop> {
    let id = std::process::id();
    for (index, (theme, screen)) in pairs.iter().enumerate() {
        guest(vm, STOP_BINARY)?;
        start(vm, theme, screen, &format!("{id}-{index}"), false)?;
        let (display_width, bounds) = match wait_for_bounds(vm)? {
            Ok(found) => found,
            Err(message) => {
                eprintln!("{theme} {screen}: {message}");
                if let Some(reason) = binary_cannot_show(&message) {
                    eprintln!("{reason}");
                    return Err(Stop::Exit(3));
                }
                continue;
            }
        };
        std::thread::sleep(Duration::from_secs(1));
        let shown = client.refresh()?;
        if shown.is_black() {
            return Err(black_screen(theme, screen));
        }
        let crop = guest::crop(&shown.image(), display_width, bounds);
        let log = guest(vm, "cat /tmp/capture.log 2>/dev/null || true")?;
        let popover = log.lines().rev().find(|line| line.starts_with("POPOVER "));
        save(out, (theme, screen), &crop, popover)?;
    }
    Ok(())
}

fn capture_served(
    vm: &str,
    client: &mut Client,
    out: &Path,
    pairs: &[(String, String)],
) -> Result<(), Stop> {
    let id = std::process::id();
    let mut starts = 0usize;
    let mut next_start = || {
        starts += 1;
        start_command(
            &serve_arguments(),
            &format!("{id}-{starts}"),
            true,
            &setenv(),
        )
    };
    let mut running = false;
    let mut sound = false;
    for (index, (theme, screen)) in pairs.iter().enumerate() {
        let (x, y) = parked_pointer(client.screen().width(), client.screen().height());
        client.move_to(x, y)?;
        if index == LINUX_SESSION_SCREENS {
            eprintln!("a new session for the next screens");
            return Err(Stop::Exit(2));
        }
        if !std::mem::take(&mut sound) && !session_sound(vm)? {
            eprintln!("GNOME Shell does not run");
            return Err(Stop::Exit(1));
        }
        let n = index as u64 + 1;
        if running {
            let cleared = format!("CLEARED {n}");
            let log = guest_wait(
                vm,
                &format!(
                    "{}; {}",
                    write_control(&clear_request(n)),
                    wait_for_markers(std::slice::from_ref(&cleared))
                ),
            )?;
            running = log.lines().any(|line| line == cleared);
        }
        if !running {
            guest(vm, STOP_BINARY)?;
        }
        let before = client.refresh()?.image();
        if session_is_black(&before) {
            eprintln!("{theme} {screen}: the session shows a black screen without windows");
            return Err(Stop::Exit(1));
        }
        let wait = wait_for_markers(&[format!("READY {n}"), format!("RESTART {n}")]);
        let mut command = write_control(&show_request(n, theme, screen));
        if !running {
            command = format!("{command}; {}", next_start());
        }
        let mut log = guest_wait(vm, &format!("{command}; {wait}"))?;
        if outcome(&log, n) == Outcome::Restart {
            guest(vm, STOP_BINARY)?;
            log = guest_wait(vm, &format!("{}; {wait}", next_start()))?;
        }
        let (display_width, bounds, popover) = match outcome(&log, n) {
            Outcome::Ready {
                display_width,
                bounds,
                popover,
            } => (display_width, bounds, popover),
            Outcome::Restart => {
                eprintln!("{theme} {screen}: a new process asked for a new process");
                running = false;
                continue;
            }
            Outcome::NotReady(message) => {
                eprintln!("{theme} {screen}: the capture binary did not get ready:\n{message}");
                if let Some(reason) = binary_cannot_show(&message) {
                    eprintln!("{reason}");
                    return Err(Stop::Exit(3));
                }
                running = false;
                continue;
            }
        };
        running = true;
        let found = fresh_shot((theme, screen), client, &before, display_width, bounds)?;
        let Some(crop) = found else {
            eprintln!(
                "{theme} {screen}: after {} s the screen still shows the frame from before the screen",
                FRESH_LIMIT.as_secs()
            );
            continue;
        };
        if !session_sound(vm)? {
            eprintln!("{theme} {screen}: GNOME failed during the capture");
            return Err(Stop::Exit(1));
        }
        sound = true;
        save(out, (theme, screen), &crop, popover.as_deref())?;
    }
    Ok(())
}

fn save(
    out: &Path,
    (theme, screen): (&str, &str),
    crop: &RgbImage,
    popover: Option<&str>,
) -> Result<(), Stop> {
    let path = out.join(format!("{theme}-{screen}.png"));
    if crate::framebuffer::shows_no_window(crop) {
        eprintln!("{theme} {screen}: the bounds of the window are black");
        return Err(Stop::Exit(1));
    }
    crate::framebuffer::save_png(crop, &path)?;
    if let Some(line) = popover {
        std::fs::write(
            out.join(format!("{theme}-{screen}.txt")),
            format!("{line}\n"),
        )?;
    }
    println!("{}", path.display());
    Ok(())
}

fn black_screen(theme: &str, screen: &str) -> Stop {
    eprintln!("{theme} {screen}: the VNC server sends a black screen");
    Stop::Exit(1)
}

fn fresh_shot(
    (theme, screen): (&str, &str),
    client: &mut Client,
    before: &RgbImage,
    display_width: f64,
    bounds: Bounds,
) -> Result<Option<RgbImage>, Stop> {
    let started = Instant::now();
    let old = guest::crop(before, display_width, bounds);
    let mut last: Option<RgbImage> = None;
    loop {
        let shown = client.refresh()?;
        if shown.is_black() {
            return Err(black_screen(theme, screen));
        }
        let crop = guest::crop(&shown.image(), display_width, bounds);
        let verdict = judge(&old, last.as_ref(), &crop);
        if verdict == Shot::Ready {
            return Ok(Some(crop));
        }
        if started.elapsed() >= FRESH_LIMIT {
            return Ok((verdict == Shot::Moving).then_some(crop));
        }
        last = Some(crop);
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// `gnome-session-f` is gnome-session-failed, the failure screen: its process name is cut to 15
/// characters.
const SESSION_SOUND: &str = "pgrep -x gnome-shell >/dev/null && \
     ! pgrep -x gnome-session-f >/dev/null && echo sound; true";

fn session_is_sound(stdout: &str) -> bool {
    stdout.trim() == "sound"
}

fn session_is_black(frame: &RgbImage) -> bool {
    crate::framebuffer::shows_no_window(frame)
}

fn session_sound(vm: &str) -> io::Result<bool> {
    Ok(session_is_sound(&guest(vm, SESSION_SOUND)?))
}

fn wait_for_bounds(vm: &str) -> io::Result<Result<(f64, Bounds), String>> {
    let mut log = String::new();
    for _ in 0..60 {
        std::thread::sleep(Duration::from_secs(1));
        log = guest(vm, "cat /tmp/capture.log 2>/dev/null || true")?;
        let content = guest::last_numbers(&log, "CONTENT ");
        let display = guest::last_numbers(&log, "DISPLAY ");
        if let (Some(c), Some(d)) = (content, display)
            && c.len() >= 4
            && !d.is_empty()
        {
            return Ok(Ok((d[0], (c[0], c[1], c[2], c[3]))));
        }
        if binary_cannot_show(&log).is_some() {
            break;
        }
    }
    Ok(Err(format!(
        "the capture binary did not get ready:\n{}",
        tail(&log)
    )))
}

fn tail(log: &str) -> String {
    let start = log.len().saturating_sub(400);
    let start = (start..log.len())
        .find(|&i| log.is_char_boundary(i))
        .unwrap_or(log.len());
    log[start..].to_string()
}

const CONTROL: &str = "/tmp/capture.next";

fn serve_arguments() -> String {
    format!("--serve {CONTROL}")
}

fn show_request(n: u64, theme: &str, screen: &str) -> String {
    format!("show {n} {theme} {screen}")
}

fn clear_request(n: u64) -> String {
    format!("clear {n}")
}

/// The binary reads the file each 100 ms: with a rename it never reads half a line.
fn write_control(request: &str) -> String {
    format!("printf '%s\\n' '{request}' >{CONTROL}.new && mv -f {CONTROL}.new {CONTROL}")
}

fn wait_for_markers(markers: &[String]) -> String {
    let patterns: String = markers.iter().map(|m| format!("-e '{m}' ")).collect();
    format!(
        "for i in $(seq 600); do \
         grep -qxF {patterns}/tmp/capture.log 2>/dev/null && break; \
         [ $i -gt 20 ] && ! pgrep -x ryn-capture >/dev/null && break; \
         sleep 0.1; done; cat /tmp/capture.log 2>/dev/null; true"
    )
}

fn guest_wait(vm: &str, command: &str) -> io::Result<String> {
    Ok(guest::exec(vm, command, Duration::from_secs(120))?.stdout)
}

#[derive(Debug, PartialEq)]
pub(crate) enum Outcome {
    Ready {
        display_width: f64,
        bounds: Bounds,
        popover: Option<String>,
    },
    Restart,
    NotReady(String),
}

pub(crate) fn outcome(log: &str, n: u64) -> Outcome {
    let lines: Vec<&str> = log.lines().collect();
    if lines.iter().any(|line| *line == format!("RESTART {n}")) {
        return Outcome::Restart;
    }
    let head = format!("SHOW {n} ");
    let Some(at) = lines.iter().rposition(|line| line.starts_with(&head)) else {
        return Outcome::NotReady(tail(log));
    };
    let rest = &lines[at + 1..];
    let ready = format!("READY {n}");
    let Some(end) = rest.iter().position(|line| *line == ready) else {
        return Outcome::NotReady(tail(&rest.join("\n")));
    };
    let section = rest[..end].join("\n");
    let content = guest::last_numbers(&section, "CONTENT ");
    let display = guest::last_numbers(&section, "DISPLAY ");
    match (content, display) {
        (Some(c), Some(d)) if c.len() >= 4 && !d.is_empty() => Outcome::Ready {
            display_width: d[0],
            bounds: (c[0], c[1], c[2], c[3]),
            popover: section
                .lines()
                .rev()
                .find(|line| line.starts_with("POPOVER "))
                .map(str::to_owned),
        },
        _ => Outcome::NotReady(format!("no bounds:\n{}", tail(&section))),
    }
}

/// The text comes from the panic in `crates/ryn-ui/tests/capture/set_up.rs`. Other failures can go
/// away with a new session.
pub(crate) fn binary_cannot_show(log: &str) -> Option<String> {
    let line = log
        .lines()
        .find(|line| line.trim_start().starts_with("unknown screen "))?;
    Some(format!(
        "the capture binary says \"{}\": it is older than the tree. Run build (or install) first, then capture again.",
        line.trim()
    ))
}

fn start(vm: &str, theme: &str, screen: &str, unit: &str, linux: bool) -> io::Result<()> {
    guest(
        vm,
        &start_command(&format!("{theme} {screen}"), unit, linux, &setenv()),
    )?;
    Ok(())
}

fn setenv() -> Vec<String> {
    extra_env(std::env::var("RYN_CAPTURE_SETENV").ok().as_deref())
}

fn extra_env(text: Option<&str>) -> Vec<String> {
    text.unwrap_or_default()
        .split_whitespace()
        .filter(|word| word.contains('='))
        .map(str::to_owned)
        .collect()
}

fn start_command(arguments: &str, unit: &str, linux: bool, extra: &[String]) -> String {
    if linux {
        let setenv: String = extra.iter().map(|v| format!("--setenv={v} ")).collect();
        format!(
            "export XDG_RUNTIME_DIR=/run/user/$(id -u); \
             systemd-run --user --unit=ryn-capture-{unit} --collect \
             --setenv=RYN_CAPTURE=1 {setenv}\
             --setenv=RYN_COMIC_PAGES=/tmp/comic-pages \
             bash -c '/tmp/ryn-capture {arguments} >/tmp/capture.log 2>&1'"
        )
    } else {
        let setenv: String = extra.iter().map(|v| format!("{v} ")).collect();
        format!(
            "launchctl asuser $(id -u admin) env RYN_CAPTURE=1 {setenv}\
             /tmp/ryn-capture {arguments} >/tmp/capture.log 2>&1 &"
        )
    }
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
