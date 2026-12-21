use super::*;

#[test]
fn the_config_turns_off_audio_and_keeps_klatt() {
    let config = config_h("1.52.0");
    assert!(config.contains("#define USE_LIBPCAUDIO 0"), "{config}");
    assert!(config.contains("#define USE_LIBSONIC 0"), "{config}");
    assert!(config.contains("#define USE_MBROLA 0"), "{config}");
    assert!(config.contains("#define USE_ASYNC 0"), "{config}");
    assert!(config.contains("#define USE_KLATT 1"), "{config}");
    assert!(
        config.contains("#define PACKAGE_VERSION \"1.52.0\""),
        "{config}"
    );
}

#[test]
fn a_dictionary_needs_its_rules_and_its_list() {
    let dir = tempfile::tempdir().expect("dir");
    for name in [
        "fr_rules", "fr_list", "en_rules", "en_list", "en_listx", "xx_rules",
    ] {
        std::fs::write(dir.path().join(name), "").expect("write");
    }
    assert_eq!(dictionaries(dir.path()).expect("list"), ["en", "fr"]);
}

#[test]
fn the_files_of_a_dictionary_include_its_extras() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::create_dir(dir.path().join("extra")).expect("extra");
    for name in [
        "en_rules",
        "en_list",
        "en_emoji",
        "extra/en_listx",
        "fr_rules",
        "fr_list",
        "fr_listx",
    ] {
        std::fs::write(dir.path().join(name), "").expect("write");
    }
    let names = |d: &str| -> Vec<String> {
        dictionary_files(dir.path(), d)
            .iter()
            .map(|p| {
                p.strip_prefix(dir.path())
                    .expect("in")
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect()
    };
    assert_eq!(
        names("en"),
        ["en_rules", "en_list", "extra/en_listx", "en_emoji"]
    );
    assert_eq!(names("fr"), ["fr_rules", "fr_list", "fr_listx"]);
}

#[test]
fn linux_builds_with_zig_for_the_glibc_of_the_packages() {
    assert_eq!(
        compiler_args(Target::Linux("aarch64")),
        [
            "cc",
            "-target",
            "aarch64-linux-gnu.2.35",
            "-D_POSIX_C_SOURCE=200809L",
            "-D_DEFAULT_SOURCE"
        ]
    );
    assert_eq!(compiler_args(Target::Mac), Vec::<String>::new());
    assert_eq!(compiler(Target::Mac), "clang");
    assert_eq!(compiler(Target::Linux("x86_64")), "zig");
    assert_eq!(program_dir(Target::Linux("x86_64")), "linux-x86_64");
}

#[test]
fn each_language_takes_the_shared_files_english_and_its_own() {
    let czech = files(&["cs"]);
    for shared in [
        "phondata",
        "phonindex",
        "phontab",
        "intonations",
        "en_dict",
        "lang/gmw/en",
    ] {
        assert!(czech.contains(&shared), "{shared}");
    }
    assert!(czech.contains(&"cs_dict"));
    assert!(czech.contains(&"lang/zlw/cs"));
    assert!(!czech.contains(&"cmn_dict"));
    // A file is listed once, also for several languages.
    let natural = files(&["en", "es", "fr", "pt", "it"]);
    let mut sorted = natural.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), natural.len());
    assert!(natural.contains(&"lang/roa/pt-BR"));
    // A language without espeak-ng data (German, Pocket TTS) adds nothing of its own.
    assert_eq!(files(&["de"]), files(&[]));
}

#[test]
fn the_catalog_lists_each_file_with_its_address_size_and_hash() {
    let source = catalog_source(&[
        Entry {
            path: "phondata".into(),
            size: 3,
            sha256: "ab".into(),
        },
        Entry {
            path: "cs_dict".into(),
            size: 5,
            sha256: "cd".into(),
        },
    ]);
    assert!(source.contains("do not edit"), "{source}");
    assert!(source.contains("(\"phondata\", 3, \"ab\")"), "{source}");
    assert!(source.contains("(\"cs_dict\", 5, \"cd\")"), "{source}");
    assert!(
        source.contains("https://readwyn.com/voices/espeak-ng/1.52.0/"),
        "{source}"
    );
}

#[test]
fn the_data_path_may_be_long() {
    // espeak-ng keeps its data path in 160 bytes by default; the folder of a pack in the
    // container of the sandboxed app can be longer.
    assert!(defines().contains(&"-DN_PATH_HOME=1024"));
    assert!(defines().contains(&"-DLIBESPEAK_NG_EXPORT=1"));
}

/// The app is for Apple silicon only (`tools/make-app`): an x86_64 part would only take
/// room in the app.
#[test]
fn the_mac_program_is_for_apple_silicon_only() {
    assert_eq!(
        target_flags(Target::Mac),
        ["-arch", "arm64", "-mmacosx-version-min=11.0"]
    );
    assert!(target_flags(Target::Linux("x86_64")).is_empty());
    assert!(strips(Target::Mac));
    assert!(!strips(Target::Linux("aarch64")));
}

/// clang-cl reads an argument that starts with `/` as an option: on Linux, the source
/// `/work/readwyn/...` was the option `/w`. The sources of a Windows build come after `--`,
/// and the options before it.
#[test]
fn the_sources_of_a_windows_build_come_after_the_end_of_the_options() {
    let root = Path::new("/work/readwyn/.tools/espeak/src/espeak-ng-1.52.0");
    let config = Path::new("/work/readwyn/.tools/espeak/out/include");
    let program = Path::new("/work/readwyn/.tools/espeak/out/windows-x86_64/espeak-ng.exe");
    let args = compile_args(root, config, program, Target::Windows);
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let end = args.iter().position(|a| a == "--").expect("no --");
    let fe = args
        .iter()
        .position(|a| a.starts_with("/Fe"))
        .expect("no /Fe");
    assert!(fe < end, "{args:?}");
    let sources: Vec<&String> = args.iter().filter(|a| a.ends_with(".c")).collect();
    assert!(!sources.is_empty());
    for source in sources {
        let at = args.iter().position(|a| a == source).unwrap_or(0);
        assert!(at > end, "{source} before --: {args:?}");
    }
    // The other targets keep `-o` and no `--`.
    let mac = compile_args(root, config, Path::new("/tmp/espeak-ng"), Target::Mac);
    assert!(!mac.iter().any(|a| a == "--"));
    assert!(mac.iter().any(|a| a == "-o"));
}

/// Windows builds with `clang-cl` of the Build Tools, with the C runtime in the program:
/// `espeak-ng.exe` runs in a VM without the Visual C++ runtime.
#[test]
fn windows_builds_with_clang_cl_and_a_static_runtime() {
    assert_eq!(compiler(Target::Windows), "clang-cl");
    assert_eq!(program_dir(Target::Windows), "windows-x86_64");
    assert_eq!(program_name(Target::Windows), "espeak-ng.exe");
    assert_eq!(program_name(Target::Mac), "espeak-ng");
    let args = compiler_args(Target::Windows);
    assert!(args.contains(&"/MT".to_owned()));
    assert!(args.contains(&"-D_CRT_SECURE_NO_WARNINGS".to_owned()));
    // `espeak-ng.c` calls `_setmode` of `<io.h>` for a WAV file on stdout without the include.
    assert!(args.contains(&"/FIio.h".to_owned()));
    // `espeak_ng_InitializePath` reads the registry (`RegOpenKeyExA`).
    assert!(args.contains(&"advapi32.lib".to_owned()));
    assert!(!strips(Target::Windows));
    let config = config_h_for(Target::Windows, "1.52.0");
    assert!(config.contains("#define HAVE_MKSTEMP 0\n"));
    assert!(config_h_for(Target::Mac, "1.52.0").contains("#define HAVE_MKSTEMP 1\n"));
}

/// The tests in a Linux work container run a program and data of the pinned version: the
/// espeak-ng of Ubuntu is older (`docs/build-and-test.md`, "Checks that ran nothing").
/// The container builds both with its own `cc`, for itself.
#[test]
fn a_work_container_builds_with_its_own_compiler() {
    assert_eq!(compiler(Target::Container), "cc");
    assert_eq!(compiler_path(Target::Container), "cc");
    assert_eq!(
        compiler_args(Target::Container),
        ["-D_POSIX_C_SOURCE=200809L", "-D_DEFAULT_SOURCE"]
    );
    assert!(target_flags(Target::Container).is_empty());
    assert!(!strips(Target::Container));
    assert_eq!(program_dir(Target::Container), "container");
    assert_eq!(program_name(Target::Container), "espeak-ng");
    assert!(config_h_for(Target::Container, "1.52.0").contains("#define HAVE_MKSTEMP 1\n"));
}

/// GPL-3.0: each copy of the program says where its source and the scripts of its build
/// are. The tag holds the version, so a new version cannot keep the old tag.
#[test]
fn the_note_of_the_source_names_the_tag_of_this_version() {
    let note = source_note();
    assert!(
        note.ends_with(&format!(
            "The source with the tool: {SOURCE_REPOSITORY}/tree/{SOURCE_TAG}\n"
        )),
        "{note}"
    );
    let number = SOURCE_TAG
        .strip_prefix(&format!("readwyn-{VERSION}-"))
        .expect("the tag is readwyn-<VERSION>-<n>");
    assert!(number.parse::<u32>().is_ok_and(|n| n >= 1), "{SOURCE_TAG}");
}
