use super::*;

#[test]
fn a_file_has_the_names_that_nextest_gives_to_its_binary_and_its_module() {
    let manifest: toml::Table = "[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n"
        .parse()
        .expect("a manifest");
    let sources = [
        ("tools/p/src/lib.rs", "pub mod a;\nmod b;\nmod gone;\n"),
        (
            "tools/p/src/a.rs",
            "mod deep;\n#[path = \"a_tests.rs\"]\nmod tests;\n",
        ),
        ("tools/p/src/a/deep.rs", ""),
        ("tools/p/src/a_tests.rs", "mod inner {\n    mod part;\n}\n"),
        ("tools/p/src/inner/part.rs", ""),
        ("tools/p/src/b/mod.rs", "mod c;\n"),
        ("tools/p/src/b/c.rs", ""),
        ("tools/p/src/main.rs", ""),
        ("tools/p/src/bin/other/main.rs", "mod tests;\n"),
        ("tools/p/src/bin/other/tests.rs", ""),
        ("tools/p/tests/support/mod.rs", ""),
        ("tools/p/tests/one.rs", "mod support;\n"),
        (
            "tools/p/tests/checks/main.rs",
            "#[path = \"../support/mod.rs\"]\nmod shared;\n",
        ),
    ];
    let files: Vec<String> = sources.iter().map(|(file, _)| (*file).to_owned()).collect();
    let read = |file: &str| {
        let (_, source) = sources.iter().find(|(f, _)| *f == file).expect("a source");
        (*source).to_owned()
    };
    let places = places(&Package {
        name: "p",
        folder: "tools/p",
        manifest: &manifest,
        files: &files,
        read: &read,
    });
    let of = |file: &str| -> Vec<(&str, &str)> {
        let mut found: Vec<(&str, &str)> = places[file]
            .iter()
            .map(|e| (e.binary.as_str(), e.path.as_str()))
            .collect();
        found.sort_unstable();
        found
    };
    assert_eq!(of("tools/p/src/lib.rs"), [("p", "")]);
    assert_eq!(of("tools/p/src/a/deep.rs"), [("p", "a::deep")]);
    assert_eq!(of("tools/p/src/a_tests.rs"), [("p", "a::tests")]);
    assert_eq!(
        of("tools/p/src/inner/part.rs"),
        [("p", "a::tests::inner::part")]
    );
    assert_eq!(of("tools/p/src/b/c.rs"), [("p", "b::c")]);
    assert_eq!(of("tools/p/src/main.rs"), [("p::bin/tool", "")]);
    assert_eq!(
        of("tools/p/src/bin/other/tests.rs"),
        [("p::bin/other", "tests")]
    );
    assert_eq!(
        of("tools/p/tests/support/mod.rs"),
        [("p::checks", "shared"), ("p::one", "support")]
    );
}
