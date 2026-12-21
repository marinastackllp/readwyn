//! `ryn-win-session`: runs in the desktop session of a Windows VM
//! (docs/platforms/vm-windows.md). `tools/readwyn-windows` starts it there with `run`.
//!
//! ```text
//! ryn-win-session shot PATH [X Y WIDTH HEIGHT]   the screen, or a part of it, as a PNG
//! ryn-win-session do ACTION...                   mouse and keyboard actions (`actions`)
//! ryn-win-session capture BIN OUT THEME:SCREEN... the captures of the screens of the app
//! ryn-win-session uia [TITLE]                    the UI Automation tree of a window (`uia`)
//! ```
//!
//! `capture` starts BIN (the test binary `capture` of `ryn-ui`) for each screen with
//! `RYN_CAPTURE=1`, waits for its last `CONTENT x y width height` line, and writes the
//! content of the window to `OUT/<theme>-<screen>.png`, as `ryn-vnc capture` does. A
//! window whose bottom is past the bottom of the screen or under the taskbar moves up
//! into the work area first (`place`).
//!
//! `uia` prints the tree of the first visible window whose title contains TITLE (default
//! `Readwyn`), as a screen reader sees it: one element of the control view per line.

// The actions and the PNG writer run on Windows only; their tests run everywhere.
#[cfg_attr(not(windows), allow(dead_code))]
mod actions;
// The place of a window of a capture; its tests run everywhere.
#[cfg_attr(not(windows), allow(dead_code))]
mod place;
// The words of the UI Automation dump; their tests run everywhere.
#[cfg_attr(not(windows), allow(dead_code))]
mod uia;
#[cfg(windows)]
mod uia_win;
#[cfg(windows)]
mod win;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = run(&args);
    if let Err(error) = result {
        eprintln!("ryn-win-session: {error}");
        std::process::exit(1);
    }
}

/// Writes RGBA pixels to a PNG file.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn run(_: &[String]) -> Result<(), String> {
    Err("ryn-win-session runs in the desktop session of a Windows VM".into())
}

#[cfg(windows)]
fn run(args: &[String]) -> Result<(), String> {
    use std::path::PathBuf;
    win::physical_pixels();
    match args.split_first().map(|(c, r)| (c.as_str(), r)) {
        Some(("shot", [path])) => win::shot(Path::new(path), None),
        Some(("shot", [path, x, y, w, h])) => {
            let n = |t: &String| t.parse::<i32>().map_err(|_| format!("not a number: {t}"));
            win::shot(Path::new(path), Some((n(x)?, n(y)?, n(w)?, n(h)?)))
        }
        Some(("do", words)) => {
            for action in actions::parse(words)? {
                win::run(&action)?;
            }
            Ok(())
        }
        Some(("capture", [bin, out, pairs @ ..])) if !pairs.is_empty() => {
            capture(Path::new(bin), &PathBuf::from(out), pairs)
        }
        Some(("uia", words)) => uia_win::dump(&uia::parse(words)?),
        _ => Err("usage: ryn-win-session shot PATH [X Y W H] | do ACTION... | capture BIN OUT THEME:SCREEN... | uia [TITLE]".into()),
    }
}

/// The captures of the screens `pairs` (`dark:library`).
#[cfg(windows)]
fn capture(bin: &Path, out: &Path, pairs: &[String]) -> Result<(), String> {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut failed = 0;
    for pair in pairs {
        let Some((theme, screen)) = pair.split_once(':') else {
            return Err(format!("not THEME:SCREEN: {pair}"));
        };
        let mut child = Command::new(bin)
            .args([theme, screen])
            .env("RYN_CAPTURE", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {e}", bin.display()))?;
        let log = Arc::new(Mutex::new(String::new()));
        if let Some(stdout) = child.stdout.take() {
            let log = log.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if let Ok(mut log) = log.lock() {
                        log.push_str(&line);
                        log.push('\n');
                    }
                }
            });
        }
        let text = || log.lock().map(|l| l.clone()).unwrap_or_default();
        let start = Instant::now();
        let mut bounds = None;
        while start.elapsed() < Duration::from_secs(90) {
            std::thread::sleep(Duration::from_millis(500));
            if let Some(found) = actions::content_bounds(&text()) {
                bounds = Some(found);
                break;
            }
        }
        // A Settings or About window prints its bounds after the library window; the
        // window can also move once after it maps. The last bounds count.
        std::thread::sleep(Duration::from_secs(3));
        let bounds = actions::content_bounds(&text()).or(bounds);
        let path = out.join(format!("{theme}-{screen}.png"));
        // A window that grew past the bottom of the screen, or under the taskbar, moves
        // up first: the capture shows the whole window (`place`).
        let bounds = bounds.map(|b| {
            let b = scaled(b, &text());
            match win::fit_in_work_area(child.id(), b) {
                Ok(moved) => {
                    if moved != b {
                        std::thread::sleep(Duration::from_secs(1));
                    }
                    moved
                }
                Err(e) => {
                    eprintln!("{theme} {screen}: {e}");
                    b
                }
            }
        });
        match bounds {
            Some(b) => match win::shot(&path, Some(b)) {
                Ok(()) => println!("{}", path.display()),
                Err(e) => {
                    eprintln!("{theme} {screen}: {e}");
                    failed += 1;
                }
            },
            None => {
                // A binary that Windows did not start ends at once: its status tells why
                // (0xC0000135 a DLL not found, 0xC0000139 an entry point not found).
                let ended = match child.try_wait() {
                    Ok(Some(status)) => format!(", ended with {:#X}", status.code().unwrap_or(0)),
                    _ => String::new(),
                };
                eprintln!("{theme} {screen}: no CONTENT line in 90 s{ended}");
                failed += 1;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    if failed > 0 {
        Err(format!("{failed} of {} captures failed", pairs.len()))
    } else {
        Ok(())
    }
}

/// The bounds in screen pixels: GPUI gives the bounds in points; the line `DISPLAY width`
/// gives the width of the display in points.
#[cfg(windows)]
fn scaled(b: (i32, i32, i32, i32), log: &str) -> (i32, i32, i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN};
    let display = log.lines().rev().find_map(|l| {
        l.trim()
            .strip_prefix("DISPLAY ")?
            .split_whitespace()
            .next()?
            .parse::<f64>()
            .ok()
    });
    // SAFETY: no preconditions.
    let pixels = f64::from(unsafe { GetSystemMetrics(SM_CXSCREEN) });
    let scale = display.filter(|d| *d > 0.0).map_or(1.0, |d| pixels / d);
    let s = |v: i32| (f64::from(v) * scale).round() as i32;
    (s(b.0), s(b.1), s(b.2), s(b.3))
}
