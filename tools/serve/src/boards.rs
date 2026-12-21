//! `ryn-serve --boards [PORT]`: serves the boards of the design system Quire
//! (`design/quire/`) to a browser.
//!
//! `tools/view-boards [PORT]` runs it (default port 8750) and opens the canvas
//! (`canvas.html`): each page of `design/quire/canvas.json` with its boards at their
//! places, to pan and zoom as on the design canvas, in the Light or the Dark scheme.
//! `/list` lists every board by its page. The server also gives what a board loads from
//! the canvas:
//!
//! - `/_blob/<id>`: the picture `<id>`. The cover of a sample book is a file of
//!   `design/quire/covers/`, which `ryn-make-brand covers` draws. Another picture (a view of
//!   the 3D library) is not in git: it comes from `.design-cache/covers/` of the main
//!   checkout, or from the folder that `RYN_BOARD_COVERS` names. The folder of the
//!   repository is first, so a board never shows another picture for a cover that the
//!   repository draws. A missing picture is a 404, and the board draws an empty box.
//! - `support.js`: an empty script (the script of the canvas; a board draws without it).
//! - `<Board>.dc.html?dark`: the board in the Dark scheme. Links from a board to another
//!   board keep the scheme.

use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;

use ryn_parse::escape;

struct Site {
    boards: PathBuf,
    /// The folders of the pictures of `/_blob/<id>`, in the order of the search.
    pictures: [PathBuf; 2],
}

pub fn main(args: &[String]) {
    let port: u16 = args.first().and_then(|p| p.parse().ok()).unwrap_or(8750);
    let repo = ryn_test_rules::tree::tool_root();
    let site = Site {
        boards: repo.join("design/quire"),
        pictures: [
            repo.join(COVERS),
            std::env::var_os("RYN_BOARD_COVERS")
                .map(PathBuf::from)
                .unwrap_or_else(|| main_checkout(&repo).join(".design-cache/covers")),
        ],
    };
    let listener = crate::listen(port);
    let url = format!("http://127.0.0.1:{port}/");
    println!("Quire boards at {url} (Ctrl-C stops)");
    if std::env::var_os("RYN_NO_BROWSER").is_none() {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let _ = Command::new(opener).arg(&url).spawn();
    }
    crate::serve(listener, site, serve);
}

/// The covers of the sample books, from the root of the repository.
const COVERS: &str = "design/quire/covers";

/// The main checkout of the repository: the first entry of `git worktree list`. The
/// pictures that are not in git are in its ignored `.design-cache/`, not in a worktree.
fn main_checkout(repo: &Path) -> PathBuf {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|text| {
            text.lines()
                .next()
                .and_then(|line| line.strip_prefix("worktree "))
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| repo.to_path_buf())
}

fn serve(site: &Site, mut stream: TcpStream) -> std::io::Result<()> {
    let request = crate::read_request(&stream)?;
    let target = request.target.as_str();
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let (status, kind, body) = respond(site, path, query);
    let head = crate::head(
        status,
        &format!("Content-Type: {kind}\r\n"),
        body.len() as u64,
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(&body)
}

const HTML: &str = "text/html; charset=utf-8";

const CANVAS: &str = include_str!("canvas.html");

/// The board in the Dark scheme. A board sets its scheme with the class `light` on its
/// root (`win light`, `desk light`, `yr light`, and others): every class attribute gets
/// `dark` for it. Links to other boards keep the scheme.
fn dark(page: &str) -> String {
    let mut out = String::with_capacity(page.len() + 64);
    let mut rest = page;
    while let Some(at) = rest.find("class=\"") {
        let start = at + "class=\"".len();
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('"').unwrap_or(rest.len());
        let classes: Vec<&str> = rest[..end]
            .split(' ')
            .map(|c| if c == "light" { "dark" } else { c })
            .collect();
        out.push_str(&classes.join(" "));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out.replace(".dc.html\"", ".dc.html?dark\"")
}

/// The picture `id` of the first folder of `folders` that holds it, with its media type.
fn picture(folders: &[PathBuf], id: &str) -> Option<(&'static str, Vec<u8>)> {
    folders.iter().find_map(|folder| {
        [
            ("jpg", "image/jpeg"),
            ("png", "image/png"),
            ("webp", "image/webp"),
        ]
        .into_iter()
        .find_map(|(ext, kind)| {
            let bytes = std::fs::read(folder.join(format!("{id}.{ext}"))).ok()?;
            Some((kind, bytes))
        })
    })
}

fn respond(site: &Site, path: &str, query: &str) -> (&'static str, &'static str, Vec<u8>) {
    let not_found = |what: &str| ("404 Not Found", "text/plain", what.as_bytes().to_vec());
    // Only one level of names: a request never leaves the folders.
    let name = path.rsplit('/').next().unwrap_or("");
    if path == "/" || path == "/index.html" {
        return ("200 OK", HTML, CANVAS.as_bytes().to_vec());
    }
    if path == "/list" {
        return match index(site) {
            Some(page) => ("200 OK", HTML, page.into_bytes()),
            None => not_found("no design/quire/canvas.json"),
        };
    }
    if name == "support.js" {
        return ("200 OK", "text/javascript", Vec::new());
    }
    if path.starts_with("/_blob/") {
        return match picture(&site.pictures, name) {
            Some((kind, bytes)) => ("200 OK", kind, bytes),
            None => not_found("no cover"),
        };
    }
    if name.is_empty() || name.starts_with('.') {
        return not_found("no file");
    }
    let Ok(bytes) = std::fs::read(site.boards.join(name)) else {
        return not_found("no file");
    };
    if name.ends_with(".dc.html") {
        let mut page = String::from_utf8_lossy(&bytes).into_owned();
        if query == "dark" {
            page = dark(&page);
        }
        return ("200 OK", HTML, page.into_bytes());
    }
    let kind = match name.rsplit('.').next() {
        Some("css") => "text/css",
        Some("json") => "application/json",
        Some("md") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    ("200 OK", kind, bytes)
}

/// The index: the boards of each page of the canvas, in their order on the canvas (top
/// to bottom, then left to right).
fn index(site: &Site) -> Option<String> {
    let text = std::fs::read_to_string(site.boards.join("canvas.json")).ok()?;
    let canvas: serde_json::Value = serde_json::from_str(&text).ok()?;
    let boards = canvas["boards"].as_object()?;
    let mut pages: Vec<(String, String)> = canvas["pages"]
        .as_array()
        .map(|pages| {
            pages
                .iter()
                .map(|p| {
                    let id = p["id"].as_str().unwrap_or_default().to_owned();
                    let name = p["name"].as_str().unwrap_or(&id).to_owned();
                    (id, name)
                })
                .collect()
        })
        .unwrap_or_default();
    if pages.is_empty() {
        pages.push((String::new(), "Boards".to_owned()));
    }
    let first = pages[0].0.clone();
    let mut sections = String::new();
    for (id, page_name) in &pages {
        let mut rows: Vec<(f64, f64, &String, &serde_json::Value)> = boards
            .iter()
            .filter(|(_, b)| b["page"].as_str().unwrap_or(&first) == id)
            .map(|(file, b)| {
                (
                    b["y"].as_f64().unwrap_or(0.),
                    b["x"].as_f64().unwrap_or(0.),
                    file,
                    b,
                )
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut list = String::new();
        for (_, _, file, board) in &rows {
            let title = board["title"].as_str().unwrap_or(file);
            let short = file.trim_end_matches(".dc.html");
            list.push_str(&format!(
                "<li><a href=\"{f}\">{t}</a> <a class=\"d\" href=\"{f}?dark\">dark</a><span>{s} · {w} × {h}</span></li>",
                f = escape::quoted(file),
                t = escape::quoted(title),
                s = escape::quoted(short),
                w = board["w"],
                h = board["h"],
            ));
        }
        sections.push_str(&format!(
            "<section><h2>{} <small>{}</small></h2><ul>{list}</ul></section>",
            escape::quoted(page_name),
            rows.len()
        ));
    }
    let covers = if site.pictures[0].is_dir() {
        String::new()
    } else {
        format!(
            "<p class=\"warn\">No covers at {}: the boards draw empty cover boxes.</p>",
            escape::quoted(&site.pictures[0].display().to_string())
        )
    };
    Some(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Quire boards</title>
<style>
body{{font:14px/1.45 -apple-system,BlinkMacSystemFont,sans-serif;margin:32px 40px;color:#0d1017;background:#f5f6f8}}
h1{{font-size:22px;margin:0 0 4px}} p{{color:#5b6270;margin:0 0 24px}} .warn{{color:#8a5a00}}
main{{columns:3 340px;column-gap:40px}} section{{break-inside:avoid;margin:0 0 28px}}
h2{{font-size:15px;margin:0 0 8px}} h2 small{{color:#5b6270;font-weight:400}}
ul{{list-style:none;margin:0;padding:0}} li{{padding:3px 0}}
a{{color:#2448d8;text-decoration:none}} a:hover{{text-decoration:underline}}
a.d{{font-size:12px;color:#5b6270;margin-left:4px}} li span{{display:block;font-size:12px;color:#8a919e}}
</style></head><body><h1>Quire</h1><p>{count} boards in design/quire/. A board is drawn for the size under its name; make the window at least that size.</p>{covers}<main>{sections}</main></body></html>"#,
        count = boards.len()
    ))
}

#[cfg(test)]
#[path = "boards_tests.rs"]
mod tests;
