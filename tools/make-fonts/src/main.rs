//! Makes the static fonts of the UI from the variable fonts of Google Fonts.
//!
//! GPUI selects a face by family name, weight, and style. It does not set the axes of a
//! variable font, so each weight that the themes use is a static font here.
//!
//! GPUI has no letter spacing. Each font gets an empty hair space (U+200A) that is
//! `HAIR_SPACE_EM` wide; the UI puts hair spaces between the letters of a tracked label.
//! Negative letter spacing cannot be made of spaces: the faces of `TRACKING` have it in
//! the advance of each glyph, as CSS letter-spacing adds it after each letter.
//!
//! The UI faces have no italics in the design system's previews: the browser slants the
//! upright face instead. `OBLIQUES` makes the same slanted faces as their own families
//! ("Geist Oblique"), with the advances of the upright face, for the grammar labels of
//! the lookup popover (`.lk-gl`).
//!
//! A reader face (`docs/reading/reader.md`, "Fonts") can have no italic (`SLANTED`). `SLANTED`
//! slants the upright face, as a browser does, and keeps the result in the same family.
//!
//! Usage:
//!     ryn-make-fonts [--out DIR] SOURCE_DIR [FAMILY...]
//!     ryn-make-fonts [--out DIR] --obliques
//!     ryn-make-fonts [--out DIR] --derived
//!     ryn-make-fonts compare OLD_DIR NEW_DIR
//!     ryn-make-fonts scripts publish SOURCE_DIR OUT
//!     ryn-make-fonts scripts names SOURCE_DIR
//!
//! `scripts` makes the fonts of the scripts: its module (`src/scripts/mod.rs`) tells what
//! it makes.
//!
//! With FAMILY names, the tool makes only those families of `SOURCES` and keeps the
//! other fonts. With --obliques, it makes only the oblique faces, from the static fonts
//! in the output folder. With --derived, it makes only the faces of `DERIVED`, from the
//! same static fonts. `compare` compares the fonts of two folders: the outlines, the
//! metrics, the names, cmap, the layout features, and the shaping of sample text.
//!
//! SOURCE_DIR holds the files of github.com/google/fonts (`ofl/<family>/`), renamed as in
//! `SOURCES`: for example `ofl/literata/Literata[opsz,wght].ttf` as `Literata-VF.ttf`,
//! and the license `ofl/literata/OFL.txt` as `OFL-literata.txt`. The output folder is
//! `crates/ryn-ui/assets/fonts` (or DIR). All of these fonts use the SIL Open Font
//! License; the license files go next to the fonts.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ryn_make_fonts::sfnt::tag;
use ryn_make_fonts::{Result, compare, err, finish, glyphs, instance, names, scripts};

/// The advance of the added hair space, in ems. The UI uses the same value.
const HAIR_SPACE_EM: f64 = 0.02;

/// A family made from a variable font: (family name, source file, fixed axes, weights,
/// italic).
type Source = (
    &'static str,
    &'static str,
    &'static [(&'static [u8; 4], f32)],
    &'static [u16],
    bool,
);

const SOURCES: &[Source] = &[
    // Manrope is the face of the wordmark (tools/make-brand); the app does not load it.
    ("Manrope", "Manrope-VF.ttf", &[], &[700], false),
    ("Geist", "Geist-VF.ttf", &[], &[400, 500, 600, 700], false),
    ("Geist", "Geist-Italic-VF.ttf", &[], &[400], true),
    // The book face: the optical size of body text.
    (
        "Literata",
        "Literata-VF.ttf",
        &[(b"opsz", 18.0)],
        &[400, 500, 600, 700],
        false,
    ),
    (
        "Literata",
        "Literata-Italic-VF.ttf",
        &[(b"opsz", 18.0)],
        &[400, 700],
        true,
    ),
    // The examples of the lookup popover are 14 px: the italic at that optical size, as
    // a browser sets it.
    (
        "Literata 14",
        "Literata-Italic-VF.ttf",
        &[(b"opsz", 14.0)],
        &[400],
        true,
    ),
    // A reader font (`docs/reading/reader.md`, "Fonts"). `SLANTED` makes its italic.
    ("Lexend", "Lexend-VF.ttf", &[], &[400, 700], false),
    // A reader font: Atkinson Hyperlegible Next (`ofl/atkinsonhyperlegiblenext/`), in the
    // family "Atkinson Hyperlegible" of the app, from its two variable fonts, upright and
    // italic. The first Atkinson Hyperlegible had no capital sharp s (ẞ) of German, and Next
    // has it (a decision of the owner). The family name of the app stays, so the reader
    // settings, the menus, and the styles keep it. The credits name Atkinson Hyperlegible
    // Next.
    (
        "Atkinson Hyperlegible",
        "AtkinsonHyperlegibleNext-VF.ttf",
        &[],
        &[400, 700],
        false,
    ),
    (
        "Atkinson Hyperlegible",
        "AtkinsonHyperlegibleNext-Italic-VF.ttf",
        &[],
        &[400, 700],
        true,
    ),
    // The headlines of the cards of year in review (`.hd` of `YearReview*.dc.html`, 34
    // and 44 px): the optical size of the 34 px headline, as a browser sets it, with the
    // letter spacing of TRACKING.
    (
        "Literata Display",
        "Literata-VF.ttf",
        &[(b"opsz", 34.0)],
        &[500],
        false,
    ),
    // The emphasis lines of the framing cards of year in review: the italic of the same
    // optical size, weight, and letter spacing. Without it, Windows slanted the upright
    // face and Linux drew it upright (`docs/reading/stats.md`, "The cards").
    (
        "Literata Display",
        "Literata-Italic-VF.ttf",
        &[(b"opsz", 34.0)],
        &[500],
        true,
    ),
];

/// (family, weight, bundled face): faces made from a bundled static face, with the
/// letter spacing of TRACKING.
const DERIVED: &[(&str, u16, &str)] = &[
    // The big numbers of the cards of year in review (`.huge`, 84 px).
    ("Geist Display", 600, "Geist-SemiBold"),
    // The titles of the screens (`.h1`, 22 px), and the other large titles and figures.
    ("Geist Title", 600, "Geist-SemiBold"),
    // The sentences of the introduction (`.say`, 18 px).
    ("Geist Sentence", 500, "Geist-Medium"),
];

/// The letter spacing of a family, in ems, in the advance of each glyph that has one (not
/// in the hair space). The values are the letter-spacing of the design system. GPUI has no
/// letter spacing, and hair spaces (`theme::tracked` of `ryn-ui`) give only a positive one:
/// a negative letter spacing needs a face of its own with the spacing in its advances
/// ("Literata Display", "Geist Display", "Geist Title", "Geist Sentence"). Without this face, a
/// line that the board sets with a negative letter spacing is wider in the app and can
/// wrap.
const TRACKING: &[(&str, f64)] = &[
    ("Literata Display", -0.015),
    ("Geist Display", -0.04),
    ("Geist Title", -0.02),
    ("Geist Sentence", -0.01),
];

/// The slant of an oblique face: x moves by this share of y, as a browser slants a face
/// that has no italic (about 14 degrees).
const OBLIQUE_SKEW: f64 = 0.25;
const OBLIQUE_ANGLE: f64 = -14.0;

/// (family, weight): the upright faces that get an oblique family (see the module
/// comment).
const OBLIQUES: &[(&str, u16)] = &[("Geist", 400)];

/// (family, weight): the italic of a family without one, slanted from its upright face.
const SLANTED: &[(&str, u16)] = &[("Lexend", 400), ("Lexend", 700)];

const LICENSES: &[&str] = &[
    "manrope",
    "geist",
    "literata",
    "lexend",
    "atkinsonhyperlegible",
];

fn tracking(family: &str) -> Option<f64> {
    TRACKING
        .iter()
        .find(|(f, _)| *f == family)
        .map(|(_, em)| *em)
}

fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|e| err(format!("cannot read {}: {e}", path.display())))
}

fn write(path: &Path, data: &[u8]) -> Result<()> {
    std::fs::write(path, data).map_err(|e| err(format!("cannot write {}: {e}", path.display())))
}

/// Renames, tracks, and adds the hair space; then the values that follow from the glyphs.
fn finish_face(data: &[u8], family: &str, weight: u16, italic: bool) -> Result<Vec<u8>> {
    let mut font = names::rename(data, family, weight, italic)?;
    if let Some(em) = tracking(family) {
        font = glyphs::track(&font, em)?;
    }
    font = glyphs::add_hair_space(&font, HAIR_SPACE_EM)?;
    finish::finish(&font, false)
}

fn make_static(source: &Path, out: &Path, s: &Source) -> Result<Vec<String>> {
    let (family, file, axes, weights, italic) = *s;
    let data = read(&source.join(file))?;
    let mut written = Vec::new();
    for &weight in weights {
        let mut location: Vec<_> = axes.iter().map(|(t, v)| (tag(t), *v)).collect();
        location.push((tag(b"wght"), f32::from(weight)));
        let font = instance::instantiate(&data, &location)?;
        let font = finish_face(&font, family, weight, italic)?;
        let name = format!("{}.ttf", names::postscript_name(family, weight, italic)?);
        write(&out.join(&name), &font)?;
        println!("wrote {name}");
        written.push(name);
    }
    Ok(written)
}

fn make_slanted(out: &Path, only: &[String]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for &(family, weight) in SLANTED {
        if !only.is_empty() && !only.iter().any(|f| f == family) {
            continue;
        }
        let upright = names::postscript_name(family, weight, false)?;
        let data = read(&out.join(format!("{upright}.ttf")))?;
        let slanted = glyphs::oblique(&data, OBLIQUE_SKEW)?;
        let renamed = names::rename(&slanted, family, weight, true)?;
        let font = glyphs::oblique_angle(&renamed, OBLIQUE_ANGLE)?;
        let font = finish::finish(&font, false)?;
        let name = format!("{}.ttf", names::postscript_name(family, weight, true)?);
        write(&out.join(&name), &font)?;
        println!("wrote {name}");
        written.push(name);
    }
    Ok(written)
}

fn make_oblique(out: &Path, family: &str, weight: u16) -> Result<String> {
    let upright = names::postscript_name(family, weight, false)?;
    let data = read(&out.join(format!("{upright}.ttf")))?;
    let slanted = glyphs::oblique(&data, OBLIQUE_SKEW)?;
    let oblique_family = format!("{family} Oblique");
    let renamed = names::rename(&slanted, &oblique_family, weight, false)?;
    // The rename sets the angle of an upright face; the oblique keeps its slant.
    let font = glyphs::oblique_angle(&renamed, OBLIQUE_ANGLE)?;
    let font = finish::finish(&font, false)?;
    let name = format!(
        "{}.ttf",
        names::postscript_name(&oblique_family, weight, false)?
    );
    write(&out.join(&name), &font)?;
    println!("wrote {name}");
    Ok(name)
}

fn make_derived(out: &Path) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for &(family, weight, face) in DERIVED {
        let data = read(&out.join(format!("{face}.ttf")))?;
        let font = finish_face(&data, family, weight, false)?;
        let name = format!("{}.ttf", names::postscript_name(family, weight, false)?);
        write(&out.join(&name), &font)?;
        println!("wrote {name}");
        written.push(name);
    }
    Ok(written)
}

fn make_obliques(out: &Path) -> Result<Vec<String>> {
    OBLIQUES
        .iter()
        .map(|&(f, w)| make_oblique(out, f, w))
        .collect()
}

fn run(args: Vec<String>) -> Result<()> {
    let mut args = args.into_iter().peekable();
    if args.peek().map(String::as_str) == Some("compare") {
        args.next();
        let (Some(old), Some(new), None) = (args.next(), args.next(), args.next()) else {
            return Err(err("usage: ryn-make-fonts compare OLD_DIR NEW_DIR"));
        };
        return compare::compare_dirs(Path::new(&old), Path::new(&new));
    }
    if args.peek().map(String::as_str) == Some("scripts") {
        args.next();
        return scripts::run(&args.collect::<Vec<_>>());
    }
    let mut out = ryn_test_rules::tree::tool_root().join("crates/ryn-ui/assets/fonts");
    let mut rest = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--out" {
            out = PathBuf::from(args.next().ok_or_else(|| err("--out needs a folder"))?);
        } else {
            rest.push(arg);
        }
    }
    std::fs::create_dir_all(&out)
        .map_err(|e| err(format!("cannot make {}: {e}", out.display())))?;
    match rest.as_slice() {
        [flag] if flag == "--obliques" => {
            make_obliques(&out)?;
        }
        [flag] if flag == "--derived" => {
            make_derived(&out)?;
        }
        [source, only @ ..] if !source.starts_with('-') => {
            let source = Path::new(source);
            if !only.is_empty() {
                for s in SOURCES.iter().filter(|s| only.iter().any(|f| f == s.0)) {
                    make_static(source, &out, s)?;
                }
                make_slanted(&out, only)?;
                return Ok(());
            }
            let mut written = Vec::new();
            for s in SOURCES {
                written.extend(make_static(source, &out, s)?);
            }
            written.extend(make_slanted(&out, &[])?);
            for name in LICENSES {
                let file = format!("OFL-{name}.txt");
                write(&out.join(&file), &read(&source.join(&file))?)?;
                written.push(file);
            }
            written.extend(make_obliques(&out)?);
            written.extend(make_derived(&out)?);
            let stale: Vec<String> = std::fs::read_dir(&out)
                .map_err(|e| err(format!("cannot list {}: {e}", out.display())))?
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !written.contains(n))
                .collect();
            println!("wrote {} files to {}", written.len(), out.display());
            for name in stale {
                println!("not made by this run (remove it if no face needs it): {name}");
            }
        }
        _ => {
            return Err(err(
                "usage: ryn-make-fonts [--out DIR] SOURCE_DIR [FAMILY...] | --obliques | --derived; ryn-make-fonts compare OLD_DIR NEW_DIR",
            ));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ryn-make-fonts: {e}");
            ExitCode::FAILURE
        }
    }
}
