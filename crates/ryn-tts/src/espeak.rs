//! espeak-ng drops the punctuation, and the voices pause at the marks: so each clause goes alone,
//! and its mark goes back after its IPA.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ryn_api::child::ChildError;

use crate::TtsError;

const CLAUSE_DEADLINE: Duration = Duration::from_secs(10);

fn is_mark(c: char) -> bool {
    matches!(c, ',' | '.' | ';' | ':' | '!' | '?' | '…') || is_full_width_mark(c)
}

fn is_full_width_mark(c: char) -> bool {
    matches!(c, '，' | '。' | '；' | '：' | '！' | '？' | '、')
}

fn is_closer(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '»' | '«' | '”' | '“' | '’' | '‘' | '›' | '‹' | ')' | ']'
    )
}

pub fn clauses(text: &str) -> Vec<(&str, Option<char>)> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        let next = chars.get(i + 1).map(|&(_, n)| n);
        let closers = chars[i + 1..]
            .iter()
            .take_while(|&&(_, n)| is_closer(n))
            .count();
        let after = chars.get(i + 1 + closers).map(|&(_, n)| n);
        let ends = is_full_width_mark(c) || (is_mark(c) && after.is_none_or(char::is_whitespace));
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

/// espeak-ng puts language switches around a word of another language: "(en)wˈɜːld(fr)".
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

const PROGRAM: &str = if cfg!(windows) {
    "espeak-ng.exe"
} else {
    "espeak-ng"
};

pub fn find() -> Option<(PathBuf, Option<PathBuf>)> {
    if let Some(program) = ryn_knobs::ESPEAK.var_os() {
        let data = ryn_knobs::ESPEAK_DATA.var_os().map(PathBuf::from);
        return Some((PathBuf::from(program), data));
    }
    if let Some(helper) = std::env::current_exe().ok().and_then(|exe| helper_of(&exe)) {
        return Some((helper, None));
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(PROGRAM))
        .find(|p| p.is_file())
        .map(|p| (p, None))
}

fn helper_of(app: &Path) -> Option<PathBuf> {
    let helpers: &[&str] = if cfg!(windows) {
        &[PROGRAM]
    } else {
        &["../Helpers/espeak-ng", "../lib/readwyn/espeak-ng"]
    };
    // On macOS, `current_exe` gives the link that started the program.
    let real = app.canonicalize().ok().filter(|_| cfg!(unix));
    let dir = real.as_deref().unwrap_or(app).parent()?;
    helpers.iter().map(|h| dir.join(h)).find(|h| h.is_file())
}

#[derive(Debug, Clone)]
pub struct Espeak {
    program: PathBuf,
    data: Option<PathBuf>,
    voice: String,
    pinyin: bool,
}

impl Espeak {
    pub fn new(voice: &str, pack: Option<&Path>) -> Option<Espeak> {
        let (program, data) = find()?;
        // `run` starts the program in its data folder, where a relative path does not find it.
        let program = std::path::absolute(program).ok()?;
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

    pub fn pinyin(voice: &str, pack: Option<&Path>) -> Option<Espeak> {
        Some(Espeak {
            pinyin: true,
            ..Espeak::new(voice, pack)?
        })
    }

    pub fn is_pinyin(&self) -> bool {
        self.pinyin
    }

    pub fn data(&self) -> Option<&Path> {
        self.data.as_deref()
    }

    pub fn phonemes(&self, text: &str) -> Result<String, TtsError> {
        let mut out = String::new();
        let mut text = text.to_owned();
        // espeak-ng reads the text after "[[" as phoneme codes.
        while text.contains("[[") {
            text = text.replace("[[", "[");
        }
        for (clause, mark) in clauses(&text) {
            let mut ipa = if self.pinyin {
                self.run(&crate::pinyin::with_codes(clause))?
            } else {
                self.run(clause)?
            };
            if self.voice == "ru" {
                ipa = crate::phonemes::russian_ipa(clause, &ipa);
            }
            if ipa.is_empty() && mark.is_none() {
                continue;
            }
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

    fn run(&self, clause: &str) -> Result<String, TtsError> {
        let mut command = Command::new(&self.program);
        // Without CREATE_NO_WINDOW, a console window flashes for each clause.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let form = if self.pinyin { "-x" } else { "--ipa" };
        command.args(["-q", form, "-v", &self.voice]);
        if let Some(data) = &self.data {
            // espeak-ng.exe loses each letter of an argument outside the ANSI code page of Windows.
            command.arg("--path=.").current_dir(data);
        }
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
            .map(|line| {
                if self.pinyin {
                    crate::pinyin::symbols(&crate::pinyin::mandarin(line))
                } else {
                    clean(line)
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
