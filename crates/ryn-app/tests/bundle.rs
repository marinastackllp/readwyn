use std::path::Path;

fn info_plist() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../macos/Info.plist");
    std::fs::read_to_string(path).unwrap()
}

/// The allocator of macOS keeps the large blocks that the app frees (the textures and the
/// meshes of the 3D library as the scene builds, hundreds of megabytes) in a cache, and
/// they count in the memory of the app until the app quits. `MallocLargeCache=0` turns the
/// cache off: the 3D library of 10,000 books took 1,427 MB instead of 791 MB, and 860 MB
/// instead of 153 MB 30 s after the user left it
/// (`docs/engine/render3d.md`, "The cache of large blocks in a measurement of memory").
#[test]
fn the_app_starts_without_the_cache_of_large_blocks() {
    let plist = info_plist();
    let env = plist
        .split("<key>LSEnvironment</key>")
        .nth(1)
        .expect("Info.plist has no LSEnvironment");
    let dict = &env[..env.find("</dict>").expect("an LSEnvironment dict")];
    let compact: String = dict.split_whitespace().collect();
    assert!(
        compact.contains("<key>MallocLargeCache</key><string>0</string>"),
        "{dict}"
    );
}

fn repo_file(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The SIL Open Font License asks for the copyright notice and the licence with each copy
/// of a font. The app binary embeds the fonts of `crates/ryn-ui/src/fonts.rs`, so
/// `Readwyn.app` (`tools/make-app`) and the deb and rpm packages (`Cargo.toml` of this
/// crate) carry the licence of each of them (`docs/platforms/linux.md`, "Packages").
/// A person who gets the program under GPL-3.0 gets the text of the licence with it.
#[test]
fn every_package_carries_the_licence_of_readwyn() {
    assert!(repo_file("LICENSE").contains("GNU GENERAL PUBLIC LICENSE"));
    for (file, lines) in [
        (
            "tools/make-app",
            ["cp \"$REPO/LICENSE\" \"$app/"].as_slice(),
        ),
        (
            "tools/make-linux-packages",
            &["\"$REPO/linux/server/README\" \"$REPO/LICENSE\" \"$stage/\""],
        ),
        (
            "tools/make-windows-packages/src/stage.rs",
            &["app(repo.join(\"LICENSE\")"],
        ),
        (
            "crates/ryn-app/Cargo.toml",
            &[
                "[\"../../LICENSE\", \"usr/share/doc/readwyn/\"",
                "dest = \"/usr/share/doc/readwyn/LICENSE\"",
            ],
        ),
        (
            "crates/ryn-headless/Cargo.toml",
            &[
                "[\"../../LICENSE\", \"usr/share/doc/readwyn-server/\"",
                "dest = \"/usr/share/doc/readwyn-server/LICENSE\"",
            ],
        ),
    ] {
        let text = repo_file(file);
        for line in lines {
            assert!(text.contains(line), "{file} has no {line}");
        }
    }
}

#[test]
fn every_embedded_font_ships_with_its_licence() {
    let fonts = repo_file("crates/ryn-ui/src/fonts.rs");
    let list = fonts
        .split("bundled!(\n")
        .nth(1)
        .expect("the list of bundled!");
    let names: Vec<&str> = list[..list.find(");").unwrap()]
        .split('"')
        .skip(1)
        .step_by(2)
        .collect();
    assert!(names.len() > 10, "{names:?}");

    let make_app = repo_file("tools/make-app");
    let line = make_app
        .lines()
        .find_map(|l| l.strip_prefix("font_licences=("))
        .expect("tools/make-app has no line font_licences=(...)");
    let licences: Vec<&str> = line.trim_end_matches(')').split_whitespace().collect();
    for name in &names {
        let lower = name.to_lowercase();
        assert!(
            licences
                .iter()
                .any(|l| lower.starts_with(l.trim_start_matches("OFL-"))),
            "tools/make-app copies no licence of the font {name}"
        );
    }

    let manifest = repo_file("crates/ryn-app/Cargo.toml");
    let (deb, rpm) = manifest
        .split_once("[package.metadata.generate-rpm]")
        .expect("an rpm section");
    for licence in &licences {
        let text = repo_file(&format!("crates/ryn-ui/assets/fonts/{licence}.txt"));
        assert!(
            text.starts_with("Copyright "),
            "{licence}: no copyright line"
        );
        // The licence of the Noto CJK serif fonts breaks this line after the comma.
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.contains("SIL Open Font License, Version 1.1"),
            "{licence}"
        );
        let source = format!("crates/ryn-ui/assets/fonts/{licence}.txt\"");
        assert!(deb.contains(&source), "the deb package lacks {licence}");
        assert!(rpm.contains(&source), "the rpm package lacks {licence}");
    }
}

/// Listening runs espeak-ng as a separate program (`docs/reading/listening.md`, "Text to sounds").
/// The app carries the program, its licence (GPL-3.0), and where its source is, but no
/// data: each download of voices brings the data of its languages. The Linux packages
/// carry their own program in `/usr/lib/readwyn/`: the `espeak-ng-data` of Ubuntu and
/// Debian has no Mandarin.
#[test]
fn espeak_ng_ships_as_a_separate_program_with_its_licence() {
    let make_app = repo_file("tools/make-app");
    for part in ["\"$helpers/espeak-ng\"", "Licenses/espeak-ng", "SOURCE.txt"] {
        assert!(make_app.contains(part), "tools/make-app has no {part}");
    }
    assert!(
        !make_app.contains("cp -R \"$espeak/espeak-ng-data\""),
        "the app carries no data of espeak-ng"
    );
    let cargo = repo_file("crates/ryn-app/Cargo.toml");
    let deb = cargo
        .split("[package.metadata.deb]")
        .nth(1)
        .expect("deb metadata");
    let depends = deb
        .lines()
        .find(|l| l.starts_with("depends"))
        .expect("deb depends");
    assert!(!depends.contains("espeak-ng"), "{depends}");
    let rpm = cargo
        .split("[package.metadata.generate-rpm]")
        .nth(1)
        .expect("rpm metadata");
    let requires = rpm
        .split("[package.metadata.generate-rpm.requires]")
        .nth(1)
        .expect("rpm requires");
    assert!(!requires.contains("espeak-ng"), "{requires}");
    for package in [deb, rpm] {
        for part in [
            "target/linux-packages/espeak-ng/espeak-ng",
            "target/linux-packages/espeak-ng/COPYING",
            "target/linux-packages/espeak-ng/SOURCE.txt",
            "/usr/lib/readwyn/",
        ] {
            assert!(package.contains(part), "a Linux package lacks {part}");
        }
    }
    let packages = repo_file("tools/make-linux-packages");
    assert!(
        packages.contains("espeak-build -- linux"),
        "tools/make-linux-packages"
    );
}

/// The app ships with no voice and no model (`docs/reading/listening.md`, "Downloads"): no file of
/// a model, a voice, or the data of espeak-ng goes into the app or the Linux packages.
#[test]
fn the_packages_carry_no_voice_and_no_model() {
    let make_app = repo_file("tools/make-app");
    let cargo = repo_file("crates/ryn-app/Cargo.toml");
    for part in [
        ".onnx\"",
        ".onnx.json",
        ".safetensors",
        "voices/",
        "espeak-ng-data",
    ] {
        assert!(!cargo.contains(part), "a Linux package carries {part}");
    }
    for part in [".onnx", ".safetensors", "espeak-ng-data\" \"$app"] {
        assert!(!make_app.contains(part), "the app carries {part}");
    }
}

/// The app has its own encryption: standard algorithms that are not the encryption of the
/// system, TLS 1.3 (rustls with aws-lc-rs) and CPace for the pairing code
/// (`docs/engine/server.md`). The app is not in the store of France, so this encryption needs
/// no export compliance documentation, and Apple says `false` for such an app.
/// With `true` and no `ITSEncryptionExportComplianceCode`,
/// App Store Connect refuses the upload (90592). If the app goes into the store of France,
/// the French encryption declaration comes first, and then the key is `true` with the code
/// of Apple in `ITSEncryptionExportComplianceCode`.
#[test]
fn the_app_declares_its_encryption() {
    let compact: String = info_plist().split_whitespace().collect();
    assert!(
        compact.contains("<key>ITSAppUsesNonExemptEncryption</key><false/>"),
        "Info.plist has no ITSAppUsesNonExemptEncryption false"
    );
}

/// The background server is a job that macOS may throttle: `ProcessType` `Standard`, not
/// `Interactive`, in the agent of the bundle and in the agent outside a bundle
/// (`docs/engine/server.md`, "The background server").
#[test]
fn the_agent_of_the_background_server_lets_macos_throttle_it() {
    for path in [
        "macos/server-agent.plist",
        "crates/ryn-app/src/login_item.rs",
    ] {
        let compact: String = repo_file(path).split_whitespace().collect();
        assert!(
            compact.contains("<key>ProcessType</key><string>Standard</string>"),
            "{path}: the agent has no ProcessType Standard"
        );
        assert!(!compact.contains("Interactive"), "{path}");
    }
}

/// In the App Sandbox, the command-line program reads a book file of the Downloads folder
/// without a folder that the user allowed (`docs/engine/cli.md`, "In the App Sandbox").
#[test]
fn the_app_reads_the_downloads_folder_in_the_sandbox() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../macos/Readwyn.entitlements");
    let compact: String = std::fs::read_to_string(path)
        .unwrap()
        .split_whitespace()
        .collect();
    assert!(
        compact.contains("<key>com.apple.security.files.downloads.read-only</key><true/>"),
        "macos/Readwyn.entitlements has no com.apple.security.files.downloads.read-only"
    );
}

/// In the App Sandbox, a file that the app makes in a folder that the user selected gets no
/// quarantine, so the app leaves no `._<name>` file beside it on a FAT e-reader
/// (`docs/security.md`, "Secrets and the sandbox").
#[test]
fn the_app_leaves_no_quarantine_file_on_an_e_reader() {
    let compact: String = repo_file("macos/Readwyn.entitlements")
        .split_whitespace()
        .collect();
    assert!(
        compact.contains("<key>com.apple.security.files.user-selected.executable</key><true/>"),
        "macos/Readwyn.entitlements has no com.apple.security.files.user-selected.executable"
    );
}

/// The app and the Linux packages carry no asset of the 3D library: the app downloads the
/// files that the library of the user needs (`docs/library/3d.md`, "Assets").
#[test]
fn the_packages_carry_no_asset_of_the_3d_library() {
    let make_app = repo_file("tools/make-app");
    let packages = repo_file("tools/make-linux-packages");
    let cargo = repo_file("crates/ryn-app/Cargo.toml");
    assert!(
        !make_app.contains("Resources/library3d"),
        "the app carries the assets of the 3D library"
    );
    assert!(
        !cargo.contains("library3d"),
        "a Linux package carries the assets of the 3D library"
    );
    assert!(
        !packages.contains("stage_library3d"),
        "tools/make-linux-packages stages the assets of the 3D library"
    );
}

/// The app carries no accent icon helper (the owner, 2026-11-16): on macOS 26 and later it
/// downloads the icon of an accent and makes the helper in its data folder
/// (`crates/ryn-ui/src/app_icon.rs`, `docs/storage.md`, "Accent icons"). The app carries the
/// one program `Contents/Helpers/readwyn-icon`, to which each helper links, and the Cobalt
/// icon of the bundle.
#[test]
fn the_app_carries_no_accent_icon_helper() {
    let make_app = repo_file("tools/make-app");
    for part in [
        "Readwyn $name.app",
        "icon-helper/Info.plist",
        "icon \"$theme\"",
    ] {
        assert!(
            !make_app.contains(part),
            "tools/make-app makes an accent icon helper: {part}"
        );
    }
    assert!(
        !make_app.contains("\"$helpers\"/*.app"),
        "tools/make-app signs the helper apps"
    );
    for part in [
        "\"$helpers/readwyn-icon\"",
        "icon cobalt \"$app/Contents/Resources\"",
    ] {
        assert!(make_app.contains(part), "tools/make-app has no {part}");
    }
}

/// The app binary embeds no pronunciation data (`docs/reading/listening.md`, "Downloads"):
/// vendor/misaki-rs reads its lexicons and its tagger from the folder of a download, and
/// piper-plus-g2p builds without its embedded dictionaries.
#[test]
fn the_app_binary_embeds_no_pronunciation_data() {
    let root = repo_file("Cargo.toml");
    assert!(root.contains("misaki-rs = { path = \"vendor/misaki-rs\" }"));
    let tts = repo_file("crates/ryn-tts/Cargo.toml");
    assert!(!tts.contains("bundled-dicts"));
    for file in [
        "vendor/misaki-rs/src/data.rs",
        "vendor/misaki-rs/src/spacy_tagger.rs",
    ] {
        let source = repo_file(file);
        for data in ["us_gold.json", "gb_silver.json", "tagger.bin\")"] {
            assert!(
                !source.contains(&format!("include_str!(\"../data/{data}"))
                    && !source.contains(&format!("include_bytes!(\"../data/{data}")),
                "{file} embeds {data}"
            );
        }
    }
}

/// The Quick Look extension reads the size of a cover from its header
/// (`ryn_formats::comic::image_size`) and decodes it with ImageIO: it links no image
/// decoder of Rust (`docs/build-and-test.md`, "The Quick Look extension").
#[test]
fn the_quick_look_extension_links_no_image_decoder() {
    let cargo = repo_file("crates/ryn-quicklook/Cargo.toml");
    let dependencies = cargo
        .split("[dependencies]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .expect("ryn-quicklook has dependencies");
    assert!(
        !dependencies.lines().any(|l| l.starts_with("image")),
        "{dependencies}"
    );
    let source = repo_file("crates/ryn-quicklook/src/lib.rs");
    assert!(
        !source.contains("image::"),
        "ryn-quicklook calls the image crate"
    );
}

/// The binary of the Quick Look extension ships without symbols: `tools/make-app` makes its
/// dSYM next to the dSYM of the app, then strips it, then signs it.
#[test]
fn the_quick_look_extension_ships_stripped_with_its_dsym() {
    let make_app = repo_file("tools/make-app");
    let at = |part: &str| {
        make_app
            .find(part)
            .unwrap_or_else(|| panic!("tools/make-app has no {part}"))
    };
    let dsym = at("dsymutil \"$preview/Contents/MacOS/ReadwynPreview\"");
    let strip = at("strip \"$preview/Contents/MacOS/ReadwynPreview\"");
    let sign = at("--entitlements \"$preview_entitlements\" \"$preview\"");
    assert!(dsym < strip && strip < sign, "dSYM, then strip, then sign");
    assert!(make_app.contains("$REPO/target/$profile/ReadwynPreview.dSYM"));
}

/// The app embeds the metallibs of the 3D library and of GPUI. Their shaders have no debug
/// line tables: the code is the same without them.
#[test]
fn the_shaders_carry_no_debug_line_tables() {
    for file in ["crates/ryn-render3d/build.rs", "vendor/gpui/build.rs"] {
        let source = repo_file(file);
        assert!(source.contains("\"metal\""), "{file} compiles no shader");
        assert!(!source.contains("-gline-tables-only"), "{file}");
    }
}

/// The crash reports of App Store Connect name the functions and the lines only with the dSYMs
/// of the build (`docs/build-and-test.md`, "Crash reports"). The cache wrapper kache makes an
/// empty dSYM for a program that it caches, so `tools/make-app` builds the programs without
/// its cache, stops if a dSYM has no function, and keeps the dSYMs of a store build in an
/// archive of Xcode.
#[test]
fn the_build_that_ships_keeps_the_symbols_of_its_crash_reports() {
    let make_app = repo_file("tools/make-app");
    let build = make_app
        .lines()
        .find(|l| l.contains("cargo build -p ryn-app"))
        .expect("tools/make-app builds ryn-app");
    assert!(build.contains("KACHE_CACHE_EXECUTABLES=0"), "{build}");
    assert!(make_app.contains("dwarfdump --statistics"));
    assert!(make_app.contains("Library/Developer/Xcode/Archives"));
    assert!(make_app.contains(".xcarchive\"") && make_app.contains("\"$archive/dSYMs\""));
}

/// Each package carries the command-line program `readwyn-cli` (`docs/engine/cli.md`, "The
/// program"): a link to the app in `Readwyn.app`, and the launcher in the deb and rpm
/// packages, which `tools/make-linux-packages` builds.
#[test]
fn every_package_carries_the_command_line_program() {
    let make_app = repo_file("tools/make-app");
    assert!(
        make_app.contains(r#"ln -s ../MacOS/readwyn "$helpers/readwyn-cli""#),
        "tools/make-app makes no link Contents/Helpers/readwyn-cli"
    );
    let manifest = repo_file("crates/ryn-app/Cargo.toml");
    assert!(
        manifest.contains(r#"["target/release/readwyn-cli", "usr/bin/", "755"]"#),
        "the deb package has no /usr/bin/readwyn-cli"
    );
    assert!(
        manifest
            .contains(r#"source = "target/release/readwyn-cli", dest = "/usr/bin/readwyn-cli""#),
        "the rpm package has no /usr/bin/readwyn-cli"
    );
    let packages = repo_file("tools/make-linux-packages");
    assert!(
        packages.contains("ryn-cli-launcher readwyn-cli"),
        "tools/make-linux-packages does not build the launcher"
    );
}

/// Runs `tools/make-app --store` from a copy of the script in an empty checkout, on a Mac
/// whose `uname -m` is `arch`, with signing values and profiles that are not real. The fake
/// `cargo` exits at once, so no build runs. Gives the result and whether the build started.
#[cfg(unix)]
fn store_build_on(arch: &str) -> (std::process::Output, bool) {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let bin = dir.path().join("bin");
    let store = repo.join(".tools/store");
    for folder in [&repo.join("tools"), &bin, &store] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(repo.join("tools/make-app"), repo_file("tools/make-app")).unwrap();
    for profile in [
        "Readwyn.provisionprofile",
        "ReadwynPreview.provisionprofile",
    ] {
        std::fs::write(store.join(profile), "").unwrap();
    }
    let started = dir.path().join("the build started");
    let fakes = [
        ("uname", format!("#!/bin/sh\necho {arch}\n")),
        (
            "cargo",
            format!("#!/bin/sh\ntouch '{}'\nexit 1\n", started.display()),
        ),
    ];
    for (name, script) in fakes {
        ryn_test_rules::script::write(&bin.join(name), &script);
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let output = std::process::Command::new("bash")
        .arg(repo.join("tools/make-app"))
        .arg("--store")
        .env_clear()
        .env("PATH", path)
        .env("READWYN_SIGN_IDENTITY", "Apple Distribution: Test")
        .env(
            "READWYN_INSTALLER_IDENTITY",
            "3rd Party Mac Developer Installer: Test",
        )
        .env("READWYN_TEAM_ID", "TESTTEAM00")
        .output()
        .unwrap();
    (output, started.exists())
}

/// The Mac app runs on a Mac with Apple silicon, and `tools/make-app --store` builds for the
/// architecture of the Mac that builds it (`docs/features.md`, "macOS"). On another Mac, it
/// stops before the build and names the rule.
#[cfg(unix)]
#[test]
fn the_store_build_refuses_a_mac_without_apple_silicon() {
    let (output, started) = store_build_on("x86_64");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(!started, "the store build started on x86_64: {stderr}");
    assert!(
        stderr.contains("Apple silicon") && stderr.contains("docs/features.md"),
        "{stderr}"
    );

    let (output, started) = store_build_on("arm64");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(started, "the store build did not start on arm64: {stderr}");
}
