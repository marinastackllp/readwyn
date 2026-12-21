//! Makes `corpus/pdf/baseline.json`: converts each corpus PDF with calibre and measures it.
//!
//! The corpus is in the private repository (`ryn_test_rules::private`). The tool reads and
//! writes the folder `corpus/pdf` of the clone of the private repository, not the folder of
//! the private files: that folder is a copy of one commit, and nothing writes to it. The new
//! baseline reaches the tests after a commit in the private repository, a new commit hash
//! in `tools/private-files.commit`, and `tools/private-files fetch`.
//!
//! For each PDF of `corpus/pdf/manifest.json`, this tool runs:
//!
//! ```text
//! ebook-convert IN.pdf OUT.epub --enable-heuristics --pdf-engine calibre
//! ebook-convert IN.pdf OUT.epub --enable-heuristics --pdf-engine pdftohtml
//! ```
//!
//! It measures both outputs with `pdf-measure` (`crates/ryn-pdf-eval`) against the
//! reference edition. The baseline of the book is the run with the lower word error rate
//! (the first engine on a tie). The tool records the calibre version, the wall-clock time
//! of each run, and every measure. calibre runs as a black box (`docs/clean-room/README.md`).
//!
//! The calibre runs go one at a time, so the times do not disturb each other. A run that
//! takes longer than the time limit (`--timeout`, 300 seconds by default) stops; the file
//! records it as timed out, and the baseline of the book is the other run. If both runs
//! time out, calibre gives no book: the baseline is the measures of an empty EPUB (each
//! reference word is an error), with the engine "none". The tool writes the file after
//! each book and goes on from the books that the file already has (with the same calibre
//! version), unless `--fresh` is given. The file has the form of Python's
//! `json.dump(indent=1, ensure_ascii=False)` (`json`).

pub mod json;

use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use json::{Json, dumps, parse};

pub type Result<T> = std::result::Result<T, String>;

pub const EBOOK_CONVERT: &str = "/opt/homebrew/bin/ebook-convert";
pub const ENGINES: [&str; 2] = ["calibre", "pdftohtml"];

pub const USAGE: &str = "usage: ryn-pdf-baseline [--only N[,N...]] [--keep DIR] [--corpus DIR] \
                         [--timeout S] [--fresh]";

#[derive(Debug)]
pub struct Options {
    /// The ebook numbers to run.
    pub only: Option<Vec<i64>>,
    pub keep: Option<PathBuf>,
    /// The corpus folder (default `corpus/pdf` of the clone of the private repository).
    pub corpus: Option<PathBuf>,
    /// The seconds of each calibre run, as the file records them: the default is the
    /// integer 300, a value of `--timeout` is a float.
    pub timeout: Json,
    pub fresh: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            only: None,
            keep: None,
            corpus: None,
            timeout: Json::Int("300".into()),
            fresh: false,
        }
    }
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options> {
        let mut options = Options::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let (name, inline) = match arg.split_once('=') {
                Some((name, value)) if name.starts_with("--") => {
                    (name.to_string(), Some(value.to_string()))
                }
                _ => (arg.clone(), None),
            };
            let mut value = || {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .ok_or_else(|| format!("{name} needs a value\n{USAGE}"))
            };
            match name.as_str() {
                "--only" => {
                    let numbers = value()?
                        .split(',')
                        .map(|n| n.trim().parse::<i64>())
                        .collect::<std::result::Result<Vec<_>, _>>()
                        .map_err(|_| format!("--only takes numbers\n{USAGE}"))?;
                    options.only = Some(numbers);
                }
                "--keep" => options.keep = Some(PathBuf::from(value()?)),
                "--corpus" => options.corpus = Some(PathBuf::from(value()?)),
                "--timeout" => {
                    let seconds: f64 = value()?
                        .trim()
                        .parse()
                        .map_err(|_| format!("--timeout takes seconds\n{USAGE}"))?;
                    options.timeout = Json::Float(seconds);
                }
                "--fresh" if inline.is_none() => options.fresh = true,
                _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
            }
        }
        Ok(options)
    }

    pub fn timeout_seconds(&self) -> f64 {
        self.timeout.as_f64().unwrap_or(300.0)
    }
}

/// Seconds rounded to three places, as Python's `round(seconds, 3)` gives them.
pub fn seconds(x: f64) -> Json {
    Json::Float(format!("{x:.3}").parse().unwrap_or(x))
}

/// The runs of one book, by engine, in the order of the runs.
#[derive(Clone, Debug)]
pub struct Runs(pub Json);

impl Default for Runs {
    fn default() -> Self {
        Runs(Json::Object(Vec::new()))
    }
}

impl Runs {
    /// Sets a field of the run of `engine`, and adds the run if it is new.
    pub fn set(&mut self, engine: &str, key: &str, value: Json) {
        let mut run = self
            .0
            .get(engine)
            .cloned()
            .unwrap_or(Json::Object(Vec::new()));
        run.set(key, value);
        self.0.set(engine, run);
    }

    pub fn get(&self, engine: &str, key: &str) -> Option<&Json> {
        self.0.get(engine)?.get(key)
    }

    fn engines(&self) -> Vec<&str> {
        match &self.0 {
            Json::Object(fields) => fields.iter().map(|(k, _)| k.as_str()).collect(),
            _ => Vec::new(),
        }
    }

    /// The run with measures and the lowest word error rate; the first on a tie.
    pub fn best(&self) -> Option<String> {
        let mut best: Option<(&str, f64)> = None;
        for engine in self.engines() {
            let Some(wer) = self
                .get(engine, "measures")
                .and_then(|m| m.get("word_error_rate"))
                .and_then(Json::as_f64)
            else {
                continue;
            };
            if best.is_none_or(|(_, low)| wer < low) {
                best = Some((engine, wer));
            }
        }
        best.map(|(engine, _)| engine.to_string())
    }
}

pub fn to_run(
    manifest: &[i64],
    have: &HashSet<i64>,
    only: Option<&[i64]>,
    fresh: bool,
) -> Vec<i64> {
    manifest
        .iter()
        .copied()
        .filter(|n| match only {
            Some(only) => only.contains(n),
            None => fresh || !have.contains(n),
        })
        .collect()
}

pub fn line(number: i64, best: &str, runs: &Runs) -> String {
    let f = |key: &str| {
        runs.get(best, "measures")
            .and_then(|m| m.get(key))
            .and_then(Json::as_f64)
            .unwrap_or(f64::NAN)
    };
    let late: Vec<&str> = ENGINES
        .into_iter()
        .filter(|e| runs.get(e, "timed_out") == Some(&Json::Bool(true)))
        .collect();
    let note = if late.is_empty() {
        String::new()
    } else {
        format!("  (timed out: {})", late.join(", "))
    };
    let secs = runs
        .get(best, "seconds")
        .and_then(Json::as_f64)
        .unwrap_or(f64::NAN);
    format!(
        "{number:>6} {best:<9} {secs:7.1}s  WER {:.4}  F1 {:.3}{note}",
        f("word_error_rate"),
        f("paragraph_f1")
    )
}

pub fn baseline(version: &str, books: &BTreeMap<i64, Json>) -> Json {
    Json::Object(vec![
        ("calibre".into(), Json::Str(version.into())),
        (
            "commands".into(),
            Json::Array(
                ENGINES
                    .iter()
                    .map(|e| {
                        Json::Str(format!(
                            "ebook-convert IN.pdf OUT.epub --enable-heuristics --pdf-engine {e}"
                        ))
                    })
                    .collect(),
            ),
        ),
        (
            "books".into(),
            Json::Array(books.values().cloned().collect()),
        ),
    ])
}

pub fn write(path: &Path, version: &str, books: &BTreeMap<i64, Json>) -> Result<()> {
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let text = dumps(&baseline(version, books)) + "\n";
    std::fs::write(&partial, text).map_err(|e| format!("{}: {e}", path.display()))?;
    std::fs::rename(&partial, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn tail(text: &str, n: usize) -> &str {
    let count = text.chars().count();
    match text.char_indices().nth(count.saturating_sub(n)) {
        Some((at, _)) if count > n => &text[at..],
        _ => text,
    }
}

fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

/// Runs calibre (`program`). Returns the wall-clock seconds, or `None` if the run timed
/// out.
pub fn run_calibre(
    program: &Path,
    pdf: &Path,
    out: &Path,
    engine: &str,
    timeout: f64,
) -> Result<Option<f64>> {
    let start = Instant::now();
    let mut child = Command::new(program)
        .arg(pdf)
        .arg(out)
        .args(["--enable-heuristics", "--pdf-engine", engine])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", program.display()))?;
    let stdout = drain(child.stdout.take().expect("a pipe"));
    let stderr = drain(child.stderr.take().expect("a pipe"));
    let deadline = start + Duration::from_secs_f64(timeout);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            // ebook-convert runs workers of its own; stop them too.
            let _ = Command::new("pkill")
                .arg("-f")
                .arg(pdf)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let seconds = start.elapsed().as_secs_f64();
    let stdout = String::from_utf8_lossy(&stdout.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&stderr.join().unwrap_or_default()).into_owned();
    if !status.success() || !out.exists() {
        let text = if stderr.is_empty() { &stdout } else { &stderr };
        return Err(format!(
            "ebook-convert ({engine}) failed: {}",
            tail(text, 500)
        ));
    }
    Ok(Some(seconds))
}

/// Writes a valid EPUB 3 without text: what a conversion that gives nothing scores.
pub fn empty_epub(path: &Path) -> Result<()> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let files = [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            "<?xml version=\"1.0\"?><container version=\"1.0\" \
             xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles>\
             <rootfile full-path=\"content.opf\" media-type=\"application/oebps-package+xml\"/>\
             </rootfiles></container>",
        ),
        (
            "content.opf",
            "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" \
             unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
             <dc:identifier id=\"id\">empty</dc:identifier><dc:title>Empty</dc:title>\
             <dc:language>und</dc:language></metadata><manifest>\
             <item id=\"t\" href=\"t.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"n\" href=\"t.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\
             </manifest><spine><itemref idref=\"t\"/></spine></package>",
        ),
        (
            "t.xhtml",
            "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head>\
             <title>Empty</title></head><body></body></html>",
        ),
    ];
    for (name, text) in files {
        zip.start_file(name, stored)
            .and_then(|_| zip.write_all(text.as_bytes()).map_err(Into::into))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    zip.finish()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(())
}

pub fn root() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

fn build_measure(root: &Path) -> Result<PathBuf> {
    let status = Command::new("cargo")
        .args([
            "build",
            "--release",
            "-q",
            "-p",
            "ryn-pdf-eval",
            "--bin",
            "pdf-measure",
        ])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build of pdf-measure: {status}"));
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .map(|t| if t.is_absolute() { t } else { root.join(t) })
        .unwrap_or_else(|| root.join("target"));
    Ok(target.join("release/pdf-measure"))
}

fn calibre_version() -> Result<String> {
    let out = Command::new(EBOOK_CONVERT)
        .arg("--version")
        .output()
        .map_err(|e| format!("{EBOOK_CONVERT}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{EBOOK_CONVERT} --version: {}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim()
        .lines()
        .next()
        .unwrap_or("")
        .to_string())
}

fn read_json(path: &Path) -> Result<Json> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

struct Entry {
    number: i64,
    slug: String,
    pdf: String,
    epub: String,
}

fn entries(manifest: &Json) -> Result<Vec<Entry>> {
    let Json::Array(items) = manifest else {
        return Err("the manifest is not a list".into());
    };
    items
        .iter()
        .map(|item| {
            let text = |key: &str| {
                item.get(key)
                    .and_then(Json::as_str)
                    .map(String::from)
                    .ok_or_else(|| format!("a manifest entry has no {key}"))
            };
            Ok(Entry {
                number: item
                    .get("number")
                    .and_then(Json::as_i64)
                    .ok_or("a manifest entry has no number")?,
                slug: text("slug")?,
                pdf: text("pdf")?,
                epub: text("epub")?,
            })
        })
        .collect()
}

pub fn run(options: &Options) -> Result<()> {
    let root = root();
    let corpus = match &options.corpus {
        Some(corpus) => corpus.clone(),
        None => ryn_test_rules::private::clone_folder(&root)?.join("corpus/pdf"),
    };
    let manifest = entries(&read_json(&corpus.join("manifest.json"))?)?;
    let baseline_path = corpus.join("baseline.json");
    let measure = build_measure(&root)?;
    let version = calibre_version()?;
    let mut books: BTreeMap<i64, Json> = BTreeMap::new();
    if baseline_path.exists() {
        let old = read_json(&baseline_path)?;
        if old.get("calibre").and_then(Json::as_str) == Some(version.as_str())
            && let Some(Json::Array(old_books)) = old.get("books")
        {
            for book in old_books {
                if let Some(n) = book.get("number").and_then(Json::as_i64) {
                    books.insert(n, book.clone());
                }
            }
        }
    }
    let numbers: Vec<i64> = manifest.iter().map(|e| e.number).collect();
    books.retain(|n, _| numbers.contains(n));
    let have: HashSet<i64> = books.keys().copied().collect();
    let plan = to_run(&numbers, &have, options.only.as_deref(), options.fresh);

    let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
    let out_dir = options
        .keep
        .clone()
        .unwrap_or_else(|| scratch.path().to_path_buf());
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let timeout = options.timeout_seconds();
    for entry in manifest.iter().filter(|e| plan.contains(&e.number)) {
        let number = entry.number;
        let pdf = corpus.join(&entry.pdf);
        let reference = corpus.join(&entry.epub);
        let mut runs = Runs::default();
        let mut outputs: Vec<(String, PathBuf)> = Vec::new();
        for engine in ENGINES {
            let out = out_dir.join(format!("{}-pg{number}-{engine}.epub", entry.slug));
            if out.exists() {
                std::fs::remove_file(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            }
            match run_calibre(Path::new(EBOOK_CONVERT), &pdf, &out, engine, timeout)? {
                None => {
                    runs.set(engine, "seconds", options.timeout.clone());
                    runs.set(engine, "timed_out", Json::Bool(true));
                }
                Some(s) => {
                    runs.set(engine, "seconds", seconds(s));
                    outputs.push((engine.to_string(), out));
                }
            }
        }
        if outputs.is_empty() {
            // Calibre gives nothing within the time limit: the baseline is an empty book.
            let empty = out_dir.join(format!("{}-pg{number}-none.epub", entry.slug));
            empty_epub(&empty)?;
            outputs.push(("none".into(), empty));
            runs.set("none", "seconds", options.timeout.clone());
        }
        let result = Command::new(&measure)
            .arg(&pdf)
            .arg(&reference)
            .args(outputs.iter().map(|(_, o)| o))
            .output()
            .map_err(|e| format!("{}: {e}", measure.display()))?;
        if !result.status.success() {
            return Err(format!(
                "pdf-measure failed for {number}: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        let stdout = String::from_utf8_lossy(&result.stdout);
        for ((engine, _), text) in outputs.iter().zip(stdout.trim().lines()) {
            runs.set(engine, "measures", parse(text)?);
        }
        let best = runs
            .best()
            .ok_or_else(|| format!("pdf-measure gave no measures for {number}"))?;
        let book = Json::Object(vec![
            ("number".into(), Json::Int(number.to_string())),
            ("pdf".into(), Json::Str(entry.pdf.clone())),
            ("engine".into(), Json::Str(best.clone())),
            (
                "seconds".into(),
                runs.get(&best, "seconds").cloned().unwrap_or(Json::Null),
            ),
            (
                "measures".into(),
                runs.get(&best, "measures").cloned().unwrap_or(Json::Null),
            ),
            ("runs".into(), runs.0.clone()),
        ]);
        books.insert(number, book);
        write(&baseline_path, &version, &books)?;
        println!("{}", line(number, &best, &runs));
        std::io::stdout().flush().ok();
    }
    write(&baseline_path, &version, &books)?;
    println!("wrote {} ({} books)", baseline_path.display(), books.len());
    Ok(())
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
