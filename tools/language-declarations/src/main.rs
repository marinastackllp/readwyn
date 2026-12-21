//! Declares the languages of the app to the systems. It runs from the root of the checkout:
//!
//! - `ryn-language-declarations languages` prints the languages of the app, English first.
//! - `ryn-language-declarations macos app|preview CONTENTS` declares the languages in the
//!   bundle of the app or of the Quick Look extension whose `Contents` folder is CONTENTS
//!   (`tools/make-app`).
//! - `ryn-language-declarations linux TEMPLATE OUTPUT` writes the menu entry or the AppStream
//!   metadata TEMPLATE of `linux/app/` in each language to OUTPUT
//!   (`tools/make-linux-packages`).

use std::path::Path;
use std::process::ExitCode;

use ryn_language_declarations::{Catalog, embedded, linux, macos};

const USAGE: &str = "usage: ryn-language-declarations languages | macos app|preview CONTENTS \
                     | linux TEMPLATE OUTPUT";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("language-declarations: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let catalog = Catalog::new(&embedded())?;
    match args.as_slice() {
        ["languages"] => {
            for language in catalog.languages() {
                println!("{language}");
            }
            Ok(())
        }
        ["macos", "app", contents] => macos::write(Path::new(contents), &macos::APP_KEYS, &catalog),
        ["macos", "preview", contents] => {
            macos::write(Path::new(contents), &macos::PREVIEW_KEYS, &catalog)
        }
        ["linux", template, output] => {
            let kind = linux::Kind::of_file(template)
                .ok_or_else(|| format!("{template}: not a .desktop or an .xml file"))?;
            let text = std::fs::read_to_string(template).map_err(|e| format!("{template}: {e}"))?;
            let out =
                linux::expand(&text, kind, &catalog).map_err(|e| format!("{template}: {e}"))?;
            std::fs::write(output, out).map_err(|e| format!("{output}: {e}"))
        }
        _ => Err(USAGE.to_owned()),
    }
}
