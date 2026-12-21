//! `ryn-serve DIR PORT [PATH] [--gzip]`: serves a folder.
//!
//! - `tools/site check` and `tools/site vitals` serve the built site with `--gzip`: text
//!   files (`.html`, `.css`, `.js`, `.json`, `.svg`, `.xml`, `.txt`) go out compressed if
//!   the client accepts gzip, as the host sends them, so that Lighthouse measures the
//!   sizes of the real transfer.
//! - `prototypes/library-3d/serve [PORT]` serves the repository root for the 3D library
//!   prototype, because the page reads `.design-cache/`.
//!
//! A folder gives its `index.html`; a folder without a slash at the end is redirected to
//! the address with the slash, so that the relative links of its page work. The server
//! prints the address of PATH (default `/`) when it listens.

use std::fs::File;
use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};

use crate::head;

struct Options {
    root: PathBuf,
    gzip: bool,
}

pub fn main(mut args: Vec<String>) {
    let gzip = args.iter().any(|a| a == "--gzip");
    args.retain(|a| a != "--gzip");
    let (Some(dir), Some(port)) = (
        args.first(),
        args.get(1).and_then(|p| p.parse::<u16>().ok()),
    ) else {
        eprintln!("usage: ryn-serve DIR PORT [PATH] [--gzip] | --boards [PORT]");
        std::process::exit(2);
    };
    let root = match Path::new(dir).canonicalize() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("no folder {dir}: {error}");
            std::process::exit(1);
        }
    };
    let listener = crate::listen(port);
    println!(
        "http://localhost:{port}{}",
        args.get(2).map(String::as_str).unwrap_or("/")
    );
    crate::serve(listener, Options { root, gzip }, serve);
}

#[derive(Debug, PartialEq)]
enum Answer {
    File(PathBuf),
    /// A folder without the slash at the end: the address with the slash.
    Redirect(String),
    NotFound,
}

/// The file of the request target `target` under `root`. The target is decoded (`%20`),
/// its query and fragment are dropped, and a target that leaves the root is not found.
fn find(root: &Path, target: &str) -> Answer {
    let path = target.split(['?', '#']).next().unwrap_or("");
    let Some(decoded) = decode(path) else {
        return Answer::NotFound;
    };
    let mut file = root.to_path_buf();
    for part in decoded.split('/') {
        match part {
            "" | "." => {}
            ".." => return Answer::NotFound,
            part => file.push(part),
        }
    }
    if file.is_dir() {
        if !path.ends_with('/') {
            return Answer::Redirect(format!("{path}/"));
        }
        file.push("index.html");
    }
    if file.is_file() {
        Answer::File(file)
    } else {
        Answer::NotFound
    }
}

/// The text of a percent-encoded path, or `None` if it is not UTF-8.
fn decode(path: &str) -> Option<String> {
    String::from_utf8(ryn_parse::percent::decode_signed(path)).ok()
}

fn content_type(file: &Path) -> &'static str {
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "xml" => "application/xml",
        "txt" | "md" => "text/plain",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "ico" => "image/vnd.microsoft.icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wasm" => "application/wasm",
        "glb" => "model/gltf-binary",
        "gltf" => "model/gltf+json",
        "ktx2" => "image/ktx2",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// Whether the file goes out compressed: with `--gzip`, a text file to a client that
/// accepts gzip.
fn compress(options: &Options, file: &Path, accept_encoding: &str) -> bool {
    const TEXT: [&str; 7] = ["html", "css", "js", "json", "svg", "xml", "txt"];
    options.gzip
        && accept_encoding.contains("gzip")
        && file
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| TEXT.contains(&e))
}

fn serve(options: &Options, mut stream: TcpStream) -> std::io::Result<()> {
    let request = crate::read_request(&stream)?;
    let accept_encoding = request.accept_encoding;
    let head_only = request.method == "HEAD";
    if request.method != "GET" && !head_only {
        return stream.write_all(head("501 Not Implemented", "", 0).as_bytes());
    }
    match find(&options.root, &request.target) {
        Answer::NotFound => {
            let body = b"not found";
            stream.write_all(
                head(
                    "404 Not Found",
                    "Content-Type: text/plain\r\n",
                    body.len() as u64,
                )
                .as_bytes(),
            )?;
            if !head_only {
                stream.write_all(body)?;
            }
            Ok(())
        }
        Answer::Redirect(to) => stream
            .write_all(head("301 Moved Permanently", &format!("Location: {to}\r\n"), 0).as_bytes()),
        Answer::File(file) => {
            let kind = content_type(&file);
            if compress(options, &file, &accept_encoding) {
                let mut encoder =
                    flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                encoder.write_all(&std::fs::read(&file)?)?;
                let body = encoder.finish()?;
                stream.write_all(
                    head(
                        "200 OK",
                        &format!("Content-Type: {kind}\r\nContent-Encoding: gzip\r\n"),
                        body.len() as u64,
                    )
                    .as_bytes(),
                )?;
                if !head_only {
                    stream.write_all(&body)?;
                }
                return Ok(());
            }
            let mut source = File::open(&file)?;
            let length = source.metadata()?.len();
            stream.write_all(
                head("200 OK", &format!("Content-Type: {kind}\r\n"), length).as_bytes(),
            )?;
            if !head_only {
                std::io::copy(&mut source, &mut stream)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
