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
    let natural = files(&["en", "es", "fr", "pt", "it"]);
    let mut sorted = natural.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), natural.len());
    assert!(natural.contains(&"lang/roa/pt-BR"));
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
    assert!(defines().contains(&"-DN_PATH_HOME=1024"));
    assert!(defines().contains(&"-DLIBESPEAK_NG_EXPORT=1"));
}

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
    let mac = compile_args(root, config, Path::new("/tmp/espeak-ng"), Target::Mac);
    assert!(!mac.iter().any(|a| a == "--"));
    assert!(mac.iter().any(|a| a == "-o"));
}

#[test]
fn windows_builds_with_clang_cl_and_a_static_runtime() {
    assert_eq!(compiler(Target::Windows), "clang-cl");
    assert_eq!(program_dir(Target::Windows), "windows-x86_64");
    assert_eq!(program_name(Target::Windows), "espeak-ng.exe");
    assert_eq!(program_name(Target::Mac), "espeak-ng");
    let args = compiler_args(Target::Windows);
    assert!(args.contains(&"/MT".to_owned()));
    assert!(args.contains(&"-D_CRT_SECURE_NO_WARNINGS".to_owned()));
    assert!(args.contains(&"/FIio.h".to_owned()));
    assert!(args.contains(&"advapi32.lib".to_owned()));
    assert!(!strips(Target::Windows));
    let config = config_h_for(Target::Windows, "1.52.0");
    assert!(config.contains("#define HAVE_MKSTEMP 0\n"));
    assert!(config_h_for(Target::Mac, "1.52.0").contains("#define HAVE_MKSTEMP 1\n"));
}

/// The espeak-ng of Ubuntu is older than the pinned version, so the container builds its own.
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

#[test]
fn a_download_ends_with_an_error_if_the_server_stops_sending() {
    use std::io::Write;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!(
        "http://{}/a.tar.gz",
        listener.local_addr().expect("address")
    );
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut request = [0u8; 4096];
        let _ = stream.read(&mut request);
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\npart");
        while stream.read(&mut request).is_ok_and(|n| n > 0) {}
    });
    let (send, result) = std::sync::mpsc::channel();
    let from = url.clone();
    std::thread::spawn(move || {
        let _ = send.send(download(&from, Duration::from_millis(300)));
    });
    let error = result
        .recv_timeout(Duration::from_secs(30))
        .expect("the download never ends")
        .expect_err("the body is not whole");
    assert!(error.contains(&url), "{error}");
}

#[test]
fn an_unpack_that_stops_leaves_no_source_that_a_later_build_takes() {
    let dir = tempfile::tempdir().expect("dir");
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none());
    let mut builder = tar::Builder::new(encoder);
    for (name, size) in [("src/common.c", 10), ("phsource/ph_french", 100_000)] {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(size as u64);
        let path = format!("espeak-ng-{VERSION}/{name}");
        builder
            .append_data(&mut header, path, &vec![b'x'; size][..])
            .expect("an entry");
    }
    let good = builder
        .into_inner()
        .and_then(|gz| gz.finish())
        .expect("the archive");
    let (archive, dest) = (dir.path().join("a.tar.gz"), dir.path().join("src"));
    std::fs::write(&archive, &good[..50_000]).expect("a cut archive");
    unpack(&archive, &dest).expect_err("the archive is cut");

    std::fs::write(&archive, &good).expect("the archive");
    let root = unpack(&archive, &dest).expect("the whole archive");
    assert_eq!(root, dest.join(format!("espeak-ng-{VERSION}")));
    let last = std::fs::read(root.join("phsource/ph_french")).expect("each file");
    assert_eq!(last.len(), 100_000);
}

#[test]
fn a_program_of_another_build_is_built_again_and_the_one_of_this_build_stays() {
    for target in [Target::Container, Target::Mac] {
        let out = tempfile::tempdir().expect("dir");
        let folder = out.path().join(program_dir(target));
        let program = folder.join("espeak-ng");
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::write(&program, "old").expect("old");
        let run = |text: &'static str| {
            unless_built(out.path(), target, || {
                std::fs::write(&program, text).map_err(|e| e.to_string())?;
                Ok(program.clone())
            })
            .expect("build");
            std::fs::read_to_string(&program).expect("program")
        };
        assert_eq!(run("new"), "new");
        assert_eq!(run("again"), "new");
        std::fs::write(folder.join(BUILD_STAMP), "other").expect("stamp");
        assert_eq!(run("changed"), "changed");
    }
}

#[test]
fn a_build_that_failed_half_way_runs_again() {
    let out = tempfile::tempdir().expect("dir");
    let program = out.path().join("container/espeak-ng");
    std::fs::create_dir(out.path().join("container")).expect("container");
    let stamp = out.path().join("container").join(BUILD_STAMP);
    std::fs::write(&stamp, build_stamp()).expect("stamp");
    let failed = unless_built(out.path(), Target::Container, || {
        std::fs::write(&program, "half").map_err(|e| e.to_string())?;
        Err("no compiler".to_owned())
    });
    assert_eq!(failed, Err("no compiler".to_owned()));
    let built = unless_built(out.path(), Target::Container, || {
        Err("built again".to_owned())
    });
    assert_eq!(built, Err("built again".to_owned()));
}

#[test]
fn a_published_file_of_the_data_keeps_its_bytes_and_its_entry() {
    let dir = tempfile::tempdir().expect("dir");
    let (out, site) = (dir.path().join("out"), dir.path().join("static"));
    let all = files(&LANGUAGES.iter().map(|(tag, _)| *tag).collect::<Vec<_>>());
    let build = |text: &str| {
        for path in &all {
            let file = match *path {
                "COPYING" | "SOURCE.txt" => out.join(path),
                _ => out.join("espeak-ng-data").join(path),
            };
            std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
            std::fs::write(file, format!("{text} {path}")).expect("file");
        }
    };
    let published = |path: &str| {
        std::fs::read_to_string(site.join(site_folder()).join(path)).expect("published")
    };
    build("first");
    let first = publish(&out, &site).expect("first");
    std::fs::remove_file(site.join(site_folder()).join("pl_dict")).expect("remove");

    build("the second");
    let second = publish(&out, &site).expect("second");

    for (path, (old, new)) in all.iter().zip(first.iter().zip(&second)) {
        if *path == "pl_dict" {
            assert_eq!(published(path), "the second pl_dict");
            assert_eq!(new.size, "the second pl_dict".len() as u64);
        } else {
            assert_eq!(published(path), format!("first {path}"));
            assert_eq!(new, old);
        }
    }
}
