use super::*;

/// The icon that the app downloads is the icon that `tools/make-app` would put into a helper:
/// both compile it with the same options.
#[test]
fn make_app_compiles_the_bundle_icon_with_the_same_options() {
    let make_app = std::fs::read_to_string(crate::repo().join("tools/make-app")).expect("make-app");
    let command: String = make_app
        .split("xcrun actool")
        .nth(1)
        .expect("tools/make-app runs actool")
        .split(">\"$out/actool.log\"")
        .next()
        .expect("the actool command")
        .split_whitespace()
        .filter(|word| *word != "\\")
        .collect::<Vec<_>>()
        .join(" ");
    for (option, value) in ACTOOL_OPTIONS {
        assert!(
            command.contains(&format!("{option} {value}")),
            "tools/make-app gives actool no {option} {value}: {command}"
        );
    }
    assert_eq!(
        command.matches(" --").count(),
        ACTOOL_OPTIONS.len() + 2,
        "tools/make-app gives actool another option: {command}"
    );
}

#[test]
fn the_table_is_rust_that_rustfmt_keeps() {
    let icons = [Published {
        accent: "mint".to_owned(),
        size: 1_672_920,
        sha256: "ab".repeat(32),
    }];
    let text = table(&icons);
    assert!(text.contains(&format!(
        "    IconFile {{\n        accent: \"mint\",\n        size: 1672920,\n        sha256: \"{}\",\n    }},\n",
        "ab".repeat(32)
    )));
    assert!(text.starts_with("//! `cargo run --release -p ryn-make-brand"));
    assert!(text.ends_with("];\n"));
}

/// The checked-in table names every accent of the brand but Cobalt, once.
#[test]
fn the_table_has_each_accent_but_cobalt() {
    let text = std::fs::read_to_string(crate::repo().join(TABLE)).expect("the table");
    for (accent, _) in &THEMES {
        let count = text.matches(&format!("accent: \"{accent}\"")).count();
        assert_eq!(count, usize::from(*accent != "cobalt"), "{accent}");
    }
}
