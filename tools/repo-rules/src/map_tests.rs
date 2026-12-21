use super::*;

#[test]
fn a_top_module_is_a_declared_module_that_is_not_a_test() {
    let lib = "pub mod sync;\nmod reader;\npub(crate) mod jobs;\n#[path = \"lib_tests.rs\"]\nmod tests;\nmod x_tests;\npub mod fuzz_api {\n    mod inner;\n}\n";
    let names: Vec<String> = top_modules(lib).into_iter().collect();
    assert_eq!(names, ["jobs", "reader", "sync"]);
}

#[test]
fn a_document_names_a_module_with_dashes_or_underscores() {
    assert!(is_name_of("my-words", "my_words"));
    assert!(is_name_of("stats", "stats"));
    assert!(!is_name_of("statistics", "stats"));
}

#[test]
fn a_moved_module_is_a_reexport_of_a_crate_or_of_its_module() {
    let lib = "pub use ryn_listening as listening;\npub use ryn_host::reading;\nuse ryn_host::fault_probe;\n#[cfg(windows)]\npub use ryn_host::known_folders;\npub use secrets::{FileSecrets, MemorySecrets};\npub use reader::format_error as book_file_error;\npub(crate) use ryn_host::store::{LibrarySlot, StoreLock};\npub use ryn_host::store::libraries_closed;\n";
    let moved: Vec<(String, (String, Option<String>))> = moved_modules(lib).into_iter().collect();
    let module = |name: &str, krate: &str, module: Option<&str>| {
        (
            name.to_owned(),
            (krate.to_owned(), module.map(str::to_owned)),
        )
    };
    assert_eq!(
        moved,
        [
            module("fault_probe", "ryn-host", Some("fault_probe")),
            module("known_folders", "ryn-host", Some("known_folders")),
            module("listening", "ryn-listening", None),
            module("reading", "ryn-host", Some("reading")),
        ]
    );
}

#[test]
fn a_moved_module_is_an_inline_module_of_reexports_of_a_module() {
    let lib = "/// The panic hook: `ryn_platform::crash` at its old path.\npub mod crash {\n    pub use ryn_platform::crash::{\n        About, Panic, install,\n    };\n}\npub mod script_fonts {\n    pub(crate) use ryn_assets::script_fonts::{Downloads, choose};\n    pub use ryn_assets::script_fonts::{FontFile, ready};\n}\npub mod fuzz_api {\n    pub use crate::reader::open;\n}\nmod sync;\n";
    let moved: Vec<(String, (String, Option<String>))> = moved_modules(lib).into_iter().collect();
    let module =
        |name: &str, krate: &str| (name.to_owned(), (krate.to_owned(), Some(name.to_owned())));
    assert_eq!(
        moved,
        [
            module("crash", "ryn-platform"),
            module("script_fonts", "ryn-assets"),
        ]
    );
}

/// The moved modules of `lib`, in the order of the names.
fn moved(lib: &str) -> Vec<(String, (String, Option<String>))> {
    moved_modules(lib).into_iter().collect()
}

/// The module `stats` in the crate `ryn-stats` itself.
fn stats_in_its_crate() -> Vec<(String, (String, Option<String>))> {
    vec![("stats".to_owned(), ("ryn-stats".to_owned(), None))]
}

#[test]
fn an_inline_module_of_a_list_on_one_line_from_the_root_of_a_crate_is_the_crate() {
    let lib = "pub mod stats {\n    pub use ryn_stats::{Figures, figures_of};\n}\n";
    assert_eq!(moved(lib), stats_in_its_crate());
}

#[test]
fn an_inline_module_of_a_list_on_many_lines_from_the_root_of_a_crate_is_the_crate() {
    let lib =
        "pub mod stats {\n    pub use ryn_stats::{\n        Figures, figures_of,\n    };\n}\n";
    assert_eq!(moved(lib), stats_in_its_crate());
}

#[test]
fn an_inline_module_of_one_item_of_the_root_of_a_crate_is_the_crate() {
    let lib = "pub mod stats {\n    pub use ryn_stats::figures;\n}\n";
    assert_eq!(moved(lib), stats_in_its_crate());
}

#[test]
fn an_import_of_an_item_of_another_crate_reads_as_a_moved_module() {
    // `use ryn_text::text;` of `ryn-core` imports a macro, not a moved module, and the rule
    // cannot tell the two apart. It gives no row of `docs/map.md`: `features_part` keeps a
    // moved module only if its crate declares a top-level module of that name, and
    // `ryn-text` has no module `text`.
    assert_eq!(
        moved("use ryn_text::text;\n"),
        [(
            "text".to_owned(),
            ("ryn-text".to_owned(), Some("text".to_owned()))
        )]
    );
}

#[test]
fn an_area_crate_is_a_dependency_of_the_core_that_depends_on_the_host() {
    let manifest = |text: &str| text.parse::<toml::Table>().unwrap();
    let core = manifest(
        "[dependencies]\nryn-convert.workspace = true\nryn-host.workspace = true\nryn-reading.workspace = true\nserde.workspace = true\n\n[dev-dependencies]\nryn-kobo.workspace = true\n",
    );
    let crate_of = |krate: &str| match krate {
        "ryn-convert" => Some((
            manifest("[dependencies]\nryn-api.workspace = true\n"),
            "pub mod book;\n".to_owned(),
        )),
        "ryn-host" => Some((
            manifest("[dependencies]\nryn-api.workspace = true\n"),
            "pub mod config;\n".to_owned(),
        )),
        "ryn-reading" => Some((
            manifest(
                "[dependencies]\nryn-host.workspace = true\n\n[dev-dependencies]\nryn-kobo.workspace = true\n",
            ),
            "pub mod notebook;\nmod reader;\n#[path = \"lib_tests.rs\"]\nmod tests;\n".to_owned(),
        )),
        "ryn-kobo" => Some((
            manifest("[dependencies]\nryn-host.workspace = true\n"),
            "pub mod sync;\n".to_owned(),
        )),
        _ => None,
    };
    let modules = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
    assert_eq!(
        area_crates(&core, crate_of),
        [("ryn-reading".to_owned(), modules(&["notebook", "reader"]))]
    );
}
