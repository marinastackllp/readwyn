use super::*;

fn repo() -> Option<PathBuf> {
    ryn_test_rules::tree::source_tree()
}

#[test]
fn the_image_script_has_no_rm_and_fills_each_placeholder() {
    assert!(!SETUP_IMAGE.contains("rm "), "the script deletes a file");
    let script = SETUP_IMAGE
        .replace("__USER__", "ubuntu")
        .replace("__BIN_DIR__", BIN_DIR)
        .replace("__PACKAGE__", "/tmp/p");
    assert!(!script.contains("__"));
    assert!(script.contains("0.0.0.0 $host"));
}

#[test]
fn each_book_and_each_file_of_the_package_is_in_the_repository() {
    let Some(repo) = repo() else { return };
    for file in PACKAGE_FILES {
        assert!(repo.join(file).is_file(), "{file}");
    }
    let books = books().unwrap();
    assert_eq!(books.len(), 22);
    for (folder, file) in &books {
        assert!(
            ["Books", "Downloads"].contains(&folder.as_str()),
            "{folder}"
        );
        let Some(book) = ryn_test_rules::private::file(file) else {
            return;
        };
        assert!(book.is_file(), "{file}");
    }
}

#[test]
fn the_vms_of_the_seats_are_the_two_slots_of_the_pool() {
    assert_eq!(slots(), ["readwyn-stranger-1", "readwyn-stranger-2"]);
    assert!(pool_slot("readwyn-stranger-2").is_ok());
    for other in [
        "readwyn-stranger-3",
        "readwyn-stranger-r1-first-1",
        "readwyn-linux-desktop",
        "",
    ] {
        assert!(pool_slot(other).is_err(), "{other}");
    }
}

#[test]
fn a_code_is_letters_digits_and_dashes() {
    assert!(valid_code("r1-first-1").is_ok());
    assert!(valid_code("").is_err());
    assert!(valid_code("a b").is_err());
    assert!(valid_code("../x").is_err());
}

#[test]
fn the_areas_have_a_goal_and_more_personas_than_strangers() {
    let Some(repo) = repo() else { return };
    let text =
        std::fs::read_to_string(repo.join("tools/linux-driver/strangers/areas.json")).unwrap();
    let areas: serde_json::Value = serde_json::from_str(&text).unwrap();
    let areas = areas["areas"].as_array().unwrap();
    assert_eq!(areas.len(), 13);
    let total: u64 = areas.iter().map(|a| a["strangers"].as_u64().unwrap()).sum();
    assert_eq!(total, 30);
    for area in areas {
        let personas = area["personas"].as_array().unwrap().len() as u64;
        assert!(
            personas > area["strangers"].as_u64().unwrap(),
            "{}",
            area["id"]
        );
        let goal = area["goal"].as_str().unwrap();
        assert!(
            goal.contains("write the chapter of the manual"),
            "{}",
            area["id"]
        );
    }
}

#[test]
fn the_agent_of_the_process_is_the_body_of_the_agent_file_with_only_the_computer() {
    let text =
        "---\nname: stranger\ndescription: x\ntools: mcp__computer__*\n---\n\nYou are a person.\n";
    let agents = agent_definition(text).unwrap();
    assert_eq!(agents["stranger"]["prompt"], "You are a person.");
    assert_eq!(agents["stranger"]["tools"], json!(["mcp__computer__*"]));
    assert_eq!(agents["stranger"]["omitClaudeMd"], true);
    assert!(agent_definition("no frontmatter").is_err());
}

#[test]
fn the_process_loads_no_memory_no_user_settings_and_no_other_server() {
    let args = claude_args(
        Path::new("/d/agents.json"),
        Path::new("/d/mcp.json"),
        "Hello",
    );
    let joined = args.join(" ");
    for needed in [
        "-p",
        "--model claude-opus-5-6",
        "--agent stranger",
        "--agents /d/agents.json",
        "--setting-sources project",
        "--strict-mcp-config",
        "--mcp-config /d/mcp.json",
        "--allowedTools mcp__computer__*",
        "\"autoMemoryEnabled\":false",
        "claudeMdExcludes",
    ] {
        assert!(joined.contains(needed), "{needed} in {joined}");
    }
    assert_eq!(args.last().map(String::as_str), Some("Hello"));
}

#[test]
fn a_round_runs_each_code_of_its_order_without_a_record() {
    let dir = std::env::temp_dir().join(format!("ryn-stranger-round-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("devices-1")).unwrap();
    std::fs::write(dir.join("devices-1/state.json"), "{}").unwrap();
    std::fs::write(
        dir.join("order.txt"),
        "r1-devices-1\n\nr1-devices-2\nr1-stats-1\n",
    )
    .unwrap();
    assert_eq!(
        code_folder(&dir, "r1", "r1-devices-2"),
        dir.join("devices-2")
    );
    assert_eq!(pending(&dir, "r1").unwrap(), ["r1-devices-2", "r1-stats-1"]);
}

#[test]
fn a_screen_of_one_dark_colour_is_dark_and_a_desktop_is_not() {
    assert!(dark("85.6667\n"));
    assert!(dark("0"));
    assert!(!dark("14234.7"));
    assert!(!dark(""));
}

fn steps_of_a_seat(looks: [&str; 4]) -> (bool, Vec<&'static str>) {
    let steps = std::cell::RefCell::new(Vec::new());
    let mut looks = looks.into_iter();
    let drawn = draws(
        || {
            steps.borrow_mut().push("look");
            looks.next().unwrap().to_owned()
        },
        |_| steps.borrow_mut().push("new session"),
    );
    (drawn, steps.into_inner())
}

#[test]
fn a_seat_gets_a_look_after_each_new_session() {
    let steps = [
        "look",
        "new session",
        "look",
        "new session",
        "look",
        "new session",
        "look",
    ];
    assert_eq!(
        steps_of_a_seat(["85.6667"; 4]),
        (false, steps.to_vec()),
        "a screen that stays dark"
    );
    assert_eq!(
        steps_of_a_seat(["85.6667", "85.6667", "85.6667", "14234.7"]),
        (true, steps.to_vec()),
        "a screen that the third new session draws"
    );
}

#[test]
fn a_png_is_complete_only_with_its_end_chunk() {
    let end = b"\0\0\0\0IEND\xaeB`\x82";
    let mut png = b"\x89PNG\r\n\x1a\nbody".to_vec();
    png.extend_from_slice(end);
    assert!(complete_png(&png));
    assert!(!complete_png(&png[..png.len() - 3]));
    assert!(!complete_png(b"\x89PNG\r\n\x1a\n"));
    assert!(!complete_png(b""));
}

#[test]
fn the_strangers_never_take_the_default_remote_of_the_client() {
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(remote_of(some("lease"), some("own")).unwrap(), "lease");
    assert_eq!(remote_of(None, some("own")).unwrap(), "own");
    assert_eq!(remote_of(some(""), some("own")).unwrap(), "own");
    assert!(remote_of(None, None).is_err());
    assert!(remote_of(some(""), some("")).is_err());
}

#[test]
fn an_action_of_a_windows_seat_is_a_command_of_the_windows_driver_for_its_vm() {
    let words: Vec<String> = ["move", "10", "20", "click", "1", "pause", "1.2"]
        .map(String::from)
        .to_vec();
    assert_eq!(
        windows_act_args("readwyn-win-2", Path::new("/tmp/s.png"), &words),
        [
            "strangers",
            "act",
            "readwyn-win-2",
            "/tmp/s.png",
            "move",
            "10",
            "20",
            "click",
            "1",
            "pause",
            "1.2"
        ]
    );
    assert_eq!(
        windows_act_args("readwyn-win-2", Path::new("/tmp/s.png"), &[]),
        ["strangers", "act", "readwyn-win-2", "/tmp/s.png"]
    );
}

#[test]
fn the_seat_file_of_a_code_reads_its_kind() {
    let repo = std::env::temp_dir().join(format!("ryn-stranger-seats-{}", std::process::id()));
    let seats = folder(&repo).join("seats");
    std::fs::create_dir_all(&seats).unwrap();
    std::fs::write(
        seats.join("w-1.json"),
        r#"{"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a", "out": "/r"}"#,
    )
    .unwrap();
    std::fs::write(
        seats.join("l-1.json"),
        r#"{"vm": "readwyn-stranger-l-1", "out": "/r"}"#,
    )
    .unwrap();
    assert_eq!(read_seat(&repo, "w-1").unwrap().kind, Kind::Windows);
    assert_eq!(read_seat(&repo, "l-1").unwrap().kind, Kind::Linux);
    assert!(read_seat(&repo, "none").is_none());
}

#[test]
fn two_running_strangers_never_share_a_holder() {
    let taken = |codes: &[Option<&str>]| -> Vec<Option<String>> {
        codes.iter().map(|c| c.map(str::to_owned)).collect()
    };
    assert_eq!(
        holder_for("r2-a", &taken(&[None, None, None, None])),
        Some(0)
    );
    assert_eq!(
        holder_for("r2-b", &taken(&[Some("r2-a"), None, None, None])),
        Some(1)
    );
    assert_eq!(
        holder_for("r2-e", &taken(&[Some("r2-a"), None, Some("r2-c"), None])),
        Some(1)
    );
    assert_eq!(
        holder_for("r2-c", &taken(&[Some("r2-a"), None, Some("r2-c"), None])),
        Some(2)
    );
    assert_eq!(
        holder_for("r2-b", &taken(&[Some(""), None, None, None])),
        Some(1)
    );
    assert_eq!(
        holder_for(
            "r2-e",
            &taken(&[Some("r2-a"), Some("r2-b"), Some("r2-c"), Some("r2-d")])
        ),
        None
    );
}

#[test]
fn a_code_reserves_a_holder_until_its_free() {
    let repo = std::env::temp_dir().join(format!("ryn-stranger-holders-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(reserve(&repo, "r2-a").unwrap(), "seat-1");
    assert_eq!(reserve(&repo, "r2-b").unwrap(), "seat-2");
    assert_eq!(reserve(&repo, "r2-a").unwrap(), "seat-1");
    assert_eq!(reserved_holder(&repo, "r2-b").as_deref(), Some("seat-2"));
    assert_eq!(reserved_holder(&repo, "r2-z"), None);
    assert_eq!(reserved_codes(&repo), ["r2-a", "r2-b"]);
    unreserve(&repo, "seat-1", "r2-b");
    assert_eq!(reserved_holder(&repo, "r2-a").as_deref(), Some("seat-1"));
    unreserve(&repo, "seat-1", "r2-a");
    assert_eq!(reserved_holder(&repo, "r2-a"), None);
    assert_eq!(reserve(&repo, "r2-c").unwrap(), "seat-1");
    assert!(reserve(&repo, "r2-d").is_err());
    assert_eq!(
        holder_dir(&repo, "seat-2"),
        repo.join(".strangers/holders/seat-2")
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn without_the_lease_tool_a_holder_uses_the_slot_of_its_number() {
    assert_eq!(
        unleased_slot("seat-2").as_deref(),
        Some("readwyn-stranger-2")
    );
    assert_eq!(unleased_slot("seat-3"), None);
    assert_eq!(unleased_slot("other"), None);
}

#[cfg(unix)]
#[test]
fn a_seat_runs_under_the_lease_of_its_holder_and_a_free_ends_it() {
    let dir = closed_dir("words");
    let program = dir.join("dc-lease");
    let calls = dir.join("calls");
    ryn_test_rules::script::write(
        &program,
        &format!("#!/bin/sh\necho \"$@\" >> '{}'\n", calls.display()),
    );
    let leases = Leases::of(Some(program.display().to_string()));
    let args = strings(&["seat", "r2-a", "/r2/a"]);
    let mut seat = lease_command(&leases, &dir, "seat-2", None, &args).unwrap();
    assert!(seat.status().unwrap().success());
    let holder = holder_repo(&dir, "seat-2").unwrap();
    assert!(holder.ends_with("holders/seat-2"), "{holder:?}");
    assert_eq!(claim_now(&leases, &holder), Ok(true));
    release(&leases, &holder);
    let (holder, me) = (holder.display(), std::env::current_exe().unwrap());
    assert_eq!(
        calls_in(&dir),
        [
            format!(
                "run readwyn-strangers --repo {holder} -- {} strangers seat r2-a /r2/a",
                me.display()
            ),
            format!("claim readwyn-strangers --no-wait --repo {holder}"),
            format!("release readwyn-strangers --repo {holder}"),
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_variable_of_the_caller_does_not_choose_the_vm_of_a_seat() {
    let dir = tempfile::tempdir().unwrap();
    let leases = Leases::of(Some("dc-lease".to_owned()));
    for prefer in [None, Some("readwyn-stranger-2")] {
        let command = lease_command(&leases, dir.path(), "seat-1", prefer, &[]).unwrap();
        let variables: Vec<_> = command
            .get_envs()
            .map(|(name, value)| (name.to_str().unwrap(), value.and_then(|v| v.to_str())))
            .collect();
        assert_eq!(
            variables,
            [
                ("DC_LEASE_READWYN_STRANGERS", None),
                ("READWYN_STRANGER_SEAT", prefer),
            ]
        );
    }
}

#[test]
fn a_seat_restores_the_clean_snapshot_of_its_slot_and_plugs_in_clones_of_the_drives() {
    let incus = Incus::named("remote-a");
    assert_eq!(
        restore_words(&incus, "readwyn-stranger-2"),
        [
            "snapshot",
            "restore",
            "remote-a:readwyn-stranger-2",
            "clean"
        ]
    );
    assert_eq!(
        drive_clone("readwyn-stranger-2", "kobo"),
        "readwyn-stranger-2-kobo"
    );
    let kobo = drive(&incus, "readwyn-stranger-2", "readwyn-kobo", "kobo");
    assert_eq!(
        kobo.copy_words(),
        [
            "storage",
            "volume",
            "copy",
            "remote-a:default/readwyn-kobo",
            "remote-a:default/readwyn-stranger-2-kobo"
        ]
    );
    assert_eq!(
        kobo.plug_words(),
        [
            "config",
            "device",
            "add",
            "remote-a:readwyn-stranger-2",
            "kobo",
            "disk",
            "pool=default",
            "source=readwyn-stranger-2-kobo",
            "io.bus=usb"
        ]
    );
}

#[test]
fn a_free_stops_the_vm_and_deletes_the_clones_but_never_the_vm() {
    let incus = Incus::named("remote-a");
    let stop = stop_words(&incus, "readwyn-stranger-2");
    assert_eq!(stop, ["stop", "remote-a:readwyn-stranger-2", "--force"]);
    let kindle = drive(&incus, "readwyn-stranger-2", "readwyn-kindle", "kindle");
    assert_eq!(
        kindle.unplug_words(),
        [
            "config",
            "device",
            "remove",
            "remote-a:readwyn-stranger-2",
            "kindle"
        ]
    );
    let delete = kindle.delete_words();
    assert_eq!(
        delete,
        [
            "storage",
            "volume",
            "delete",
            "remote-a:default",
            "readwyn-stranger-2-kindle"
        ]
    );
    assert!(!delete.contains(&"readwyn-stranger-2".to_owned()));
    assert!(!stop.contains(&"delete".to_owned()));
}

#[test]
fn the_image_of_a_slot_replaces_its_snapshot_clean() {
    let incus = Incus::named("remote-a");
    assert_eq!(
        snapshot_words(&incus, "readwyn-stranger-2"),
        [
            "snapshot",
            "create",
            "remote-a:readwyn-stranger-2",
            "clean",
            "--reuse"
        ]
    );
    assert!(has_snapshot_in("clean\nold\n", "clean"));
    assert!(!has_snapshot_in("clean-2\n", "clean"));
    assert!(!has_snapshot_in("", "clean"));
}

#[cfg(unix)]
fn closed_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-strangers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn closed_stand_in(dir: &Path, repo: &Path, seats: bool) -> Leases {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{calls}'\n\
             case \"$1\" in\n\
             status) echo '{STRANGERS_POOL}:'; echo '  closed since 2026-12-19 08:00:00 UTC \
             (1 min) by user@machine: a test'; exit 0;;\n\
             claim|release) exit 0;;\n\
             esac\n\
             holder=$(basename \"$4\")\nshift 7\n\
             if [ \"$1\" = seat ] && [ {seats} = true ]; then\n\
             \x20 mkdir -p '{seats_dir}'\n\
             \x20 printf '{{\"kind\":\"linux\",\"vm\":\"readwyn-stranger-1\",\"out\":\"%s\",\
             \"holder\":\"%s\"}}\\n' \"$3\" \"$holder\" > '{seats_dir}'/\"$2\".json\n\
             \x20 exit 0\nfi\n\
             echo '{STRANGERS_POOL} is closed by the owner: a test. Do not retry.' >&2\nexit 69\n",
            calls = dir.join("calls").display(),
            seats_dir = folder(repo).join("seats").display(),
        ),
    );
    Leases::of(Some(program.display().to_string()))
}

#[cfg(unix)]
fn calls_in(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[cfg(unix)]
fn config_in(repo: &Path) -> Config {
    Config {
        vm: "readwyn-linux-desktop".into(),
        build: "readwyn-linux-build".into(),
        user: crate::User {
            name: "ubuntu".into(),
            id: 1000,
        },
        repo: repo.to_owned(),
    }
}

#[cfg(unix)]
const CLOSED_NOTE: &str = "the owner closed the pool readwyn-strangers: do not retry (dc-lease status \
     readwyn-strangers)";

#[cfg(unix)]
#[test]
fn a_claim_of_a_closed_pool_gives_the_note_of_the_owner_at_once_and_marks_the_pool() {
    let dir = closed_dir("claim");
    let leases = closed_stand_in(&dir, &dir, false);
    let program = dir.join("dc-lease");
    let script = std::fs::read_to_string(&program).unwrap();
    let claim_closed = script.replace("claim|release) exit 0", "claim) exit 69;;\nrelease) exit 0");
    assert_ne!(claim_closed, script);
    ryn_test_rules::script::write(&program, &claim_closed);
    let error = claim_now(&leases, &dir).unwrap_err();
    assert_eq!(error, CLOSED_NOTE);
    assert_eq!(leases.closed(), Some(error.clone()));
    assert_eq!(claim_now(&leases, &dir), Err(error));
    assert_eq!(calls_in(&dir), ["claim", "status"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_seat_of_a_closed_pool_ends_the_stranger_with_no_free_and_no_second_seat() {
    let dir = closed_dir("seat");
    let leases = closed_stand_in(&dir, &dir, false);
    let error = run_stranger(&leases, &config_in(&dir), &dir, "r1", "r1-a").unwrap_err();
    assert!(error.ends_with(CLOSED_NOTE), "{error}");
    assert_eq!(calls_in(&dir), ["run", "status"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_stranger_that_the_close_ends_frees_its_seat_with_no_claim() {
    let dir = closed_dir("agent");
    let leases = closed_stand_in(&dir, &dir, true);
    let error = run_stranger(&leases, &config_in(&dir), &dir, "r1", "r1-a").unwrap_err();
    assert_eq!(error, CLOSED_NOTE);
    assert_eq!(calls_in(&dir), ["run", "run", "status", "release"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_round_stops_before_the_next_code_after_a_close() {
    let dir = closed_dir("round");
    let leases = closed_stand_in(&dir, &dir, false);
    let round = folder(&dir).join("rounds").join("r1");
    std::fs::create_dir_all(&round).unwrap();
    std::fs::write(round.join("order.txt"), "r1-a\nr1-b\n").unwrap();
    std::fs::write(round.join("pool"), "1\n").unwrap();
    let code = round_with(
        &leases,
        &config_in(&dir),
        "r1",
        Duration::ZERO,
        Duration::from_millis(10),
    );
    assert_eq!(code, Ok(0));
    assert_eq!(calls_in(&dir), ["run", "status"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_round_with_an_invalid_code_starts_no_stranger() {
    let dir = closed_dir("invalid-code");
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\n",
            dir.join("calls").display()
        ),
    );
    let round = folder(&dir).join("rounds").join("r1");
    std::fs::create_dir_all(&round).unwrap();
    std::fs::write(round.join("pool"), "1\n").unwrap();
    for (code, reason) in [
        ("r1_b", "letters, digits, and dashes"),
        ("r1-adding-books-and-calibre", "24"),
    ] {
        std::fs::write(round.join("order.txt"), format!("r1-a\n{code}\n")).unwrap();
        let error = round_with(
            &Leases::of(Some(program.display().to_string())),
            &config_in(&dir),
            "r1",
            Duration::ZERO,
            Duration::from_millis(10),
        )
        .unwrap_err();
        assert!(error.contains(code) && error.contains(reason), "{error}");
        assert_eq!(calls_in(&dir), [""; 0], "{code}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
const AGAIN: &str = "STRANGERS_TEST_FOLDER";

#[cfg(unix)]
fn folder_of_the_child() -> Option<PathBuf> {
    let folder = std::env::var_os(AGAIN).map(PathBuf::from)?;
    ryn_incus::skip_pauses();
    Some(folder)
}

#[cfg(unix)]
fn run_again(test: &str, dir: &Path, setup: &str) {
    let path = std::env::var("PATH").unwrap();
    let out = Command::new("sh")
        .arg("-c")
        .arg(format!("{setup}\nexec \"$0\" --exact \"$1\" --nocapture"))
        .arg(std::env::current_exe().unwrap())
        .arg(format!("strangers::tests::{test}"))
        .env(AGAIN, dir)
        .env("PATH", format!("{}:{path}", dir.display()))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}

#[cfg(unix)]
const WHOLE_PNG: &str = r"printf '\211PNG\r\n\032\nbody\0\0\0\0IEND\256B`\202'";

#[cfg(unix)]
fn write_seat(dir: &Path, code: &str, seat: serde_json::Value) {
    let seats = folder(dir).join("seats");
    std::fs::create_dir_all(&seats).unwrap();
    std::fs::write(seats.join(format!("{code}.json")), seat.to_string()).unwrap();
}

#[cfg(unix)]
#[test]
fn a_shot_of_a_freed_seat_fails_and_writes_no_picture_of_the_next_seat() {
    let Some(dir) = folder_of_the_child() else {
        let dir = closed_dir("shot");
        ryn_test_rules::script::write(&dir.join("incus"), &format!("#!/bin/sh\n{WHOLE_PNG}\n"));
        for (code, freed) in [("r1-a", true), ("r1-c", false)] {
            write_seat(
                &dir,
                code,
                json!({"kind": "linux", "vm": "readwyn-stranger-1", "remote": "remote-a",
                       "out": "/r", "holder": "seat-1", "freed": freed}),
            );
        }
        run_again(
            "a_shot_of_a_freed_seat_fails_and_writes_no_picture_of_the_next_seat",
            &dir,
            "",
        );
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let shot = |code: &str| {
        let png = dir.join(format!("{code}.png"));
        let args = ["shot", code, &png.display().to_string()].map(String::from);
        (run(&config_in(&dir), &args), png.exists())
    };
    assert_eq!(shot("r1-c"), (Ok(0), true));
    assert_eq!(
        shot("r1-a"),
        (Err("the seat of r1-a is freed".to_owned()), false)
    );
}

#[cfg(unix)]
#[test]
fn a_linux_seat_gets_an_action_again_only_if_the_connection_never_opened() {
    let Some(dir) = folder_of_the_child() else {
        let dir = closed_dir("input");
        ryn_test_rules::script::write(
            &dir.join("incus"),
            &format!(
                "#!/bin/sh\n\
                 for script; do :; done\n\
                 calls='{}'/${{2#*:}}\n\
                 mkdir -p \"$calls\"\n\
                 if [ -e \"$calls/1\" ]; then\n\
                 \x20 printf '%s' \"$script\" > \"$calls/2\"; {WHOLE_PNG}; exit 0\n\
                 fi\n\
                 printf '%s' \"$script\" > \"$calls/1\"\n\
                 case \"$2\" in\n\
                 *:cut) printf '\\211PNG\\r\\n\\032\\nbo'; exit 0;;\n\
                 *:lost) echo 'Error: unexpected EOF' >&2; exit 1;;\n\
                 *:unopened) echo 'Error: Unable to connect to: 192.0.2.1:8443' >&2; exit 1;;\n\
                 esac\n",
                dir.display()
            ),
        );
        run_again(
            "a_linux_seat_gets_an_action_again_only_if_the_connection_never_opened",
            &dir,
            "",
        );
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let typed = "xdotool type -- 'Dune'";
    for (vm, again) in [("cut", false), ("lost", false), ("unopened", true)] {
        let png = linux_capture(&Incus::named("remote-a"), vm, typed, 0).unwrap();
        assert!(complete_png(&png), "{vm}");
        let sent = |call: &str| {
            std::fs::read_to_string(dir.join(vm).join(call))
                .unwrap()
                .contains(typed)
        };
        assert_eq!((sent("1"), sent("2")), (true, again), "{vm}");
    }
}

#[cfg(unix)]
#[test]
fn a_reservation_that_the_disk_refuses_leaves_the_holder_free() {
    let Some(dir) = folder_of_the_child() else {
        let dir = closed_dir("full-disk");
        run_again(
            "a_reservation_that_the_disk_refuses_leaves_the_holder_free",
            &dir,
            "trap '' XFSZ; ulimit -f 0",
        );
        assert_eq!(reservations(&dir), [None, None]);
        assert_eq!(reserve(&dir, "r1-b").as_deref(), Ok("seat-1"));
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    assert!(reserve(&dir, "r1-a").is_err());
}

#[cfg(unix)]
#[test]
fn no_seat_takes_a_holder_while_the_pool_gets_its_new_image() {
    let dir = closed_dir("image");
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $(cat '{}' 2>/dev/null)\" >> '{}'\n",
            reservation(&dir, 0).display(),
            dir.join("calls").display()
        ),
    );
    let leases = Leases::of(Some(program.display().to_string()));
    let config = config_in(&dir);
    let mut during = None;
    let image = image_pool_after(&leases, &config, || {
        during = Some((
            reserve(&dir, "r1-a"),
            image_pool_after(&leases, &config, || Ok(0)),
        ));
        Ok(0)
    });
    assert_eq!(image, Ok(0));
    assert_eq!(
        calls_in(&dir),
        [
            "release ", "run ", "release ", "release ", "run ", "release "
        ],
        "a lease of a seat ended, or two images ran"
    );
    let (seat, second) = during.unwrap();
    assert!(seat.unwrap_err().contains("`strangers image`"));
    assert!(second.unwrap_err().contains("`strangers image`"));
    assert_eq!(reserve(&dir, "r1-a").as_deref(), Ok("seat-1"));
    assert_eq!(
        image_pool_after(&leases, &config, || panic!("a build beside a seat")),
        Err("the seats of r1-a are in use: free them first".to_owned())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_second_free_of_a_windows_seat_does_not_start_the_windows_driver() {
    let Some(dir) = folder_of_the_child() else {
        let dir = closed_dir("windows-free");
        for (code, freed) in [("w-1", true), ("w-2", false)] {
            write_seat(
                &dir,
                code,
                json!({"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a",
                       "out": "/r", "freed": freed}),
            );
        }
        std::fs::create_dir_all(dir.join("tools")).unwrap();
        ryn_test_rules::script::write(
            &dir.join(WINDOWS_DRIVER),
            &format!(
                "#!/bin/sh\necho \"$*\" >> '{}'\n",
                dir.join("calls").display()
            ),
        );
        run_again(
            "a_second_free_of_a_windows_seat_does_not_start_the_windows_driver",
            &dir,
            "export CARGO_TARGET_DIR=/nonexistent",
        );
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    for code in ["w-1", "w-2"] {
        assert_eq!(free_seat(&Leases::of(None), &config_in(&dir), code), Ok(0));
    }
    assert_eq!(calls_in(&dir), ["strangers free w-2"]);
}
