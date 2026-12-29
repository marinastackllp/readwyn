use super::*;
use crate::User;

#[test]
fn a_root_command_has_no_user() {
    assert_eq!(exec_prefix("box:vm", None), ["exec", "box:vm", "-T", "--"]);
}

#[test]
fn a_user_command_runs_with_the_ids_the_home_and_the_runtime_folder() {
    let user = User {
        name: "ubuntu".into(),
        id: 1000,
    };
    let words = exec_prefix("box:vm", Some(&user));
    assert_eq!(&words[..3], ["exec", "box:vm", "-T"]);
    let line = words.join(" ");
    assert!(line.contains("--user 1000 --group 1000"));
    assert!(line.contains("--cwd /home/ubuntu"));
    assert!(line.contains("--env HOME=/home/ubuntu"));
    assert!(line.contains("--env XDG_RUNTIME_DIR=/run/user/1000"));
    assert_eq!(words.last().map(String::as_str), Some("--"));
}

#[test]
fn a_connection_that_never_opened_is_a_drop_before_the_start() {
    let err = "Error: Unable to connect to: 192.0.2.1:8443 (context cancelled)\n";
    assert_eq!(dropped(err), Some(Lost::NotOpened));
}

#[test]
fn a_connection_lost_during_the_script_is_a_drop_after_the_start() {
    for err in [
        "Error: Post \"https://x/1.0/instances/vm/exec\": EOF",
        "Error: read tcp 1:2->3:4: read: connection reset by peer",
        "Error: Operation not found",
        "Error: unexpected EOF",
        "Error: write tcp 192.0.2.2:1->192.0.2.1:8443: i/o timeout",
        "Error: Post \"https://192.0.2.1:8443/1.0/instances/vm/exec\": read tcp 192.0.2.2:1->192.0.2.1:8443: read: operation timed out",
        "Error: write: use of closed network connection",
    ] {
        assert_eq!(dropped(err), Some(Lost::Started), "{err}");
    }
}

#[test]
fn an_error_of_the_script_is_no_drop() {
    assert_eq!(dropped("bash: line 1: foo: command not found\n"), None);
    assert_eq!(dropped(""), None);
}

#[cfg(unix)]
#[test]
fn the_waits_for_an_agent_that_never_answers_end() {
    const CHILD: &str = "INCUS_WITHOUT_AN_ANSWER";
    if std::env::var_os(CHILD).is_some() {
        let start = Instant::now();
        let incus = Incus::named("fake");
        let limit = Duration::from_millis(100);
        assert!(incus.wait_agent("vm", limit).is_err());
        assert!(!crate::session_ready(&incus, &crate::config(), limit));
        assert!(start.elapsed() < Duration::from_secs(30));
        return;
    }
    let bin = tempfile::tempdir().unwrap();
    ryn_test_rules::script::write(&bin.path().join("incus"), "#!/bin/sh\nexec sleep 60\n");
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "incus::tests::the_waits_for_an_agent_that_never_answers_end",
        ])
        .env(CHILD, "1")
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .status()
        .unwrap();
    assert!(status.success());
}
