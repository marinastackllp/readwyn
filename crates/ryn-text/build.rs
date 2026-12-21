//! Embeds the Fluent files of `locales/` in the binary (`docs/ui/text.md`). Each folder of
//! `locales/` is a language, and each `.ftl` file in it is part of that language. A copy of
//! `locales/en/` under a new name is a new language: no code changes. Only the `.ftl` files
//! directly in a language folder are embedded: the build does not embed `source/`, the
//! record of the English of a translation. A new file of `locales/` is in the binary only
//! after a build: this script tells cargo to build again when a file of `locales/` changes.

use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets the variable"));
    let locales = manifest.join("../../locales");
    println!("cargo:rerun-if-changed={}", locales.display());

    let mut languages: Vec<PathBuf> = fs::read_dir(&locales)
        .expect("locales/ is in the root of the repository")
        .map(|entry| entry.expect("a folder of locales/").path())
        .filter(|path| path.is_dir())
        .collect();
    languages.sort();

    let mut code = String::from("/// Each language of `locales/`, with its Fluent files.\n");
    code.push_str("pub(crate) static LOCALES: &[(&str, &[(&str, &str)])] = &[\n");
    for language in &languages {
        println!("cargo:rerun-if-changed={}", language.display());
        let name = language
            .file_name()
            .and_then(|name| name.to_str())
            .expect("the name of a language folder is UTF-8");
        let mut files: Vec<PathBuf> = fs::read_dir(language)
            .expect("a language folder can be read")
            .map(|entry| entry.expect("a file of a language folder").path())
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("ftl"))
            .collect();
        files.sort();
        writeln!(code, "    ({name:?}, &[").expect("a String takes the text");
        for file in &files {
            println!("cargo:rerun-if-changed={}", file.display());
            let file_name = file
                .file_name()
                .and_then(|name| name.to_str())
                .expect("the name of a Fluent file is UTF-8");
            let path = file
                .canonicalize()
                .expect("the Fluent file exists")
                .to_str()
                .expect("the path of a Fluent file is UTF-8")
                .to_owned();
            writeln!(code, "        ({file_name:?}, include_str!({path:?})),")
                .expect("a String takes the text");
        }
        code.push_str("    ]),\n");
    }
    code.push_str("];\n");
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets the variable"));
    fs::write(out.join("locales.rs"), code).expect("OUT_DIR can be written");
}
