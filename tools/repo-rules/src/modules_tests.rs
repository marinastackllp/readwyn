use super::*;

#[test]
fn a_file_has_the_names_that_nextest_gives_to_its_binary_and_its_module() {
    let manifest: toml::Table = "[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n"
        .parse()
        .expect("a manifest");
    let sources = [
        (
            "tools/p/src/lib.rs",
            "pub mod a;\nmod b;\nmod gone;\nmod r#type;\n",
        ),
        (
            "tools/p/src/a.rs",
            "mod deep;\n#[path = \"a_tests.rs\"]\nmod tests;\n",
        ),
        ("tools/p/src/a/deep.rs", ""),
        ("tools/p/src/type.rs", ""),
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
    assert_eq!(of("tools/p/src/type.rs"), [("p", "r#type")]);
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

type Item<'a> = (&'a str, Option<&'a str>);

#[test]
fn only_an_item_that_the_compiler_reads_is_a_module() {
    let tests = ("tests", Some("a_tests.rs"));
    let cases: [(&str, &[Item]); 37] = [
        (
            "mod a;\npub mod b;\npub(crate) mod c;\n",
            &[("a", None), ("b", None), ("c", None)],
        ),
        (
            "#[cfg(test)]\n#[path = \"a_tests.rs\"]\nmod tests;\n",
            &[tests],
        ),
        (
            "/*\n#[cfg(test)]\n#[path = \"a_tests.rs\"]\nmod tests;\n*/\n",
            &[],
        ),
        ("/*\n\nmod a;\n*/\nmod b;\n", &[("b", None)]),
        ("const S: &str = r#\"\n\nmod a;\n\"#;\n", &[]),
        ("const S: &str = r#\"say \"hi\n\nmod a;\n\"#;\n", &[]),
        ("const S: &str = \"\n\nmod a;\n\";\n", &[]),
        ("const S: &str = \"\\\"\n\nmod a;\n\";\n", &[]),
        ("const C: (char, &str) = ('\"', \"\n\nmod a;\n\");\n", &[]),
        ("// mod a;\n/// mod b;\nmod c;\n", &[("c", None)]),
        ("mod a; // why\n", &[("a", None)]),
        ("#[path = \"a_tests.rs\"]\nmod tests; // why\n", &[tests]),
        ("#[path = \"a_tests.rs\"]\n// why\nmod tests;\n", &[tests]),
        ("#[path = \"a_tests.rs\"]\n/// why\nmod tests;\n", &[tests]),
        ("#[path = \"a_tests.rs\"]\n\nmod tests;\n", &[tests]),
        ("#[path = \"a_tests.rs\"] // why\nmod tests;\n", &[tests]),
        (
            "#[path = \"a_tests.rs\"]\n#[cfg(all(\n    test,\n    unix\n))]\nmod tests;\n",
            &[tests],
        ),
        ("#[path = \"a_tests.rs\"] mod tests;\n", &[tests]),
        ("pub(in crate::a) mod b;\n", &[("b", None)]),
        ("pub(super) mod b;\nfn mod_c() {}\n", &[("b", None)]),
        (
            "mod a {\n    #[path = \"a_tests.rs\"]\n    mod tests;\n}\n",
            &[tests],
        ),
        ("const S: &str = r##\"\n\"#\n\nmod a;\n\"##;\n", &[]),
        ("const S: &str = r###\"\n\"##\n\nmod a;\n\"###;\n", &[]),
        (
            "const S: &str = r\"\\\";\nmod a;\nconst T: &str = \"\n\nmod b;\n\";\n",
            &[("a", None)],
        ),
        (
            "fn f<'a>(_: &'a str) -> char {\n    '\\''\n}\nmod a;\n",
            &[("a", None)],
        ),
        (
            "m! {\nuse x;\n#[path = \"a_tests.rs\"]\nmod tests;\n}\n",
            &[],
        ),
        ("a::m!(\nmod a;\n);\nmod b;\n", &[("b", None)]),
        ("macro_rules! m {\n() => {\nuse x;\nmod a;\n};\n}\n", &[]),
        (
            "fn f() {\n    if !x {\n        #[path = \"a_tests.rs\"]\n        mod tests;\n    }\n}\n",
            &[tests],
        ),
        ("#[path = r\"a_tests.rs\"]\nmod tests;\n", &[tests]),
        ("#[path = r#\"a_tests.rs\"#]\nmod tests;\n", &[tests]),
        ("#[path = \"a\\u{5f}tests.rs\"]\nmod tests;\n", &[tests]),
        (
            "#[path = \"a_tests.rs\"]\nstruct A;\nmod b;\n",
            &[("b", None)],
        ),
        (
            "#[path = \"a_tests.rs\"]\nstruct A {}\nmod b;\n",
            &[("b", None)],
        ),
        ("mod a; mod b;\n", &[("a", None), ("b", None)]),
        ("mod /* x */ a;\n", &[("a", None)]),
        ("#[path = \"a_tests.rs\"]\nm! {}\nmod b;\n", &[("b", None)]),
    ];
    for (source, expected) in cases {
        let found = declared("a.rs", source);
        let found: Vec<Item> = found
            .iter()
            .map(|m| (m.name.as_str(), m.path.as_deref()))
            .collect();
        assert_eq!(found, expected, "{source}");
    }
}

#[test]
fn an_inline_module_gives_its_name_to_its_items_with_any_indentation() {
    for source in [
        "mod o {\nuse x;\nmod a;\n}\nmod b;\n",
        "mod o {\n    mod a;\n}\nmod b;\n",
    ] {
        let found: Vec<(String, String)> = declared("a.rs", source)
            .into_iter()
            .map(|m| (m.inside.join("::"), m.name))
            .collect();
        let expected = [("o", "a"), ("", "b")].map(|(o, m)| (o.to_owned(), m.to_owned()));
        assert_eq!(found, expected, "{source}");
    }
}
