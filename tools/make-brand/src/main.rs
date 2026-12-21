//! Makes the Readwyn brand assets: the mark, the wordmark, the lockup, the app icon in
//! each accent, and the web, Linux, and Windows icons. It also draws the reading devices
//! that the device box of the app shows (`devices`), and the covers of the sample books of
//! the design boards and the captures (`covers`).
//!
//! The mark is the "Bookmark W": a ribbon bookmark whose notched end is a W. The
//! wordmark is "readwyn" in Manrope Bold. The lockup hangs the mark from the cap height,
//! so that its tails drop below the baseline. The app icon is the mark on a lit gradient
//! of the accent. Each accent icon is also an Icon Composer .icon, with the Dark, Clear,
//! and Tinted appearances of macOS 26.
//!
//! Usage:
//!     ryn-make-brand
//!     ryn-make-brand check
//!     ryn-make-brand publish-icons OUT
//!     ryn-make-brand devices
//!     ryn-make-brand covers
//!
//! `check`, and the test `the_committed_assets_are_what_the_program_makes`, compare each
//! committed asset but the `.icns` files with what the program makes.
//!
//! The tool writes the asset folders of design/brand/ (not its README.md) and
//! crates/ryn-ui/assets/icons/mark.svg. It reads the wordmark font from
//! crates/ryn-ui/assets/fonts/Manrope-Bold.ttf, and it needs macOS `iconutil` for the
//! .icns files.
//!
//! `publish-icons OUT` compiles the `.icon` of each accent but Cobalt with `actool`, writes
//! the files to upload into OUT/icons/, and writes their table in
//! crates/ryn-assets/src/accent_icons_table.rs (`publish`).
//!
//! `devices` writes the device drawings, `crates/ryn-ui/assets/devices/*.svg`. Run it after
//! a change to a model of `devices.rs`. It needs no macOS tool. Do not edit the drawings
//! by hand: change the model of a drawing in `devices.rs` and run the command again.
//!
//! `covers` writes the covers of the sample books of the design boards and the captures,
//! `design/quire/covers/*.jpg` (`covers.rs`). It needs no macOS tool.

mod covers;
mod devices;
mod icon_json;
mod publish;
mod raster;
mod svg;
mod theme;
mod wordmark;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use theme::{INK, THEMES, WHITE, theme};

const ICONSET: [(&str, u32); 10] = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
];

/// The sizes of the Linux icons, in px: the hicolor folders of the packages.
const LINUX_SIZES: [u32; 8] = [16, 24, 32, 48, 64, 128, 256, 512];

const FOLDERS: [&str; 7] = [
    "mark", "wordmark", "lockup", "app-icon", "web", "linux", "windows",
];
/// The sizes of `windows/readwyn.ico`: the icon of the program in Explorer, the taskbar, and
/// the title of a window, at each scale of the display.
const WINDOWS_ICO: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
/// The images of the package (MSIX): the name, the size of the image, and the size of the
/// icon in its middle. `Square44x44Logo` is the icon of Start and the taskbar; its
/// `targetsize` images are the sizes that the shell takes, and the `altform-unplated` ones
/// are the same images without a plate.
const WINDOWS_TILES: [(&str, u32, u32, u32); 17] = [
    ("StoreLogo.png", 50, 50, 50),
    ("Square44x44Logo.png", 44, 44, 44),
    ("Square44x44Logo.targetsize-16.png", 16, 16, 16),
    ("Square44x44Logo.targetsize-24.png", 24, 24, 24),
    ("Square44x44Logo.targetsize-32.png", 32, 32, 32),
    ("Square44x44Logo.targetsize-48.png", 48, 48, 48),
    ("Square44x44Logo.targetsize-256.png", 256, 256, 256),
    (
        "Square44x44Logo.targetsize-16_altform-unplated.png",
        16,
        16,
        16,
    ),
    (
        "Square44x44Logo.targetsize-24_altform-unplated.png",
        24,
        24,
        24,
    ),
    (
        "Square44x44Logo.targetsize-32_altform-unplated.png",
        32,
        32,
        32,
    ),
    (
        "Square44x44Logo.targetsize-48_altform-unplated.png",
        48,
        48,
        48,
    ),
    (
        "Square44x44Logo.targetsize-256_altform-unplated.png",
        256,
        256,
        256,
    ),
    ("Square71x71Logo.png", 71, 71, 48),
    ("Square150x150Logo.png", 150, 150, 96),
    ("Wide310x150Logo.png", 310, 150, 96),
    ("Square310x310Logo.png", 310, 310, 200),
    ("SplashScreen.png", 620, 300, 192),
];

fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

pub fn font_path() -> PathBuf {
    repo().join("crates/ryn-ui/assets/fonts/Manrope-Bold.ttf")
}

struct Writer {
    written: Vec<PathBuf>,
    /// True if the run compares each file with the file on disk and writes nothing.
    check: bool,
    /// The files whose data differs from the file on disk (a run with `check`).
    differ: Vec<PathBuf>,
}

impl Writer {
    fn write(&mut self, path: &Path, data: impl AsRef<[u8]>) -> Result<(), String> {
        if self.check {
            if std::fs::read(path).ok().as_deref() != Some(data.as_ref()) {
                self.differ.push(path.to_owned());
            }
            self.written.push(path.to_owned());
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
        }
        std::fs::write(path, data).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        self.written.push(path.to_owned());
        Ok(())
    }
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(files(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

/// Makes every asset. With `check`, writes nothing and returns the files whose data differs
/// from the committed file, and leaves out the `.icns` files, which need macOS `iconutil`.
fn run(check: bool) -> Result<Vec<PathBuf>, String> {
    let out = repo().join("design/brand");
    let rail_icon = repo().join("crates/ryn-ui/assets/icons/mark.svg");
    let mut w = Writer {
        written: Vec::new(),
        check,
        differ: Vec::new(),
    };

    w.write(&out.join("mark/readwyn-mark-black.svg"), svg::mark_svg(INK))?;
    w.write(
        &out.join("mark/readwyn-mark-white.svg"),
        svg::mark_svg(WHITE),
    )?;
    for (name, t) in &THEMES {
        w.write(
            &out.join(format!("mark/readwyn-mark-{name}.svg")),
            svg::mark_svg(t.mark),
        )?;
    }

    w.write(&rail_icon, svg::rail_icon_svg())?;

    let font =
        std::fs::read(font_path()).map_err(|e| format!("cannot read the wordmark font: {e}"))?;
    let word = wordmark::wordmark(&font)?;
    w.write(
        &out.join("wordmark/readwyn-wordmark-black.svg"),
        wordmark::word_svg(&word, INK),
    )?;
    w.write(
        &out.join("wordmark/readwyn-wordmark-white.svg"),
        wordmark::word_svg(&word, WHITE),
    )?;
    w.write(
        &out.join("lockup/readwyn-lockup-black.svg"),
        wordmark::lockup_svg(&word, INK, INK),
    )?;
    w.write(
        &out.join("lockup/readwyn-lockup-white.svg"),
        wordmark::lockup_svg(&word, WHITE, WHITE),
    )?;
    for (name, t) in &THEMES {
        w.write(
            &out.join(format!("lockup/readwyn-lockup-{name}.svg")),
            wordmark::lockup_svg(&word, t.mark, t.ink),
        )?;
    }
    let cobalt = theme("cobalt");
    let cobalt_lockup = wordmark::lockup_svg(&word, cobalt.mark, cobalt.ink);
    w.write(
        &out.join("lockup/readwyn-lockup-cobalt.png"),
        raster::png(&raster::render_width(&cobalt_lockup, 1200)?)?,
    )?;

    for (name, t) in &THEMES {
        let folder = out.join(format!("app-icon/{name}"));
        let artwork = svg::icon_svg(t);
        w.write(&folder.join(format!("readwyn-{name}.svg")), &artwork)?;
        w.write(
            &folder.join(format!("readwyn-{name}-1024.png")),
            raster::png(&raster::with_shadow(&raster::render(
                &artwork,
                svg::CANVAS,
            )?))?,
        )?;
        // The app shows this one in the Dock while the accent has no helper icon: 512 px is the
        // largest Dock tile on a Retina display.
        w.write(
            &folder.join(format!("readwyn-{name}-512.png")),
            raster::png(&raster::with_shadow(&raster::render(&artwork, 512)?))?,
        )?;
        // About Readwyn draws the icon at 128 pt: 256 px is 128 pt at 2x.
        w.write(
            &folder.join(format!("readwyn-{name}-256.png")),
            raster::png(&raster::with_shadow(&raster::render(&artwork, 256)?))?,
        )?;
        let (background, mark) = svg::layer_svgs(t);
        w.write(&folder.join("icon-composer/background.svg"), background)?;
        w.write(&folder.join("icon-composer/mark.svg"), &mark)?;
        w.write(
            &folder.join("Readwyn.icon/icon.json"),
            icon_json::icon_json(t),
        )?;
        w.write(&folder.join("Readwyn.icon/Assets/mark.svg"), &mark)?;

        let icns = folder.join(format!("readwyn-{name}.icns"));
        if w.check {
            w.written.push(icns);
            continue;
        }
        let tmp = tempfile::tempdir().map_err(|e| format!("no temporary folder: {e}"))?;
        let iconset = tmp.path().join(format!("readwyn-{name}.iconset"));
        std::fs::create_dir_all(&iconset).map_err(|e| e.to_string())?;
        for (file, size) in ICONSET {
            let image = raster::with_shadow(&raster::render(&artwork, size)?);
            std::fs::write(iconset.join(file), raster::png(&image)?).map_err(|e| e.to_string())?;
        }
        let status = Command::new("iconutil")
            .arg("-c")
            .arg("icns")
            .arg(&iconset)
            .arg("-o")
            .arg(&icns)
            .status()
            .map_err(|e| format!("cannot run iconutil: {e}"))?;
        if !status.success() {
            return Err(format!("iconutil failed for {name}"));
        }
        w.written.push(icns);
    }

    let web = out.join("web");
    let favicon = svg::tile_svg(cobalt, 64, 0.224);
    w.write(&web.join("favicon.svg"), &favicon)?;
    w.write(
        &web.join("favicon.ico"),
        raster::ico(&raster::render(&favicon, 256)?, &[16, 32, 48])?,
    )?;
    let full = svg::tile_svg(cobalt, 64, 0.0);
    w.write(
        &web.join("apple-touch-icon.png"),
        raster::png(&raster::render(&full, 180)?)?,
    )?;
    w.write(
        &web.join("icon-192.png"),
        raster::png(&raster::render(&full, 192)?)?,
    )?;
    w.write(
        &web.join("icon-512.png"),
        raster::png(&raster::render(&full, 512)?)?,
    )?;

    // The Linux icons: Cobalt, flat, for the menus of the desktop (the hicolor theme of
    // the packages, docs/platforms/linux.md).
    let linux = out.join("linux");
    let artwork = svg::icon_svg(cobalt);
    w.write(&linux.join("readwyn.svg"), &artwork)?;
    for size in LINUX_SIZES {
        w.write(
            &linux.join(format!("readwyn-{size}.png")),
            raster::png(&raster::render(&artwork, size)?)?,
        )?;
    }

    // The Windows icons: Cobalt, flat. `readwyn.ico` goes into the program as its icon
    // (`crates/ryn-app/build.rs`), and the tiles into the package (docs/platforms/windows.md,
    // "The package").
    let windows = out.join("windows");
    w.write(
        &windows.join("readwyn.ico"),
        raster::ico(&raster::render(&artwork, 256)?, &WINDOWS_ICO)?,
    )?;
    for (name, width, height, icon) in WINDOWS_TILES {
        let image = raster::padded(&raster::render(&artwork, icon)?, width, height);
        w.write(&windows.join(name), raster::png(&image)?)?;
    }

    if !check {
        println!(
            "wrote {} files to design/brand/ and crates/ryn-ui/assets/icons/mark.svg",
            w.written.len()
        );
    }
    let written: Vec<PathBuf> = w
        .written
        .iter()
        .filter_map(|p| p.canonicalize().ok())
        .collect();
    for folder in FOLDERS {
        for file in files(&out.join(folder)) {
            if !file.canonicalize().is_ok_and(|f| written.contains(&f)) {
                println!(
                    "not made by this run (remove it if no asset needs it): {}",
                    file.display()
                );
            }
        }
    }
    Ok(w.differ)
}

fn publish_icons(out: &Path) -> Result<(), String> {
    for icon in publish::publish_icons(&repo(), out)? {
        println!(
            "{} {} bytes: {}/icons/{}",
            icon.accent,
            icon.size,
            out.display(),
            icon.sha256
        );
    }
    println!("wrote {}", publish::TABLE);
    Ok(())
}

/// Writes the device drawings that the device box shows (`devices.rs`).
fn write_devices() -> Result<(), String> {
    let out = repo().join("crates/ryn-ui/assets/devices");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let out = out.canonicalize().unwrap_or(out);
    let drawings = devices::drawings();
    for (name, content) in &drawings {
        let path = out.join(name);
        std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("{} drawings in {}", drawings.len(), out.display());
    Ok(())
}

/// Writes the covers of the sample books (`covers.rs`), and removes each other file of
/// their folder: a board shows only a cover that this program drew.
fn write_covers() -> Result<(), String> {
    let out = repo().join(covers::FOLDER);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let out = out.canonicalize().unwrap_or(out);
    let drawings = covers::drawings(&repo().join(covers::FONT_FOLDER))?;
    for file in files(&out) {
        let made = file
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| drawings.iter().any(|(made, _)| made == name));
        if !made {
            std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        }
    }
    for (name, content) in &drawings {
        let path = out.join(name);
        std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("{} covers in {}", drawings.len(), out.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => run(false).map(|_| ()),
        [command] if command == "check" => run(true).and_then(|differ| {
            if differ.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "these files differ from what the program makes: {differ:?}"
                ))
            }
        }),
        [command, out] if command == "publish-icons" => publish_icons(Path::new(out)),
        [command] if command == "devices" => write_devices(),
        [command] if command == "covers" => write_covers(),
        _ => Err("usage: ryn-make-brand [check | publish-icons OUT | devices | covers]".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ryn-make-brand: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
