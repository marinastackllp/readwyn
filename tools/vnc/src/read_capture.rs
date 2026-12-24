//! The binary `read_capture` prints `READY n NAME x y width height` for each page and waits until
//! `/tmp/ryn-read-ack` holds `n`.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use crate::guest;
use crate::rfb::Client;

const IDLE_LIMIT: Duration = Duration::from_secs(900);

pub fn run(vm: &str, server: &str, password: &str, out: &Path, started: &Path) -> i32 {
    let started = match modified(started) {
        Ok(started) => started,
        Err(error) => {
            eprintln!("{}: {error}", started.display());
            return 1;
        }
    };
    let mut client = match Client::connect(server, Some(password), Duration::from_secs(60))
        .and_then(|mut client| {
            client.refresh()?;
            Ok(client)
        }) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("no VNC connection: {error}");
            return 1;
        }
    };
    let guest = |command: &str| guest(vm, command);
    match capture_pages(&guest, &mut client, out, started, IDLE_LIMIT) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("ryn-vnc: read-capture: {error}");
            1
        }
    }
}

fn modified(path: &Path) -> io::Result<SystemTime> {
    std::fs::metadata(path)?.modified()
}

fn guest(vm: &str, command: &str) -> io::Result<String> {
    let output = guest::exec(vm, command, Duration::from_secs(120))?;
    if !output.success
        && (output.stdout.contains("not running") || output.stderr.contains("not running"))
    {
        return Err(io::Error::other(format!("the VM {vm} stopped")));
    }
    Ok(output.stdout)
}

pub fn capture_pages(
    guest: &dyn Fn(&str) -> io::Result<String>,
    client: &mut Client,
    out: &Path,
    started: SystemTime,
    idle_limit: Duration,
) -> io::Result<()> {
    let mut done = 0u64;
    let mut display_width: Option<f64> = None;
    let mut idle = Instant::now();
    loop {
        let log = guest("cat /tmp/read-capture.log 2>/dev/null || true")?;
        if let Some(d) = guest::last_numbers(&log, "DISPLAY ")
            && let Some(&width) = d.first()
        {
            display_width = Some(width);
        }
        let pending = log
            .lines()
            .filter_map(|line| line.strip_prefix("READY "))
            .map(|rest| rest.split_whitespace().collect::<Vec<_>>())
            .filter(|r| r.len() >= 6)
            .filter_map(|r| {
                let n: u64 = r[0].parse().ok()?;
                let numbers: Vec<f64> = r[2..6]
                    .iter()
                    .map(|v| v.parse().ok())
                    .collect::<Option<_>>()?;
                Some((n, r[1].to_string(), numbers))
            })
            .find(|(n, _, _)| *n > done);
        if let Some((n, name, b)) = pending {
            let path = out.join(format!("{}.png", name.replace('@', "-")));
            if modified(&path).map_or(true, |written| written <= started) {
                std::thread::sleep(Duration::from_millis(500));
                let shown = client.refresh()?;
                if shown.is_black() {
                    return Err(io::Error::other("the VNC server sends a black screen"));
                }
                let image = shown.image();
                let width = display_width.unwrap_or(f64::from(image.width()));
                let part = guest::crop(&image, width, (b[0], b[1], b[2], b[3]));
                crate::framebuffer::save_png(&part, &path)?;
                println!("{}", path.display());
            }
            guest(&format!("echo {n} > /tmp/ryn-read-ack"))?;
            done = n;
            idle = Instant::now();
            continue;
        }
        if log.lines().any(|line| line.starts_with("DONE")) {
            return Ok(());
        }
        if idle.elapsed() > idle_limit {
            let start = log.len().saturating_sub(800);
            let start = (start..log.len())
                .find(|&i| log.is_char_boundary(i))
                .unwrap_or(log.len());
            return Err(io::Error::other(format!(
                "the capture binary stopped:\n{}",
                &log[start..]
            )));
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
