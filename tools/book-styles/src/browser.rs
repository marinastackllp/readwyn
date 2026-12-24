use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, PipeReader, PipeWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use base64::Engine;
use image::{GenericImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::readwyn::{self, FONT_SIZE, MAX_HEIGHT, WIDTH};

const SHOT: u32 = 4_000;
const MAX_ELEMENTS: usize = 20_000;
const TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub i: usize,
    /// The index of the parent element, 0 for a child of `body`.
    pub p: usize,
    pub tag: String,
    #[serde(default)]
    pub cls: String,
    #[serde(default)]
    pub ty: String,
    pub shown: bool,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub w: f32,
    #[serde(default)]
    pub h: f32,
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub align: String,
    #[serde(default)]
    pub indent: f32,
    #[serde(default)]
    pub ml: f32,
    #[serde(default)]
    pub mr: f32,
    #[serde(default)]
    pub mt: f32,
    #[serde(default)]
    pub mb: f32,
    #[serde(default)]
    pub pl: f32,
    #[serde(default)]
    pub size: f32,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub weight: f32,
    #[serde(default)]
    pub caps: String,
    #[serde(default)]
    pub transform: String,
    #[serde(default)]
    pub valign: String,
    #[serde(default)]
    pub bt: f32,
    #[serde(default)]
    pub bb: f32,
    #[serde(default)]
    pub float: String,
    #[serde(default)]
    pub space: String,
    /// The first shown text at or after the start of the element.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub raw: String,
    #[serde(default)]
    pub text_y: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub height: f32,
    pub elements: Vec<Element>,
}

const SCRIPT: &str = r#"(async () => {
  const XHTML = 'http://www.w3.org/1999/xhtml';
  const EPUB = 'http://www.idpf.org/2007/ops';
  const style = document.createElementNS(XHTML, 'style');
  style.textContent = __CSS__;
  (document.head || document.documentElement).appendChild(style);
  try { await document.fonts.ready; } catch (e) {}
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  const root = document.body || document.documentElement;
  const norm = s => (s || '').replace(/\s+/g, ' ').trim();
  const start = s => Array.from(norm(s)).slice(0, 60).join('');
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  const textAfter = el => {
    walker.currentNode = el;
    let out = '', y = null, node;
    while (out.length < 60 && (node = walker.nextNode())) {
      if (!node.data.trim()) continue;
      range.selectNodeContents(node);
      const rects = range.getClientRects();
      if (!rects.length || rects[0].right < 0) continue;
      if (y === null) y = rects[0].top + window.scrollY;
      out += ' ' + node.data;
    }
    return [start(out), y];
  };
  const px = v => parseFloat(v) || 0;
  const all = Array.from(root.querySelectorAll('*')).slice(0, __MAX__);
  const index = new Map(all.map((el, i) => [el, i + 1]));
  const elements = all.map((el, i) => {
    const cs = getComputedStyle(el);
    const r = el.getBoundingClientRect();
    const shown = el.getClientRects().length > 0 && r.right > 0 && cs.visibility !== 'hidden';
    const e = {
      i: i + 1,
      p: index.get(el.parentElement) || 0,
      tag: el.localName,
      cls: el.getAttribute('class') || '',
      ty: el.getAttributeNS(EPUB, 'type') || el.getAttribute('epub:type') || '',
      shown,
    };
    if (!shown) { e.raw = start(el.textContent); return e; }
    const [text, ty] = textAfter(el);
    return Object.assign(e, {
      x: r.left, y: r.top + window.scrollY, w: r.width, h: r.height,
      display: cs.display, align: cs.textAlign, indent: px(cs.textIndent),
      ml: px(cs.marginLeft), mr: px(cs.marginRight), mt: px(cs.marginTop), mb: px(cs.marginBottom),
      pl: px(cs.paddingLeft), size: px(cs.fontSize), italic: cs.fontStyle !== 'normal',
      weight: px(cs.fontWeight), caps: cs.fontVariantCaps, transform: cs.textTransform,
      valign: cs.verticalAlign,
      bt: cs.borderTopStyle === 'none' ? 0 : px(cs.borderTopWidth),
      bb: cs.borderBottomStyle === 'none' ? 0 : px(cs.borderBottomWidth),
      float: cs.float, space: cs.whiteSpace, text, text_y: ty,
    });
  });
  const height = Math.max(document.documentElement.scrollHeight, root.scrollHeight);
  const whole = (_, v) => typeof v === 'string' ? v.toWellFormed() : v;
  return JSON.stringify({ height, elements }, whole);
})()"#;

const FACES: [(&str, u32, &str); 6] = [
    ("Literata-Regular", 400, "normal"),
    ("Literata-Medium", 500, "normal"),
    ("Literata-SemiBold", 600, "normal"),
    ("Literata-Bold", 700, "normal"),
    ("Literata-Italic", 400, "italic"),
    ("Literata-BoldItalic", 700, "italic"),
];

pub fn user_css(fonts: &Path) -> String {
    let mut css = String::new();
    for (name, weight, style) in FACES {
        css.push_str(&format!(
            "@font-face {{ font-family: \"Readwyn Measure\"; src: url(\"{}/{name}.ttf\"); \
             font-weight: {weight}; font-style: {style}; }}\n",
            ryn_api::file_url(fonts)
        ));
    }
    css.push_str(&format!(
        "html, body {{ margin: 0 !important; padding: 0 !important; border: 0 !important; \
         width: auto !important; max-width: none !important; min-width: 0 !important; \
         font-size: {FONT_SIZE}px !important; background-color: #fff !important; \
         columns: auto !important; }}\n\
         * {{ font-family: \"Readwyn Measure\" !important; line-height: {} !important; \
         color: #000 !important; background-color: transparent !important; \
         text-shadow: none !important; }}\n\
         html, body {{ background-color: #fff !important; }}\n\
         code, pre, kbd, samp, tt, code *, pre *, kbd *, samp *, tt * {{ \
         font-family: monospace !important; }}\n\
         a, a * {{ color: #2f5fb3 !important; }}\n",
        readwyn::line_spacing()
    ));
    css
}

pub fn script(css: &str) -> String {
    let quoted = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_owned());
    SCRIPT
        .replace("__CSS__", &quoted)
        .replace("__MAX__", &MAX_ELEMENTS.to_string())
}

pub fn program() -> String {
    std::env::var("CHROME").unwrap_or_else(|_| "google-chrome".to_owned())
}

/// `--remote-debugging-pipe` reads the commands on the file descriptor 3 and writes the answers on
/// 4.
#[cfg(unix)]
fn hand_pipes(
    command: &mut Command,
    commands: &PipeReader,
    answers: &PipeWriter,
) -> Result<(), String> {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let (read_fd, write_fd) = (commands.as_raw_fd(), answers.as_raw_fd());
    // SAFETY: the closure calls only `fcntl` and `dup2`, which are safe after a fork.
    unsafe {
        command.pre_exec(move || {
            // Out of the way of 3 and 4 first: one of the two can be 3 or 4 itself.
            let high_read = libc::fcntl(read_fd, libc::F_DUPFD_CLOEXEC, 10);
            let high_write = libc::fcntl(write_fd, libc::F_DUPFD_CLOEXEC, 10);
            if high_read < 0 || high_write < 0 {
                return Err(std::io::Error::last_os_error());
            }
            place_fd(high_read, 3)?;
            place_fd(high_write, 4)
        });
    }
    Ok(())
}

#[cfg(not(unix))]
fn hand_pipes(_: &mut Command, _: &PipeReader, _: &PipeWriter) -> Result<(), String> {
    Err("the browser page runs on macOS and Linux only".into())
}

#[cfg(unix)]
fn place_fd(fd: i32, to: i32) -> std::io::Result<()> {
    // SAFETY: `dup2` and `fcntl` only change the table of file descriptors of the child.
    if unsafe { libc::dup2(fd, to) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub struct Chrome {
    child: Child,
    commands: PipeWriter,
    answers: Receiver<Value>,
    events: Vec<Value>,
    next: u64,
    session: String,
    profile: PathBuf,
}

impl Chrome {
    pub fn start() -> Result<Chrome, String> {
        let (command_read, commands) = std::io::pipe().map_err(|e| e.to_string())?;
        let (answer_read, answer_write) = std::io::pipe().map_err(|e| e.to_string())?;
        let profile = std::env::temp_dir().join(format!("book-styles-{}", std::process::id()));
        let mut command = Command::new(program());
        command
            .args([
                "--headless=new",
                "--disable-gpu",
                "--hide-scrollbars",
                "--remote-debugging-pipe",
                "--no-first-run",
                "--no-default-browser-check",
                "--force-color-profile=srgb",
                "--host-resolver-rules=MAP * ~NOTFOUND",
                // The resolver rule does not cover the UDP packets of WebRTC.
                "--webrtc-ip-handling-policy=disable_non_proxied_udp",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        hand_pipes(&mut command, &command_read, &answer_write)?;
        let child = command.spawn().map_err(|e| format!("{}: {e}", program()))?;
        drop(command_read);
        drop(answer_write);
        let (send, answers) = channel();
        std::thread::Builder::new()
            .name("devtools".into())
            .spawn(move || {
                let mut reader = BufReader::new(answer_read);
                loop {
                    let mut message = Vec::new();
                    match reader.read_until(0, &mut message) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            if message.last() == Some(&0) {
                                message.pop();
                            }
                            if let Ok(value) = serde_json::from_slice::<Value>(&message)
                                && send.send(value).is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let mut chrome = Chrome {
            child,
            commands,
            answers,
            events: Vec::new(),
            next: 0,
            session: String::new(),
            profile,
        };
        let target = chrome.call("Target.createTarget", json!({"url": "about:blank"}))?;
        let id = target["targetId"].clone();
        let attached = chrome.call(
            "Target.attachToTarget",
            json!({"targetId": id, "flatten": true}),
        )?;
        chrome.session = attached["sessionId"]
            .as_str()
            .ok_or("no session")?
            .to_owned();
        chrome.call("Page.enable", json!({}))?;
        chrome.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": WIDTH as u32, "height": 900, "deviceScaleFactor": 1, "mobile": false}),
        )?;
        Ok(chrome)
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let id = self.next;
        let mut message = json!({"id": id, "method": method, "params": params});
        if !self.session.is_empty() {
            message["sessionId"] = json!(self.session);
        }
        let mut bytes = serde_json::to_vec(&message).map_err(|e| e.to_string())?;
        bytes.push(0);
        self.commands
            .write_all(&bytes)
            .map_err(|e| format!("{method}: {e}"))?;
        loop {
            let answer = self
                .answers
                .recv_timeout(TIMEOUT)
                .map_err(|_| format!("{method}: no answer"))?;
            if answer["id"].as_u64() == Some(id) {
                if let Some(error) = answer.get("error") {
                    return Err(format!("{method}: {error}"));
                }
                return Ok(answer["result"].clone());
            }
            self.events.push(answer);
        }
    }

    fn wait_event(&mut self, method: &str) -> Result<Value, String> {
        if let Some(at) = self.events.iter().position(|e| e["method"] == method) {
            return Ok(self.events.remove(at));
        }
        loop {
            let message = self
                .answers
                .recv_timeout(TIMEOUT)
                .map_err(|_| format!("no {method}"))?;
            if message["method"] == method {
                return Ok(message);
            }
        }
    }

    pub fn render(&mut self, page: &Path, script: &str) -> Result<(RgbaImage, Page), String> {
        self.events.clear();
        let url = ryn_api::file_url(page);
        let opened = self.call("Page.navigate", json!({"url": url}))?;
        if let Some(error) = opened["errorText"].as_str().filter(|e| !e.is_empty()) {
            // The error page has its own load event, which the next page must not take for its own.
            let _ = self.wait_event("Page.loadEventFired");
            return Err(format!("{url}: {error}"));
        }
        self.wait_event("Page.loadEventFired")?;
        let result = self.call(
            "Runtime.evaluate",
            json!({"expression": script, "awaitPromise": true, "returnByValue": true}),
        )?;
        let text = result["result"]["value"]
            .as_str()
            .ok_or_else(|| format!("{}: the script gave {result}", page.display()))?;
        let record: Page = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let height = (record.height.ceil() as u32).clamp(1, MAX_HEIGHT);
        let mut column = RgbaImage::from_pixel(WIDTH as u32, height, Rgba([255, 255, 255, 255]));
        let mut y = 0;
        while y < height {
            let part = SHOT.min(height - y);
            let shot = self.call(
                "Page.captureScreenshot",
                json!({"format": "png", "captureBeyondViewport": true,
                       "clip": {"x": 0, "y": y, "width": WIDTH, "height": part, "scale": 1}}),
            )?;
            let data = base64::engine::general_purpose::STANDARD
                .decode(shot["data"].as_str().unwrap_or_default())
                .map_err(|e| e.to_string())?;
            let picture = image::load_from_memory(&data)
                .map_err(|e| e.to_string())?
                .to_rgba8();
            let picture = image::imageops::crop_imm(
                &picture,
                0,
                0,
                picture.width().min(WIDTH as u32),
                picture.height().min(part),
            )
            .to_image();
            column
                .copy_from(&picture, 0, y)
                .map_err(|e| e.to_string())?;
            y += part;
        }
        Ok((column, record))
    }
}

impl Drop for Chrome {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

pub fn render_book(chrome: &mut Chrome, out: &Path, script: &str) -> Result<(), String> {
    let record: readwyn::BookRecord = serde_json::from_str(
        &fs::read_to_string(out.join("chapters.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let source = out.join("epub").canonicalize().map_err(|e| e.to_string())?;
    let files = |index: usize| {
        let name = readwyn::chapter_name(index);
        ["png", "json"].map(|kind| out.join(format!("{name}.browser.{kind}")))
    };
    for file in record.chapters.iter().flat_map(|c| files(c.index)) {
        match fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(format!("{}: {e}", file.display()));
            }
            _ => {}
        }
    }
    let mut failed = Vec::new();
    for chapter in &record.chapters {
        let page = source.join(&chapter.path);
        let named_xhtml = page.extension().is_some_and(|e| e == "xhtml");
        let render = if chapter.xhtml_in_manifest && !named_xhtml {
            render_as_xhtml
        } else {
            render_page
        };
        if let Err(e) = render(chrome, &page, script, &files(chapter.index)) {
            eprintln!("{}: {e}", page.display());
            failed.push(readwyn::chapter_name(chapter.index));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("no page of the chapters {}", failed.join(", ")))
    }
}

fn render_page(
    chrome: &mut Chrome,
    page: &Path,
    script: &str,
    [png, json]: &[PathBuf; 2],
) -> Result<(), String> {
    let (column, record) = chrome.render(page, script)?;
    column.save(png).map_err(|e| e.to_string())?;
    let record = serde_json::to_string(&record).map_err(|e| e.to_string())?;
    fs::write(json, record).map_err(|e| e.to_string())
}

/// Chrome chooses the parser of a file by its extension, not by the type in the manifest. The copy
/// is beside the page, so that its relative links hold.
fn render_as_xhtml(
    chrome: &mut Chrome,
    page: &Path,
    script: &str,
    files: &[PathBuf; 2],
) -> Result<(), String> {
    let copy = page.with_added_extension("book-styles.xhtml");
    fs::copy(page, &copy).map_err(|e| e.to_string())?;
    let rendered = render_page(chrome, &copy, script, files);
    let _ = fs::remove_file(&copy);
    rendered
}

#[cfg(test)]
#[path = "browser_tests.rs"]
mod tests;
