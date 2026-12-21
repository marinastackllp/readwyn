//! `ryn-vnc read-capture`: the reader pages that the binary `read_capture` shows in the
//! tart guest (`tools/readwyn-vm read-capture`).
//!
//! The binary prints `READY n NAME x y width height` for each page and waits until
//! `/tmp/ryn-read-ack` holds `n`. The driver captures the screen over one VNC
//! connection, crops the window content to OUT/NAME.png (with "@" as "-"), and
//! acknowledges. Pages that OUT already has are acknowledged without a new capture.
//! The exit status is 1 if the VNC connection fails or the VM stops.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::guest;
use crate::rfb::Client;

pub fn run(vm: &str, server: &str, password: &str, out: &Path) -> i32 {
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
    match capture_pages(vm, &mut client, out) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("the VNC connection failed: {error}");
            1
        }
    }
}

/// Runs a command in the guest. Fails if the VM does not run.
fn guest(vm: &str, command: &str) -> io::Result<String> {
    let output = guest::exec(vm, command, Duration::from_secs(120))?;
    if !output.success
        && (output.stdout.contains("not running") || output.stderr.contains("not running"))
    {
        return Err(io::Error::other(format!("the VM {vm} stopped")));
    }
    Ok(output.stdout)
}

fn capture_pages(vm: &str, client: &mut Client, out: &Path) -> io::Result<()> {
    let mut done = 0u64;
    let mut display_width: Option<f64> = None;
    let mut idle = Instant::now();
    loop {
        let log = guest(vm, "cat /tmp/read-capture.log 2>/dev/null || true")?;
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
            if !path.exists() {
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
            guest(vm, &format!("echo {n} > /tmp/ryn-read-ack"))?;
            done = n;
            idle = Instant::now();
            continue;
        }
        if log.lines().any(|line| line.starts_with("DONE")) {
            return Ok(());
        }
        if idle.elapsed() > Duration::from_secs(900) {
            let start = log.len().saturating_sub(800);
            let start = (start..log.len())
                .find(|&i| log.is_char_boundary(i))
                .unwrap_or(log.len());
            eprintln!("the capture binary stopped:\n{}", &log[start..]);
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
