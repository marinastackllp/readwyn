use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const WIDTHS: [i64; 3] = [320, 375, 1440];
pub const SCHEMES: [&str; 2] = ["light", "dark"];
/// Chrome repeats a screenshot from the top after 16,384 px.
const PART: i64 = 8000;

const PROBE: &str = r#"(async () => {
  await document.fonts.ready;
  const imgs = [...document.images];
  for (const img of imgs) { img.loading = "eager"; }
  await Promise.all(imgs.map((img) => img.complete ? null : new Promise((r) => { img.onload = img.onerror = r; })));
  const w = document.documentElement.clientWidth;
  const missing = imgs.filter((img) => !img.complete || img.naturalWidth === 0).map((img) => img.currentSrc || img.src);
  const wide = [...document.querySelectorAll("body *")].filter((el) => {
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.right <= w + 0.5) return false;
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (s.overflowX !== "visible" && p.getBoundingClientRect().right <= w + 0.5) return false;
    }
    return true;
  }).slice(0, 5).map((el) => el.tagName.toLowerCase() + (el.className && typeof el.className === "string" ? "." + el.className.split(" ").join(".") : "") + " " + Math.round(el.getBoundingClientRect().right));
  return JSON.stringify({ loaded: location.protocol.startsWith("http") && document.styleSheets.length > 0, scrollWidth: document.documentElement.scrollWidth, width: w, height: document.documentElement.scrollHeight, missing, wide, images: imgs.length, scheme: matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light" });
})()"#;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub loaded: bool,
    pub scroll_width: i64,
    pub width: i64,
    pub height: i64,
    pub missing: Vec<String>,
    pub wide: Vec<String>,
    pub images: i64,
    pub scheme: String,
}

impl State {
    pub fn ok(&self, scheme: &str) -> bool {
        self.loaded
            && self.scroll_width <= self.width
            && self.missing.is_empty()
            && self.wide.is_empty()
            && self.scheme == scheme
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Line<'a> {
    page: &'a str,
    width: i64,
    scheme: &'a str,
    ok: bool,
    loaded: bool,
    scroll_width: i64,
    height: i64,
    missing: &'a [String],
    wide: &'a [String],
    images: i64,
    shot: String,
}

pub fn line(page: &str, scheme: &str, state: &State, shots: &[String]) -> String {
    serde_json::to_string(&Line {
        page,
        width: state.width,
        scheme: &state.scheme,
        ok: state.ok(scheme),
        loaded: state.loaded,
        scroll_width: state.scroll_width,
        height: state.height,
        missing: &state.missing,
        wide: &state.wide,
        images: state.images,
        shot: shots.join(" "),
    })
    .unwrap_or_default()
}

pub fn shot_name(page: &str, width: i64, scheme: &str) -> String {
    let (page, fragment) = page.split_once('#').unwrap_or((page, ""));
    let path = page.strip_prefix('/').unwrap_or(page);
    let path = path.strip_suffix('/').unwrap_or(path).replace('/', "-");
    let path = if path.is_empty() { "index" } else { &path };
    let fragment = if fragment.is_empty() {
        String::new()
    } else {
        format!("-{fragment}")
    };
    format!("{path}{fragment}-{width}-{scheme}.png")
}

pub fn part_name(name: &str, index: usize) -> String {
    let stem = name.strip_suffix(".png").unwrap_or(name);
    format!("{stem}-{index}.png")
}

pub fn page_url(base: &str, page: &str) -> String {
    let slash = if page.starts_with('/') { "" } else { "/" };
    format!("{base}{slash}{page}")
}

pub fn clips(height: i64) -> Vec<(i64, i64)> {
    (0..height.max(0))
        .step_by(PART as usize)
        .map(|y| (y, PART.min(height - y)))
        .collect()
}

pub fn viewport(width: i64) -> Value {
    let phone = width < 768;
    json!({
        "width": width,
        "height": if phone { 812 } else { 900 },
        "deviceScaleFactor": 1,
        "mobile": phone,
    })
}

pub struct Cdp<W> {
    from: mpsc::Receiver<Result<Value, String>>,
    pub(crate) to: W,
    next: u64,
    events: Vec<Value>,
    limit: Duration,
}

pub const LIMIT: Duration = Duration::from_secs(60);

fn read_messages<R: BufRead>(mut from: R, to: &mpsc::Sender<Result<Value, String>>) {
    loop {
        let mut bytes = Vec::new();
        let message = match from.read_until(0, &mut bytes) {
            Err(e) => Err(format!("the pipe of Chrome: {e}")),
            Ok(_) if bytes.pop() != Some(0) => Err("Chrome closed its pipe".into()),
            Ok(_) => {
                serde_json::from_slice(&bytes).map_err(|e| format!("a message of Chrome: {e}"))
            }
        };
        let end = message.is_err();
        if to.send(message).is_err() || end {
            return;
        }
    }
}

impl<W: Write> Cdp<W> {
    pub fn new<R: BufRead + Send + 'static>(from: R, to: W) -> Self {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || read_messages(from, &sender));
        Self {
            from: receiver,
            to,
            next: 1,
            events: Vec::new(),
            limit: LIMIT,
        }
    }

    fn read(&mut self, deadline: Instant, what: &str) -> Result<Value, String> {
        let left = deadline.saturating_duration_since(Instant::now());
        let next = if left.is_zero() {
            // `recv_timeout` still gives each message that waits, and Chrome can write without end.
            Err(mpsc::RecvTimeoutError::Timeout)
        } else {
            self.from.recv_timeout(left)
        };
        match next {
            Ok(message) => message,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
                "{what} did not come in {} s",
                self.limit.as_secs_f64()
            )),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err("Chrome closed its pipe".into()),
        }
    }

    pub fn call(
        &mut self,
        method: &str,
        params: Value,
        session: Option<&str>,
    ) -> Result<Value, String> {
        let id = self.next;
        self.next += 1;
        let mut message = json!({"id": id, "method": method, "params": params});
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        self.to
            .write_all(&bytes)
            .and_then(|()| self.to.flush())
            .map_err(|e| format!("the pipe to Chrome: {e}"))?;
        let (deadline, what) = (
            Instant::now() + self.limit,
            format!("the reply to {method}"),
        );
        loop {
            let message = self.read(deadline, &what)?;
            if message["id"].as_u64() == Some(id) {
                if let Some(error) = message.get("error") {
                    let text = error["message"].as_str().unwrap_or("an error");
                    return Err(format!("{method}: {text}"));
                }
                return Ok(message["result"].clone());
            }
            if message.get("method").is_some() {
                self.events.push(message);
            }
        }
    }

    pub fn forget_events(&mut self) {
        self.events.clear();
    }

    pub fn wait_event(&mut self, method: &str, session: &str) -> Result<Value, String> {
        let matches = |m: &Value| m["method"] == method && m["sessionId"] == session;
        if let Some(at) = self.events.iter().position(matches) {
            return Ok(self.events.remove(at)["params"].clone());
        }
        let (deadline, what) = (Instant::now() + self.limit, format!("the event {method}"));
        loop {
            let message = self.read(deadline, &what)?;
            if matches(&message) {
                return Ok(message["params"].clone());
            }
        }
    }
}

/// If only the fragment changes, Chrome stays in the same document: the reply has no `loaderId`,
/// and no load event comes.
pub fn load<W: Write>(cdp: &mut Cdp<W>, session: &str, url: &str) -> Result<(), String> {
    cdp.forget_events();
    let navigated = cdp.call("Page.navigate", json!({"url": url}), Some(session))?;
    if navigated.get("loaderId").is_none() {
        cdp.call("Page.reload", json!({}), Some(session))?;
    }
    cdp.wait_event("Page.loadEventFired", session)?;
    Ok(())
}

fn chrome_program() -> std::ffi::OsString {
    std::env::var_os("CHROME").unwrap_or_else(|| {
        if cfg!(target_os = "macos") {
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into()
        } else {
            "google-chrome".into()
        }
    })
}

/// Ubuntu 24.04 has ImageMagick 6, with the command `convert`.
fn magick_program() -> std::ffi::OsString {
    std::env::var_os("MAGICK").unwrap_or_else(|| {
        if cfg!(target_os = "macos") {
            "magick".into()
        } else {
            "convert".into()
        }
    })
}

#[cfg(unix)]
mod chrome {
    use std::fs::File;
    use std::io::BufReader;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    pub struct Chrome {
        child: Child,
        pub cdp: super::Cdp<File>,
    }

    /// At 10 or above, so that the child can put it at 3 or 4 without a clash with the other end.
    fn high(fd: RawFd) -> std::io::Result<OwnedFd> {
        // SAFETY: fcntl with F_DUPFD_CLOEXEC reads no memory; it returns a new descriptor
        // that only this OwnedFd owns, or -1.
        let copy = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 10) };
        if copy < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `copy` is a new open descriptor with no other owner.
        Ok(unsafe { OwnedFd::from_raw_fd(copy) })
    }

    impl Chrome {
        pub fn start(program: &std::ffi::OsStr, profile: &Path) -> Result<Self, String> {
            let pipe = |what: &str| std::io::pipe().map_err(|e| format!("a pipe {what}: {e}"));
            let (chrome_reads, we_write) = pipe("to Chrome")?;
            let (we_read, chrome_writes) = pipe("from Chrome")?;
            let reads = high(chrome_reads.as_raw_fd()).map_err(|e| e.to_string())?;
            let writes = high(chrome_writes.as_raw_fd()).map_err(|e| e.to_string())?;
            drop((chrome_reads, chrome_writes));
            let (reads_fd, writes_fd) = (reads.as_raw_fd(), writes.as_raw_fd());
            let mut command = Command::new(program);
            command.args([
                "--headless=new",
                "--remote-debugging-pipe",
                &format!("--user-data-dir={}", profile.display()),
                "--no-first-run",
                "--hide-scrollbars",
            ]);
            // Chrome refuses to run as root without `--no-sandbox`.
            // SAFETY: getuid has no preconditions and cannot fail.
            if unsafe { libc::getuid() } == 0 {
                command.arg("--no-sandbox");
            }
            command
                .arg("about:blank")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            // SAFETY: the closure runs in the child between fork and exec and calls only
            // dup2, which is async-signal-safe. dup2 clears close-on-exec on 3 and 4.
            unsafe {
                command.pre_exec(move || {
                    if libc::dup2(reads_fd, 3) < 0 || libc::dup2(writes_fd, 4) < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            let child = command
                .spawn()
                .map_err(|e| format!("{}: {e}", program.to_string_lossy()))?;
            drop((reads, writes));
            Ok(Self {
                child,
                cdp: super::Cdp::new(
                    BufReader::new(File::from(OwnedFd::from(we_read))),
                    File::from(OwnedFd::from(we_write)),
                ),
            })
        }
    }

    impl Drop for Chrome {
        fn drop(&mut self) {
            if let Ok(pid) = i32::try_from(self.child.id()) {
                // SAFETY: kill reads no memory; the pid is our own child, not yet reaped.
                unsafe { libc::kill(pid, libc::SIGTERM) };
            }
            let start = Instant::now();
            while matches!(self.child.try_wait(), Ok(None)) {
                if start.elapsed() > Duration::from_secs(5) {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

#[cfg(unix)]
pub fn run(base: &str, out: &Path, pages: &[String]) -> Result<bool, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut chrome = chrome::Chrome::start(&chrome_program(), &out.join(".profile"))?;
    let cdp = &mut chrome.cdp;
    let targets = cdp.call("Target.getTargets", json!({}), None)?;
    let first = targets["targetInfos"]
        .as_array()
        .and_then(|t| t.iter().find(|t| t["type"] == "page"))
        .and_then(|t| t["targetId"].as_str())
        .map(str::to_owned);
    let target = match first {
        Some(target) => target,
        None => cdp.call("Target.createTarget", json!({"url": "about:blank"}), None)?["targetId"]
            .as_str()
            .ok_or("Target.createTarget gave no target")?
            .to_owned(),
    };
    let attached = cdp.call(
        "Target.attachToTarget",
        json!({"targetId": target, "flatten": true}),
        None,
    )?;
    let session_id = attached["sessionId"]
        .as_str()
        .ok_or("Target.attachToTarget gave no session")?
        .to_owned();
    let session = Some(session_id.as_str());
    cdp.call("Page.enable", json!({}), session)?;
    cdp.call("Runtime.enable", json!({}), session)?;
    let magick = magick_program();
    let mut failed = false;
    for page in pages {
        for width in WIDTHS {
            for scheme in SCHEMES {
                cdp.call(
                    "Emulation.setDeviceMetricsOverride",
                    viewport(width),
                    session,
                )?;
                cdp.call(
                    "Emulation.setEmulatedMedia",
                    json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]}),
                    session,
                )?;
                load(cdp, &session_id, &page_url(base, page))?;
                let probe = cdp.call(
                    "Runtime.evaluate",
                    json!({"expression": PROBE, "awaitPromise": true, "returnByValue": true}),
                    session,
                )?;
                let text = probe["result"]["value"]
                    .as_str()
                    .ok_or_else(|| format!("the probe of {page} failed: {probe}"))?;
                let state: State =
                    serde_json::from_str(text).map_err(|e| format!("the probe of {page}: {e}"))?;
                // Let the layout settle after the lazy images came in.
                std::thread::sleep(Duration::from_millis(300));
                let name = shot_name(page, width, scheme);
                let mut parts = Vec::new();
                for (y, height) in clips(state.height) {
                    let shot = cdp.call(
                        "Page.captureScreenshot",
                        json!({
                            "format": "png",
                            "captureBeyondViewport": true,
                            "clip": {"x": 0, "y": y, "width": width, "height": height, "scale": 1},
                        }),
                        session,
                    )?;
                    let data = shot["data"].as_str().ok_or("a screenshot without data")?;
                    let png =
                        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, data)
                            .map_err(|e| format!("a screenshot of {page}: {e}"))?;
                    let part = out.join(format!(".part-{}.png", parts.len()));
                    std::fs::write(&part, png).map_err(|e| format!("{}: {e}", part.display()))?;
                    parts.push(part);
                }
                let shots = stack(&magick, &parts, out, &name, state.height)?;
                failed |= !state.ok(scheme);
                println!("{}", line(page, scheme, &state, &shots));
            }
        }
    }
    Ok(!failed)
}

#[cfg(not(unix))]
pub fn run(_base: &str, _out: &Path, _pages: &[String]) -> Result<bool, String> {
    Err("the check of the site runs on macOS and Linux".into())
}

/// ImageMagick 6 of Ubuntu 24.04 refuses an image taller than this (its policy.xml).
const JOINED_MAX: i64 = 16_000;

fn stack(
    magick: &std::ffi::OsStr,
    parts: &[std::path::PathBuf],
    out: &Path,
    name: &str,
    height: i64,
) -> Result<Vec<String>, String> {
    let program = magick.display();
    let joined = Command::new(magick)
        .args(parts)
        .args(["-append", "+repage"])
        .arg(out.join(name))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| {
            format!("ImageMagick ({program}): {e}. Install it, or name its program in MAGICK")
        })?;
    if joined.success() {
        return Ok(vec![name.to_owned()]);
    }
    if height <= JOINED_MAX {
        return Err(format!(
            "ImageMagick ({program}) did not make {name}: {joined}"
        ));
    }
    let mut shots = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let shot = part_name(name, index);
        let to = out.join(&shot);
        std::fs::rename(part, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        shots.push(shot);
    }
    Ok(shots)
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
