//! Downloads: the packs of the catalog, the Whisper models, and the books of the check
//! of a book.
//!
//! - A Piper file goes to `<tools>/tts/piper/<file name of its URL>`, and the folder of
//!   the pack, `<tools>/tts/packs/<pack id>/`, links it under `PackFile::name`.
//! - Each other file of a pack (`Pack::all_files`: a Kokoro or Pocket TTS file, the data
//!   of espeak-ng, the pronunciation data) goes to `<tools>/tts/packs/<pack id>/<name>`,
//!   as the app downloads it. A file of readwyn.com comes from the copy of the site in
//!   the checkout (`site/static/`), which the site publishes.
//! - A Whisper model goes to `<tools>/whisper/<model>/`.
//! - A book of `corpus/listening-books.json` goes to `<books>/<id>.epub`, one book at a
//!   time.
//!
//! Each file is checked against its SHA-256 before it takes its name.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use ryn_tts::catalog::{self, Engine};

/// A Whisper model on Hugging Face, pinned to one revision.
pub struct WhisperModel {
    pub name: &'static str,
    pub repo: &'static str,
    pub revision: &'static str,
    /// (file, size, SHA-256)
    pub files: &'static [(&'static str, u64, &'static str)],
}

pub const WHISPER: &[WhisperModel] = &[
    WhisperModel {
        name: "small",
        repo: "openai/whisper-small",
        revision: "973afd24965f72e36ca33b3055d56a652f456b4d",
        files: &[
            (
                "config.json",
                1967,
                "e6a2b489da1b5aed65a8eb8d1e7466fa867ad5643a8bc138ba708bd56b2875c4",
            ),
            (
                "tokenizer.json",
                2480466,
                "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            ),
            (
                "model.safetensors",
                966995080,
                "1d7734884874f1a1513ed9aa760a4f8e97aaa02fd6d93a3a85d27b2ae9ca596b",
            ),
        ],
    },
    WhisperModel {
        name: "large-v3-turbo",
        repo: "openai/whisper-large-v3-turbo",
        revision: "41f01f3fe87f28c78e2fbf8b568835947dd65ed9",
        files: &[
            (
                "config.json",
                1256,
                "c5b526b3e3cd64cd8940dabb45e8ba726629e22d8ed389c29b552f9140daf04a",
            ),
            (
                "tokenizer.json",
                2710337,
                "297b13372ac43916285644fb9687add3cc62ee2a1adb60da3dc25cc94c1871fd",
            ),
            (
                "model.safetensors",
                1617824864,
                "542566a422ae4f3fd23f1ba11add198fca01bbf82e66e6a2857b3f608b1eb9d1",
            ),
        ],
    },
];

pub fn whisper_model(name: &str) -> Option<&'static WhisperModel> {
    WHISPER.iter().find(|m| m.name == name)
}

/// The folder of a Whisper model.
pub fn whisper_dir(tools: &Path, model: &WhisperModel) -> PathBuf {
    tools.join("whisper").join(model.name)
}

/// The SHA-256 of a file, in hex.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ryn_hash::sha256_hex_of(file).map_err(|e| e.to_string())
}

/// Downloads `url` to `dest` unless `dest` is there with the right size. An empty `sha`
/// or a zero `size` is not checked.
fn download(url: &str, dest: &Path, size: u64, sha: &str) -> Result<(), String> {
    if dest.is_file() {
        let len = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
        if (size == 0 || len == size) && (sha.is_empty() || sha256_file(dest)? == sha) {
            return Ok(());
        }
    }
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    eprintln!("download {url}");
    let response = ureq::get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let mut reader = response.into_body().into_reader();
    let part = dest.with_extension("part");
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut len = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("{url}: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        len += n as u64;
    }
    file.flush().map_err(|e| e.to_string())?;
    let got = hex::encode(hasher.finalize());
    if size != 0 && len != size {
        return Err(format!("{url}: {len} bytes, expected {size}"));
    }
    if !sha.is_empty() && got != sha {
        return Err(format!("{url}: SHA-256 {got}, expected {sha}"));
    }
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// The last segment of a URL, percent-decoded.
pub fn url_file_name(url: &str) -> String {
    let last = url.rsplit('/').next().unwrap_or(url);
    let bytes = last.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(h) = last.get(i + 1..i + 3)
            && let Ok(b) = u8::from_str_radix(h, 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The prefix of the files that readwyn.com serves from `site/static/` of the checkout.
const SITE: &str = "https://readwyn.com/";

/// Puts the file of `url` at `dest`: a copy of `site/static/` for a file of readwyn.com,
/// else a download. The SHA-256 is checked in both cases.
fn fetch_file(url: &str, dest: &Path, size: u64, sha: &str) -> Result<(), String> {
    let Some(path) = url.strip_prefix(SITE) else {
        return download(url, dest, size, sha);
    };
    let source = ryn_test_rules::tree::tool_root()
        .join("site/static")
        .join(path);
    if !dest.is_file() || sha256_file(dest)? != sha {
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::copy(&source, dest).map_err(|e| format!("{}: {e}", source.display()))?;
    }
    let got = sha256_file(dest)?;
    if got != sha {
        return Err(format!(
            "{}: SHA-256 {got}, expected {sha}",
            source.display()
        ));
    }
    Ok(())
}

/// Downloads every pack of the catalog (or those of `only`) into `<tools>/tts/packs/`.
pub fn packs(tools: &Path, only: Option<&[String]>) -> Result<(), String> {
    let tts = tools.join("tts");
    for pack in catalog::packs() {
        if only.is_some_and(|ids| !ids.iter().any(|id| id == pack.id)) {
            continue;
        }
        let folder = tts.join("packs").join(pack.id);
        // The files of the voices of a Piper pack are shared by name in `piper/`.
        let own: &[catalog::PackFile] = if pack.engine == Engine::Piper {
            piper_files(&tts, pack)?;
            pack.files
        } else {
            &[]
        };
        for file in pack.all_files() {
            if own.contains(&file) {
                continue;
            }
            fetch_file(file.url, &folder.join(file.name), file.size, file.sha256)?;
        }
        eprintln!("pack {} ready", pack.id);
    }
    Ok(())
}

/// Downloads the files of the voices of a Piper pack into `<tools>/tts/piper/` and
/// links them in the folder of the pack.
fn piper_files(tts: &Path, pack: &catalog::Pack) -> Result<(), String> {
    let stem = pack
        .files
        .iter()
        .find(|f| f.name == "model.onnx")
        .map(|f| url_file_name(f.url).trim_end_matches(".onnx").to_owned())
        .ok_or_else(|| format!("{}: no model.onnx", pack.id))?;
    let folder = tts.join("packs").join(pack.id);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    for file in pack.files {
        let real = match file.name {
            "MODEL_CARD" => format!("{stem}.MODEL_CARD"),
            _ => url_file_name(file.url),
        };
        download(
            file.url,
            &tts.join("piper").join(&real),
            file.size,
            file.sha256,
        )?;
        let link = folder.join(file.name);
        if link.symlink_metadata().is_err() {
            #[cfg(unix)]
            let made = std::os::unix::fs::symlink(format!("../../piper/{real}"), &link);
            #[cfg(not(unix))]
            let made = std::fs::copy(tts.join("piper").join(&real), &link).map(|_| ());
            made.map_err(|e| format!("{}: {e}", link.display()))?;
        }
    }
    Ok(())
}

/// Downloads a Whisper model.
pub fn whisper(tools: &Path, model: &WhisperModel) -> Result<PathBuf, String> {
    let dir = whisper_dir(tools, model);
    for (file, size, sha) in model.files {
        let url = format!(
            "https://huggingface.co/{}/resolve/{}/{file}",
            model.repo, model.revision
        );
        download(&url, &dir.join(file), *size, sha)?;
    }
    Ok(dir)
}

/// One book of the list of the check of a book (`corpus/listening-books.json`).
#[derive(Debug, Clone)]
pub struct Book {
    pub id: String,
    pub language: String,
    pub title: String,
    pub url: String,
    pub sha256: String,
}

/// The books of the list `list`.
pub fn book_list(list: &Path) -> Result<Vec<Book>, String> {
    let bytes = std::fs::read(list).map_err(|e| format!("{}: {e}", list.display()))?;
    let json: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", list.display()))?;
    let field = |book: &serde_json::Value, key: &str| {
        book[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{}: a book has no “{key}”", list.display()))
    };
    json["books"]
        .as_array()
        .ok_or_else(|| format!("{}: no “books”", list.display()))?
        .iter()
        .map(|book| {
            Ok(Book {
                id: field(book, "id")?,
                language: field(book, "language")?,
                title: field(book, "title")?,
                url: field(book, "url")?,
                sha256: field(book, "sha256")?,
            })
        })
        .collect()
}

/// The file of a book in the folder `books`.
pub fn book_file(books: &Path, book: &Book) -> PathBuf {
    books.join(format!("{}.epub", book.id))
}

/// Downloads the books of `list` (only those of the languages `languages`, if given)
/// into `books`, one book at a time, and checks each SHA-256. A book whose SHA-256 the
/// list does not give yet downloads, and its SHA-256 is printed for the list.
pub fn books(list: &Path, books: &Path, languages: Option<&[String]>) -> Result<(), String> {
    for book in book_list(list)? {
        if languages.is_some_and(|l| !l.contains(&book.language)) {
            continue;
        }
        let dest = book_file(books, &book);
        download(&book.url, &dest, 0, &book.sha256)?;
        if book.sha256.is_empty() {
            println!("{}\t{}", book.id, sha256_file(&dest)?);
        }
        eprintln!("book {} ({}) ready", book.id, book.title);
    }
    Ok(())
}
