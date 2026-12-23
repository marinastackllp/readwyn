//! Makes the Readwyn font of each script that the faces of the UI do not have: the static
//! faces that the app downloads from `downloads.readwyn.com/fonts/<sha256>`, their pinned
//! table (`crates/ryn-assets/src/script_fonts_table.rs`), and the small fonts that the app
//! embeds for the names of the languages and the offers
//! (`crates/ryn-ui/assets/fonts/script-names/`). The faces come from the instancer and the
//! names of this crate.
//! `docs/information/interface.md`, "Make and publish the design assets", gives the upload.
//!
//! Usage:
//!     ryn-make-fonts scripts publish SOURCE_DIR OUT
//!     ryn-make-fonts scripts names SOURCE_DIR
//!
//! SOURCE_DIR holds the variable fonts of `sources::SOURCES` under their file names in
//! github.com/google/fonts (`NotoSansJP[wght].ttf`), and the `OFL.txt` of each of their
//! folders as `OFL-<folder>.txt` (`OFL-notosansjp.txt`). The tool checks the SHA-256 of each
//! font.
//!
//! `publish` makes the static faces of each script, writes each to `OUT/fonts/<sha256>`,
//! and writes the table `crates/ryn-assets/src/script_fonts_table.rs`. `names` makes the small
//! font of each script, `crates/ryn-ui/assets/fonts/script-names/<script id>.ttf`, from the
//! messages of `locales/` that this build of the tool embeds, and copies the licence files
//! to `crates/ryn-ui/assets/fonts/`. The tool reads `locales/` through `ryn-text`, which
//! embeds the folders when it builds: `cargo run` builds again after a change of
//! `locales/`, but a binary of the tool that was built earlier makes the small fonts of the
//! earlier messages.

pub mod faces;
pub mod names_font;
pub mod sources;
pub mod table;

use std::path::{Path, PathBuf};

use crate::{Result, err};
use ryn_text::Script;
use table::Entry;

fn repository() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

fn write(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| err(format!("cannot make {}: {e}", parent.display())))?;
    }
    std::fs::write(path, data).map_err(|e| err(format!("cannot write {}: {e}", path.display())))
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}

/// The faces of `source` in every weight of `faces::WEIGHTS`, made at the same time.
fn faces_of(dir: &Path, source: &sources::Source) -> Result<Vec<(u16, Vec<u8>)>> {
    let data = sources::read(dir, source)?;
    std::thread::scope(|scope| {
        let jobs: Vec<_> = faces::WEIGHTS
            .into_iter()
            .map(|weight| {
                let data = &data;
                scope.spawn(move || {
                    faces::face(data, source.family, weight).map(|face| (weight, face))
                })
            })
            .collect();
        jobs.into_iter()
            .map(|job| {
                job.join()
                    .map_err(|_| err(format!("the instance of {} failed", source.family)))?
            })
            .collect()
    })
}

fn publish(dir: &Path, out: &Path) -> Result<()> {
    let mut entries = Vec::new();
    for script in Script::ALL {
        let mut made = Vec::new();
        for serif in [false, true] {
            let source = sources::of(script, serif)?;
            for (weight, face) in faces_of(dir, source)? {
                made.push((source, weight, face));
            }
        }
        let total: u64 = made.iter().map(|(_, _, f)| f.len() as u64).sum();
        let kept = faces::kept_weights(total);
        if kept.len() < faces::WEIGHTS.len() {
            println!(
                "{script:?}: {} with every weight, above {}: weight {} dropped",
                megabytes(total),
                megabytes(faces::LARGEST),
                faces::DROPPED_WEIGHT
            );
        }
        let mut script_total = 0;
        for (source, weight, face) in made {
            if !kept.contains(&weight) {
                continue;
            }
            let sha = ryn_hash::sha256_hex(&face);
            write(&out.join("fonts").join(&sha), &face)?;
            let name = faces::file_name(source.family, weight)?;
            println!("{name}: {} bytes, {sha}", face.len());
            script_total += face.len() as u64;
            entries.push(Entry {
                script,
                name,
                family: source.family.to_owned(),
                serif: source.serif,
                size: face.len() as u64,
                sha256: sha,
            });
        }
        println!(
            "{script:?}: {} bytes ({})",
            script_total,
            megabytes(script_total)
        );
    }
    let path = repository().join("crates/ryn-assets/src/script_fonts_table.rs");
    write(&path, table::render(&entries).as_bytes())?;
    println!("wrote {} faces to {}", entries.len(), out.display());
    Ok(())
}

fn names(dir: &Path) -> Result<()> {
    let fonts = repository().join("crates/ryn-ui/assets/fonts");
    let mut total = 0;
    for script in Script::ALL {
        let source = sources::of(script, false)?;
        let regular = faces::face(&sources::read(dir, source)?, source.family, 400)?;
        let chars = ryn_text::chars_before_font(script);
        let font = names_font::make(&regular, script, &chars)?;
        let name = names_font::file_name(script);
        write(&fonts.join("script-names").join(&name), &font)?;
        println!(
            "script-names/{name}: {} characters, {} bytes",
            chars.len(),
            font.len()
        );
        total += font.len();
    }
    println!("the small fonts: {total} bytes");
    for (name, text) in sources::licences(dir)? {
        write(&fonts.join(name), &text)?;
        println!("{name}: {} bytes", text.len());
    }
    Ok(())
}

/// `ryn-make-fonts scripts ARGS`: `publish SOURCE_DIR OUT` or `names SOURCE_DIR`.
pub fn run(args: &[String]) -> Result<()> {
    match args {
        [command, dir, out] if command == "publish" => publish(Path::new(dir), Path::new(out)),
        [command, dir] if command == "names" => names(Path::new(dir)),
        _ => Err(err(
            "usage: ryn-make-fonts scripts publish SOURCE_DIR OUT | scripts names SOURCE_DIR",
        )),
    }
}
