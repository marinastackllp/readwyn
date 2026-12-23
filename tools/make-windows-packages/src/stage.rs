use std::path::{Path, PathBuf};

pub const FONT_LICENCES: [&str; 7] = [
    "OFL-atkinsonhyperlegible.txt",
    "OFL-geist.txt",
    "OFL-lexend.txt",
    "OFL-literata.txt",
    "OFL-noto-tamil.txt",
    "OFL-noto-sans-cjk.txt",
    "OFL-noto-serif-cjk.txt",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub from: PathBuf,
    pub to: String,
    pub part: Part,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    App,
    Listening,
}

pub const CLI: &str = "readwyn-cli.exe";

pub const ESPEAK_DIR: &str = "windows-x86_64";

pub const ONNXRUNTIME_DIR: &str = ".tools/windows/onnxruntime";

pub fn entries(repo: &Path, release: &Path, tiles: &[String]) -> Vec<Entry> {
    let app = |from: PathBuf, to: &str| Entry {
        from,
        to: to.to_owned(),
        part: Part::App,
    };
    let listening = |from: PathBuf, to: &str| Entry {
        from,
        to: to.to_owned(),
        part: Part::Listening,
    };
    let mut out = vec![
        app(release.join("readwyn.exe"), "readwyn.exe"),
        app(release.join(CLI), CLI),
        app(repo.join("LICENSE"), r"licences\Readwyn.txt"),
    ];
    let ort = repo.join(ONNXRUNTIME_DIR);
    out.push(listening(ort.join("onnxruntime.dll"), "onnxruntime.dll"));
    for name in ["LICENSE", "ThirdPartyNotices.txt"] {
        out.push(listening(
            ort.join(name),
            &format!(r"licences\onnxruntime\{name}"),
        ));
    }
    let espeak = repo.join(".tools/espeak/out");
    out.push(listening(
        espeak.join(ESPEAK_DIR).join("espeak-ng.exe"),
        "espeak-ng.exe",
    ));
    for name in ["COPYING", "SOURCE.txt"] {
        out.push(listening(
            espeak.join(name),
            &format!(r"licences\espeak-ng\{name}"),
        ));
    }
    let fonts = repo.join("crates/ryn-ui/assets/fonts");
    for name in FONT_LICENCES {
        out.push(app(fonts.join(name), &format!(r"licences\fonts\{name}")));
    }
    let brand = repo.join("design/brand/windows");
    let mut tiles: Vec<&String> = tiles.iter().filter(|t| t.ends_with(".png")).collect();
    tiles.sort();
    for name in tiles {
        out.push(app(brand.join(name), &format!(r"assets\{name}")));
    }
    out
}

pub fn package_name(version: &str, test: bool) -> String {
    let suffix = if test { "-test" } else { "" };
    format!("Readwyn_{version}_x64{suffix}.msix")
}

pub fn pe_subsystem(image: &[u8]) -> Option<u16> {
    use ryn_parse::bytes::{le_u16, le_u32};
    if !image.starts_with(b"MZ") {
        return None;
    }
    let pe = le_u32(image, 0x3c)? as usize;
    if image.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    le_u16(image, pe.checked_add(4 + 20 + 68)?)
}

pub fn is_desktop_program(image: &[u8]) -> bool {
    pe_subsystem(image) == Some(2)
}

pub fn is_console_program(image: &[u8]) -> bool {
    pe_subsystem(image) == Some(3)
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;
