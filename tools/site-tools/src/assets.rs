//! The assets of the website in `site/static/`: `ryn-site assets MAC LINUX`.
//!
//! MAC and LINUX are the output folders of `tools/readwyn-vm capture` and
//! `tools/readwyn-linux capture` (`<theme>-<screen>.png`, over the sample data of the design
//! previews). `docs/website/site.md` tells when to run it. The tool writes:
//!
//! - `css/tokens.css`: the colours, shadows, and radii of Quire as CSS variables, from
//!   `crates/ryn-ui/assets/design/tokens.json`. Light is the default; dark follows
//!   `prefers-color-scheme`. Cobalt is the accent.
//! - `css/fonts.css` and `fonts/`: Geist and Literata from `crates/ryn-ui/assets/fonts`, as
//!   WOFF2 with the Latin characters only, and their licences. Each URL carries a hash of its
//!   file (the host caches the fonts for a year). `fonts.css` also has a fallback face for
//!   each family, a local font with the metrics of the web font, so that the swap to the web
//!   font moves no text (`docs/website/site.md`, "Performance").
//! - `brand/`: the files of `design/brand/` that the pages use (`design/brand/README.md`).
//! - `captures/{mac,linux}/<theme>-<screen>.webp`: the captures that the pages show.
//!
//! It needs `cwebp` and ImageMagick.

use std::path::Path;
use std::process::Command;

use indexmap::IndexMap;
use serde::Deserialize;
use skera::{Plan, SubsetFlags, parse_unicodes, subset_font};
use skrifa::raw::collections::IntSet;
use skrifa::raw::types::{NameId, Tag};
use skrifa::raw::{FontRef, TableProvider};
use skrifa::{GlyphId, MetadataProvider};

/// The screens that `site/templates/landing.html` shows.
const MAC_SCREENS: &[&str] = &[
    "library",
    "library-list",
    "library-filter",
    "import",
    "import-progress",
    "book-details",
    "comic-spread",
    "comic-book",
    "library-3d-walk",
    "library-3d-book",
    "reader",
    "book",
    "reader-private",
    "notebook",
    "reader-select",
    "lookup",
    "notebook-words",
    "find",
    "stats",
    "stats-year",
    "settings",
    "sync",
    "sync-done",
    "settings-devices",
    "reader-apps",
    "reader-listening",
    "reader-maths",
];
const LINUX_SCREENS: &[&str] = &["library", "update-app"];

/// The screens that the pages of the manual show (`site/content/help/`, the shortcode
/// `shot`; `docs/website/site.md`, "The screenshots of the manual"). A test checks that the list is
/// the screens of the pages. `tools/site help` captures these screens in both themes and makes
/// `site/static/captures/help/` again, so a change of the app makes every screenshot of the
/// manual again with one command.
pub const HELP_SCREENS: &[&str] = &[
    "added",
    "book",
    "book-audiobook",
    "book-audiobook-creating",
    "book-details",
    "book-guest",
    "book-menu",
    "book-review",
    "book-status",
    "comic-book",
    "covers-fetch",
    "covers-fetch-smaller",
    "drop",
    "edit",
    "edit-fetched",
    "edit-many-series",
    "edit-spine",
    "edit-voice",
    "find",
    "group-series",
    "health-checks",
    "health-duplicates",
    "health-fix-case",
    "health-merge",
    "health-missing-review",
    "health-one-name",
    "health-small-cover-fetch",
    "import",
    "import-device",
    "import-progress",
    "introduction-1",
    "library",
    "library-filter-genre",
    "library-list",
    "library-list-on-device",
    "library-on-device",
    "library-sort-author",
    "library-strips",
    "lookup-downloading",
    "merge",
    "merge-bar",
    "notebook",
    "notebook-context",
    "notebook-edit",
    "notebook-words",
    "offline",
    "pair-code",
    "pair-request",
    "reader",
    "reader-apps",
    "reader-listening",
    "reader-listening-away",
    "reader-scroll",
    "reader-select",
    "review",
    "review-to",
    "search",
    "select-list",
    "select-remove",
    "series",
    "settings",
    "settings-accessibility",
    "settings-devices",
    "settings-libraries",
    "settings-reading",
    "settings-speak",
    "settings-speak-picker",
    "shortcuts",
    "smart-shelf",
    "smart-shelf-edit",
    "split",
    "split-menu",
    "stats",
    "stats-all",
    "stats-all-kobo",
    "stats-week-past",
    "stats-year",
    "switcher-remote",
    "sync",
    "sync-device-only",
    "sync-done",
    "sync-kindle",
    "update-server",
    "welcome",
];

type Values = IndexMap<String, serde_json::Value>;

/// The parts of `tokens.json` that the site uses, in the order of the file.
#[derive(Deserialize)]
struct Tokens {
    appearance: IndexMap<String, Values>,
    shadow: IndexMap<String, Values>,
    accent: Accents,
    highlight: Values,
    radius: Values,
}

#[derive(Deserialize)]
struct Accents {
    cobalt: Accent,
}

#[derive(Deserialize)]
struct Accent {
    light: Values,
    dark: Values,
}

fn value(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn block(selector: &str, values: &[(String, String)]) -> String {
    let body: Vec<String> = values.iter().map(|(k, v)| format!("--{k}:{v}")).collect();
    format!("{selector}{{{}}}", body.join(";"))
}

fn tokens_css(json: &str) -> Result<String, String> {
    let tokens: Tokens = serde_json::from_str(json).map_err(|e| format!("tokens.json: {e}"))?;
    let mut out =
        vec!["/* Made by tools/site assets from tokens.json of Quire. Do not edit. */".to_string()];
    for scheme in ["light", "dark"] {
        let missing = || format!("tokens.json: no {scheme} scheme");
        let mut values: IndexMap<String, String> = IndexMap::new();
        let sources = [
            tokens.appearance.get(scheme),
            tokens.shadow.get(scheme),
            Some(if scheme == "light" {
                &tokens.accent.cobalt.light
            } else {
                &tokens.accent.cobalt.dark
            }),
        ];
        for source in sources {
            for (k, v) in source.ok_or_else(missing)? {
                values.insert(k.clone(), value(v));
            }
        }
        values.insert("color-scheme".into(), scheme.into());
        let values: Vec<(String, String)> = values.into_iter().collect();
        if scheme == "light" {
            out.push(block(":root", &values));
        } else {
            out.push(format!(
                "@media (prefers-color-scheme: dark){{{}}}",
                block(":root", &values)
            ));
        }
    }
    let mut values: Vec<(String, String)> = Vec::new();
    values.extend(
        tokens
            .highlight
            .iter()
            .map(|(k, v)| (format!("hl-{k}"), value(v))),
    );
    values.extend(
        tokens
            .radius
            .iter()
            .map(|(k, v)| (format!("r-{k}"), format!("{}px", value(v)))),
    );
    values.push((
        "font-ui".into(),
        r#"Geist,"Geist fallback","Helvetica Neue",Arial,sans-serif"#.into(),
    ));
    values.push((
        "font-book".into(),
        r#"Literata,"Literata fallback","Literata fallback 2",Georgia,serif"#.into(),
    ));
    out.push(block(":root", &values));
    Ok(out.join("\n") + "\n")
}

/// The web faces: the family, the file name, the weight, and the style.
const FONTS: &[(&str, &str, u16, &str)] = &[
    ("Geist", "Geist-Regular", 400, "normal"),
    ("Geist", "Geist-Medium", 500, "normal"),
    ("Geist", "Geist-SemiBold", 600, "normal"),
    ("Geist", "Geist-Bold", 700, "normal"),
    ("Literata", "Literata-Regular", 400, "normal"),
    ("Literata", "Literata-Medium", 500, "normal"),
    ("Literata", "Literata-SemiBold", 600, "normal"),
    ("Literata", "Literata-Italic", 400, "italic"),
];

/// The characters of the pages: ASCII, Latin-1 (for names with accents), the hair space,
/// dashes, curly quotes, the ellipsis, and the single guillemets ("›"). A web font loads at
/// top priority before the first paint, so each byte of it counts (`docs/website/site.md`,
/// "Performance"). If a page uses a new character, add it here. Otherwise the browser draws
/// it in another font.
const UNICODES: &str = "U+0020-007E,U+00A0-00FF,U+200A,U+2010-2027,U+2039-203A";

/// The OpenType features that the pages use: kerning, ligatures, marks, small capitals
/// (`font-variant-caps: all-small-caps`), and the figure styles (`tabular-nums`). If a page
/// uses a new feature (for example a new small-caps label), add it here. Otherwise the
/// browser draws it in another font.
const FEATURES: &str = "kern,liga,clig,calt,ccmp,locl,mark,mkmk,smcp,c2sc,tnum,lnum,pnum";

/// The tables that a web face does not need: the legacy kerning (GPOS has it), the
/// metadata, the digital signature, the bitmap and justification tables, the Graphite
/// tables, and the tables of the hinting.
const DROP_TABLES: &[&str] = &[
    "kern", "meta", "DSIG", "JSTF", "EBDT", "EBLC", "EBSC", "PCLT", "LTSH", "Feat", "Glat", "Gloc",
    "Silf", "Sill", "cvt ", "fpgm", "prep", "hdmx", "VDMX", "cvar",
];

fn tags(list: &str) -> IntSet<Tag> {
    let mut set = IntSet::empty();
    for tag in list.split(',') {
        set.insert(Tag::new_checked(tag.as_bytes()).expect("a valid tag"));
    }
    set
}

/// The subset of a TrueType font for the site, as a TrueType font: the characters of
/// `UNICODES`, the features of `FEATURES` for every script, the names 0 to 6 in English, no
/// hinting, no glyph names, and no outline of `.notdef`.
fn subset(ttf: &[u8]) -> Result<Vec<u8>, String> {
    let font = FontRef::new(ttf).map_err(|e| format!("{e}"))?;
    let unicodes = parse_unicodes(UNICODES).map_err(|e| format!("{e:?}"))?;
    let mut drop = IntSet::empty();
    for tag in DROP_TABLES {
        drop.insert(Tag::new_checked(tag.as_bytes()).expect("a valid tag"));
    }
    let mut name_ids = IntSet::empty();
    for id in 0..=6u16 {
        name_ids.insert(NameId::new(id));
    }
    let mut languages = IntSet::empty();
    languages.insert(0x0409u16);
    let plan = Plan::new(
        &IntSet::<GlyphId>::empty(),
        &unicodes,
        &font,
        SubsetFlags::SUBSET_FLAGS_NO_HINTING | SubsetFlags::SUBSET_FLAGS_DESUBROUTINIZE,
        &drop,
        &IntSet::all(),
        &tags(FEATURES),
        &name_ids,
        &languages,
    );
    subset_font(&font, &plan).map_err(|e| format!("{e:?}"))
}

/// The WOFF2 of a subset, with the encoder of Google (`woofwoof`). The subset comes from
/// `skera`, the subsetter of fontations. A face is 10 KB (Geist) to 25 KB (Literata). Do not
/// use `fontcull-klippa`, a fork of the older version of `skera`: it writes an Extension
/// lookup without its Extension subtables, and Literata then lost its kerning in each
/// browser while its feature list stayed.
fn woff2(ttf: &[u8]) -> Result<Vec<u8>, String> {
    woofwoof::compress(ttf, "", 11, true).ok_or_else(|| "the WOFF2 encoder failed".to_string())
}

/// The first 10 hexadecimal digits of the SHA-256 of `bytes`.
fn short_hash(bytes: &[u8]) -> String {
    ryn_hash::sha256_hex(bytes)[..10].to_owned()
}

/// English text of the kind the pages set: the width of this sample decides the size of a
/// fallback face, so that a line breaks at about the same word in both fonts.
const SAMPLE: &str = "Readwyn imports your calibre library in one step and opens EPUB, MOBI, AZW3, and PDF \
in its own reader. Plug in your Kobo to sync your highlights, notes, and progress both \
ways. Show your books as covers or as a list. Filter by status, shelf, author, series, \
language, or format, and the search finds titles, authors, and series while you type.";

/// The metrics of a font in em: the width of `SAMPLE`, and the ascent, the descent, and
/// the line gap of `hhea` (the descent as a positive number).
#[derive(Debug, PartialEq)]
struct Metrics {
    advance: f64,
    ascent: f64,
    descent: f64,
    gap: f64,
}

fn metrics(ttf: &[u8]) -> Result<Metrics, String> {
    let font = FontRef::new(ttf).map_err(|e| format!("{e}"))?;
    let em = f64::from(
        font.head()
            .map_err(|e| format!("head: {e}"))?
            .units_per_em(),
    );
    let hhea = font.hhea().map_err(|e| format!("hhea: {e}"))?;
    let hmtx = font.hmtx().map_err(|e| format!("hmtx: {e}"))?;
    let charmap = font.charmap();
    let mut width = 0u32;
    for c in SAMPLE.chars() {
        let glyph = charmap
            .map(c)
            .ok_or_else(|| format!("no glyph for {c:?}"))?;
        width += u32::from(hmtx.advance(glyph).unwrap_or(0));
    }
    Ok(Metrics {
        advance: f64::from(width) / em,
        ascent: f64::from(hhea.ascender().to_i16()) / em,
        descent: -f64::from(hhea.descender().to_i16()) / em,
        gap: f64::from(hhea.line_gap().to_i16()) / em,
    })
}

/// For each face of a web font: the local font that stands in for it until it loads, and
/// that font's file on macOS, to measure it. The fallback face scales the local font to the
/// mean advance of the web face and gives it the vertical metrics of the web face, so that
/// the swap moves no line. Each weight has its own fallback face: Literata Medium is wider
/// than Literata Regular.
///
/// Linux often has no Georgia and no Arial. Liberation Sans has the advances of Arial, so the
/// Geist faces name it after Arial. Liberation Serif has the advances of Times New Roman, so
/// each Literata face has a second fallback family, "Literata fallback 2", from Times New
/// Roman. `--font-book` names it after "Literata fallback". So one measurement on macOS gives
/// the faces for both systems. If a fallback face is missing, the browser draws the headline
/// in another font: the headline then breaks at other words, and the swap moves the story
/// under it.
const SUPPLEMENTAL: &str = "/System/Library/Fonts/Supplemental/";
/// A fallback face: its family, the file name, the weight, and the style of the web face,
/// the local names of the stand-in font, and its file in `SUPPLEMENTAL`.
struct Fallback {
    face: &'static str,
    name: &'static str,
    weight: u16,
    style: &'static str,
    local: &'static [&'static str],
    file: &'static str,
}

const fn fallback(
    face: &'static str,
    name: &'static str,
    weight: u16,
    style: &'static str,
    local: &'static [&'static str],
    file: &'static str,
) -> Fallback {
    Fallback {
        face,
        name,
        weight,
        style,
        local,
        file,
    }
}

const FALLBACKS: &[Fallback] = &[
    fallback(
        "Literata fallback",
        "Literata-Regular",
        400,
        "normal",
        &["Georgia"],
        "Georgia.ttf",
    ),
    fallback(
        "Literata fallback",
        "Literata-Medium",
        500,
        "normal",
        &["Georgia"],
        "Georgia.ttf",
    ),
    fallback(
        "Literata fallback",
        "Literata-SemiBold",
        600,
        "normal",
        &["Georgia Bold", "Georgia-Bold"],
        "Georgia Bold.ttf",
    ),
    fallback(
        "Literata fallback",
        "Literata-Italic",
        400,
        "italic",
        &["Georgia Italic", "Georgia-Italic"],
        "Georgia Italic.ttf",
    ),
    fallback(
        "Literata fallback 2",
        "Literata-Regular",
        400,
        "normal",
        &[
            "Times New Roman",
            "TimesNewRomanPSMT",
            "Liberation Serif",
            "LiberationSerif",
        ],
        "Times New Roman.ttf",
    ),
    fallback(
        "Literata fallback 2",
        "Literata-Medium",
        500,
        "normal",
        &[
            "Times New Roman",
            "TimesNewRomanPSMT",
            "Liberation Serif",
            "LiberationSerif",
        ],
        "Times New Roman.ttf",
    ),
    fallback(
        "Literata fallback 2",
        "Literata-SemiBold",
        600,
        "normal",
        &[
            "Times New Roman Bold",
            "TimesNewRomanPS-BoldMT",
            "Liberation Serif Bold",
            "LiberationSerif-Bold",
        ],
        "Times New Roman Bold.ttf",
    ),
    fallback(
        "Literata fallback 2",
        "Literata-Italic",
        400,
        "italic",
        &[
            "Times New Roman Italic",
            "TimesNewRomanPS-ItalicMT",
            "Liberation Serif Italic",
            "LiberationSerif-Italic",
        ],
        "Times New Roman Italic.ttf",
    ),
    fallback(
        "Geist fallback",
        "Geist-Regular",
        400,
        "normal",
        &["Arial", "ArialMT", "Liberation Sans", "LiberationSans"],
        "Arial.ttf",
    ),
    fallback(
        "Geist fallback",
        "Geist-Medium",
        500,
        "normal",
        &["Arial", "ArialMT", "Liberation Sans", "LiberationSans"],
        "Arial.ttf",
    ),
    fallback(
        "Geist fallback",
        "Geist-SemiBold",
        600,
        "normal",
        &[
            "Arial Bold",
            "Arial-BoldMT",
            "Liberation Sans Bold",
            "LiberationSans-Bold",
        ],
        "Arial Bold.ttf",
    ),
    fallback(
        "Geist fallback",
        "Geist-Bold",
        700,
        "normal",
        &[
            "Arial Bold",
            "Arial-BoldMT",
            "Liberation Sans Bold",
            "LiberationSans-Bold",
        ],
        "Arial Bold.ttf",
    ),
];

fn fallback_rule(
    face: &str,
    weight: u16,
    style: &str,
    local: &[&str],
    web: &Metrics,
    stand_in: &Metrics,
) -> String {
    let scale = web.advance / stand_in.advance;
    let sources: Vec<String> = local.iter().map(|f| format!("local(\"{f}\")")).collect();
    format!(
        "@font-face{{font-family:\"{face}\";src:{};font-weight:{weight};font-style:{style};\
         size-adjust:{:.2}%;ascent-override:{:.2}%;descent-override:{:.2}%;line-gap-override:{:.2}%}}",
        sources.join(","),
        scale * 100.0,
        web.ascent / scale * 100.0,
        web.descent / scale * 100.0,
        web.gap / scale * 100.0,
    )
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn fonts(repo: &Path, statics: &Path) -> Result<(), String> {
    let src = repo.join("crates/ryn-ui/assets/fonts");
    let dst = statics.join("fonts");
    let mut css = vec![
        "/* Geist and Literata (SIL Open Font License, see /fonts/OFL-*.txt). Made by tools/site assets. */"
            .to_string(),
    ];
    for (family, name, weight, style) in FONTS {
        let ttf = read(&src.join(format!("{name}.ttf")))?;
        let web = woff2(&subset(&ttf).map_err(|e| format!("{name}: {e}"))?)?;
        write(&dst.join(format!("{name}.woff2")), &web)?;
        css.push(format!(
            "@font-face{{font-family:\"{family}\";src:url(\"/fonts/{name}.woff2?h={}\") format(\"woff2\");\
             font-weight:{weight};font-style:{style};font-display:swap}}",
            short_hash(&web)
        ));
    }
    for face in FALLBACKS {
        let web = metrics(&read(&src.join(format!("{}.ttf", face.name)))?)
            .map_err(|e| format!("{}: {e}", face.name))?;
        let stand_in = metrics(&read(&Path::new(SUPPLEMENTAL).join(face.file))?)
            .map_err(|e| format!("{}: {e}", face.file))?;
        css.push(fallback_rule(
            face.face,
            face.weight,
            face.style,
            face.local,
            &web,
            &stand_in,
        ));
    }
    for licence in ["OFL-geist.txt", "OFL-literata.txt"] {
        write(&dst.join(licence), &read(&src.join(licence))?)?;
    }
    write(
        &statics.join("css/fonts.css"),
        (css.join("\n") + "\n").as_bytes(),
    )
}

fn run_tool(program: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{program} {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn path_str(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{}: not UTF-8", path.display()))
}

const BRAND: &[&str] = &[
    "lockup/readwyn-lockup-cobalt.svg",
    "lockup/readwyn-lockup-white.svg",
    "web/favicon.svg",
    "web/favicon.ico",
    "web/apple-touch-icon.png",
];

fn brand(repo: &Path, statics: &Path) -> Result<(), String> {
    let dst = statics.join("brand");
    for rel in BRAND {
        let src = repo.join("design/brand").join(rel);
        let name = src
            .file_name()
            .ok_or_else(|| format!("{rel}: no file name"))?;
        write(&dst.join(name), &read(&src)?)?;
    }
    // The macOS app icon of the download page: 256 px, shown at 76 px.
    let icon = repo.join("design/brand/app-icon/cobalt/readwyn-cobalt-1024.png");
    let out = dst.join("readwyn-cobalt-256.png");
    run_tool(
        "magick",
        &[
            path_str(&icon)?,
            "-resize",
            "256x256",
            "-strip",
            path_str(&out)?,
        ],
    )
}

/// Converts the captures of `screens` in `folder` to WebP. Returns the missing captures.
fn captures(
    statics: &Path,
    system: &str,
    folder: &Path,
    screens: &[&str],
) -> Result<Vec<String>, String> {
    let dst = statics.join("captures").join(system);
    std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let mut missing = Vec::new();
    for screen in screens {
        for theme in ["light", "dark"] {
            let png = folder.join(format!("{theme}-{screen}.png"));
            if !png.exists() {
                missing.push(format!("{system}/{theme}-{screen}.png"));
                continue;
            }
            let webp = dst.join(format!("{theme}-{screen}.webp"));
            run_tool(
                "cwebp",
                &[
                    "-quiet",
                    "-q",
                    "90",
                    "-m",
                    "6",
                    "-sharp_yuv",
                    path_str(&png)?,
                    "-o",
                    path_str(&webp)?,
                ],
            )?;
        }
    }
    Ok(missing)
}

pub fn run(repo: &Path, mac: &Path, linux: &Path) -> Result<bool, String> {
    let statics = repo.join("site/static");
    let tokens = read(&repo.join("crates/ryn-ui/assets/design/tokens.json"))?;
    let css = tokens_css(&String::from_utf8_lossy(&tokens))?;
    write(&statics.join("css/tokens.css"), css.as_bytes())?;
    fonts(repo, &statics)?;
    brand(repo, &statics)?;
    let mut missing = captures(&statics, "mac", mac, MAC_SCREENS)?;
    missing.extend(captures(&statics, "linux", linux, LINUX_SCREENS)?);
    if !missing.is_empty() {
        return Err(format!("missing captures: {}", missing.join(" ")));
    }
    Ok(true)
}

/// `ryn-site help CAPTURES`: the screenshots of the manual, `captures/help/<theme>-<screen>.webp`,
/// from a folder of VM captures with both themes.
pub fn help(repo: &Path, folder: &Path) -> Result<bool, String> {
    let missing = captures(&repo.join("site/static"), "help", folder, HELP_SCREENS)?;
    if !missing.is_empty() {
        return Err(format!("missing captures: {}", missing.join(" ")));
    }
    Ok(true)
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
