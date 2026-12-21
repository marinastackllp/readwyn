use super::*;
use crate::resolve::tests::{dep, linux, mac, metadata, package, windows, with};

/// The app links `serde` and the vendored `gpui`, derives with the proc macro
/// `serde_derive`, and builds with `cc`. `cc` needs `jobserver` only on a Linux host.
fn sample(order: impl Fn(&mut Vec<serde_json::Value>)) -> Metadata {
    let build = |name: &str| with(dep(name), "kind", "build".into());
    let mut packages = vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([dep("ryn-ui"), dep("serde"), build("cc")]),
        ),
        with(
            package("ryn-ui", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([dep("gpui"), dep("serde_derive")]),
        ),
        package("gpui", "1.0.0", "vendor"),
        package("serde", "1.0.0", "crate"),
        package("serde_derive", "1.0.0", "proc-macro"),
        with(
            package("cc", "1.0.0", "crate"),
            "dependencies",
            serde_json::json!([with(
                dep("jobserver"),
                "target",
                "cfg(target_os = \"linux\")".into()
            )]),
        ),
        package("jobserver", "1.0.0", "crate"),
    ];
    order(&mut packages);
    metadata(packages)
}

fn lists(meta: &Metadata, target: &Platform, host: &Platform) -> Lists {
    merge(vec![
        rows(meta, &graph(meta, "ryn-app", target, host).unwrap()).unwrap(),
    ])
}

fn names(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|r| format!("{} {} {}", r.name, r.version, r.kind.label()))
        .collect()
}

#[test]
fn the_app_crates_and_the_build_crates_share_a_list_and_vendored_crates_have_their_own() {
    let lists = lists(&sample(|_| {}), &mac(), &mac());
    assert_eq!(
        names(&lists.crates),
        [
            "cc 1.0.0 build",
            "serde 1.0.0 app",
            "serde_derive 1.0.0 build"
        ]
    );
    assert_eq!(names(&lists.vendored), ["gpui 1.0.0 app"]);
    assert_eq!(lists.crates[1].license, "MIT OR Apache-2.0");
    assert_eq!(lists.crates[1].repository, "https://example.com/serde");
}

#[test]
fn a_crate_that_only_the_host_of_one_system_builds_is_only_in_its_column() {
    let meta = sample(|_| {});
    let systems = [
        lists(&meta, &mac(), &mac()).crates,
        lists(&meta, &windows(), &linux()).crates,
    ];
    let lines = table(&systems);
    let jobserver = lines.iter().find(|l| l.name == "jobserver").unwrap();
    assert_eq!(jobserver.kinds, [None, Some(Kind::Build)]);
    let serde = lines.iter().find(|l| l.name == "serde").unwrap();
    assert_eq!(serde.kinds, [Some(Kind::App), Some(Kind::App)]);
    assert_eq!(
        csv(&["macOS", "Windows"], &lines),
        "name,version,license,repository,macOS,Windows\n\
         cc,1.0.0,MIT OR Apache-2.0,https://example.com/cc,build,build\n\
         jobserver,1.0.0,MIT OR Apache-2.0,https://example.com/jobserver,,build\n\
         serde,1.0.0,MIT OR Apache-2.0,https://example.com/serde,app,app\n\
         serde_derive,1.0.0,MIT OR Apache-2.0,https://example.com/serde_derive,build,build\n"
    );
}

#[test]
fn the_same_input_gives_the_same_file() {
    let file = |meta: &Metadata| {
        let systems = [
            lists(meta, &mac(), &mac()).crates,
            lists(meta, &linux(), &mac()).crates,
            lists(meta, &windows(), &linux()).crates,
        ];
        csv(&["macOS", "Linux", "Windows"], &table(&systems))
    };
    let first = file(&sample(|_| {}));
    assert_eq!(file(&sample(|_| {})), first);
    assert_eq!(file(&sample(|p| p.reverse())), first);
}

#[test]
fn a_path_dependency_outside_vendor_is_an_error() {
    let meta = metadata(vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([dep("local")]),
        ),
        package("local", "1.0.0", "path"),
    ]);
    let graph = graph(&meta, "ryn-app", &mac(), &mac()).unwrap();
    assert!(rows(&meta, &graph).is_err());
}

fn row(name: &str, version: &str, kind: Kind) -> Row {
    Row {
        name: name.into(),
        version: version.into(),
        license: String::new(),
        repository: String::new(),
        kind,
    }
}

#[test]
fn a_crate_that_one_target_links_and_another_only_runs_counts_as_linked() {
    let x86 = Lists {
        crates: vec![row("taffy", "0.9.0", Kind::Build)],
        vendored: vec![],
    };
    let arm = Lists {
        crates: vec![row("taffy", "0.9.0", Kind::App)],
        vendored: vec![],
    };
    let merged = merge(vec![x86, arm]);
    assert_eq!(names(&merged.crates), ["taffy 0.9.0 app"]);
}

#[test]
fn the_rows_are_in_the_order_of_the_name_and_then_of_the_version() {
    let systems = [vec![
        row("smallvec", "0.10.0", Kind::App),
        row("Smallvec", "0.10.0", Kind::App),
        row("smallvec", "0.9.0", Kind::App),
        row("cc", "1.2.0", Kind::Build),
    ]];
    let lines: Vec<String> = table(&systems)
        .iter()
        .map(|l| format!("{} {}", l.name, l.version))
        .collect();
    assert_eq!(
        lines,
        [
            "cc 1.2.0",
            "smallvec 0.9.0",
            "Smallvec 0.10.0",
            "smallvec 0.10.0"
        ]
    );
}

#[test]
fn a_tree_line_gives_the_name_and_the_version() {
    let packages = tree_packages(
        "ryn-app v0.1.0 (/repo/crates/ryn-app)\nserde v1.0.200\ngpui v0.2.2 (/repo/vendor/gpui)\nserde v1.0.200 (*)\n\n",
    );
    assert_eq!(
        packages.into_iter().collect::<Vec<_>>(),
        [
            ("gpui".to_string(), "0.2.2".to_string()),
            ("ryn-app".into(), "0.1.0".into()),
            ("serde".into(), "1.0.200".into()),
        ]
    );
}

#[test]
fn a_difference_from_cargo_tree_names_the_crate_and_the_side() {
    let meta = sample(|_| {});
    let graph = graph(&meta, "ryn-app", &mac(), &mac()).unwrap();
    let linked = tree_packages("ryn-app v0.1.0\nryn-ui v0.1.0\ngpui v1.0.0\nserde v1.0.0\n");
    let built = tree_packages(
        "ryn-app v0.1.0\nryn-ui v0.1.0\ngpui v1.0.0\nserde v1.0.0\nserde_derive v1.0.0\ncc v1.0.0\n",
    );
    assert!(differences(&meta, &graph, &linked, &built).is_empty());
    let with_jobserver = tree_packages(
        "ryn-app v0.1.0\nryn-ui v0.1.0\ngpui v1.0.0\nserde v1.0.0\nserde_derive v1.0.0\ncc v1.0.0\njobserver v1.0.0\n",
    );
    let without_serde = tree_packages("ryn-app v0.1.0\nryn-ui v0.1.0\ngpui v1.0.0\n");
    assert_eq!(
        differences(&meta, &graph, &without_serde, &with_jobserver),
        [
            "linked: serde 1.0.0 is not in cargo tree",
            "built: jobserver 1.0.0 of cargo tree is missing",
        ]
    );
}

#[test]
fn each_system_has_its_rules_in_the_style_of_the_site() {
    let css = std::fs::read_to_string(crate::repo().join("site/static/css/site.css")).unwrap();
    for system in SYSTEMS {
        let id = system.name.to_lowercase();
        assert!(
            css.contains(&format!("#{id}:checked")),
            "site/static/css/site.css has no rule of the system {id} of the page /acknowledgements/"
        );
    }
}

#[test]
fn the_old_licence_separator_becomes_or() {
    assert_eq!(license("a", Some("MIT/Apache-2.0")), "MIT OR Apache-2.0");
    assert_eq!(license("a", Some("MIT / Apache-2.0")), "MIT OR Apache-2.0");
    assert_eq!(
        license("a", Some("(MIT OR Apache-2.0) AND Unicode-3.0")),
        "(MIT OR Apache-2.0) AND Unicode-3.0"
    );
    assert_eq!(license("a", None), "");
}

/// The page showed `language-tokenizer` without a licence: its `Cargo.toml` names the
/// licence file `LICENSE.md` (the WTFPL) and no licence expression.
#[test]
fn a_crate_with_a_licence_file_and_no_expression_gets_the_licence_of_the_list() {
    assert_eq!(license("language-tokenizer", None), "WTFPL");
    assert_eq!(license("language-tokenizer", Some("MIT")), "MIT");
    for (name, licence) in LICENCE_FILES {
        assert!(!name.is_empty() && !licence.is_empty());
    }
}

#[test]
fn a_field_with_a_comma_or_a_quote_is_quoted() {
    let lines = [Line {
        name: "a".into(),
        version: "1.0.0".into(),
        license: "MIT, see \"NOTICE\"".into(),
        repository: String::new(),
        kinds: vec![Some(Kind::Build), None],
    }];
    assert_eq!(
        csv(&["macOS", "Linux"], &lines),
        "name,version,license,repository,macOS,Linux\na,1.0.0,\"MIT, see \"\"NOTICE\"\"\",,build,\n"
    );
}
