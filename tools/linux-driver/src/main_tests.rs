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

/// "Restart now" of Settings starts a new process of the app and ends the old one. The new
/// process must outlive the main process of the unit (`docs/platforms/vm-linux.md`, "A restart in a
/// unit").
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

/// A process that outlived its unit stays in the group of the unit, and `systemctl stop` of
/// the inactive unit leaves it. The next `run` ends it before it starts its command.
#[test]
fn the_next_run_ends_the_processes_of_the_old_unit() {
    let script = unit_script(&args(&["systemd-run", "--", "/opt/readwyn/readwyn"]));
    let kill = script.find("systemctl --user kill readwyn-run");
    let start = script.find("systemd-run");
    assert!(kill.is_some() && kill < start, "{script}");
}

/// A command that only compiles takes no lease of the desktop VM, and a command that only
/// uses the VM takes no work container (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases"). `build` takes the
/// lease of the VM itself, for its last step `install`.
#[test]
fn each_command_takes_the_lease_of_the_pools_that_it_uses() {
    for words in [
        &["sync"][..],
        &["cargo", "test"],
        &["build", "--release"],
        &["setup", "build"],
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

/// `strangers image` builds the app in a work container. The other commands of the
/// strangers take the lease of the pool `readwyn-strangers` themselves, through the holder
/// of each seat (`docs/platforms/vm-linux.md`, "The pool and the holders"), not the lease
/// of the checkout.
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

/// The tree of a work container is the tree of `tools/readwyn-windows linux` too
/// (`docs/platforms/vm-linux.md`, "The VM on the build server"): one tree and one `target`.
#[test]
fn box_and_the_linux_check_share_one_tree() {
    assert_eq!(TREE, "/work/readwyn");
}

/// The sync sends what git would: the files that git ignores (other worktrees, `.tools`, the
/// built site) stay on this side, each as an exclude anchored at the root.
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
    // A copy of an older run (a driver that a timeout killed) can still run in the container
    // or the VM: it uses another port and another file, so it cannot cut this stream.
    let pack = a.pack_script();
    assert!(
        pack.contains(&a.tag) && pack.contains("sha256sum"),
        "{pack}"
    );
    let serve = a.serve_script();
    assert!(serve.contains(&format!("nc -N -l {}", a.port)), "{serve}");
    // `nc` stays in the process group of the server, so the end of the server ends it.
    assert!(serve.contains("timeout --foreground"), "{serve}");
    assert!(!serve.contains("7070"), "{serve}");
}

/// A second attempt of one driver does not take the port or the files of the first, whose
/// server can still end.
#[test]
fn each_attempt_of_a_copy_has_its_own_port_and_tag() {
    let first = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let second = CopyRun::new(4242, 1_700_000_000, 2, CopyFiles::binaries());
    assert_ne!(first.port, second.port);
    assert_ne!(first.tag, second.tag);
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&second.port));
    // Each tag is a copy that the next copy ends (`STOP_OLD_COPIES`).
    assert!(second.tag.starts_with("readwyn-copy-"), "{}", second.tag);
    let last = CopyRun::new(u32::MAX, 0, COPY_ATTEMPTS, CopyFiles::binaries());
    assert!((COPY_PORTS.0..COPY_PORTS.1).contains(&last.port));
}

#[test]
fn the_vm_takes_a_stream_only_if_its_sum_is_the_sum_of_the_container() {
    let run = CopyRun::new(4242, 1_700_000_000, 1, CopyFiles::binaries());
    let receive = run.receive_script("10.0.0.5", &"ab".repeat(32));
    // A stream that ended early (the sender stopped, or a stale reader took a part of it) is
    // no copy: the VM reads it again.
    assert!(
        receive.contains(&format!("{}  ", "ab".repeat(32))) && receive.contains("sha256sum -c"),
        "{receive}"
    );
    assert!(
        receive.contains(&format!("nc -d -w 60 10.0.0.5 {}", run.port)),
        "{receive}"
    );
    assert!(receive.contains(&run.tag), "{receive}");
    // The binaries change only after a whole stream came.
    let check = receive.find("sha256sum -c").unwrap();
    let unpack = receive.find("--zstd -xf").unwrap();
    assert!(check < unpack, "{receive}");
    // The VM checks the sums of the binaries after the unpack.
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

/// The retry of a copy: a stream through `nc` ended early in about 4 copies of 10
/// ("zstd: unexpected end of file"). A failed copy runs again, at most `attempts` times.
#[test]
fn a_failed_copy_runs_again_until_it_succeeds() {
    let mut seen = Vec::new();
    let mut failed = Vec::new();
    let result = with_attempts(
        3,
        |attempt| {
            seen.push(attempt);
            if attempt < 3 {
                Err(format!("the copy into the VM failed ({attempt})"))
            } else {
                Ok("copied")
            }
        },
        |attempt, e| failed.push((attempt, e.to_owned())),
    );
    assert_eq!(result, Ok("copied"));
    assert_eq!(seen, [1, 2, 3]);
    assert_eq!(
        failed,
        [
            (1, "the copy into the VM failed (1)".to_owned()),
            (2, "the copy into the VM failed (2)".to_owned()),
        ]
    );
}

#[test]
fn a_copy_that_succeeds_at_once_runs_once() {
    let mut seen = 0;
    let result = with_attempts(
        COPY_ATTEMPTS,
        |_| {
            seen += 1;
            Ok(())
        },
        |attempt, e| panic!("attempt {attempt} failed: {e}"),
    );
    assert_eq!(result, Ok(()));
    assert_eq!(seen, 1);
}

/// The attempts are bounded: after the last one, the copy fails with the error of the last
/// attempt.
#[test]
fn a_copy_that_always_fails_stops_after_the_last_attempt() {
    let mut seen = Vec::new();
    let result: Result<()> = with_attempts(
        COPY_ATTEMPTS,
        |attempt| {
            seen.push(attempt);
            Err(format!("zstd: unexpected end of file ({attempt})"))
        },
        |_, _| {},
    );
    assert_eq!(seen, (1..=COPY_ATTEMPTS).collect::<Vec<_>>());
    let e = result.unwrap_err();
    assert!(
        e.contains(&format!("failed {COPY_ATTEMPTS} times"))
            && e.contains(&format!("unexpected end of file ({COPY_ATTEMPTS})")),
        "{e}"
    );
    const { assert!(COPY_ATTEMPTS > 1) };
}

#[test]
fn no_attempt_is_no_copy() {
    let result: Result<()> = with_attempts(0, |_| Ok(()), |_, _| {});
    assert!(result.is_err());
}

#[test]
fn a_stream_sum_is_64_hex_digits() {
    assert_eq!(stream_sum("  ab12\n"), None);
    let sum = "0123456789abcdef".repeat(4);
    assert_eq!(stream_sum(&format!("{sum}\n")), Some(sum.clone()));
    assert_eq!(stream_sum(&format!("noise\n{sum}  /tmp/x\n")), Some(sum));
}

/// `build --capture` builds and stages only the capture binary of `ryn-ui`: loop C of a
/// task needs no link of the app (`docs/platforms/vm-linux.md`, "The VM on the build server").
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
fn a_nextest_run_takes_the_profile_of_the_container_unless_it_names_one() {
    assert_eq!(
        cargo_words(&args(&["nextest", "run", "-p", "ryn-view"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "TMPDIR=/dev/shm/readwyn-tests",
            "cargo",
            "nextest",
            "run",
            "--no-tests=fail",
            "--profile",
            "container",
            "-p",
            "ryn-view"
        ]
    );
    assert_eq!(
        cargo_words(&args(&["--config", "env.A=\"1\"", "nextest", "run"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "TMPDIR=/dev/shm/readwyn-tests",
            "cargo",
            "--config",
            "env.A=\"1\"",
            "nextest",
            "run",
            "--no-tests=fail",
            "--profile",
            "container"
        ]
    );
    for named in [
        &["nextest", "run", "--profile", "default"][..],
        &["nextest", "run", "--profile=default"][..],
    ] {
        let words = cargo_words(&args(named));
        assert!(!words.contains(&"container".to_owned()), "{words:?}");
        assert_eq!(words.iter().filter(|w| w.contains("--profile")).count(), 1);
    }
}

/// A run of tests in a work container sets `RYN_REQUIRE_ALL`, so a test that skips fails
/// (docs/build-and-test.md, "Checks that ran nothing").
#[test]
fn a_run_of_tests_requires_every_test() {
    assert_eq!(
        cargo_words(&args(&["test", "-p", "ryn-core"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "TMPDIR=/dev/shm/readwyn-tests",
            "cargo",
            "test",
            "-p",
            "ryn-core"
        ]
    );
    assert_eq!(
        cargo_words(&args(&["+nightly", "--config", "env.A=\"1\"", "test"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "TMPDIR=/dev/shm/readwyn-tests",
            "cargo",
            "+nightly",
            "--config",
            "env.A=\"1\"",
            "test"
        ]
    );
    let words = cargo_words(&args(&["nextest", "run", "--profile", "default"]));
    assert_eq!(&words[..2], ["env", "RYN_REQUIRE_ALL=1"]);
    assert_eq!(words[5], "cargo");
}

/// nextest fails a run that ran no test only with `--no-tests=fail`. A run that names
/// `--no-tests` keeps its own choice.
#[test]
fn a_nextest_run_that_runs_no_test_fails() {
    assert!(
        cargo_words(&args(&["nextest", "run", "-E", "test(nothing)"]))
            .contains(&"--no-tests=fail".to_owned())
    );
    for named in [
        &["nextest", "run", "--no-tests", "warn"][..],
        &["nextest", "run", "--no-tests=pass"][..],
    ] {
        let words = cargo_words(&args(named));
        assert!(!words.contains(&"--no-tests=fail".to_owned()), "{words:?}");
        assert_eq!(&words[..2], ["env", "RYN_REQUIRE_ALL=1"]);
    }
}

/// A word `test` that is not the subcommand does not make a run of tests.
#[test]
fn a_command_that_runs_no_tests_does_not_require_every_test() {
    for words in [
        &["build", "--profile", "test"][..],
        &["clippy", "-p", "ryn-core", "--test", "corpus"],
        &["--color", "test", "build"],
        &["nextest", "list"],
    ] {
        let mut expected = vec!["cargo"];
        expected.extend_from_slice(words);
        assert_eq!(cargo_words(&args(words)), expected, "{words:?}");
    }
}

/// `speech cargo` runs cargo through the same rule.
#[test]
fn the_words_of_another_cargo_run_get_the_same_rule() {
    assert_eq!(
        test_run_words(args(&["cargo", "test", "-p", "ryn-speech"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "cargo",
            "test",
            "-p",
            "ryn-speech"
        ]
    );
    assert_eq!(
        test_run_words(args(&["cargo", "nextest", "run"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "cargo",
            "nextest",
            "run",
            "--no-tests=fail"
        ]
    );
    assert_eq!(
        test_run_words(args(&["cargo", "build"])),
        ["cargo", "build"]
    );
}

#[test]
fn another_cargo_command_keeps_its_words() {
    assert_eq!(
        cargo_words(&args(&["clippy", "-p", "ryn-view", "--all-targets"])),
        ["cargo", "clippy", "-p", "ryn-view", "--all-targets"]
    );
    assert_eq!(
        cargo_words(&args(&["nextest", "list"])),
        ["cargo", "nextest", "list"]
    );
}

/// A run of tests in a work container takes the espeak-ng of the pinned version that `box
/// setup build` builds into `.tools/` of the container: the espeak-ng of Ubuntu is older
/// and gives other pinyin for Mandarin (`docs/platforms/vm-linux.md`, "The tools of the work
/// container").
#[test]
fn a_run_of_tests_takes_the_espeak_ng_of_the_container() {
    let program = "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng";
    let data = "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out";
    for run in [&["test", "-p", "ryn-tts"][..], &["nextest", "run"]] {
        let words = cargo_words(&args(run));
        assert_eq!(
            &words[..4],
            ["env", "RYN_REQUIRE_ALL=1", program, data],
            "{run:?}"
        );
        assert_eq!(words[5], "cargo");
    }
    let words = cargo_words(&args(&["build", "-p", "ryn-tts"]));
    assert!(!words.iter().any(|w| w.starts_with("READWYN_ESPEAK")));
    // `speech cargo` runs in the VM of the speech checks, which has no such build.
    let words = test_run_words(args(&["cargo", "test"]));
    assert!(!words.iter().any(|w| w.starts_with("READWYN_ESPEAK")));
}

/// A run of tests in a work container keeps its temporary files on the tmpfs of
/// `TEST_TMP`, which the script empties before the run and after it; another command keeps
/// the plain script.
#[test]
fn a_run_of_tests_keeps_its_temporary_files_in_memory_and_empties_them() {
    let words = cargo_words(&args(&["nextest", "run"]));
    assert!(words.contains(&"TMPDIR=/dev/shm/readwyn-tests".to_owned()));
    assert_eq!(
        container_script(&words, "/work/readwyn-private/0123"),
        format!(
            "rm -rf /dev/shm/readwyn-tests && mkdir -m 1777 -p /dev/shm/readwyn-tests && cd \
             /work/readwyn && export READWYN_PRIVATE=/work/readwyn-private/0123 && {}; \
             code=$?; rm -rf /dev/shm/readwyn-tests; exit $code",
            shell::join(&words)
        )
    );
    let build = cargo_words(&args(&["build", "-p", "ryn-app"]));
    assert!(!build.iter().any(|w| w.starts_with("TMPDIR=")));
    assert_eq!(
        container_script(&build, "/work/readwyn-private/0123"),
        "cd /work/readwyn && export READWYN_PRIVATE=/work/readwyn-private/0123 && cargo build \
         -p ryn-app"
    );
}

/// The size of the desktop VMs in the table of the instances of `docs/platforms/vm-linux.md`:
/// the vCPUs, the memory in GiB, and the root disk in GiB of the row of
/// `readwyn-linux-desktop`, from its words "N vCPU, M GiB, a D GiB root disk".
fn vm_size_of_the_document(text: &str) -> Option<(u32, u32, u32)> {
    let row = text
        .lines()
        .find(|l| l.starts_with("| `readwyn-linux-desktop`"))?;
    let (before, after) = row.split_once(" vCPU, ")?;
    let cpus = before.rsplit(' ').next()?.parse().ok()?;
    let (memory, after) = after.split_once(" GiB, a ")?;
    let (disk, _) = after.split_once(" GiB root disk")?;
    Some((cpus, memory.parse().ok()?, disk.parse().ok()?))
}

#[test]
fn setup_vm_makes_a_vm_of_the_size_of_the_document() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let text = std::fs::read_to_string(root.join("docs/platforms/vm-linux.md")).unwrap();
    let size = vm_size_of_the_document(&text).expect("the document gives the size of the VM");
    assert_eq!(size, VM_SIZE);
    let words = vm_launch_words("readwyn-linux-desktop");
    for word in [
        format!("limits.cpu={}", size.0),
        format!("limits.memory={}GiB", size.1),
        format!("root,size={}GiB", size.2),
    ] {
        assert!(words.contains(&word), "{word} is not in {words:?}");
    }
    // The test reads the row: another size fails.
    assert_eq!(
        vm_size_of_the_document(
            "| `readwyn-linux-desktop` x | VM, x86_64, 2 vCPU, 3 GiB, a 4 GiB root disk. |"
        ),
        Some((2, 3, 4))
    );
}
