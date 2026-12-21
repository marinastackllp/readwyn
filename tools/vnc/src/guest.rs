//! Commands in a tart guest (`tart exec VM bash -lc COMMAND`), and the crop of a capture
//! to the window content that a capture binary in the guest reports.

use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use image::RgbImage;
use image::imageops::{self, FilterType};

pub struct Output {
    pub success: bool,
    /// The standard output, without carriage returns.
    pub stdout: String,
    pub stderr: String,
}

/// The words of the program that runs `command` in the guest: `tart exec VM bash -lc
/// COMMAND`. A prefix (the words of `RYN_VNC_EXEC`, split at white space) takes the place
/// of `tart exec VM`, for a guest that another program reaches, for example `incus exec
/// REMOTE:VM --user 1000 --group 1000 --` for the VM of the build server
/// (docs/platforms/vm-linux.md, "The VM on the build server").
pub fn guest_command(vm: &str, prefix: Option<&str>, command: &str) -> Vec<String> {
    let mut words: Vec<String> = prefix
        .map(|p| p.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default();
    if words.is_empty() {
        words = vec!["tart".into(), "exec".into(), vm.into()];
    }
    words.extend(["bash".into(), "-lc".into(), command.into()]);
    words
}

/// Runs a shell command in the guest. Fails if it takes longer than `timeout`.
pub fn exec(vm: &str, command: &str, timeout: Duration) -> io::Result<Output> {
    let prefix = std::env::var("RYN_VNC_EXEC").ok();
    let words = guest_command(vm, prefix.as_deref(), command);
    let mut child = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let out = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.read_to_string(&mut text);
        text
    });
    let err = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "`{command}` in {vm} took longer than {} s",
                    timeout.as_secs()
                ),
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    Ok(Output {
        success: status.success(),
        stdout: out.join().unwrap_or_default().replace('\r', ""),
        stderr: err.join().unwrap_or_default(),
    })
}

/// Bounds in points of the guest screen: x, y, width, height.
pub type Bounds = (f64, f64, f64, f64);

/// The last line of `log` that starts with `prefix`, as numbers after the prefix.
pub fn last_numbers(log: &str, prefix: &str) -> Option<Vec<f64>> {
    let line = log.lines().rev().find(|line| line.starts_with(prefix))?;
    line[prefix.len()..]
        .split_whitespace()
        .map(|v| v.parse().ok())
        .collect()
}

/// Crops the bounds out of a screen capture and scales them to their size in points.
/// The screen is `display_width` points wide; the capture can have more pixels (a
/// Retina mode).
pub fn crop(screen: &RgbImage, display_width: f64, bounds: Bounds) -> RgbImage {
    let (x, y, w, h) = bounds;
    let scale = f64::from(screen.width()) / display_width;
    let edge =
        |v: f64, limit: u32| (v * scale).round_ties_even().clamp(0.0, f64::from(limit)) as u32;
    let (x0, y0) = (edge(x, screen.width()), edge(y, screen.height()));
    let (x1, y1) = (edge(x + w, screen.width()), edge(y + h, screen.height()));
    let part =
        imageops::crop_imm(screen, x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)).to_image();
    let (width, height) = (w.round_ties_even() as u32, h.round_ties_even() as u32);
    if part.dimensions() == (width, height) {
        part
    } else {
        imageops::resize(&part, width, height, FilterType::CatmullRom)
    }
}

#[cfg(test)]
#[path = "guest_tests.rs"]
mod tests;
