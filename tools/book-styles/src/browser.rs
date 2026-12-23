//! The page of the browser: each chapter of a book in headless Chrome, with the CSS of the
//! book, in a column of the width of the view Scroll. A style sheet of the tool sets the
//! font, the text size, the line spacing, and the colours of the reader, so that only the
//! styles of the publisher differ.
//!
//! The tool drives one Chrome for all chapters over the DevTools protocol on a pipe
//! (`--remote-debugging-pipe`): Chrome reads the commands on its file descriptor 3 and
//! writes the answers on 4, each message ended by a NUL byte. The program is the Chrome of
//! `tools/render-board`: `CHROME`, else `google-chrome`.

use std::fs;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use base64::Engine;
use image::{GenericImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::readwyn::{self, FONT_SIZE, MAX_HEIGHT, WIDTH};

/// The height of one screenshot: a taller page takes several.
const SHOT: u32 = 4_000;
/// The most elements of one chapter that the browser records.
const MAX_ELEMENTS: usize = 20_000;
const TIMEOUT: Duration = Duration::from_secs(90);

/// One element of a chapter in the browser, with its box and the computed styles that the
/// comparison reads. Lengths are in px.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// The place of the element in the document order of `body`, from 1.
    pub i: usize,
    /// The index of the parent element, 0 for a child of `body`.
    pub p: usize,
    pub tag: String,
    #[serde(default)]
    pub cls: String,
    #[serde(default)]
    pub ty: String,
    /// False if the browser draws no box for the element.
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
    /// The widths of the top and the bottom borders.
    #[serde(default)]
    pub bt: f32,
    #[serde(default)]
    pub bb: f32,
    #[serde(default)]
    pub float: String,
    #[serde(default)]
    pub space: String,
    /// The first shown text at or after the start of the element, and its top.
    #[serde(default)]
    pub text: String,
    /// The text of an element that the browser does not show.
    #[serde(default)]
    pub raw: String,
    #[serde(default)]
    pub text_y: Option<f32>,
}

/// What the tool records of one chapter in the browser.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub height: f32,
    pub elements: Vec<Element>,
}

/// The script that runs in the page after its load: it adds the style sheet of the tool,
/// waits for the fonts, and gives the elements as JSON.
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
    return [norm(out).slice(0, 60), y];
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
    if (!shown) { e.raw = norm(el.textContent).slice(0, 60); return e; }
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
  return JSON.stringify({ height, elements });
})()"#;

/// The faces of Literata that the app bundles, with their weight and style.
const FACES: [(&str, u32, &str); 6] = [
    ("Literata-Regular", 400, "normal"),
    ("Literata-Medium", 500, "normal"),
    ("Literata-SemiBold", 600, "normal"),
    ("Literata-Bold", 700, "normal"),
    ("Literata-Italic", 400, "italic"),
    ("Literata-BoldItalic", 700, "italic"),
];

/// The style sheet of the tool: the typography of the reader, which a book does not set.
pub fn user_css(fonts: &Path) -> String {
    let mut css = String::new();
    for (name, weight, style) in FACES {
        css.push_str(&format!(
            "@font-face {{ font-family: \"Readwyn Measure\"; src: url(\"file://{}/{name}.ttf\"); \
             font-weight: {weight}; font-style: {style}; }}\n",
            fonts.display()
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

/// The script of the page, with the style sheet of the tool.
pub fn script(css: &str) -> String {
    let quoted = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_owned());
    SCRIPT
        .replace("__CSS__", &quoted)
        .replace("__MAX__", &MAX_ELEMENTS.to_string())
}

/// The Chrome of `tools/render-board`.
pub fn program() -> String {
    std::env::var("CHROME").unwrap_or_else(|_| "google-chrome".to_owned())
}

/// Gives the child `commands` as its file descriptor 3 and `answers` as 4, where
/// `--remote-debugging-pipe` reads and writes.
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

/// Windows gives a child no file descriptor 3 or 4, so the browser page runs on macOS
/// and Linux only.
#[cfg(not(unix))]
fn hand_pipes(_: &mut Command, _: &PipeReader, _: &PipeWriter) -> Result<(), String> {
    Err("the browser page runs on macOS and Linux only".into())
}

/// Puts `fd` at file descriptor `to` in the child, without the close on exec.
#[cfg(unix)]
fn place_fd(fd: i32, to: i32) -> std::io::Result<()> {
    // SAFETY: `dup2` and `fcntl` only change the table of file descriptors of the child.
    if unsafe { libc::dup2(fd, to) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// One headless Chrome, and its one tab.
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

    /// Opens `page`, adds the style sheet of the tool, and gives the image of the column
    /// and the record of the page.
    pub fn render(&mut self, page: &Path, script: &str) -> Result<(RgbaImage, Page), String> {
        self.events.clear();
        let url = format!("file://{}", page.display());
        self.call("Page.navigate", json!({"url": url}))?;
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

/// Renders each chapter of the book in `out` (after [`readwyn::render_book`]) in the browser:
/// `NNN.browser.png` and `NNN.browser.json`.
pub fn render_book(chrome: &mut Chrome, out: &Path, script: &str) -> Result<(), String> {
    let record: readwyn::BookRecord = serde_json::from_str(
        &fs::read_to_string(out.join("chapters.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let source = out.join("epub").canonicalize().map_err(|e| e.to_string())?;
    for chapter in &record.chapters {
        let page = source.join(&chapter.path);
        if !page.exists() {
            eprintln!("{}: no file", page.display());
            continue;
        }
        let name = readwyn::chapter_name(chapter.index);
        match chrome.render(&page, script) {
            Ok((column, page)) => {
                column
                    .save(out.join(format!("{name}.browser.png")))
                    .map_err(|e| e.to_string())?;
                fs::write(
                    out.join(format!("{name}.browser.json")),
                    serde_json::to_string(&page).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
            }
            Err(e) => eprintln!("{}: {e}", page.display()),
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "browser_tests.rs"]
mod tests;
