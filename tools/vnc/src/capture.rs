//! `ryn-vnc capture`: the screens of the capture binary in a tart guest, over one VNC
//! connection.
//!
//! `tools/readwyn-vm capture` and `tools/readwyn-linux capture` run it. Each new VNC
//! connection can stop the VM, so the driver connects once and captures every screen
//! through that connection. It crops the window content of each THEME:SCREEN pair to
//! OUT/<theme>-<screen>.png.
//!
//! On macOS it starts `/tmp/ryn-capture THEME SCREEN` in the guest for each pair, waits
//! until the binary prints the bounds of the window content, and captures the screen.
//!
//! On Linux one process of the binary shows many screens: `/tmp/ryn-capture --serve
//! /tmp/capture.next` (`crates/ryn-ui/tests/capture_parts/serve.rs`). For each pair the
//! driver writes `clear N` into the control file and waits for `CLEARED N` in the log of
//! the binary, takes the frame without the windows, writes `show N THEME SCREEN`, and
//! waits for `READY N`. It reads only the lines between `SHOW N` and `READY N`, so the
//! bounds of the screen before never count (`outcome`). If the binary prints `RESTART N`
//! (a screen that needs a process of its own), or ends, the driver starts a new process.
//! Then it takes shots until one differs from the frame without the windows and the next
//! shot, 1 s later, shows the same (`judge`): x11vnc runs with `-noxdamage` and can send a
//! frame seconds late. A screen that still shows the old frame after `FRESH_LIMIT` is left
//! for the next attempt.
//!
//! The exit status is 1 if the VNC connection fails; the caller then starts the VM
//! again and runs the driver for the pairs that are left. On Linux it is 2 after 40
//! screens: the caller starts a new session of GNOME for the next ones.
//!
//! With RYN_CAPTURE_SYSTEM=linux the binary starts as a unit of the systemd user
//! manager, in the X11 session of the guest user (`docs/platforms/vm-linux.md`, "Wayland and the
//! captures").
//!
//! Each start sets RYN_CAPTURE=1. Without it the binary exits at once with status 0, and
//! no screen shows.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use image::RgbImage;

use crate::guest::{self, Bounds};
use crate::rfb::Client;

/// The screens of one session of GNOME on Linux (see `run`). Each window of a capture leaves
/// a notification in GNOME Shell, and after some hundred windows the shell fails ("Oh no!
/// Something has gone wrong"): every later capture then shows the failure screen.
const LINUX_SESSION_SCREENS: usize = 40;

/// The pixels in which two shots of one screen can differ: the text caret and the mouse
/// pointer. A shot that differs from the frame before the start by no more shows that
/// frame still.
const STEADY_PIXELS: usize = 600;

/// How long the driver takes shots on Linux until one shows the new window and stays.
const FRESH_LIMIT: Duration = Duration::from_secs(15);

/// The command of the guest that ends the binary of the screen before and waits until
/// its process is gone, so that its window cannot be in the next shot. `pkill` only
/// sends the signal.
const STOP_BINARY: &str = "pkill -x ryn-capture; \
     for i in $(seq 50); do pgrep -x ryn-capture >/dev/null || break; sleep 0.1; done; \
     pkill -9 -x ryn-capture; rm -f /tmp/capture.log; true";

/// What a shot on Linux shows, against the frame from before the start of the binary and
/// the shot before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shot {
    /// The shot still shows the frame from before the start: the desktop, or the window
    /// of the screen before.
    Stale,
    /// The shot differs from the shot before it: the screen still changes, or it is the
    /// first shot.
    Moving,
    /// The new window, the same as in the shot before it.
    Ready,
}

/// The number of pixels in which `a` and `b` differ; every pixel if their sizes differ.
pub(crate) fn differing_pixels(a: &RgbImage, b: &RgbImage) -> usize {
    if a.dimensions() != b.dimensions() {
        return usize::MAX;
    }
    a.pixels().zip(b.pixels()).filter(|(p, q)| p != q).count()
}

/// Judges the crop `shot` against the crop of the frame from before the start (`before`)
/// and the crop of the shot before it (`last`).
///
/// On 2026-12-02 x11vnc of the desktop VM sent frames seconds late: the capture of a
/// screen showed the desktop (`edit-fetched`, `health-missing-none`), or, to the pixel,
/// the screen before it (`health-fix-case` showed `health-edit-details`,
/// `library-sort-author` showed `library-on-device`, `stats-all-kobo` showed
/// `stats-all`). The binary had printed its bounds after its screen was ready. x11vnc
/// runs with `-noxdamage` and finds a change only by its polls of the screen.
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
    /// Exit status 1, 2, or 3.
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

/// The place of the pointer during the captures on Linux: the last pixel of the screen.
/// The window of a screen is in the middle of the screen, and the place is the same in each
/// session, so two captures of a screen do not differ by the pointer.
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

/// macOS: one process of the binary for each screen.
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

/// Linux: one process of the binary shows many screens (`capture --serve`, see the
/// module comment).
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
    // True right after the check of the session at the end of the screen before.
    let mut sound = false;
    for (index, (theme, screen)) in pairs.iter().enumerate() {
        // The pointer waits outside the window, so that no capture shows it or a hover.
        let (x, y) = parked_pointer(client.screen().width(), client.screen().height());
        client.move_to(x, y)?;
        if index == LINUX_SESSION_SCREENS {
            // A new session before GNOME Shell wears out: each start of the binary left a
            // notification in it, and after some hundred starts the shell failed ("Oh no!
            // Something has gone wrong"). One process now shows many screens, and the
            // session still ends after 40 screens.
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
        // The frame without the windows of the screen before: a shot that still shows it
        // is stale (`judge`).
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
            // The screen needs a new process; the new process reads the same request.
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
            // The next attempt captures the screen again.
            eprintln!(
                "{theme} {screen}: after {} s the screen still shows the frame from before the screen",
                FRESH_LIMIT.as_secs()
            );
            continue;
        };
        if !session_sound(vm)? {
            // The session failed while the screen showed: the image holds the failure
            // screen of GNOME, not the app.
            eprintln!("{theme} {screen}: GNOME failed during the capture");
            return Err(Stop::Exit(1));
        }
        sound = true;
        save(out, (theme, screen), &crop, popover.as_deref())?;
    }
    Ok(())
}

/// Saves the crop as OUT/<theme>-<screen>.png, and the POPOVER line of the binary as
/// OUT/<theme>-<screen>.txt.
fn save(
    out: &Path,
    (theme, screen): (&str, &str),
    crop: &RgbImage,
    popover: Option<&str>,
) -> Result<(), Stop> {
    let path = out.join(format!("{theme}-{screen}.png"));
    if crate::framebuffer::shows_no_window(crop) {
        // The bounds of the window are black but for the pointer: the session shows no
        // frame of the window. The caller starts again, as for a black screen.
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

/// A black screen is never the app: the server shows no frame of the guest. The caller
/// starts again (on Linux with a new session of GNOME).
fn black_screen(theme: &str, screen: &str) -> Stop {
    eprintln!("{theme} {screen}: the VNC server sends a black screen");
    Stop::Exit(1)
}

/// The crop of the window on Linux, once a shot shows the new window and the next shot,
/// 1 s later, shows the same (`judge`). After `FRESH_LIMIT`, a screen that still changes
/// gives its last shot, and a shot that still shows the frame from before the start
/// gives None.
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

/// The command of the guest that prints `sound` while GNOME Shell runs and GNOME shows no
/// failure screen. The failure screen ("Oh no! Something has gone wrong") is the program
/// gnome-session-failed; its process name is cut to 15 characters.
const SESSION_SOUND: &str = "pgrep -x gnome-shell >/dev/null && \
     ! pgrep -x gnome-session-f >/dev/null && echo sound; true";

fn session_is_sound(stdout: &str) -> bool {
    stdout.trim() == "sound"
}

/// True if the frame without windows is black but for the pointer: the session shows
/// nothing, and no window that the binary opens shows (`docs/platforms/vm-linux.md`, "Black captures
/// of the desktop VM"). The caller starts a new session.
fn session_is_black(frame: &RgbImage) -> bool {
    crate::framebuffer::shows_no_window(frame)
}

fn session_sound(vm: &str) -> io::Result<bool> {
    Ok(session_is_sound(&guest(vm, SESSION_SOUND)?))
}

/// The display width and the window content bounds, once the screen is ready. The
/// inner error says that the binary did not get ready.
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
        // A binary that does not know the screen ends at once: waiting longer shows nothing.
        if binary_cannot_show(&log).is_some() {
            break;
        }
    }
    Ok(Err(format!(
        "the capture binary did not get ready:\n{}",
        tail(&log)
    )))
}

/// The last 400 bytes of `log`, from a character boundary.
fn tail(log: &str) -> String {
    let start = log.len().saturating_sub(400);
    let start = (start..log.len())
        .find(|&i| log.is_char_boundary(i))
        .unwrap_or(log.len());
    log[start..].to_string()
}

/// The control file of `capture --serve` in the guest.
const CONTROL: &str = "/tmp/capture.next";

/// The arguments of the binary that shows many screens.
fn serve_arguments() -> String {
    format!("--serve {CONTROL}")
}

fn show_request(n: u64, theme: &str, screen: &str) -> String {
    format!("show {n} {theme} {screen}")
}

fn clear_request(n: u64) -> String {
    format!("clear {n}")
}

/// The command of the guest that replaces the control file with `request`. The binary
/// reads the file each 100 ms; a rename gives it the old request or the new one, never
/// half a line.
fn write_control(request: &str) -> String {
    format!("printf '%s\\n' '{request}' >{CONTROL}.new && mv -f {CONTROL}.new {CONTROL}")
}

/// The command of the guest that waits until the log has one of `markers` as a whole
/// line, at most about 60 s, and then prints the log. It stops early when no binary runs
/// 2 s after its start: a binary that panics prints no marker.
fn wait_for_markers(markers: &[String]) -> String {
    let patterns: String = markers.iter().map(|m| format!("-e '{m}' ")).collect();
    format!(
        "for i in $(seq 600); do \
         grep -qxF {patterns}/tmp/capture.log 2>/dev/null && break; \
         [ $i -gt 20 ] && ! pgrep -x ryn-capture >/dev/null && break; \
         sleep 0.1; done; cat /tmp/capture.log 2>/dev/null; true"
    )
}

/// Runs a guest command that waits (`wait_for_markers`).
fn guest_wait(vm: &str, command: &str) -> io::Result<String> {
    Ok(guest::exec(vm, command, Duration::from_secs(120))?.stdout)
}

/// What the log of `capture --serve` says of request `n`.
#[derive(Debug, PartialEq)]
pub(crate) enum Outcome {
    /// The binary printed `READY n`: the display width, the bounds of the last `CONTENT`
    /// line of the screen, and its last `POPOVER` line.
    Ready {
        display_width: f64,
        bounds: Bounds,
        popover: Option<String>,
    },
    /// The binary ended before the screen: a new process shows it.
    Restart,
    /// No `READY n`: the binary failed or still waits. The text is the end of the lines of
    /// the screen.
    NotReady(String),
}

/// Reads the lines of request `n` in `log`: the lines between `SHOW n` and `READY n`. The
/// lines of another screen never count.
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

/// The reason to stop every attempt, if the log of the binary says that it does not know
/// the screen (`panic!("unknown screen …")` of `crates/ryn-ui/tests/capture/set_up.rs`). A
/// binary of an older tree does not know a new screen, and a new attempt starts the
/// same binary. Other failures can go away with a new session, so they are no stop.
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

/// The variables of `RYN_CAPTURE_SETENV`.
fn setenv() -> Vec<String> {
    extra_env(std::env::var("RYN_CAPTURE_SETENV").ok().as_deref())
}

/// The variables of `RYN_CAPTURE_SETENV` (`NAME=VALUE` words, split at white space) for
/// the binary on Linux, for example the system language of `tools/readwyn-linux box
/// capture --language` (docs/platforms/vm-linux.md, "The VM on the build server").
fn extra_env(text: Option<&str>) -> Vec<String> {
    text.unwrap_or_default()
        .split_whitespace()
        .filter(|word| word.contains('='))
        .map(str::to_owned)
        .collect()
}

/// The command of the guest that starts the binary with `arguments`: `THEME SCREEN` for one
/// screen, or `serve_arguments` on Linux.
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
        format!(
            "launchctl asuser $(id -u admin) env RYN_CAPTURE=1 \
             /tmp/ryn-capture {arguments} >/tmp/capture.log 2>&1 &"
        )
    }
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
