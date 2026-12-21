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

#[test]
fn the_message_of_a_fault_has_its_text_in_each_language() {
    let patterns = message_patterns(&["fault-disk-full"]).unwrap();
    let matches = |text: &str| patterns.iter().any(|p| p.matches(text));
    assert!(matches(
        "The disk is full. Make space on the disk, then try again."
    ));
    assert!(matches(ryn_text::texts_of("de").message("fault-disk-full")));
    let offline = message_patterns(&["fault-network-offline"]).unwrap();
    for start in [
        "This Mac is not connected",
        "This computer is not connected",
    ] {
        let text = format!("{start} to the internet. Connect to the internet, then try again.");
        assert!(offline.iter().any(|p| p.matches(&text)), "{text}");
    }
    assert!(message_patterns(&["no-such-message"]).is_err());
}

#[test]
fn a_message_shows_in_a_longer_text_of_any_node() {
    let patterns = message_patterns(&["fault-disk-full"]).unwrap();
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
}

#[test]
fn the_sentry_waits_for_the_guest_then_tears_down() {
    let script = sentry_script(4242, "umount -l /x");
    assert_eq!(
        script,
        "while kill -0 4242 2>/dev/null; do sleep 0.2; done\numount -l /x\n"
    );
}

#[test]
fn each_kind_of_fault_is_built_and_e_waits_for_the_message_of_a_gone_e_reader() {
    for kind in [FaultKind::K, FaultKind::D, FaultKind::N, FaultKind::E] {
        assert!(built(kind).is_ok(), "{kind:?}");
    }
    let e = Fault {
        kind: FaultKind::E,
        after: Some("read".into()),
        during: None,
        when: None,
        recover: Vec::new(),
        checks: Vec::new(),
        message: None,
    };
    assert_eq!(messages(&e), ["fault-device-gone"]);
    assert!(injector(&e).is_ok());
    assert!(validate_messages(FaultKind::E, &["fault-device-gone"]).is_ok());
}

#[test]
fn a_message_with_the_name_of_the_other_computer_matches_any_name() {
    let patterns = message_patterns(&["library-unreachable"]).unwrap();
    let matches = |text: &str| patterns.iter().any(|p| p.matches(text));
    assert!(matches("Can’t reach the computer of the VM."));
    assert!(!matches("Can’t open the book."));
}

#[test]
fn a_fault_waits_for_its_own_message_or_the_messages_of_its_kind() {
    let fault = |message: Option<Messages>| Fault {
        kind: FaultKind::N,
        after: Some("read".into()),
        during: None,
        when: None,
        recover: Vec::new(),
        checks: Vec::new(),
        message,
    };
    assert_eq!(messages(&fault(None)).len(), network::MESSAGES.len());
    assert_eq!(
        messages(&fault(Some(Messages::One("library-unreachable".into())))),
        ["library-unreachable"]
    );
    assert!(validate_messages(FaultKind::N, &["library-unreachable"]).is_ok());
    let e = validate_messages(FaultKind::N, &["no-such-message"]).unwrap_err();
    assert!(e.contains("no-such-message"), "{e}");
    assert!(validate_messages(FaultKind::K, &["fault-disk-full"]).is_err());
}

#[test]
fn a_stopped_process_goes_on_at_the_drop_of_the_pause() {
    let state = |pid: u32| {
        let out = Command::new("ps")
            .args(["-o", "state=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let pause = Pause { pid: child.id() };
    signal(pause.pid, libc::SIGSTOP).unwrap();
    assert!(state(child.id()).starts_with('T'), "{}", state(child.id()));
    drop(pause);
    assert!(!state(child.id()).starts_with('T'), "{}", state(child.id()));
    child.kill().unwrap();
    child.wait().unwrap();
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
