//! The files of the package: where each one comes from in the checkout, and where it goes
//! in the package.

use std::path::{Path, PathBuf};

/// The licences of the fonts that the app embeds and downloads (`crates/ryn-ui/assets/fonts/`).
pub const FONT_LICENCES: [&str; 7] = [
    "OFL-atkinsonhyperlegible.txt",
    "OFL-geist.txt",
    "OFL-lexend.txt",
    "OFL-literata.txt",
    "OFL-noto-tamil.txt",
    "OFL-noto-sans-cjk.txt",
    "OFL-noto-serif-cjk.txt",
];

/// One file of the package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The file in the checkout.
    pub from: PathBuf,
    /// The path in the package, with `\`.
    pub to: String,
    /// The part of the app that the file is for.
    pub part: Part,
}

/// What a missing file stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The app: the package cannot be made without it.
    App,
    /// Listening (`onnxruntime.dll`, `espeak-ng.exe`): a check package without listening
    /// can leave it out (`--without-listening`).
    Listening,
}

/// The console program of the command line (`crates/ryn-cli-launcher`, `docs/engine/cli.md`). It
/// runs `readwyn.exe --cli` in the terminal that started it, and the manifest gives it the
/// alias `readwyn-cli.exe`.
pub const CLI: &str = "readwyn-cli.exe";

/// The folder of the build of `espeak-ng.exe` in `.tools/espeak/out`
/// (`espeak-build windows`).
pub const ESPEAK_DIR: &str = "windows-x86_64";

/// The folder of ONNX Runtime that the driver unpacks from its NuGet package
/// (`tools/windows-driver/src/package.rs`).
pub const ONNXRUNTIME_DIR: &str = ".tools/windows/onnxruntime";

/// The files of the package. `release` is the folder of the release build
/// (`target/release`), and `tiles` the names of the files in `design/brand/windows/`.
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
        // The licence of Readwyn (GPL-3.0) goes with each copy of the program.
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

/// The name of the package file: `Readwyn_<version>_x64.msix`, and
/// `Readwyn_<version>_x64-test.msix` for the signed copy of the checks.
pub fn package_name(version: &str, test: bool) -> String {
    let suffix = if test { "-test" } else { "" };
    format!("Readwyn_{version}_x64{suffix}.msix")
}

/// The subsystem of a PE image (`IMAGE_OPTIONAL_HEADER::Subsystem`): 2 is a program of the
/// desktop, 3 a console program. `None` if `image` is no PE image.
pub fn pe_subsystem(image: &[u8]) -> Option<u16> {
    use ryn_parse::bytes::{le_u16, le_u32};
    if !image.starts_with(b"MZ") {
        return None;
    }
    let pe = le_u32(image, 0x3c)? as usize;
    if image.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    // The signature, the COFF header of 20 bytes, then the subsystem at 68 of the optional
    // header.
    le_u16(image, pe.checked_add(4 + 20 + 68)?)
}

/// True if `image` is a program of the desktop: a console program opens a console window
/// beside the app (`docs/platforms/windows.md`, "The package").
pub fn is_desktop_program(image: &[u8]) -> bool {
    pe_subsystem(image) == Some(2)
}

/// True if `image` is a console program: a program of the desktop gets no console, so the
/// terminal does not wait for it and sees none of its output.
pub fn is_console_program(image: &[u8]) -> bool {
    pe_subsystem(image) == Some(3)
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;
