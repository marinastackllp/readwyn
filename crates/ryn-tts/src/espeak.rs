//! espeak-ng as a separate program (the decision: `docs/information/listening.md`,
//! "Downloads, licences, and the clean room").
//!
//! espeak-ng is a project of its own, with its own licence (GPL-3.0). Readwyn does not link
//! it, so espeak-ng stays a separate program (`README.md`, "Licence"): Readwyn runs the
//! program `espeak-ng -q --ipa -v VOICE` through `ryn_api::child::run`, with a
//! deadline for each clause (`CLAUSE_DEADLINE`), and reads its output. The Piper voices
//! and the Kokoro voices of languages other than English learned the IPA of espeak-ng.
//!
//! - espeak-ng writes one line for each clause and drops the punctuation. The voices
//!   pause at the marks, so Readwyn sends one clause at a time ([`clauses`]) and puts its
//!   mark after its IPA.
//! - A word of another language gets a language switch, "(en)wˈɜːld(fr)". [`clean`]
//!   takes the switches out.
//! - [`find`] gives the program: `READWYN_ESPEAK`, else the copy in the app (macOS:
//!   `Contents/Helpers/espeak-ng`; Linux: `/usr/lib/readwyn/espeak-ng`; Windows:
//!   `espeak-ng.exe` beside `readwyn.exe`), else
//!   `espeak-ng` of `PATH`. The app carries no data: each download of voices brings the
//!   `espeak-ng-data` of its languages ([`crate::catalog::Pack::all_files`]), and
//!   [`Espeak::new`] reads the folder of the pack.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ryn_api::child::ChildError;

use crate::TtsError;

/// The longest wait for espeak-ng on one clause: 10 s. A clause takes some milliseconds; a
/// program that hangs is killed, and the clause fails.
const CLAUSE_DEADLINE: Duration = Duration::from_secs(10);

/// The marks that end a clause.
fn is_mark(c: char) -> bool {
    matches!(c, ',' | '.' | ';' | ':' | '!' | '?' | '…') || is_full_width_mark(c)
}

/// The marks of Chinese and Japanese, which no space follows.
fn is_full_width_mark(c: char) -> bool {
    matches!(c, '，' | '。' | '；' | '：' | '！' | '？' | '、')
}

/// A quote or a bracket that closes: a mark before it ends its clause.
fn is_closer(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '»' | '«' | '”' | '“' | '’' | '‘' | '›' | '‹' | ')' | ']'
    )
}

/// The clauses of `text`, each with the mark that ends it. A mark ends a clause only
/// before a space or the end, after any closing quotes or brackets: "3.50", "1,000", and
/// "U.S." stay in one clause, and the "?" of `вечером?" спросил` ends its clause. The
/// text of a clause is trimmed, and an empty clause is left out.
pub fn clauses(text: &str) -> Vec<(&str, Option<char>)> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        let next = chars.get(i + 1).map(|&(_, n)| n);
        // The closing quotes and brackets after the mark go with it.
        let closers = chars[i + 1..]
            .iter()
            .take_while(|&&(_, n)| is_closer(n))
            .count();
        let after = chars.get(i + 1 + closers).map(|&(_, n)| n);
        let ends = is_full_width_mark(c) || (is_mark(c) && after.is_none_or(char::is_whitespace));
        // "U.S." before a space: a stop after a single letter that a stop comes before
        // is part of an abbreviation.
        let abbreviation = c == '.'
            && i >= 2
            && chars[i - 1].1.is_alphabetic()
            && chars[i - 2].1 == '.'
            && next.is_some();
        if ends && !abbreviation {
            let clause = text[start..at].trim();
            if !clause.is_empty() {
                out.push((clause, Some(c)));
            }
            if !is_full_width_mark(c) {
                i += closers;
            }
            start = chars.get(i + 1).map_or(text.len(), |&(at, _)| at);
        }
        i += 1;
    }
    let rest = text[start..].trim();
    if !rest.is_empty() {
        out.push((rest, None));
    }
    out
}

/// One line of espeak-ng without its language switches ("(en)") and outer spaces.
pub fn clean(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '(' {
            let mut tag = String::new();
            for d in chars.by_ref() {
                if d == ')' {
                    break;
                }
                tag.push(d);
            }
            // A switch is a short tag of letters and dashes: "en", "en-us".
            if tag.chars().all(|d| d.is_ascii_alphabetic() || d == '-') {
                continue;
            }
            out.push('(');
            out.push_str(&tag);
            out.push(')');
            continue;
        }
        out.push(c);
    }
    out.trim().to_owned()
}

/// The voice of espeak-ng for a Kokoro voice of `tag`: the one that Kokoro's language
/// codes name. `None` for a language that Kokoro does not speak through espeak-ng.
pub fn kokoro_voice(tag: &str) -> Option<&'static str> {
    Some(match crate::catalog::primary(tag).as_str() {
        "es" => "es",
        "fr" => "fr-fr",
        "pt" => "pt-br",
        "it" => "it",
        "hi" => "hi",
        _ => return None,
    })
}

/// The name of the program: `espeak-ng`, or `espeak-ng.exe` on Windows.
const PROGRAM: &str = if cfg!(windows) {
    "espeak-ng.exe"
} else {
    "espeak-ng"
};

/// Where the program and its data are: `(program, data)`. `data` is the folder that
/// holds `espeak-ng-data`, for `--path`; `None` uses the data that the program knows. The
/// knobs [`ryn_knobs::ESPEAK`] and [`ryn_knobs::ESPEAK_DATA`] win, else the helper beside the
/// program, else the `PATH`.
pub fn find() -> Option<(PathBuf, Option<PathBuf>)> {
    if let Some(program) = ryn_knobs::ESPEAK.var_os() {
        let data = ryn_knobs::ESPEAK_DATA.var_os().map(PathBuf::from);
        return Some((PathBuf::from(program), data));
    }
    let exe = std::env::current_exe().ok();
    let dir = exe.as_deref().and_then(Path::parent);
    if let Some(dir) = dir {
        // The macOS app, the Linux packages (`/usr/bin/readwyn`), then the Windows package
        // (beside `readwyn.exe`).
        let helpers: &[&str] = if cfg!(windows) {
            &[PROGRAM]
        } else {
            &["../Helpers/espeak-ng", "../lib/readwyn/espeak-ng"]
        };
        for helper in helpers {
            let helper = dir.join(helper);
            if helper.is_file() {
                return Some((helper, None));
            }
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(PROGRAM))
        .find(|p| p.is_file())
        .map(|p| (p, None))
}

/// espeak-ng with one voice.
#[derive(Debug, Clone)]
pub struct Espeak {
    program: PathBuf,
    data: Option<PathBuf>,
    voice: String,
    /// Pinyin from the codes of `-x` ([`crate::pinyin`]) in place of IPA.
    pinyin: bool,
}

impl Espeak {
    /// The program with `voice` ("fr-fr"), if [`find`] finds it. If `pack` (the folder
    /// of a pack) holds `espeak-ng-data`, the program reads that data.
    pub fn new(voice: &str, pack: Option<&Path>) -> Option<Espeak> {
        let (program, data) = find()?;
        let data = pack
            .filter(|p| p.join("espeak-ng-data").is_dir())
            .map(Path::to_path_buf)
            .or(data);
        Some(Espeak {
            program,
            data,
            voice: voice.to_owned(),
            pinyin: false,
        })
    }

    /// The program with `voice` ("cmn"), for a voice that learned pinyin.
    pub fn pinyin(voice: &str, pack: Option<&Path>) -> Option<Espeak> {
        Some(Espeak {
            pinyin: true,
            ..Espeak::new(voice, pack)?
        })
    }

    /// The folder whose `espeak-ng-data` the program reads; `None` for its own data.
    pub fn data(&self) -> Option<&Path> {
        self.data.as_deref()
    }

    /// The IPA of `text`: the IPA of each clause, with its mark, joined by spaces. For a
    /// voice of pinyin, the symbols of each clause, with its mark and a pad.
    pub fn phonemes(&self, text: &str) -> Result<String, TtsError> {
        let mut out = String::new();
        let text = if self.pinyin {
            crate::pinyin::numbers(text)
        } else {
            text.to_owned()
        };
        for (clause, mark) in clauses(&text) {
            let mut ipa = self.run(clause)?;
            if self.voice == "ru" {
                ipa = crate::phonemes::russian_ipa(clause, &ipa);
            }
            if ipa.is_empty() && mark.is_none() {
                continue;
            }
            // Pinyin has its own pads ([`crate::pinyin::symbols`]): a pad follows the mark
            // in place of a space.
            if !out.is_empty() && !self.pinyin {
                out.push(' ');
            }
            out.push_str(&ipa);
            if let Some(mark) = mark {
                out.push(mark);
                if self.pinyin {
                    out.push('_');
                }
            }
        }
        Ok(out)
    }

    /// The IPA of one clause: the lines of the output, cleaned, joined by spaces.
    fn run(&self, clause: &str) -> Result<String, TtsError> {
        let mut command = Command::new(&self.program);
        // Without CREATE_NO_WINDOW, a console window flashes for each clause on Windows.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let form = if self.pinyin { "-x" } else { "--ipa" };
        command.args(["-q", form, "-v", &self.voice]);
        if let Some(data) = &self.data {
            command.arg(format!("--path={}", data.display()));
        }
        // The input and the outputs go through their own threads, so that a long clause
        // cannot fill a pipe and block espeak-ng.
        let output = ryn_api::child::run(&mut command, Some(clause.as_bytes()), CLAUSE_DEADLINE)
            .map_err(|error| match error {
                ChildError::NotStarted(e) => {
                    // Not UI text: an error of espeak-ng, for developers.
                    TtsError::Phonemes(format!("espeak-ng does not start: {e}"))
                }
                // Not UI text: an error of espeak-ng, for developers.
                other => TtsError::Phonemes(format!("espeak-ng: {other}")),
            })?;
        if !output.status.success() {
            return Err(TtsError::Phonemes(format!(
                // Not UI text: an error of espeak-ng, for developers.
                "espeak-ng: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(text
            .lines()
            .map(clean)
            .map(|line| {
                if self.pinyin {
                    crate::pinyin::symbols(&line)
                } else {
                    line
                }
            })
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(if self.pinyin { "" } else { " " }))
    }
}

#[cfg(test)]
#[path = "espeak_tests.rs"]
mod tests;
