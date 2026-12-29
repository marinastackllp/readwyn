use ryn_ax_probe::Node;

use super::*;
use crate::journey::Messages;

fn node(role: &str, name: &str, children: Vec<Node>) -> Node {
    Node {
        role: role.to_owned(),
        name: name.to_owned(),
        children,
        ..Node::default()
    }
}

fn fault(kind: FaultKind, message: Option<Messages>) -> Fault {
    Fault {
        kind,
        after: Some("read".into()),
        during: None,
        when: None,
        recover: Vec::new(),
        checks: Vec::new(),
        message,
    }
}

#[test]
fn the_message_of_a_fault_is_found_in_a_longer_text_of_each_language() {
    let patterns = message_patterns(&["fault-disk-full"]).unwrap();
    let matches = |text: &str| patterns.iter().any(|p| p.matches(text));
    assert!(matches(
        "The disk is full. Make space on the disk, then try again."
    ));
    assert!(matches(ryn_text::texts_of("de").message("fault-disk-full")));
    let tree = node(
        "window",
        "Readwyn",
        vec![
            node("status", "Adding books", vec![]),
            node(
                "alert",
                "big.mobi failed: The disk is full. Make space on the disk, then try again.",
                vec![],
            ),
        ],
    );
    assert_eq!(
        shown_message(&tree, &patterns),
        Some("big.mobi failed: The disk is full. Make space on the disk, then try again.")
    );
    let mut described = node("button", "Details", vec![]);
    described.description =
        "Failed. The disk is full. Make space on the disk, then try again.".into();
    assert!(shown_message(&described, &patterns).is_some());
    assert_eq!(
        shown_message(&node("status", "Added 1 book.", vec![]), &patterns),
        None
    );
    let offline = message_patterns(&["fault-network-offline"]).unwrap();
    for start in [
        "This Mac is not connected",
        "This computer is not connected",
    ] {
        let text = format!("{start} to the internet. Connect to the internet, then try again.");
        assert!(offline.iter().any(|p| p.matches(&text)), "{text}");
    }
    let unreachable = message_patterns(&["library-unreachable"]).unwrap();
    let matches = |text: &str| unreachable.iter().any(|p| p.matches(text));
    assert!(matches("Can’t reach the computer of the VM."));
    assert!(!matches("Can’t open the book."));
    assert!(message_patterns(&["no-such-message"]).is_err());
}

#[test]
fn the_sentry_waits_for_the_guest_then_tears_down() {
    use std::io::{BufRead, BufReader};
    let mut guest = Command::new("sleep").arg("60").spawn().unwrap();
    let script = sentry_script(guest.id(), "echo teardown");
    let mut sentry = Command::new("/bin/sh")
        .args([
            "-c",
            &format!("sleep() {{ echo wait; command sleep 0.01; }}\n{script}"),
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(sentry.stdout.take().unwrap()).lines();
    let two: Vec<String> = lines.by_ref().take(2).map(|line| line.unwrap()).collect();
    guest.kill().unwrap();
    guest.wait().unwrap();
    assert_eq!(two, ["wait", "wait"], "a teardown while the guest runs");
    let after: Vec<String> = lines
        .map(|line| line.unwrap())
        .filter(|line| line != "wait")
        .collect();
    assert_eq!(after, ["teardown"]);
    assert!(sentry.wait().unwrap().success());
}

#[test]
fn each_kind_of_fault_is_built() {
    for kind in [FaultKind::K, FaultKind::D, FaultKind::N, FaultKind::E] {
        assert!(built(kind).is_ok(), "{kind:?}");
        assert!(injector(&fault(kind, None)).is_ok(), "{kind:?}");
    }
}

#[test]
fn a_fault_waits_for_its_own_message_or_the_messages_of_its_kind() {
    assert_eq!(messages(&fault(FaultKind::E, None)), ["fault-device-gone"]);
    assert_eq!(messages(&fault(FaultKind::N, None)), network::MESSAGES);
    for kind in [FaultKind::D, FaultKind::N, FaultKind::E] {
        let ids = messages(&fault(kind, None));
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        assert_eq!(validate_messages(kind, &ids), Ok(()), "{kind:?}");
    }
    let own = Messages::One("library-unreachable".into());
    assert_eq!(
        messages(&fault(FaultKind::N, Some(own))),
        ["library-unreachable"]
    );
    assert!(validate_messages(FaultKind::N, &["library-unreachable"]).is_ok());
    let e = validate_messages(FaultKind::N, &["no-such-message"]).unwrap_err();
    assert!(e.contains("no-such-message"), "{e}");
    assert!(validate_messages(FaultKind::K, &["fault-disk-full"]).is_err());
}

#[test]
fn a_stopped_process_goes_on_at_the_drop_of_the_pause() {
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id().to_string();
    // The kernel changes the state a moment after the signal.
    let becomes = |stopped: bool| {
        crate::wait::until(Duration::from_secs(20), Duration::from_millis(5), || {
            let out = Command::new("ps")
                .args(["-o", "state=", "-p", &pid])
                .output();
            let state = String::from_utf8_lossy(&out.unwrap().stdout).into_owned();
            (state.trim().starts_with('T') == stopped)
                .then_some(())
                .ok_or(state)
        })
    };
    let pause = Pause { pid: child.id() };
    signal(pause.pid, libc::SIGSTOP).unwrap();
    let stopped = becomes(true);
    drop(pause);
    let goes_on = becomes(false);
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!((stopped, goes_on), (Ok(()), Ok(())));
}

#[test]
fn a_stopped_app_is_a_leftover_and_a_running_one_is_not() {
    assert!(stopped_app(
        "S    /usr/lib/systemd\nT    /usr/bin/readwyn\n"
    ));
    assert!(stopped_app(
        "T /Applications/Readwyn.app/Contents/MacOS/readwyn\n"
    ));
    assert!(!stopped_app("S readwyn\nT readwyn-cli\n"));
}

#[test]
fn the_teardown_of_the_leftovers_lets_the_app_go_on_first() {
    let folders = crate::desktop::Folders {
        app: "/home/u/.local/share/readwyn".into(),
        cache: "/home/u/.cache/readwyn".into(),
        downloads: "/home/u/Downloads".into(),
    };
    let script = teardown_all(&folders);
    assert!(script.starts_with("pkill -CONT -x readwyn"), "{script}");
    assert!(script.contains("ryn-server"), "{script}");
    assert!(script.ends_with(&fault_teardown(&folders)), "{script}");
}
