use super::*;

#[test]
fn a_filter_splits_at_the_bars_of_its_top_level_only() {
    assert_eq!(
        alternatives("a | (b | c) | test(/^(x|y)$/) | binary_id(p::bin/q)"),
        ["a", "(b | c)", "test(/^(x|y)$/)", "binary_id(p::bin/q)"]
    );
    assert_eq!(
        left_out("not (\n    a\n  | (b & c)\n)"),
        Some(vec!["a".to_owned(), "(b & c)".to_owned()])
    );
    assert_eq!(left_out("a | b"), None);
}

#[test]
fn a_part_that_the_container_leaves_out_needs_its_place() {
    let elsewhere = [("package(a)", "the host"), ("package(gone)", "nowhere")];
    let parts = ["package(a)".to_owned(), "test(new)".to_owned()];
    let faults = left_out_faults(&parts, &elsewhere);
    assert_eq!(faults.len(), 2, "{faults:?}");
    assert!(faults[0].contains("`test(new)`"), "{faults:?}");
    assert!(faults[1].contains("`package(gone)`"), "{faults:?}");
    assert!(left_out_faults(&parts[..1], &elsewhere[..1]).is_empty());
}

#[test]
fn the_daily_set_is_the_text_of_its_macro() {
    let source = "macro_rules! daily {\n    () => {\n        concat!(\n            \
                  // 3.0 s\n            \"(binary_id(p) & test(=m::a))\",\n            \
                  \" | (binary_id(p::checks) & test(/^b::/))\"\n        )\n    };\n}\n";
    assert_eq!(
        daily_filter(source).as_deref(),
        Some("(binary_id(p) & test(=m::a)) | (binary_id(p::checks) & test(/^b::/))")
    );
}

#[test]
fn an_entry_names_a_test_or_a_module_of_one_binary() {
    assert_eq!(
        entry("(binary_id(p::checks) & test(=m::a_test))"),
        Some(Entry {
            binary: "p::checks".to_owned(),
            path: "m::a_test".to_owned()
        })
    );
    let module = entry("(binary_id(p::bin/p) & test(/^book::sweep::/))").expect("entry");
    assert_eq!((module.package(), module.name()), ("p", "sweep"));
    assert_eq!(
        entry("(package(p) & test(/^(scene::)?a_test$/))"),
        Some(Entry {
            binary: "p::scene".to_owned(),
            path: "a_test".to_owned()
        })
    );
    assert_eq!(entry("(package(p) & test(=a))"), None);
    assert_eq!(entry("(binary_id(p) & test(/a.*/))"), None);
}

#[test]
fn an_entry_of_a_test_that_is_gone_breaks_the_rule() {
    let sources = |package: &str| match package {
        "p" => vec!["fn a_test() {}\nsweep_tests!(sweep, x);".to_owned()],
        _ => Vec::new(),
    };
    let filter = "(binary_id(p) & test(=m::a_test)) | (binary_id(p::checks) & test(/^b::sweep::/)) \
                  | (binary_id(p) & test(=m::a_tes)) | (binary_id(q) & test(=a_test)) | package(p)";
    let faults = entry_faults(filter, &sources);
    assert_eq!(faults.len(), 3, "{faults:?}");
    assert!(faults[0].contains("`m::a_tes`"), "{faults:?}");
    assert!(faults[1].contains("package q"), "{faults:?}");
    assert!(faults[2].contains("`package(p)`"), "{faults:?}");
    assert!(entry_faults("none()", &sources).is_empty());
}

#[test]
fn a_test_that_reads_the_user_id_or_names_the_superuser_checks_for_the_superuser() {
    let source = "fn superuser() -> bool { unsafe { libc::geteuid() == 0 } }\n\
                  #[test]\nfn a() {\n    if superuser() {\n        return;\n    }\n}\n\
                  #[test]\nfn b() {\n    let root = unsafe { libc::geteuid() } == 0;\n}\n\
                  #[test]\nfn c() {\n    assert!(true);\n}\n\
                  mod inner {\n    #[test]\n    fn d() {\n        skip(\"the test runs as the superuser\");\n    }\n}\n";
    assert_eq!(superuser_tests("x.rs", source), ["a", "b", "inner::d"]);
}

#[test]
fn a_test_that_takes_a_permission_away_checks_for_the_superuser() {
    let source = "#[test]\nfn a() {\n    PermissionsExt::set_mode(&mut perms, 0o000);\n    \
                  if File::open(&f).is_err() {\n        assert_eq!(status(), 500);\n    }\n}\n\
                  #[test]\nfn b() {\n    set_permissions(&dir, Permissions::from_mode(0o555)).unwrap();\n}\n\
                  #[test]\nfn c() {\n    perms.set_mode(0o400);\n}\n\
                  #[test]\nfn d() {\n    perms.set_mode(0o644);\n    file.set_mode(0o4775);\n}\n\
                  #[test]\nfn e() {\n    form.set_mode(Field::Tags, Mode::Add);\n}\n";
    assert_eq!(superuser_tests("x.rs", source), ["a", "b", "c"]);
}

#[test]
fn a_part_that_leaves_out_a_test_of_the_superuser_breaks_the_rule() {
    let parts = alternatives("test(/^(a_fault|other)$/) | package(p)");
    assert!(superuser_faults(&parts, &["a_faults".to_owned()]).is_empty());
    let faults = superuser_faults(&parts, &["a_fault".to_owned(), "elsewhere".to_owned()]);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("`a_fault`"), "{faults:?}");
}

fn superuser_wrapper_faults(filter: &str, name: &str, sources: &[(&str, &str)]) -> Vec<String> {
    let files: Vec<String> = sources.iter().map(|(file, _)| (*file).to_owned()).collect();
    let read = |file: &str| {
        let (_, source) = sources.iter().find(|(f, _)| *f == file).expect("a source");
        (*source).to_owned()
    };
    let tests = superuser_entries(&Package {
        name,
        folder: "crates/p",
        manifest: &toml::Table::new(),
        files: &files,
        read: &read,
    });
    assert!(!tests.is_empty(), "{sources:?}");
    wrapper_faults(filter, &tests)
}

#[test]
fn a_test_of_the_superuser_that_the_wrapper_does_not_name_breaks_the_rule() {
    const FILTER: &str = "\n  (binary_id(p) & test(=m::tests::a_fault))\n\
                          | (binary_id(p::checks) & test(/^faults::/))\n";
    const TEST: &str = "#[test]\nfn a_fault() {\n    superuser();\n}\n";
    let unit = |module: &str, name: &str| {
        let module = format!("#[cfg(test)]\n#[path = \"m_tests.rs\"]\nmod {module};\n");
        superuser_wrapper_faults(
            FILTER,
            name,
            &[
                ("crates/p/src/lib.rs", "mod m;\n"),
                ("crates/p/src/m.rs", &module),
                ("crates/p/src/m_tests.rs", TEST),
            ],
        )
    };
    let named = unit("tests", "p");
    assert!(named.is_empty(), "{named:?}");
    let renamed = unit("other_tests", "p");
    assert_eq!(renamed.len(), 1, "{renamed:?}");
    assert!(
        renamed[0].contains("`m::other_tests::a_fault` of `p`"),
        "{renamed:?}"
    );
    let other_package = unit("tests", "q");
    assert_eq!(other_package.len(), 1, "{other_package:?}");
    assert!(
        other_package[0].contains("`m::tests::a_fault` of `q`"),
        "{other_package:?}"
    );
    let checks = superuser_wrapper_faults(
        FILTER,
        "p",
        &[
            (
                "crates/p/tests/checks/main.rs",
                "mod faults;\nmod others;\n",
            ),
            ("crates/p/tests/checks/faults.rs", TEST),
            ("crates/p/tests/checks/others.rs", TEST),
        ],
    );
    assert_eq!(checks.len(), 1, "{checks:?}");
    assert!(
        checks[0].contains("`others::a_fault` of `p::checks`"),
        "{checks:?}"
    );
}

#[test]
fn a_test_of_the_data_of_a_user_in_the_daily_set_breaks_the_rule_unless_it_is_an_exception() {
    let filter = "(binary_id(ryn-store) & test(=store::tests::a_slow_save)) \
                  | (binary_id(ryn-core) & test(=hosts::health::tests::the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s)) \
                  | (binary_id(ryn-scene3d::bases) & test(=every_bookcase_has_a_closed_base)) \
                  | (binary_id(ryn-kindle) & test(/^collections::/))";
    let faults = user_data_faults(filter);
    assert_eq!(faults.len(), 2, "{faults:?}");
    assert!(
        faults[0].contains("`store::tests::a_slow_save` of `ryn-store`"),
        "{faults:?}"
    );
    assert!(
        faults[1].contains("`collections` of `ryn-kindle`"),
        "{faults:?}"
    );
}

#[test]
fn an_ignored_test_names_its_place_unless_linux_runs_it() {
    let source = "#[test]\n#[ignore = \"on request, a live service: sends requests\"]\nfn a() {}\n\
                  #[test]\n#[ignore = \"sends requests\"]\nfn b() {}\n\
                  #[test]\n#[ignore]\nfn c() {}\n\
                  #[test]\n#[cfg_attr(windows, ignore = \"NTFS\")]\nfn d() {}\n\
                  #[test]\n#[cfg_attr(target_os = \"macos\", ignore = \"APFS\")]\nfn e() {}\n\
                  #[test]\n#[cfg_attr(not(target_os = \"macos\"), ignore = \"macOS tools\")]\nfn f() {}\n\
                  #[test]\n#[cfg_attr(not(target_os = \"macos\"), ignore = \"a macOS test group: macOS tools\")]\nfn g() {}\n\
                  #[test]\nfn h() {}\n";
    let (ignored, faults) = ignore_faults("x.rs", source);
    assert_eq!(ignored, ["a", "b", "c", "f", "g"]);
    assert_eq!(faults.len(), 3, "{faults:?}");
    assert!(faults[0].contains("`b`") && faults[1].contains("`c`") && faults[2].contains("`f`"));
}

#[test]
fn each_form_of_the_test_attribute_makes_a_test() {
    let forms = "#[gpui::test]\n#[ignore]\nfn a(cx: &mut TestAppContext) {}\n\
                 #[gpui::test(iterations = 8)]\n#[ignore]\nfn b(cx: &mut TestAppContext) {}\n\
                 #[core::prelude::v1::test]\n#[ignore]\nfn c() {}\n\
                 #[cfg(test)]\n#[ignore]\nfn helper() {}\n";
    let (ignored, faults) = ignore_faults("x.rs", forms);
    assert_eq!(ignored, ["a", "b", "c"]);
    assert_eq!(faults.len(), 3, "{faults:?}");
    let superuser = "#[gpui::test]\nfn a(cx: &mut TestAppContext) {\n    superuser();\n}\n\
                     #[core::prelude::v1::test]\nfn b() {\n    superuser();\n}\n";
    assert_eq!(superuser_tests("x.rs", superuser), ["a", "b"]);
}
