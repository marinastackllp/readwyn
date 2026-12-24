use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::{Incus, capture, devices, job, linux, run, send, testvm, win_vm};

const FOLDER: &str = "FAKE_INCUS_FOLDER";

fn folder_of_the_child() -> Option<PathBuf> {
    std::env::var_os(FOLDER).map(PathBuf::from)
}

fn fake_incus(folder: &Path, body: &str) {
    for name in ["bin", "tmp"] {
        std::fs::create_dir(folder.join(name)).unwrap();
    }
    ryn_test_rules::script::write(
        &folder.join("bin/incus"),
        &format!(
            r#"#!/bin/sh
cd "${FOLDER}" || exit 9
wait_for() {{
    tries=0
    until [ -e "$1" ]; do
        tries=$((tries + 1))
        [ $tries -lt 600 ] || exit 9
        sleep 0.1
    done
}}
vm=$READWYN_WIN_VM
{body}
"#
        ),
    );
}

fn driver_command(folder: &Path, vm: &str, test: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            &format!("fake_incus_tests::{test}"),
            "--nocapture",
        ])
        .env(FOLDER, folder)
        .env("TMPDIR", folder.join("tmp"))
        .env(
            "PATH",
            format!(
                "{}:{}",
                folder.join("bin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("READWYN_INCUS_REMOTE", "fake")
        .env("READWYN_WIN_VM", vm)
        .env("KOBO_IMAGE", folder.join("kobo.img"))
        .stdout(Stdio::piped());
    command
}

fn driver(folder: &Path, vm: &str, test: &str) -> Child {
    driver_command(folder, vm, test).spawn().unwrap()
}

fn passes(folder: &Path, test: &str) {
    let out = driver(folder, VMS[0], test).wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

fn within<T: Send + 'static>(
    limit: Duration,
    call: impl FnOnce(&Incus) -> T + Send + 'static,
) -> Option<T> {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || send.send(call(&Incus::new().unwrap())));
    receive.recv_timeout(limit).ok()
}

const VMS: [&str; 2] = ["readwyn-win-1", "readwyn-win-2"];

fn on_both_vms(folder: &Path, test: &str) -> [String; 2] {
    VMS.map(|vm| driver(folder, vm, test)).map(|child| {
        let out = child.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success(), "{text}");
        text
    })
}

#[test]
fn two_captures_at_one_time_each_give_the_pictures_of_their_own_vm() {
    if let Some(folder) = folder_of_the_child() {
        let out = folder.join("out").join(win_vm());
        capture::pull_captures(&Incus::new().unwrap(), &win_vm(), &out).unwrap();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for vm in VMS {
        std::fs::create_dir(dir.path().join(vm)).unwrap();
        std::fs::write(dir.path().join(vm).join("light-library.png"), vm).unwrap();
    }
    fake_incus(
        dir.path(),
        r#"[ "$vm" = readwyn-win-1 ] || wait_for pulled-1
tar -cf "$5" -C "$vm" light-library.png
if [ "$vm" = readwyn-win-1 ]; then
    : > pulled-1
    wait_for pulled-2
else
    : > pulled-2
fi"#,
    );
    on_both_vms(
        dir.path(),
        "two_captures_at_one_time_each_give_the_pictures_of_their_own_vm",
    );
    let pictures = VMS.map(|vm| {
        std::fs::read_to_string(dir.path().join("out").join(vm).join("light-library.png")).unwrap()
    });
    assert_eq!(pictures, VMS);
}

#[test]
fn two_commands_at_one_time_each_give_the_status_and_the_output_of_their_own_vm() {
    if let Some(folder) = folder_of_the_child() {
        let code = testvm::run_in_session(
            &Incus::new().unwrap(),
            &win_vm(),
            "a.exe",
            Duration::from_secs(60),
        );
        std::fs::write(folder.join(format!("ended-{}", win_vm())), "").unwrap();
        println!("the status is {code:?}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"[ "$vm" = readwyn-win-1 ] || wait_for failed-1
[ "$1 $2" = "file pull" ] || exit 0
case "$vm $4" in
*win-1*.done) echo 1 > "$5" ;;
*win-1*.log)
    : > failed-1
    wait_for passed-2
    echo "the output of $vm" > "$5" ;;
*win-2*.done)
    echo 0 > "$5"
    : > passed-2 ;;
*win-2*.log)
    wait_for ended-readwyn-win-1
    echo "the output of $vm" > "$5" ;;
esac"#,
    );
    let [first, second] = on_both_vms(
        dir.path(),
        "two_commands_at_one_time_each_give_the_status_and_the_output_of_their_own_vm",
    );
    assert!(first.contains("the status is Ok(1)"), "{first}");
    assert!(first.contains("the output of readwyn-win-1"), "{first}");
    assert!(second.contains("the status is Ok(0)"), "{second}");
    assert!(second.contains("the output of readwyn-win-2"), "{second}");
}

fn output_of_a_command(pull_of_the_log: &str, test: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        &format!(
            r#"[ "$1 $2" = "file pull" ] || exit 0
case "$4" in
*.done) echo 0 > "$5" ;;
*.log) {pull_of_the_log} ;;
esac"#
        ),
    );
    let out = driver_command(dir.path(), VMS[0], test)
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}");
    text.into_owned()
}

fn run_a_command() {
    let vm = win_vm();
    let ended = testvm::run_in_session(&Incus::new().unwrap(), &vm, "dir", Duration::from_secs(60));
    assert_eq!(ended, Ok(0));
}

#[test]
fn a_command_whose_output_is_not_utf_8_shows_its_output() {
    if folder_of_the_child().is_some() {
        return run_a_command();
    }
    let text = output_of_a_command(
        r#"printf 'caf\202.epub\r\nplain.epub\r\n' > "$5""#,
        "a_command_whose_output_is_not_utf_8_shows_its_output",
    );
    assert!(text.contains("caf\u{fffd}.epub"), "{text}");
    assert!(text.contains("plain.epub"), "{text}");
}

#[test]
fn a_command_whose_output_does_not_come_back_says_so() {
    if folder_of_the_child().is_some() {
        return run_a_command();
    }
    let text = output_of_a_command(
        r#"echo "Error: EOF" >&2; exit 1"#,
        "a_command_whose_output_does_not_come_back_says_so",
    );
    assert!(text.contains("the output of the command"), "{text}");
    assert!(text.contains("EOF"), "{text}");
}

fn copy(folder: &Path, tree: &[(&str, char)]) -> Result<(), String> {
    let sums: String = tree
        .iter()
        .map(|(path, sum)| format!("{}  {path}\n", sum.to_string().repeat(64)))
        .collect();
    std::fs::write(folder.join("container.sums"), sums).unwrap();
    for name in ["copied.send", "copied.remove"] {
        let _ = std::fs::remove_file(folder.join(name));
    }
    let files: Vec<String> = tree.iter().map(|(path, _)| format!("/{path}")).collect();
    let incus = Incus::new().unwrap();
    send::send(&incus, "work", &win_vm(), &files, &["/work/readwyn/"])
}

fn last_copy_of(test: &str) -> [String; 2] {
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"case "$1 $2" in
"file pull")
    [ -e sent.sums ] || { echo "Error: file does not exist" >&2; exit 1; }
    cp sent.sums "$5" ;;
"file push")
    case "$5" in
    */sent.sums) cp "$4" sent.sums ;;
    *.send) cp "$4" copied.send ;;
    *.remove) cp "$4" copied.remove ;;
    *.ps1) cp "$4" script.ps1 ;;
    esac ;;
"list fake:")
    echo '[{"name": "work", "state": {"network": {"eth0": {"addresses": [{"family": "inet", "scope": "global", "address": "10.0.0.2"}]}}}}]' ;;
"exec fake:work")
    case "$*" in
    *".list sha256sum"*) cat container.sums ;;
    *"tar -cf"*) echo "$(printf '%064d' 1)  copy.tar" ;;
    esac ;;
"exec fake:$vm")
    if [ -e fails ] && grep -q "tar.exe -xmf" script.ps1; then exit 1; fi ;;
esac"#,
    );
    let out = driver(dir.path(), VMS[0], test).wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    ["send", "remove"].map(|list| {
        std::fs::read_to_string(dir.path().join(format!("copied.{list}"))).unwrap_or_default()
    })
}

#[test]
fn the_copy_after_a_failed_copy_makes_the_tree_of_the_vm_equal_to_the_sent_tree_again() {
    if let Some(folder) = folder_of_the_child() {
        let first = [
            ("work/readwyn/both.rs", 'a'),
            ("work/readwyn/only-first.rs", 'b'),
            ("work/readwyn/same.rs", 'c'),
        ];
        let second = [
            ("work/readwyn/both.rs", 'd'),
            ("work/readwyn/only-second.rs", 'e'),
            ("work/readwyn/same.rs", 'c'),
        ];
        copy(&folder, &first).unwrap();
        std::fs::write(folder.join("fails"), "").unwrap();
        copy(&folder, &second).unwrap_err();
        std::fs::remove_file(folder.join("fails")).unwrap();
        copy(&folder, &first).unwrap();
        return;
    }
    assert_eq!(
        last_copy_of(
            "the_copy_after_a_failed_copy_makes_the_tree_of_the_vm_equal_to_the_sent_tree_again"
        ),
        [
            "work/readwyn/both.rs\nwork/readwyn/only-first.rs\n",
            r"C:\work\readwyn\only-second.rs"
        ]
    );
}

#[test]
fn a_file_whose_name_changes_only_its_case_stays_in_the_vm() {
    if let Some(folder) = folder_of_the_child() {
        for name in ["work/readwyn/Foo.md", "work/readwyn/foo.md"].repeat(2) {
            copy(&folder, &[(name, 'a')]).unwrap();
        }
        return;
    }
    assert_eq!(
        last_copy_of("a_file_whose_name_changes_only_its_case_stays_in_the_vm"),
        ["work/readwyn/foo.md\n", ""]
    );
}

fn attach_the_kobo() {
    let attached = devices::attach(&Incus::new().unwrap(), &devices::KOBO, &win_vm());
    assert_eq!(attached, Ok(0));
}

fn fake_volumes(folder: &Path, push_of_the_image: &str) {
    std::fs::write(folder.join("kobo.img"), "books").unwrap();
    fake_incus(
        folder,
        &format!(
            r#"free() {{ ! grep -qx "$1" attached-* 2>/dev/null; }}
case "$1 $2 $3" in
"storage volume show") [ -e "volume-$5" ] || {{ echo "Error: not found" >&2; exit 1; }} ;;
"storage volume create") [ ! -e "volume-$5" ] && echo blank > "volume-$5" ;;
"storage volume attach") [ ! -e "attached-$6" ] && echo "$5" > "attached-$6" ;;
"storage volume detach") rm "attached-$6" ;;
"storage volume delete") free "$5" && rm "volume-$5" ;;
"storage volume rename") free "$5" && [ ! -e "volume-$6" ] && mv "volume-$5" "volume-$6" ;;
"storage volume copy") cp "volume-${{4##*/}}" "volume-${{5##*/}}" ;;
"config device add") : > "plugged-$vm" ;;
"file push --quiet")
    case "$5" in
    *.ps1) cp "$4" "script-$vm" ;;
    *.img.gz)
        {push_of_the_image} ;;
    esac ;;
"exec fake:$vm --")
    case "$4" in
    powershell)
        if grep -q PhysicalDrive "script-$vm"; then
            echo whole > "volume-$(cat "attached-$vm")"
        fi ;;
    esac ;;
esac"#
        ),
    );
}

fn volumes(folder: &Path) -> Vec<(String, String)> {
    let mut volumes: Vec<(String, String)> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            let volume = name.strip_prefix("volume-")?.to_owned();
            Some((volume, std::fs::read_to_string(entry.path()).unwrap()))
        })
        .collect();
    volumes.sort();
    volumes
}

fn whole(names: &[&str]) -> Vec<(String, String)> {
    names
        .iter()
        .map(|name| ((*name).to_owned(), "whole\n".to_owned()))
        .collect()
}

#[test]
fn the_kobo_after_a_stopped_upload_of_its_image_is_whole() {
    const TEST: &str = "the_kobo_after_a_stopped_upload_of_its_image_is_whole";
    if folder_of_the_child().is_some() {
        return attach_the_kobo();
    }
    let dir = tempfile::tempdir().unwrap();
    fake_volumes(
        dir.path(),
        "if [ ! -e stopped ]; then : > stopped; kill -9 $PPID; fi",
    );
    let stopped = driver(dir.path(), VMS[0], TEST).wait_with_output().unwrap();
    assert!(!stopped.status.success());
    assert!(!dir.path().join("plugged-readwyn-win-1").exists());
    let next = driver(dir.path(), VMS[0], TEST).wait_with_output().unwrap();
    assert!(
        next.status.success(),
        "{}",
        String::from_utf8_lossy(&next.stdout)
    );
    assert_eq!(
        volumes(dir.path()),
        whole(&["readwyn-kobo-mbr", "readwyn-win-1-kobo"])
    );
}

#[test]
fn the_kobo_of_one_vm_is_whole_while_the_upload_for_the_other_vm_runs() {
    const TEST: &str = "the_kobo_of_one_vm_is_whole_while_the_upload_for_the_other_vm_runs";
    if folder_of_the_child().is_some() {
        return attach_the_kobo();
    }
    let dir = tempfile::tempdir().unwrap();
    fake_volumes(
        dir.path(),
        r#"if [ "$vm" = readwyn-win-1 ]; then : > sending-1; wait_for plugged-readwyn-win-2; fi"#,
    );
    let first = driver(dir.path(), VMS[0], TEST);
    while !dir.path().join("sending-1").exists() {
        std::thread::sleep(Duration::from_millis(50));
    }
    for child in [driver(dir.path(), VMS[1], TEST), first] {
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
    assert_eq!(
        volumes(dir.path()),
        whole(&[
            "readwyn-kobo-mbr",
            "readwyn-win-1-kobo",
            "readwyn-win-2-kobo"
        ])
    );
}

#[test]
fn the_wait_for_an_agent_that_never_answers_ends_with_an_error() {
    if folder_of_the_child().is_some() {
        let waited = within(Duration::from_secs(30), |incus| {
            incus.wait_agent(&win_vm(), Duration::from_secs(1))
        });
        assert!(matches!(waited, Some(Err(_))), "{waited:?}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(dir.path(), "exec sleep 90");
    passes(
        dir.path(),
        "the_wait_for_an_agent_that_never_answers_ends_with_an_error",
    );
}

#[test]
fn a_dropped_push_into_the_container_goes_again_after_a_moment() {
    if let Some(folder) = folder_of_the_child() {
        let file = folder.join("sync.tar");
        std::fs::write(&file, "tree").unwrap();
        let pushed = within(Duration::from_secs(60), move |incus| {
            incus.push(&file, "work", "/work/sync.tar")
        });
        assert_eq!(pushed, Some(Ok(())));
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"[ "$1 $2" = "file push" ] || exit 127
[ -e dropped ] || { : > dropped; exit 1; }"#,
    );
    passes(
        dir.path(),
        "a_dropped_push_into_the_container_goes_again_after_a_moment",
    );
}

#[test]
fn an_error_text_that_is_not_utf_8_ends_neither_the_command_nor_its_errors() {
    if folder_of_the_child().is_some() {
        let incus = Incus::new().unwrap();
        let exec = |command: &str| incus.exec(&win_vm(), None, &[], &[command]);
        assert_eq!(exec("succeeds"), Ok(0));
        let dropped = exec("drops");
        assert!(
            dropped
                .as_ref()
                .is_err_and(|e| e.contains("Lost connection")),
            "{dropped:?}"
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"printf '\202 is missing\n' >&2
if [ "$4" = drops ]; then
    echo "Error: Lost connection" >&2
    exit 1
fi
lines=0
while [ $lines -lt 4000 ]; do
    echo "a later line of the errors" >&2
    lines=$((lines + 1))
done"#,
    );
    passes(
        dir.path(),
        "an_error_text_that_is_not_utf_8_ends_neither_the_command_nor_its_errors",
    );
}

#[test]
fn a_job_that_a_restart_of_the_vm_ended_starts_again() {
    if let Some(folder) = folder_of_the_child() {
        let status = within(Duration::from_secs(60), |incus| {
            job::run_resumable(incus, &win_vm(), "test", "exit 0")
        });
        assert_eq!(status, Some(Ok(0)));
        let starts = std::fs::read_to_string(folder.join("starts")).unwrap();
        assert_eq!(starts.lines().count(), 2);
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"case "$1 $2 $4" in
"file push "*) cp "$4" pushed ;;
"file pull "*.done)
    if [ "$(grep -c start starts)" = 1 ]; then
        echo "Error: file does not exist" >&2
        exit 1
    fi
    echo 0 > "$5" ;;
"file pull "*) echo "the output" > "$5" ;;
"exec fake:$vm powershell")
    case "$*" in
    *" -File "*) if grep -q "^Start-ScheduledTask" pushed; then echo start >> starts; fi ;;
    *Get-ScheduledTask*) echo Ready ;;
    esac ;;
esac"#,
    );
    passes(
        dir.path(),
        "a_job_that_a_restart_of_the_vm_ended_starts_again",
    );
}

#[test]
fn a_job_that_a_restart_of_the_container_ended_gives_an_error() {
    if folder_of_the_child().is_some() {
        let ended = within(Duration::from_secs(60), |incus| {
            linux::run_job(incus, "work", "cargo build")
        });
        assert!(
            matches!(&ended, Some(Err(e)) if e.contains("status")),
            "{ended:?}"
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"case "$1 $2 $4" in
"file pull "*.done) echo "Error: file does not exist" >&2; exit 1 ;;
"file pull "*) echo "the output" > "$5" ;;
"exec fake:work"*) case "$*" in *pgrep*) echo gone ;; esac ;;
esac"#,
    );
    passes(
        dir.path(),
        "a_job_that_a_restart_of_the_container_ended_gives_an_error",
    );
}

#[test]
fn without_an_answer_the_vm_counts_neither_as_stopped_nor_as_missing() {
    if folder_of_the_child().is_some() {
        let ended = std::thread::scope(|scope| {
            ["down", "up", "fresh"]
                .map(|command| scope.spawn(move || run(&[command.to_owned()])))
                .map(|running| running.join().unwrap())
        });
        for without_an_answer in &ended {
            assert!(
                without_an_answer
                    .as_ref()
                    .is_err_and(|e| e.contains("no answer")),
                "{ended:?}"
            );
        }
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    fake_incus(
        dir.path(),
        r#"echo "Error: Get \"https://server\": EOF" >&2
exit 1"#,
    );
    passes(
        dir.path(),
        "without_an_answer_the_vm_counts_neither_as_stopped_nor_as_missing",
    );
}
