//! Checks the voices of `ryn-tts`.
//!
//! ```text
//! tts-check fetch [--tools DIR] [--packs ID,ID,...] [--whisper MODEL]
//! tts-check books [--list FILE] [--out DIR] [--languages L,L,...]
//! tts-check book --voice ID [--books FILE,FILE,...] [--words N] [--chapter-words N]
//!                [--pack SECONDS] [--tools DIR] [--whisper MODEL] [--out DIR]
//!                [--reuse UNITS.JSON]
//! tts-check rescore --units UNITS.JSON --out DIR
//! tts-check pronounce [--tools DIR] [--voices ID,ID,...] [--whisper MODEL] [--out FILE] [--wav DIR]
//! tts-check compare [--tools DIR] [--corpus DIR] [--words N] [--out FILE]
//! tts-check phonemes --tag TAG --text TEXT
//! ```
//!
//! - `fetch` downloads the packs of the catalog into `<tools>/tts/` and a Whisper model
//!   into `<tools>/whisper/`, and checks each file against its SHA-256.
//! - `books` downloads the books of the check of a book (default list
//!   `corpus/listening-books.json` of the private files, `ryn_test_rules::private`) into
//!   `<tools>/books/speech/`, one book at a time, and checks each SHA-256.
//! - `book` lets one voice read chapters of books through the path of the app, and
//!   compares what Whisper hears with the words of the books (`src/book.rs`). Without
//!   `--books`, it reads the books of the list in the language of the voice. The default
//!   is 3400 words of each book, at most 600 after each heading (more if a book has too
//!   few parts), windows of Whisper of 28 s, and the output folder `book-check/<voice>`.
//!   `--reuse` names the `units.json` of an earlier run of the same voice and the same
//!   Whisper model: a unit with the same voice input keeps the words that Whisper heard there.
//! - `rescore` scores the heard words of a `units.json` of `book` again, with the
//!   expected words of today, and writes `report.md` and `units.json` into DIR: two runs
//!   of `book` compare with the same expected words.
//! - `pronounce` lets each voice speak the test sentences of its language
//!   (`data/sentences/<language>.txt`), transcribes the audio with Whisper in that
//!   language, and writes the word error rate per voice and per sentence.
//! - `compare` phonemizes the frequent words of each language with `piper-plus-g2p` and
//!   with the program `espeak-ng`, and writes how often they differ. It also lists the
//!   symbols of the phonemizers that a voice drops. The words come from the books of the
//!   folder `--corpus` (default `corpus` of the private files).
//! - `phonemes` prints what each phonemizer of `ryn-tts` and espeak-ng make of one text
//!   in the language TAG ("fr-FR").
//!
//! `<tools>` is `$READWYN_TOOLS`, else `.tools`. The Whisper model is `large-v3-turbo`
//! unless `--whisper` names `small`.

mod book;
mod compare;
mod decoder;
mod fetch;
mod ipa;
mod pronounce;
mod whisper;
mod words;

use std::path::{Path, PathBuf};

const USAGE: &str = "usage: tts-check fetch|books|book|rescore|pronounce|compare|phonemes [options] (see the comment of src/main.rs)";

struct Args {
    command: String,
    flags: Vec<(String, String)>,
}

impl Args {
    fn parse() -> Result<Args, String> {
        let mut args = std::env::args().skip(1);
        let command = args.next().ok_or(USAGE)?;
        let mut flags = Vec::new();
        while let Some(flag) = args.next() {
            let Some(name) = flag.strip_prefix("--") else {
                return Err(format!("unexpected “{flag}”\n{USAGE}"));
            };
            let value = args
                .next()
                .ok_or_else(|| format!("--{name} needs a value"))?;
            flags.push((name.to_owned(), value));
        }
        Ok(Args { command, flags })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.flags
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    fn list(&self, name: &str) -> Option<Vec<String>> {
        self.get(name).map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
    }

    fn tools(&self) -> PathBuf {
        self.get("tools")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("READWYN_TOOLS").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from(".tools"))
    }

    fn check(&self, known: &[&str]) -> Result<(), String> {
        match self
            .flags
            .iter()
            .find(|(n, _)| !known.contains(&n.as_str()))
        {
            Some((n, _)) => Err(format!("unknown option --{n}\n{USAGE}")),
            None => Ok(()),
        }
    }
}

fn whisper_model(args: &Args) -> Result<&'static fetch::WhisperModel, String> {
    let name = args.get("whisper").unwrap_or("large-v3-turbo");
    fetch::whisper_model(name).ok_or_else(|| format!("no Whisper model “{name}”"))
}

/// The file or the folder `relative` of the private files (`ryn_test_rules::private`), or
/// the cause of their absence with the remedy.
fn private_file(relative: &str) -> Result<PathBuf, String> {
    Ok(ryn_test_rules::private::folder()?.join(relative))
}

/// The list of the books of the check of a book: `--list`, else the list of the private
/// files.
fn book_list(args: &Args) -> Result<PathBuf, String> {
    match args.get("list") {
        Some(list) => Ok(PathBuf::from(list)),
        None => private_file("corpus/listening-books.json"),
    }
}

/// The folder of the downloaded books: `--out` of `books`, else `<tools>/books/speech`.
fn book_folder(args: &Args, tools: &std::path::Path) -> PathBuf {
    match (args.command.as_str(), args.get("out")) {
        ("books", Some(out)) => PathBuf::from(out),
        _ => tools.join("books").join("speech"),
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse()?;
    let tools = args.tools();
    match args.command.as_str() {
        "fetch" => {
            args.check(&["tools", "packs", "whisper"])?;
            fetch::packs(&tools, args.list("packs").as_deref())?;
            let model = whisper_model(&args)?;
            fetch::whisper(&tools, model)?;
            Ok(())
        }
        "books" => {
            args.check(&["tools", "list", "out", "languages"])?;
            fetch::books(
                &book_list(&args)?,
                &book_folder(&args, &tools),
                args.list("languages").as_deref(),
            )
        }
        "book" => {
            args.check(&[
                "tools",
                "voice",
                "books",
                "words",
                "chapter-words",
                "pack",
                "whisper",
                "out",
                "list",
                "reuse",
            ])?;
            let voice = args.get("voice").ok_or("--voice needs a value")?.to_owned();
            let books = match args.list("books") {
                Some(files) => files.into_iter().map(PathBuf::from).collect(),
                None => {
                    let spec = ryn_tts::catalog::voice(&voice)
                        .ok_or_else(|| format!("no voice “{voice}”"))?;
                    let lang = ryn_tts::catalog::primary(spec.tag);
                    let folder = book_folder(&args, &tools);
                    fetch::book_list(&book_list(&args)?)?
                        .iter()
                        .filter(|b| b.language == lang)
                        .map(|b| fetch::book_file(&folder, b))
                        .collect()
                }
            };
            let number = |name: &str, default: usize| match args.get(name) {
                Some(n) => n.parse().map_err(|_| format!("--{name} {n}: not a number")),
                None => Ok(default),
            };
            let pack = match args.get("pack") {
                Some(n) => n.parse().map_err(|_| format!("--pack {n}: not a number"))?,
                None => 28.0,
            };
            let model = whisper_model(&args)?;
            let dir = fetch::whisper(&tools, model)?;
            book::run(&book::Options {
                out: PathBuf::from(
                    args.get("out")
                        .map_or_else(|| format!("book-check/{voice}"), str::to_owned),
                ),
                tools,
                voice,
                books,
                words: number("words", 3400)?,
                chapter_words: number("chapter-words", 600)?,
                pack,
                model: dir,
                model_name: model.name.to_owned(),
                reuse: args.get("reuse").map(PathBuf::from),
            })
        }
        "rescore" => {
            args.check(&["units", "out"])?;
            let units = args.get("units").ok_or("--units needs a value")?;
            let out = args.get("out").ok_or("--out needs a value")?;
            book::rescore(Path::new(units), Path::new(out))
        }
        "pronounce" => {
            args.check(&["tools", "voices", "whisper", "out", "wav"])?;
            let model = whisper_model(&args)?;
            let dir = fetch::whisper(&tools, model)?;
            pronounce::run(&pronounce::Options {
                tools,
                voices: args.list("voices"),
                model: dir,
                model_name: model.name.to_owned(),
                out: PathBuf::from(args.get("out").unwrap_or("pronounce.md")),
                wav: args.get("wav").map(PathBuf::from),
            })
        }
        "compare" => {
            args.check(&["tools", "corpus", "words", "out"])?;
            let words = match args.get("words") {
                Some(n) => n
                    .parse()
                    .map_err(|_| format!("--words {n}: not a number"))?,
                None => 1000,
            };
            compare::run(&compare::Options {
                tools,
                corpus: match args.get("corpus") {
                    Some(corpus) => PathBuf::from(corpus),
                    None => private_file("corpus")?,
                },
                words,
                out: PathBuf::from(args.get("out").unwrap_or("compare.md")),
            })
        }
        "phonemes" => {
            args.check(&["tag", "text"])?;
            let tag = args.get("tag").ok_or("--tag needs a value")?;
            let text = args.get("text").ok_or("--text needs a value")?;
            compare::show(tag, text)
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("tts-check: {e}");
        std::process::exit(1);
    }
}
