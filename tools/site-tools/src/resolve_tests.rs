use super::*;

const REG: &str = "registry+https://github.com/rust-lang/crates.io-index";

pub(crate) const MAC: &str = "unix\ntarget_os=\"macos\"\ntarget_family=\"unix\"\n";
pub(crate) const LINUX: &str = "unix\ntarget_os=\"linux\"\ntarget_family=\"unix\"\n";
pub(crate) const WINDOWS: &str = "windows\ntarget_os=\"windows\"\ntarget_family=\"windows\"\n";

pub(crate) fn mac() -> Platform {
    Platform::new("aarch64-apple-darwin", MAC)
}

pub(crate) fn linux() -> Platform {
    Platform::new("x86_64-unknown-linux-gnu", LINUX)
}

pub(crate) fn windows() -> Platform {
    Platform::new("x86_64-pc-windows-msvc", WINDOWS)
}

/// A package of `cargo metadata`. `kind` is `member` (a workspace member), `vendor` (a folder
/// of `vendor/`), `path` (another folder), `proc-macro`, or anything else for a crate of the
/// registry.
pub(crate) fn package(name: &str, version: &str, kind: &str) -> serde_json::Value {
    let (id, source, manifest) = match kind {
        "member" | "path" => (
            format!("path+file:///repo/crates/{name}#{version}"),
            serde_json::Value::Null,
            format!("/repo/crates/{name}/Cargo.toml"),
        ),
        "vendor" => (
            format!("path+file:///repo/vendor/{name}#{version}"),
            serde_json::Value::Null,
            format!("/repo/vendor/{name}/Cargo.toml"),
        ),
        _ => (
            format!("{REG}#{name}@{version}"),
            serde_json::Value::String(REG.into()),
            format!("/registry/{name}-{version}/Cargo.toml"),
        ),
    };
    let target_kind = if kind == "proc-macro" {
        "proc-macro"
    } else {
        "lib"
    };
    serde_json::json!({
        "id": id,
        "name": name,
        "version": version,
        "license": "MIT OR Apache-2.0",
        "repository": format!("https://example.com/{name}"),
        "source": source,
        "manifest_path": manifest,
        "targets": [{"kind": [target_kind]}],
        "dependencies": [],
        "features": {},
    })
}

/// A normal dependency on `name` 1.0.0 with the default features.
pub(crate) fn dep(name: &str) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "kind": null,
        "rename": null,
        "optional": false,
        "uses_default_features": true,
        "features": [],
        "target": null,
    })
}

/// Sets `key` of a JSON object and gives it back.
pub(crate) fn with(
    mut value: serde_json::Value,
    key: &str,
    set: serde_json::Value,
) -> serde_json::Value {
    value[key] = set;
    value
}

/// The metadata of the packages, with the resolve that `cargo metadata` gives: each
/// dependency resolves to the package of its name, and each package whose name starts with
/// `ryn-` is a workspace member.
pub(crate) fn metadata(packages: Vec<serde_json::Value>) -> Metadata {
    let id_of = |name: &str| -> String {
        let found: Vec<&serde_json::Value> =
            packages.iter().filter(|p| p["name"] == name).collect();
        assert_eq!(found.len(), 1, "one package {name}");
        found[0]["id"].as_str().unwrap().to_string()
    };
    let nodes: Vec<serde_json::Value> = packages
        .iter()
        .map(|p| {
            let deps: Vec<serde_json::Value> = p["dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| {
                    serde_json::json!({
                        "pkg": id_of(d["name"].as_str().unwrap()),
                        "dep_kinds": [{"kind": d["kind"], "target": d["target"]}],
                    })
                })
                .collect();
            serde_json::json!({"id": p["id"], "deps": deps})
        })
        .collect();
    let members: Vec<serde_json::Value> = packages
        .iter()
        .filter(|p| p["name"].as_str().unwrap().starts_with("ryn-"))
        .map(|p| p["id"].clone())
        .collect();
    serde_json::from_value(serde_json::json!({
        "packages": packages,
        "workspace_members": members,
        "resolve": {"nodes": nodes},
    }))
    .unwrap()
}

/// The names of the packages of a set of ids, without the root.
fn names(meta: &Metadata, ids: &BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = meta
        .packages
        .iter()
        .filter(|p| ids.contains(&p.id) && p.name != "ryn-app")
        .map(|p| p.name.clone())
        .collect();
    out.sort();
    out
}

#[test]
fn a_cfg_expression_matches_the_values_of_rustc() {
    let mac = mac();
    assert!(mac.matches("cfg(target_os = \"macos\")").unwrap());
    assert!(mac.matches("cfg(unix)").unwrap());
    assert!(!mac.matches("cfg(windows)").unwrap());
    assert!(
        mac.matches("cfg(all(unix, not(target_os = \"linux\")))")
            .unwrap()
    );
    assert!(
        mac.matches("cfg(any(windows, target_os=\"macos\"))")
            .unwrap()
    );
    assert!(mac.matches("cfg(all())").unwrap());
    assert!(!mac.matches("cfg(any())").unwrap());
    assert!(mac.matches("aarch64-apple-darwin").unwrap());
    assert!(!mac.matches("x86_64-apple-darwin").unwrap());
}

#[test]
fn a_cfg_expression_that_does_not_parse_is_an_error() {
    let mac = mac();
    for spec in [
        "cfg(target_os = )",
        "cfg(target_os = \"macos)",
        "cfg(all(unix)",
        "cfg(unix windows)",
        "cfg(maybe(unix))",
        "cfg(not(unix, windows))",
    ] {
        assert!(mac.matches(spec).is_err(), "{spec}");
    }
}

/// The app depends on `mac-only` on macOS, and builds with `cc`, which needs `mac-tool` on a
/// macOS host and `linux-tool` on a Linux host.
fn platforms() -> Metadata {
    let only = |name: &str, cfg: &str| with(dep(name), "target", cfg.into());
    let build = |name: &str| with(dep(name), "kind", "build".into());
    metadata(vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([
                only("mac-only", "cfg(target_os = \"macos\")"),
                build("cc"),
                with(dep("test-only"), "kind", "dev".into()),
            ]),
        ),
        package("mac-only", "1.0.0", "crate"),
        package("test-only", "1.0.0", "crate"),
        with(
            package("cc", "1.0.0", "crate"),
            "dependencies",
            serde_json::json!([
                only("mac-tool", "cfg(target_os = \"macos\")"),
                only("linux-tool", "cfg(target_os = \"linux\")"),
            ]),
        ),
        package("mac-tool", "1.0.0", "crate"),
        package("linux-tool", "1.0.0", "crate"),
    ])
}

#[test]
fn a_normal_dependency_follows_the_target_and_a_build_dependency_the_host() {
    let meta = platforms();
    let on_mac = graph(&meta, "ryn-app", &mac(), &mac()).unwrap();
    assert_eq!(names(&meta, &on_mac.linked), ["mac-only"]);
    assert_eq!(names(&meta, &on_mac.built), ["cc", "mac-only", "mac-tool"]);
    let linux_on_mac = graph(&meta, "ryn-app", &linux(), &mac()).unwrap();
    assert!(names(&meta, &linux_on_mac.linked).is_empty());
    assert_eq!(names(&meta, &linux_on_mac.built), ["cc", "mac-tool"]);
    let mac_on_linux = graph(&meta, "ryn-app", &mac(), &linux()).unwrap();
    assert_eq!(
        names(&meta, &mac_on_linux.built),
        ["cc", "linux-tool", "mac-only"]
    );
}

#[test]
fn a_proc_macro_and_all_that_it_needs_are_on_the_host() {
    let only = |name: &str, cfg: &str| with(dep(name), "target", cfg.into());
    let meta = metadata(vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([dep("derive")]),
        ),
        with(
            package("derive", "1.0.0", "proc-macro"),
            "dependencies",
            serde_json::json!([dep("syn")]),
        ),
        with(
            package("syn", "1.0.0", "crate"),
            "dependencies",
            serde_json::json!([only("windows-helper", "cfg(windows)")]),
        ),
        package("windows-helper", "1.0.0", "crate"),
    ]);
    let windows_on_linux = graph(&meta, "ryn-app", &windows(), &linux()).unwrap();
    assert!(names(&meta, &windows_on_linux.linked).is_empty());
    assert_eq!(names(&meta, &windows_on_linux.built), ["derive", "syn"]);
    let linux_on_windows = graph(&meta, "ryn-app", &linux(), &windows()).unwrap();
    assert_eq!(
        names(&meta, &linux_on_windows.built),
        ["derive", "syn", "windows-helper"]
    );
}

/// `lib` has the optional dependencies `a` (implicit feature), `b` (`dep:b`), and `c`, and
/// the features `fa = ["a"]`, `fb = ["dep:b"]`, and `fc = ["c?/extra"]`. `c` has the optional
/// dependency `d`, which its feature `extra` turns on.
fn optional(features: &[&str]) -> Metadata {
    let opt = |name: &str| with(dep(name), "optional", true.into());
    metadata(vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([with(dep("lib"), "features", serde_json::json!(features))]),
        ),
        with(
            with(
                package("lib", "1.0.0", "crate"),
                "dependencies",
                serde_json::json!([opt("a"), opt("b"), opt("c")]),
            ),
            "features",
            serde_json::json!({
                "a": ["dep:a"], "c": ["dep:c"],
                "fa": ["a"], "fb": ["dep:b"], "fc": ["c?/extra"],
            }),
        ),
        package("a", "1.0.0", "crate"),
        package("b", "1.0.0", "crate"),
        with(
            with(
                package("c", "1.0.0", "crate"),
                "dependencies",
                serde_json::json!([opt("d")]),
            ),
            "features",
            serde_json::json!({"d": ["dep:d"], "extra": ["dep:d"]}),
        ),
        package("d", "1.0.0", "crate"),
    ])
}

#[test]
fn an_optional_dependency_counts_only_if_a_feature_turns_it_on() {
    let linked = |features: &[&str]| {
        let meta = optional(features);
        names(
            &meta,
            &graph(&meta, "ryn-app", &linux(), &linux()).unwrap().linked,
        )
    };
    assert_eq!(linked(&[]), ["lib"]);
    assert_eq!(linked(&["fa"]), ["a", "lib"]);
    assert_eq!(linked(&["fb"]), ["b", "lib"]);
    assert_eq!(linked(&["fc"]), ["lib"], "c?/extra does not turn c on");
    assert_eq!(linked(&["c"]), ["c", "lib"]);
    assert_eq!(linked(&["fc", "c"]), ["c", "d", "lib"]);
    assert_eq!(
        linked(&["c", "fc"]),
        ["c", "d", "lib"],
        "the order does not count"
    );
    assert_eq!(linked(&["c/extra"]), ["c", "d", "lib"]);
}

#[test]
fn a_feature_of_the_host_does_not_turn_on_a_dependency_on_the_target() {
    let opt = |name: &str| with(dep(name), "optional", true.into());
    let meta = metadata(vec![
        with(
            package("ryn-app", "0.1.0", "member"),
            "dependencies",
            serde_json::json!([
                dep("lib"),
                with(
                    with(dep("lib"), "kind", "build".into()),
                    "features",
                    serde_json::json!(["big"])
                ),
            ]),
        ),
        with(
            with(
                package("lib", "1.0.0", "crate"),
                "dependencies",
                serde_json::json!([opt("heavy")]),
            ),
            "features",
            serde_json::json!({"big": ["dep:heavy"]}),
        ),
        package("heavy", "1.0.0", "crate"),
    ]);
    let built = graph(&meta, "ryn-app", &linux(), &linux()).unwrap();
    assert_eq!(names(&meta, &built.linked), ["lib"]);
    assert_eq!(names(&meta, &built.built), ["heavy", "lib"]);
}

#[test]
fn a_dependency_that_the_resolve_does_not_have_is_an_error() {
    let mut meta = platforms();
    meta.resolve.nodes.retain(|n| !n.id.contains("cc@"));
    assert!(graph(&meta, "ryn-app", &mac(), &mac()).is_err());
    assert!(graph(&platforms(), "ryn-server", &mac(), &mac()).is_err());
}
