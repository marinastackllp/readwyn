//! GPUI does not set the axes of a variable font, so each weight that the themes use is a static
//! font.
//! SOURCE_DIR holds the files of github.com/google/fonts (`ofl/<family>/`), renamed as in
//! `SOURCES`: for example `ofl/literata/Literata[opsz,wght].ttf` as `Literata-VF.ttf`, and the
//! license `ofl/literata/OFL.txt` as `OFL-literata.txt`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ryn_make_fonts::sfnt::tag;
use ryn_make_fonts::{Result, compare, err, finish, glyphs, instance, names, scripts};

const USAGE: &str = "usage: ryn-make-fonts [--out DIR] SOURCE_DIR [FAMILY...] | --obliques | --derived; ryn-make-fonts compare OLD_DIR NEW_DIR";

const HAIR_SPACE_EM: f64 = 0.02;

/// (family name, source file, fixed axes, weights, italic).
type Source = (
    &'static str,
    &'static str,
    &'static [(&'static [u8; 4], f32)],
    &'static [u16],
    bool,
);

const SOURCES: &[Source] = &[
    // The face of the wordmark (`tools/make-brand`): the app does not load it.
    ("Manrope", "Manrope-VF.ttf", &[], &[700], false),
    ("Geist", "Geist-VF.ttf", &[], &[400, 500, 600, 700], false),
    ("Geist", "Geist-Italic-VF.ttf", &[], &[400], true),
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
    // The examples of the lookup popover are 14 px: the italic at that optical size, as a browser
    // sets it.
    (
        "Literata 14",
        "Literata-Italic-VF.ttf",
        &[(b"opsz", 14.0)],
        &[400],
        true,
    ),
    ("Lexend", "Lexend-VF.ttf", &[], &[400, 700], false),
    // Atkinson Hyperlegible Next (`ofl/atkinsonhyperlegiblenext/`): the first one has no capital
    // sharp s (ẞ). The family name stays without "Next", so the reader settings and the styles keep
    // it.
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
    // The headlines of year in review (34 and 44 px), at the optical size of the 34 px one.
    (
        "Literata Display",
        "Literata-VF.ttf",
        &[(b"opsz", 34.0)],
        &[500],
        false,
    ),
    // Without this face, Windows slants the upright face and Linux draws it upright.
    (
        "Literata Display",
        "Literata-Italic-VF.ttf",
        &[(b"opsz", 34.0)],
        &[500],
        true,
    ),
];

const DERIVED: &[(&str, u16, &str)] = &[
    ("Geist Display", 600, "Geist-SemiBold"),
    ("Geist Title", 600, "Geist-SemiBold"),
    ("Geist Sentence", 500, "Geist-Medium"),
];

/// In ems. GPUI has no letter spacing, and hair spaces (`theme::tracked` of `ryn-ui`) give only a
/// positive one: a negative one needs a face with the spacing in its advances.
const TRACKING: &[(&str, f64)] = &[
    ("Literata Display", -0.015),
    ("Geist Display", -0.04),
    ("Geist Title", -0.02),
    ("Geist Sentence", -0.01),
];

/// x moves by this share of y, as a browser slants a face that has no italic: about 14 degrees.
const OBLIQUE_SKEW: f64 = 0.25;
const OBLIQUE_ANGLE: f64 = -14.0;

const OBLIQUES: &[(&str, u16)] = &[("Geist", 400)];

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
    // After the rename, which sets the angle of an upright face.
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

fn need_family(name: &str) -> Result<()> {
    if SOURCES.iter().any(|s| s.0 == name) {
        return Ok(());
    }
    let oblique_of = name.strip_suffix(" Oblique");
    let flag = if DERIVED.iter().any(|d| d.0 == name) {
        "--derived"
    } else if OBLIQUES.iter().any(|o| Some(o.0) == oblique_of) {
        "--obliques"
    } else {
        return Err(err(format!(
            "{name} is not a family of the sources\n{USAGE}"
        )));
    };
    Err(err(format!(
        "{name} is made from another face: run ryn-make-fonts {flag}"
    )))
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
            for family in only {
                need_family(family)?;
            }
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
            return Err(err(USAGE));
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

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
