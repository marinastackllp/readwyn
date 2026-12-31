use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_options_come_before_the_command() {
    let o = options(&args(&["--language", "ta", "--wait", "sh", "-c", "echo"])).unwrap();
    assert_eq!(o.language.as_deref(), Some("ta"));
    assert!(o.wait);
    assert_eq!(o.rest, ["sh", "-c", "echo"]);
}

#[test]
fn an_option_after_the_command_belongs_to_the_command() {
    let o = options(&args(&["/opt/readwyn/readwyn", "--language", "ta"])).unwrap();
    assert_eq!(o.language, None);
    assert_eq!(o.rest, ["/opt/readwyn/readwyn", "--language", "ta"]);
}

#[test]
fn the_language_can_follow_an_equals_sign_and_a_double_dash_ends_the_options() {
    let o = options(&args(&["--language=zh-Hant", "--", "--wait"])).unwrap();
    assert_eq!(o.language.as_deref(), Some("zh-Hant"));
    assert!(!o.wait);
    assert_eq!(o.rest, ["--wait"]);
}

#[test]
fn a_language_without_a_value_fails() {
    assert!(options(&args(&["--language"])).is_err());
}

#[test]
fn a_capture_refuses_each_word_that_it_does_not_use() {
    let read = |list: &[&str]| capture_options(&args(list));
    let ta = || Some("ta".to_owned());
    let out = || Some(PathBuf::from("out"));
    assert_eq!(read(&[]), Ok((None, None)));
    assert_eq!(read(&["out"]), Ok((None, out())));
    assert_eq!(read(&["--language", "ta"]), Ok((ta(), None)));
    assert_eq!(read(&["--language=ta", "out"]), Ok((ta(), out())));
    for wrong in [
        &["out", "--language", "ta"][..],
        &["out", "--language=ta"],
        &["out", "other"],
        &["--lang=ta"],
        &["--wait", "out"],
    ] {
        assert!(read(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn the_guest_scripts_have_no_rm_and_fill_each_placeholder() {
    for script in [SETUP_VM, SETUP_BUILD] {
        assert!(!script.contains("rm "), "a script deletes a file");
    }
    let vm = SETUP_VM
        .replace("__USER__", "ubuntu")
        .replace("__PORT__", "5900")
        .replace("__BIN_DIR__", BIN_DIR);
    assert!(!vm.contains("__"));
    assert!(vm.contains("WaylandEnable=false"));
    assert!(vm.contains("-rfbport 5900"));
}

#[test]
fn a_process_that_the_app_starts_outlives_the_unit() {
    let words = unit_words(None, false, &args(&["/opt/readwyn/readwyn"]));
    assert!(
        words.contains(&"--property=KillMode=process".to_owned()),
        "{words:?}"
    );
    let dash = words.iter().position(|w| w == "--");
    assert_eq!(dash, Some(words.len() - 2), "{words:?}");
}

#[test]
fn a_command_of_run_starts_with_its_exact_words() {
    let command = args(&["bash", "-c", "f=1; echo ${f} $$"]);
    let words = unit_words(None, true, &command);
    let dash = words.iter().position(|w| w == "--").unwrap();
    assert!(
        words[..dash].contains(&"--expand-environment=no".to_owned()),
        "{words:?}"
    );
    assert_eq!(words[dash + 1..], command);
}

#[cfg(unix)]
#[test]
fn a_command_of_the_tart_vm_starts_with_its_exact_words() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let home = tempfile::tempdir().unwrap();
    let programs = home.path().join(".local/bin");
    std::fs::create_dir_all(&programs).unwrap();
    for (name, text) in [
        ("tart", "#!/bin/bash\nexec bash -c \"${@: -1}\"\n"),
        ("systemctl", "#!/bin/bash\n"),
        (
            "systemd-run",
            "#!/bin/bash\nwhile [[ \"$1\" == --* ]]; do shift; done\nprintf '%s\\n' \"$@\"\n",
        ),
    ] {
        ryn_test_rules::script::write(&programs.join(name), text);
    }
    let out = Command::new(root.join("tools/readwyn-linux"))
        .args(["run", "bash", "-c", "f='a b'; echo ${f} $$"])
        .env("HOME", home.path())
        .env("TMPDIR", home.path())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "bash\n-c\nf='a b'; echo $${f} $$$$\n"
    );
}

#[test]
fn the_next_run_ends_the_processes_of_the_old_unit() {
    let script = unit_script(&args(&["systemd-run", "--", "/opt/readwyn/readwyn"]));
    let kill = script.find("systemctl --user kill readwyn-run");
    let start = script.find("systemd-run");
    assert!(kill.is_some() && kill < start, "{script}");
}

#[test]
fn each_command_takes_the_lease_of_the_pools_that_it_uses() {
    for words in [
        &["sync"][..],
        &["cargo", "test"],
        &["build", "--release"],
        &["setup", "build"],
        &["watch", "-p", "ryn-core"],
        &["watch", "stop"],
        &["check"],
    ] {
        assert_eq!(pools(&args(words)), [WORK_POOL], "{words:?}");
    }
    for words in [
        &["up"][..],
        &["down"],
        &["run", "--wait", "true"],
        &["log"],
        &["exec", "true"],
        &["capture"],
        &["fonts"],
        &["shot"],
        &["do", "key", "Return"],
        &["ip"],
        &["setup", "vm"],
    ] {
        assert_eq!(pools(&args(words)), [DESKTOP_POOL], "{words:?}");
    }
    for words in [&["install"][..], &["setup"], &["setup", "all"]] {
        assert_eq!(pools(&args(words)), [WORK_POOL, DESKTOP_POOL], "{words:?}");
    }
    for words in [&[][..], &["rsh", "host", "true"], &["help"]] {
        assert!(pools(&args(words)).is_empty(), "{words:?}");
    }
}

#[test]
fn only_the_image_of_the_strangers_takes_a_lease_of_the_checkout() {
    assert_eq!(pools(&args(&["strangers", "image"])), [WORK_POOL]);
    for words in [
        &["strangers"][..],
        &["strangers", "seat", "r2-a", "/tmp/a"],
        &["strangers", "free", "r2-a"],
        &["strangers", "agent", "p.md", "a.json", "r2-a"],
        &["strangers", "round", "r2"],
        &["strangers", "mcp"],
        &["strangers", "list"],
    ] {
        assert!(pools(&args(words)).is_empty(), "{words:?}");
    }
}

#[test]
fn each_file_that_git_ignores_is_an_exclude_of_the_sync() {
    let listed = b".claude/worktrees/\0.env\0site/public/\0target/\0";
    assert_eq!(
        ignored_excludes(listed),
        args(&[
            "--exclude",
            "/.claude/worktrees/",
            "--exclude",
            "/.env",
            "--exclude",
            "/site/public/",
            "--exclude",
            "/target/",
        ])
    );
}

#[test]
fn each_copy_has_its_own_port_tag_and_files() {
    let a = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let b = CopyRun::new(4243, 1_700_000_000, 1, CopyFiles::binaries());
    assert_ne!(a.port, b.port);
    assert_ne!(a.tag, b.tag);
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&a.port));
    let pack = a.pack_script();
    assert!(
        pack.contains(&a.tag) && pack.contains("sha256sum"),
        "{pack}"
    );
    let serve = a.serve_script();
    assert!(serve.contains(&format!("nc -N -l {}", a.port)), "{serve}");
    assert!(serve.contains("timeout --foreground"), "{serve}");
    assert!(!serve.contains("7070"), "{serve}");
}

#[test]
fn each_attempt_of_a_copy_has_its_own_port_and_tag() {
    let first = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let second = CopyRun::new(4242, 1_700_000_000, 2, CopyFiles::binaries());
    assert_ne!(first.port, second.port);
    assert_ne!(first.tag, second.tag);
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&second.port));
    assert!(second.tag.starts_with("readwyn-copy-"), "{}", second.tag);
    let last = CopyRun::new(u32::MAX, 0, COPY_ATTEMPTS, CopyFiles::binaries());
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&last.port));
}

#[test]
fn the_vm_takes_a_stream_only_if_its_sum_is_the_sum_of_the_container() {
    let run = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let receive = run.receive_script("10.0.0.5", &"ab".repeat(32));
    assert!(
        receive.contains(&format!("{}  ", "ab".repeat(32))) && receive.contains("sha256sum -c"),
        "{receive}"
    );
    assert!(
        receive.contains(&format!("nc -d -w 60 10.0.0.5 {}", run.port)),
        "{receive}"
    );
    assert!(receive.contains(&run.tag), "{receive}");
    let check = receive.find("sha256sum -c").unwrap();
    let unpack = receive.find("--zstd -xf").unwrap();
    assert!(check < unpack, "{receive}");
    assert!(
        receive.contains(&format!("tar -C {BIN_DIR} --zstd -xf")),
        "{receive}"
    );
    let binaries = receive.find("sha256sum -c --quiet SHA256SUMS").unwrap();
    assert!(unpack < binaries, "{receive}");
}

#[test]
fn the_container_packs_the_entries_of_the_files_from_their_folder() {
    let run = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let pack = run.pack_script();
    assert!(pack.contains(&format!("cd {STAGE}\n")), "{pack}");
    assert!(
        pack.contains(&format!(
            "tar --zstd -cf /tmp/{}.tar.zst readwyn ryn-capture SHA256SUMS",
            run.tag
        )),
        "{pack}"
    );
}

#[test]
fn a_failed_copy_runs_again_until_it_succeeds_or_the_attempts_end() {
    // (the attempts, the attempt that succeeds, the attempts that run)
    for (attempts, good, ran) in [(3, 3, 3), (3, 1, 1), (3, 4, 3), (0, 1, 0)] {
        let case = format!("{attempts} attempts, number {good} succeeds");
        let error = |attempt| format!("unexpected end of file ({attempt})");
        let (mut seen, mut failed) = (Vec::new(), Vec::new());
        let result = with_attempts(
            attempts,
            |attempt| {
                seen.push(attempt);
                if attempt == good {
                    Ok("copied")
                } else {
                    Err(error(attempt))
                }
            },
            |attempt, e| failed.push((attempt, e.to_owned())),
        );
        assert_eq!(seen, (1..=ran).collect::<Vec<_>>(), "{case}");
        let told = (1..=ran).filter(|n| *n != good).map(|n| (n, error(n)));
        assert_eq!(failed, told.collect::<Vec<_>>(), "{case}");
        match result {
            Ok(value) => assert!(good <= attempts && value == "copied", "{case}"),
            Err(e) => {
                assert!(good > attempts, "{case}: {e}");
                assert!(
                    e.contains(&format!("failed {attempts} times")),
                    "{case}: {e}"
                );
                assert!(ran == 0 || e.contains(&error(ran)), "{case}: {e}");
            }
        }
    }
    const { assert!(COPY_ATTEMPTS > 1) };
}

#[test]
fn a_stream_sum_is_64_hex_digits() {
    assert_eq!(stream_sum("  ab12\n"), None);
    let sum = "0123456789abcdef".repeat(4);
    assert_eq!(stream_sum(&format!("{sum}\n")), Some(sum.clone()));
    assert_eq!(stream_sum(&format!("noise\n{sum}  /tmp/x\n")), Some(sum));
}

#[test]
fn a_capture_build_builds_and_copies_only_the_capture_binary() {
    let options = build_options(&args(&["--capture"])).unwrap();
    assert_eq!(
        options,
        BuildOptions {
            release: false,
            capture_only: true
        }
    );
    let script = build_script(options);
    assert!(!script.contains("--bin readwyn"), "{script}");
    assert!(!script.contains("target/debug/readwyn"), "{script}");
    assert!(script.contains("--test capture --no-run"), "{script}");
    assert!(
        script.contains("sha256sum ryn-capture >SHA256SUMS"),
        "{script}"
    );
    assert_eq!(
        CopyFiles::binaries_of(true).entries,
        ["ryn-capture", "SHA256SUMS"]
    );
}

#[test]
fn a_full_build_builds_and_copies_the_app_and_the_capture_binary() {
    let options = build_options(&args(&["--release"])).unwrap();
    assert!(options.release && !options.capture_only);
    let script = build_script(options);
    assert!(
        script.contains("cargo build --release --features knobs -p ryn-app --bin readwyn"),
        "{script}"
    );
    assert!(
        script.contains("cargo test --release --features knobs -p ryn-ui --test capture --no-run"),
        "the release capture binary reads the knob RYN_LANGUAGE: {script}"
    );
    assert!(
        script.contains("sha256sum readwyn ryn-capture >SHA256SUMS"),
        "{script}"
    );
    assert_eq!(
        CopyFiles::binaries_of(false).entries,
        CopyFiles::binaries().entries
    );
    assert!(build_options(&args(&["--fast"])).is_err());
}

#[test]
fn a_capture_build_takes_the_lease_of_the_work_container_only() {
    assert_eq!(pools(&args(&["build", "--capture"])), [WORK_POOL]);
    assert_eq!(
        pools(&args(&["install", "--capture"])),
        [WORK_POOL, DESKTOP_POOL]
    );
}

#[test]
fn a_run_of_tests_keeps_its_temporary_files_in_memory_and_empties_them() {
    let words = cargo_words(&args(&["nextest", "run"]));
    let script = container_script(&words, "/work/readwyn-private/0123", false);
    let folder = "export TMPDIR=/dev/shm/readwyn-tests/$$ && rm -rf $TMPDIR && \
                  mkdir -m 1777 -p $TMPDIR && ";
    let run = format!(
        "cd /work/readwyn && export {NO_JITTER} READWYN_PRIVATE=/work/readwyn-private/0123 && {}; code=$?; ",
        shell::join(&words)
    );
    let parts = [folder, run.as_str(), "rm -rf $TMPDIR; exit $code"];
    let places = parts.map(|part| script.find(part));
    assert!(places[0].is_some() && places.is_sorted(), "{script}");
    assert!(script.ends_with(parts[2]), "{script}");
    let build = cargo_words(&args(&["build", "-p", "ryn-app"]));
    assert_eq!(
        container_script(&build, "/work/readwyn-private/0123", false),
        format!(
            "cd /work/readwyn && export {NO_JITTER} READWYN_PRIVATE=/work/readwyn-private/0123 && \
             cargo build -p ryn-app"
        )
    );
}

#[test]
fn an_incremental_build_in_the_container_uses_no_cache() {
    let build = cargo_words(&args(&["build", "-p", "ryn-app"]));
    let script = container_script(&build, "/private", true);
    let variables = "READWYN_PRIVATE=/private RUSTC_WRAPPER= CARGO_INCREMENTAL=1 \
                     CARGO_PROFILE_DEV_DEBUG=0 && cargo build";
    assert!(script.contains(variables), "{script}");
}

#[cfg(unix)]
#[test]
fn two_runs_of_tests_in_one_container_keep_their_own_temporary_files() {
    let folder = tempfile::tempdir().unwrap();
    let [tree, shm, programs] = ["tree", "shm", "programs"].map(|n| folder.path().join(n));
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::create_dir_all(&programs).unwrap();
    const ABOVE_EACH_PROCESS_ID: &str = "99999999";
    std::fs::create_dir_all(shm.join(ABOVE_EACH_PROCESS_ID)).unwrap();
    ryn_test_rules::script::write(
        &programs.join("cargo"),
        r#"#!/bin/bash
[[ "$2" == waits ]] || exit 0
echo mine >"$TMPDIR/file" && touch started
for _ in $(seq 1200); do
    [[ -e go ]] && break
    sleep 0.05
done
cat "$TMPDIR/file"
"#,
    );
    let path = std::env::var("PATH").unwrap();
    let run = |name: &str| {
        let script = container_script(&cargo_words(&args(&["test", name])), "/private", false)
            .replace(TEST_TMP, shm.to_str().unwrap())
            .replace(TREE, tree.to_str().unwrap());
        let mut command = Command::new("bash");
        command
            .args(["-c", &script])
            .env("PATH", format!("{}:{path}", programs.display()))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    };
    let first = run("waits").spawn().unwrap();
    let start = Instant::now();
    while !tree.join("started").exists() {
        assert!(start.elapsed() < Duration::from_secs(60), "no start");
        std::thread::sleep(Duration::from_millis(20));
    }
    let second = run("ends").output().unwrap();
    std::fs::write(tree.join("go"), "").unwrap();
    let first = first.wait_with_output().unwrap();
    assert!(second.status.success(), "{second:?}");
    assert!(first.status.success(), "{first:?}");
    assert_eq!(first.stdout, b"mine\n");
    assert_eq!(
        std::fs::read_dir(&shm).unwrap().count(),
        0,
        "a folder of an ended run stays in memory"
    );
}

#[test]
fn setup_vm_makes_a_vm_of_the_size_of_the_document() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let text = std::fs::read_to_string(root.join("docs/information/vm-rules.md")).unwrap();
    let size = VM_SIZE;
    let sentence = format!(
        "{} vCPU, {} GiB, and a {} GiB root disk (`VM_SIZE`",
        size.0, size.1, size.2
    );
    assert!(text.contains(&sentence), "the document says: {sentence}");
    let words = vm_launch_words("readwyn-linux-desktop");
    for word in [
        format!("limits.cpu={}", size.0),
        format!("limits.memory={}GiB", size.1),
        format!("root,size={}GiB", size.2),
    ] {
        assert!(words.contains(&word), "{word} is not in {words:?}");
    }
}
