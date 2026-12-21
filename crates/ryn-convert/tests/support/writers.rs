//! The writers of section 3.4: third-party tools that write MOBI 6, AZW3, or combo files
//! from an EPUB.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{cache, sha256, tools, with_slot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Writer {
    Calibre,
    Kindling,
    Leotaku,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Output {
    Mobi6,
    Azw3,
    Combo,
}

impl Output {
    pub fn extension(self) -> &'static str {
        match self {
            Output::Mobi6 | Output::Combo => "mobi",
            Output::Azw3 => "azw3",
        }
    }
}

impl Writer {
    pub const ALL: [Writer; 3] = [Writer::Calibre, Writer::Kindling, Writer::Leotaku];

    pub fn name(self) -> &'static str {
        match self {
            Writer::Calibre => "calibre ebook-convert",
            Writer::Kindling => "kindling-cli",
            Writer::Leotaku => "leotaku/mobi",
        }
    }

    pub fn binary(self) -> PathBuf {
        match self {
            Writer::Calibre => PathBuf::from("/opt/homebrew/bin/ebook-convert"),
            Writer::Kindling => tools().join("kindling-cli"),
            Writer::Leotaku => tools().join("leotaku-mobi"),
        }
    }

    /// The formats that the writer writes, by the table of section 3.4.
    pub fn outputs(self) -> &'static [Output] {
        match self {
            Writer::Calibre | Writer::Kindling => &[Output::Mobi6, Output::Azw3, Output::Combo],
            Writer::Leotaku => &[Output::Azw3],
        }
    }

    /// The version that the writer reports, for the cache key. The cache records it. A
    /// system without the writer takes the version of the cache: the writers are macOS
    /// tools, and on Linux the tests read their outputs from the cache of the Mac
    /// (`docs/platforms/linux.md`): run `cargo test -p ryn-convert` on the Mac before the
    /// Linux run.
    pub fn version(self) -> String {
        let recorded = cache().join(format!("writer-version-{self:?}.txt"));
        let version = self.reported_version();
        if version.is_empty() {
            return std::fs::read_to_string(&recorded).unwrap_or_default();
        }
        if std::fs::read_to_string(&recorded).ok().as_deref() != Some(version.as_str()) {
            super::write_atomic(&recorded, version.as_bytes());
        }
        version
    }

    fn reported_version(self) -> String {
        let arg = match self {
            Writer::Calibre | Writer::Kindling => "--version",
            // Without the program (Linux, Windows): no version, so the cache gives it.
            Writer::Leotaku => {
                return std::fs::read(self.binary())
                    .map(|bytes| sha256(&bytes))
                    .unwrap_or_default();
            }
        };
        Command::new(self.binary())
            .arg(arg)
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_owned()
            })
            .unwrap_or_default()
    }

    /// Runs the writer without the cache. Returns the bytes of the output.
    pub fn run(self, output: Output, input: &Path) -> Result<Vec<u8>, String> {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let out = dir.path().join(format!("out.{}", output.extension()));
        let run = |command: &mut Command| -> Result<(), String> {
            let result = with_slot(|| command.output()).map_err(|e| format!("{e}"))?;
            if !result.status.success() {
                return Err(format!(
                    "exit {}: {}",
                    result.status,
                    String::from_utf8_lossy(&result.stderr)
                        .lines()
                        .last()
                        .unwrap_or("")
                ));
            }
            Ok(())
        };
        match (self, output) {
            (Writer::Calibre, Output::Mobi6) => run(Command::new(self.binary())
                .arg(input)
                .arg(&out)
                .args(["--mobi-file-type", "old"]))?,
            (Writer::Calibre, Output::Azw3) => {
                run(Command::new(self.binary()).arg(input).arg(&out))?
            }
            (Writer::Calibre, Output::Combo) => run(Command::new(self.binary())
                .arg(input)
                .arg(&out)
                .args(["--mobi-file-type", "both"]))?,
            (Writer::Kindling, Output::Azw3) => run(Command::new(self.binary())
                .arg("build")
                .arg(input)
                .arg("-o")
                .arg(&out)
                .arg("--no-validate"))?,
            (Writer::Kindling, Output::Combo) => run(Command::new(self.binary())
                .arg("build")
                .arg(input)
                .arg("-o")
                .arg(&out)
                .args(["--legacy-mobi", "--no-validate"]))?,
            (Writer::Kindling, Output::Mobi6) => {
                // The MOBI 6 part of its combo file, cut by the split tool.
                let combo = self.write(Output::Combo, input)?;
                let (mobi6, _) = ryn_convert::split_combo(&std::fs::read(combo).unwrap())
                    .map_err(|e| e.to_string())?;
                return Ok(mobi6);
            }
            (Writer::Leotaku, Output::Azw3) => {
                run(Command::new(self.binary()).arg(input).arg(&out))?
            }
            (w, o) => return Err(format!("{} does not write {o:?}", w.name())),
        }
        std::fs::read(&out).map_err(|e| format!("no output: {e}"))
    }

    /// Runs the writer, or takes its output from the cache. The cache key holds the
    /// input, the writer, its version, and the format.
    pub fn write(self, output: Output, input: &Path) -> Result<PathBuf, String> {
        let bytes = std::fs::read(input).map_err(|e| e.to_string())?;
        let key = sha256(
            format!(
                "{}|{:?}|{}|{:?}",
                sha256(&bytes),
                self,
                self.version(),
                output
            )
            .as_bytes(),
        );
        let path = cache().join(format!("writer-{key}.{}", output.extension()));
        if path.exists() {
            return Ok(path);
        }
        let data = self.run(output, input)?;
        super::write_atomic(&path, &data);
        Ok(path)
    }
}
