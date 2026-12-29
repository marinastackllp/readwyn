use super::*;

const ROOT: &str = "RYN_SPEECH_BOX_TEST_ROOT";

const INCUS: &str = r#"#!/bin/bash
root=$RYN_SPEECH_BOX_TEST_ROOT
in_root() {
    local text=$1
    for folder in home run/user opt/robots var/lib/robots mnt work; do
        text=${text//\/$folder\//$root/$folder/}
    done
    printf '%s' "$text"
}
case "$1 $2" in
exec*)
    script=$(in_root "${!#}")
    if [[ $script == *"tar -xf"* && -e $root/cut ]]; then
        rm "$root/cut"
        head -c 50000 | bash -c "$script"
        exit 1
    fi
    if [[ $script == *"mv -T"* && -e $root/lost ]]; then
        rm "$root/lost"
        exit 0
    fi
    if [[ $script == *speech-kindle* && -e $root/dropped ]]; then
        rm "$root/dropped"
        bash -c "$script" >/dev/null 2>&1 &
        until [[ -e $root/busy ]]; do sleep 0.01; done
        echo "Error: unexpected EOF" >&2
        exit 1
    fi
    if [[ -e $root/unanswered && $script == *speech-seat.sh* ]]; then
        rm "$root/unanswered"
        bash -c "$script" >/dev/null
        exit 0
    fi
    if [[ $script == *incus_kobo--upload* ]]; then
        echo /dev/sdz
        exit
    fi
    [[ $script == *speech-kindle* ]] && touch "$root/again"
    bash -c "$script"
    ;;
"file push")
    file=$root/${4#*/}
    mkdir -p "$(dirname "$file")"
    in_root "$(cat)" >"$file"
    echo "$4" >>"$root/pushes"
    ;;
list*) echo '[{"name": "box", "status": "Running"}, {"name": "vm", "status": "Running"}]' ;;
"config device")
    if [[ $3 == add ]]; then
        [[ ! -e $root/attached ]] && echo "$*" >"$root/attached"
    else
        rm "$root/attached"
    fi
    ;;
"storage volume")
    case $3 in
    show) [[ -e $root/volumes/$5 ]] || { echo "Error: Storage pool volume not found" >&2; exit 1; } ;;
    create) echo blank >"$root/volumes/$5" ;;
    delete) rm "$root/volumes/$5" ;;
    rename) mv "$root/volumes/$5" "$root/volumes/$6" ;;
    esac
    ;;
esac
"#;

fn write_tool(root: &Path, name: &str, text: &str) {
    ryn_test_rules::script::write(&root.join("bin").join(name), text);
}

fn in_a_fake_box(name: &str, test: impl FnOnce(&Path, &Seats)) {
    if let Some(root) = std::env::var_os(ROOT).map(PathBuf::from) {
        ryn_incus::skip_pauses();
        let seats = Seats {
            incus: Incus::named("fake"),
            vm: "vm".to_owned(),
            build: "box".to_owned(),
            repo: root.join("repo"),
        };
        return test(&root, &seats);
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for folder in [
        "bin",
        "repo",
        "opt/robots",
        "var/lib/robots",
        "mnt",
        "work",
        "volumes",
    ] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    write_tool(root, "incus", INCUS);
    let path = std::env::var("PATH").unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg(format!("speech::box_tests::{name}"))
        .env(ROOT, root)
        .env("PATH", format!("{}:{path}", root.join("bin").display()))
        .env("READWYN_KOBO_DIR", root.join("kobo"))
        .env("BASH_ENV", root.join("functions"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout) + String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && text.contains("1 passed"),
        "{text}"
    );
}

const BOOKS: [&str; 3] = ["a", "b", "c"];

fn put_books(folder: &Path, ending: &str) {
    std::fs::create_dir_all(folder).unwrap();
    for name in BOOKS {
        std::fs::write(
            folder.join(name).with_extension(ending),
            name.repeat(40_000),
        )
        .unwrap();
    }
}

fn whole_books(folder: &Path, ending: &str) -> Vec<&'static str> {
    BOOKS
        .into_iter()
        .filter(|name| {
            std::fs::read(folder.join(name).with_extension(ending))
                .is_ok_and(|text| text == name.repeat(40_000).into_bytes())
        })
        .collect()
}

#[test]
fn a_cut_copy_of_the_calibre_library_is_made_again() {
    in_a_fake_box(
        "a_cut_copy_of_the_calibre_library_is_made_again",
        |root, seats| {
            put_books(&root.join("kobo/Calibre Library"), "epub");
            std::fs::write(root.join("cut"), "").unwrap();
            assert!(calibre_library(seats).is_err());
            assert_eq!(calibre_library(seats), Ok(()));
            let copy = root.join("opt/robots/data/calibre");
            assert_eq!(whole_books(&copy, "epub"), BOOKS);
        },
    );
}

#[test]
fn a_book_that_tar_cannot_read_fails_the_copy_of_the_calibre_library() {
    in_a_fake_box(
        "a_book_that_tar_cannot_read_fails_the_copy_of_the_calibre_library",
        |root, seats| {
            put_books(&root.join("kobo/Calibre Library"), "epub");
            let tar = "#!/bin/bash\nPATH=${PATH#*:}\n[[ $1 == -cf ]] || exec tar \"$@\"\n\
                       tar --exclude=./b.epub \"$@\"\nexit 2\n";
            write_tool(root, "tar", tar);
            assert!(calibre_library(seats).is_err());
            std::fs::remove_file(root.join("bin/tar")).unwrap();
            assert_eq!(calibre_library(seats), Ok(()));
            let copy = root.join("opt/robots/data/calibre");
            assert_eq!(whole_books(&copy, "epub"), BOOKS);
        },
    );
}

#[test]
fn a_calibre_library_that_did_not_get_its_folder_fails_the_copy() {
    in_a_fake_box(
        "a_calibre_library_that_did_not_get_its_folder_fails_the_copy",
        |root, seats| {
            put_books(&root.join("kobo/Calibre Library"), "epub");
            std::fs::write(root.join("lost"), "").unwrap();
            assert!(calibre_library(seats).is_err());
            assert_eq!(calibre_library(seats), Ok(()));
            let copy = root.join("opt/robots/data/calibre");
            assert_eq!(whole_books(&copy, "epub"), BOOKS);
        },
    );
}

fn plug_the_kindle(root: &Path) {
    put_books(&root.join("kindle/documents"), "mobi");
    write_tool(
        root,
        "lsblk",
        "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\n\
         [[ $* == *NAME,TYPE* ]] && printf '/dev/sdb disk\\n/dev/sdb1 part\\n' && exit\n\
         echo /dev/sda\n[[ ! -e $root/attached ]] || echo /dev/sdb\n",
    );
    write_tool(
        root,
        "mount",
        "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\n\
         mkdir \"$root/mounted\" && cp -r \"$root/kindle/.\" \"${!#}\"\n",
    );
    write_tool(
        root,
        "umount",
        "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\n[[ ! -e $root/busy ]] || exit 32\n\
         rmdir \"$root/mounted\" && rm -r \"${!#}\"/*\n",
    );
}

#[test]
fn a_cut_copy_of_the_kindle_books_is_made_again() {
    in_a_fake_box(
        "a_cut_copy_of_the_kindle_books_is_made_again",
        |root, seats| {
            plug_the_kindle(root);
            std::fs::create_dir_all(root.join("opt/robots/data/kindle")).unwrap();
            let cp = "#!/bin/bash\nPATH=${PATH#*:}\ncp \"$@\"\n\
                      [[ $* != *.mobi* ]] || kill -9 $PPID\n";
            write_tool(root, "cp", cp);
            assert!(kindle_books(seats).is_err());
            std::fs::remove_file(root.join("bin/cp")).unwrap();
            assert_eq!(kindle_books(seats), Ok(()));
            let copy = root.join("opt/robots/data/kindle");
            assert_eq!(whole_books(&copy, "mobi"), BOOKS);
        },
    );
}

#[test]
fn a_kindle_book_that_does_not_copy_fails_the_copy() {
    in_a_fake_box(
        "a_kindle_book_that_does_not_copy_fails_the_copy",
        |root, seats| {
            plug_the_kindle(root);
            let book = root.join("kindle/documents/b.mobi");
            std::fs::remove_file(&book).unwrap();
            std::os::unix::fs::symlink("missing", &book).unwrap();
            assert!(kindle_books(seats).is_err());
        },
    );
}

#[test]
fn a_kindle_copy_that_did_not_run_fails() {
    in_a_fake_box("a_kindle_copy_that_did_not_run_fails", |root, seats| {
        plug_the_kindle(root);
        std::fs::write(root.join("lost"), "").unwrap();
        assert!(kindle_books(seats).is_err());
    });
}

#[test]
fn a_dropped_kindle_copy_that_still_runs_comes_whole() {
    in_a_fake_box(
        "a_dropped_kindle_copy_that_still_runs_comes_whole",
        |root, seats| {
            plug_the_kindle(root);
            let cp = "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\nPATH=${PATH#*:}\n\
                      [[ $* == *.mobi* ]] || exec cp \"$@\"\n\
                      mkdir \"$root/first\" 2>/dev/null && exec cp \"$@\"\ntouch \"$root/busy\"\n\
                      until [[ -e $root/again ]]; do sleep 0.01; done\nsleep 0.1\n\
                      cp \"$@\"\ncode=$?\nrm \"$root/busy\"\nexit $code\n";
            write_tool(root, "cp", cp);
            std::fs::write(root.join("dropped"), "").unwrap();
            let copied = kindle_books(seats);
            let copy = root.join("opt/robots/data/kindle");
            for _ in 0..1000 {
                if copy.exists() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(whole_books(&copy, "mobi"), BOOKS);
            assert_eq!(copied, Ok(()));
        },
    );
}

fn run_a_job(root: &Path, unit: &str) {
    write_tool(
        root,
        "systemctl",
        "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\n[[ $1 == is-active ]] || exit 0\n\
         [[ $2 == -q ]] && exec >/dev/null\n\
         rm \"$root/running\" 2>/dev/null && echo active && exit\necho inactive\nexit 3\n",
    );
    write_tool(
        root,
        "systemd-run",
        "#!/bin/bash\nwhile [[ $1 == --* ]]; do shift; done\n\"$@\"\n",
    );
    let jobs = root.join("var/lib/robots/jobs");
    std::fs::create_dir_all(&jobs).unwrap();
    std::fs::write(jobs.join(format!("{unit}.status")), "0\n").unwrap();
    std::fs::write(root.join("running"), "").unwrap();
}

#[test]
fn a_job_runs_its_own_script_after_the_job_of_an_earlier_call() {
    in_a_fake_box(
        "a_job_runs_its_own_script_after_the_job_of_an_earlier_call",
        |root, seats| {
            run_a_job(root, "speech-cargo");
            let script = format!("echo new >{LOCAL}/answer\n");
            assert_eq!(detached(seats, "box", "speech-cargo", &script), Ok(()));
            let answer = std::fs::read_to_string(root.join("var/lib/robots/answer"));
            assert_eq!(answer.ok().as_deref(), Some("new\n"));
            let pushes = std::fs::read_to_string(root.join("pushes")).unwrap();
            assert_eq!(pushes.lines().count(), 1, "{pushes}");

            run_a_job(root, "speech-cargo");
            assert!(detached(seats, "box", "speech-cargo", "exit 3\n").is_err());
        },
    );
}

#[test]
fn a_run_of_cargo_changes_the_tree_after_the_job_of_an_earlier_call() {
    in_a_fake_box(
        "a_run_of_cargo_changes_the_tree_after_the_job_of_an_earlier_call",
        |root, seats| {
            run_a_job(root, "speech-cargo");
            write_tool(root, "git", "#!/bin/bash\n");
            write_tool(
                root,
                "rsync",
                "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\n\
                 [[ -e $root/running ]] && echo during >>\"$root/sync\" || echo after >>\"$root/sync\"\n",
            );
            let commit = "0123456789".repeat(4);
            let private = root.join("work/readwyn-private").join(&commit);
            std::fs::create_dir_all(root.join("repo/tools")).unwrap();
            std::fs::write(root.join("repo/tools/private-files.commit"), &commit).unwrap();
            std::fs::create_dir_all(&private).unwrap();
            std::fs::write(private.join("AGENTS.md"), "").unwrap();
            let config = crate::Config {
                vm: seats.vm.clone(),
                build: seats.build.clone(),
                user: crate::User {
                    name: "user".to_owned(),
                    id: 1000,
                },
                repo: seats.repo.clone(),
            };
            assert!(cargo(seats, &config, &["--version".to_owned()]).is_ok());
            let sync = std::fs::read_to_string(root.join("sync"));
            assert_eq!(sync.ok().as_deref(), Some("after\n"));
        },
    );
}

#[test]
fn a_kobo_volume_exists_only_after_the_whole_copy_of_its_image() {
    in_a_fake_box(
        "a_kobo_volume_exists_only_after_the_whole_copy_of_its_image",
        |root, seats| {
            write_tool(root, "stat", "#!/bin/bash\necho 1048576\n");
            write_tool(root, "sync", "#!/bin/bash\n");
            write_tool(root, "dd", "#!/bin/bash\nexit 1\n");
            run_a_job(root, "speech-kobo-copy");
            assert!(kobo_volume(seats).is_err());
            assert!(!seats.incus.volume_exists("readwyn-kobo"));

            write_tool(
                root,
                "dd",
                "#!/bin/bash\nroot=$RYN_SPEECH_BOX_TEST_ROOT\nvolume=$(<\"$root/attached\")\n\
                 echo whole >\"$root/volumes/${volume##*source=}\"\n",
            );
            run_a_job(root, "speech-kobo-copy");
            assert_eq!(kobo_volume(seats), Ok(()));
            let volume = std::fs::read_to_string(root.join("volumes/readwyn-kobo"));
            assert_eq!(volume.ok().as_deref(), Some("whole\n"));
        },
    );
}

fn seat_one(root: &Path, seats: &Seats) {
    let bus = root.join("run/user/2001/bus");
    for folder in [
        "home/robot1",
        "run/user/2001",
        "var/lib/robots/homes/base/robot1",
    ] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    drop(std::os::unix::net::UnixListener::bind(bus).unwrap());
    std::os::unix::fs::symlink("/bin/true", root.join("bin/xset")).unwrap();
    std::fs::write(
        root.join("functions"),
        "sleep() { :; }\nchown() { :; }\nrsync() { :; }\npkill() { :; }\n\
         runuser() { shift 3; \"$@\"; }\n",
    )
    .unwrap();
    write_tool(
        root,
        "pgrep",
        "#!/bin/sh\n[ -e \"$RYN_SPEECH_BOX_TEST_ROOT/app\" ]\n",
    );
    write_tool(
        root,
        "systemctl",
        "#!/bin/sh\ncase \"$*\" in *'start robot-orca'*)\n\
         echo \"SPEECH OUTPUT: 'Screen reader on.'\" >>\"$HOME/orca-debug.txt\" ;;\nesac\n",
    );
    write_tool(
        root,
        "systemd-run",
        "#!/bin/sh\n: >\"$RYN_SPEECH_BOX_TEST_ROOT/app\"\n\
         echo \"SPEECH OUTPUT: 'Readwyn frame'\" >>\"$HOME/orca-debug.txt\"\n",
    );
    write_tool(
        root,
        "xdotool",
        "#!/bin/sh\nroot=$RYN_SPEECH_BOX_TEST_ROOT\nfor last; do :; done\n\
         case $1 in getwindowfocus) echo 1; exit ;; key|type) ;; *) exit ;; esac\n\
         echo \"$last\" >>\"$root/pressed\"\n[ ! -e \"$root/crash\" ] || rm -f \"$root/app\"\n\
         [ \"$last\" != KP_Enter ] || [ -e \"$root/stall\" ] ||\n\
         echo \"SPEECH OUTPUT: 'Page 1 of 32'\" >>\"$HOME/orca-debug.txt\"\n",
    );
    std::fs::create_dir_all(root.join("var/lib/robots/bin")).unwrap();
    ryn_test_rules::script::write(
        &root.join("var/lib/robots/bin/ryn-check"),
        "#!/bin/bash\necho '{\"ok\": []}'\n",
    );
    push_text(seats, SEAT, SEAT_SCRIPT).unwrap();
}

fn started(root: &Path) -> Started {
    Started {
        token: "run/check".to_owned(),
        steps: 0,
        from: 0,
        transcript: root.join("transcript.md"),
    }
}

#[test]
fn a_step_hears_orca_after_a_cut_answer_and_presses_its_keys_once() {
    in_a_fake_box(
        "a_step_hears_orca_after_a_cut_answer_and_presses_its_keys_once",
        |root, seats| {
            seat_one(root, seats);
            let debug = root.join("home/robot1/orca-debug.txt");
            let tab = || "Tab".to_owned();
            let mut started = started(root);
            for action in [
                checks::Action::Key(vec![tab()]),
                checks::Action::Type(tab()),
                checks::Action::Wait(1),
                checks::Action::Seek {
                    key: tab(),
                    to: "Reading".to_owned(),
                    max: 1,
                },
            ] {
                started.from = 0;
                std::fs::write(&debug, "").unwrap();
                assert_eq!(send(seats, 1, &mut started, &action), Ok(Vec::new()));
                std::fs::write(&debug, "SPEECH OUTPUT: 'Reading the device'\n").unwrap();
                std::fs::write(root.join("unanswered"), "").unwrap();
                assert_eq!(
                    send(seats, 1, &mut started, &action),
                    Ok(vec!["Reading the device".to_owned()]),
                    "{action:?}"
                );
                assert_eq!(started.from, 1, "{action:?}");
            }
            std::fs::write(root.join("unanswered"), "").unwrap();
            assert_eq!(
                speech_after(seats, 1, 0),
                Ok((vec!["Reading the device".to_owned()], 1))
            );
            let pressed = std::fs::read_to_string(root.join("pressed")).unwrap();
            assert_eq!(pressed, "Tab\n".repeat(6));
        },
    );
}

#[test]
fn a_check_of_only_forbidden_texts_fails_without_the_app_or_without_orca() {
    in_a_fake_box(
        "a_check_of_only_forbidden_texts_fails_without_the_app_or_without_orca",
        |root, seats| {
            seat_one(root, seats);
            let tasks = root.join("repo").join(TASKS_FILE);
            std::fs::create_dir_all(tasks.parent().unwrap()).unwrap();
            std::fs::write(tasks, include_str!("../speech/tasks.json")).unwrap();
            let json = r#"[{"id": "a", "task": "reading-01", "cause": "c", "steps": [
              {"key": ["Menu"], "not": ["Selection:"]}
            ]}]"#;
            let check = checks::parse(json).unwrap().remove(0);
            std::fs::write(root.join("crash"), "").unwrap();
            std::fs::write(root.join("stall"), "").unwrap();
            const CRASHED: &str = "the app does not run after the last step";
            const STALLED: &str = "Orca does not answer after the last step";
            assert_eq!(
                run_check(seats, 1, &check, "run"),
                Ok(vec![CRASHED.to_owned(), STALLED.to_owned()])
            );

            let end = |app: bool, orca: bool| {
                for (name, there) in [("app", app), ("stall", !orca)] {
                    let _ = std::fs::remove_file(root.join(name));
                    if there {
                        std::fs::write(root.join(name), "").unwrap();
                    }
                }
                std::fs::write(root.join("home/robot1/orca-debug.txt"), "").unwrap();
                let mut started = started(root);
                faults_at_the_end(seats, 1, &mut started).unwrap()
            };
            std::fs::remove_file(root.join("crash")).unwrap();
            assert!(end(true, true).is_empty());
            assert_eq!(end(false, true), [CRASHED]);
            assert_eq!(end(true, false), [STALLED]);
        },
    );
}
