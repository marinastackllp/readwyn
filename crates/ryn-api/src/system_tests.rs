use super::*;

#[test]
fn linux_names_the_computer_a_computer() {
    assert_eq!(linux_words("On this Mac"), "On this computer");
    assert_eq!(
        linux_words("The libraries of this Mac"),
        "The libraries of this computer"
    );
    assert_eq!(linux_words("This Mac only"), "This computer only");
    assert_eq!(linux_words("Mac"), "Computer");
    assert_eq!(linux_words("No Macs connected"), "No computers connected");
    assert_eq!(linux_words("1 Mac connected"), "1 computer connected");
    assert_eq!(
        linux_words("The other Mac cannot be reached."),
        "The other computer cannot be reached."
    );
    assert_eq!(
        linux_words("another Mac’s server, this Mac."),
        "another computer’s server, this computer."
    );
}

#[test]
fn a_message_of_the_server_names_this_device_only() {
    assert_eq!(
        this_device_words("Mac A removed this Mac."),
        "Mac A removed this computer."
    );
    assert_eq!(
        this_device_words("This Mac has the Read level on Mac A."),
        "This computer has the Read level on Mac A."
    );
    let text = "Mac A removed this Mac.".to_owned();
    assert_eq!(
        of_this_device(text.clone()),
        if MAC {
            "Mac A removed this Mac."
        } else {
            "Mac A removed this computer."
        }
    );
}

#[test]
fn a_message_of_a_server_in_each_language_does_not_call_this_device_a_mac() {
    let (_, source) = ryn_text::files("en")
        .iter()
        .find(|(name, _)| *name == "server.ftl")
        .expect("the messages of the server");
    let text = |texts: &ryn_text::Texts, id: &str| {
        let args = [
            "system", "name", "level", "needed", "access", "size", "count",
        ]
        .map(|name| (name, if name == "system" { "linux" } else { "7" }.into()));
        texts.message_with(id, &args)
    };
    let english = ryn_text::texts_of_file("en", "server.ftl");
    let ids: Vec<&str> = source
        .lines()
        .filter(|line| line.starts_with("server-"))
        .filter_map(|line| Some(line.split_once(" =")?.0))
        .filter(|id| this_device_words(&text(&english, id)) != text(&english, id))
        .collect();
    assert!(ids.contains(&"server-blocked"), "{ids:?}");
    let mut failures = Vec::new();
    for language in ryn_text::languages() {
        let texts = ryn_text::texts_of_file(language, "server.ftl");
        for id in &ids {
            assert!(texts.has(id), "{language} {id}");
            let shown = this_device_words(&text(&texts, id));
            if shown.contains("Mac") {
                failures.push(format!("{language} {id}: {shown}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn linux_keeps_the_other_words() {
    assert_eq!(linux_words("macOS Dictionary"), "macOS Dictionary");
    assert_eq!(linux_words("Sid’s iMac"), "Sid’s iMac");
    assert_eq!(linux_words("MacBook Air"), "MacBook Air");
    assert_eq!(linux_words("Macsimum"), "Macsimum");
    assert_eq!(linux_words("a device"), "a device");
    assert_eq!(linux_words(""), "");
}

#[test]
fn match_the_system_is_named_for_the_system() {
    let label = crate::Scheme::System.label();
    assert_eq!(
        label,
        if MAC {
            "Match the Mac"
        } else {
            "Match the system"
        }
    );
}

#[test]
fn the_words_follow_the_system() {
    let text = "Kept on this Mac";
    assert_eq!(MAC, cfg!(target_os = "macos"));
    let name = if MAC {
        "mac"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    };
    assert_eq!(NAME, name);
    if MAC {
        assert!(matches!(words(text), Cow::Borrowed("Kept on this Mac")));
        assert_eq!(words_of(text.to_owned()), "Kept on this Mac");
        assert!(std::ptr::eq(super::text(text), text));
    } else {
        assert_eq!(words(text), "Kept on this computer");
        assert_eq!(words_of(text.to_owned()), "Kept on this computer");
        assert_eq!(super::text(text), "Kept on this computer");
        assert!(std::ptr::eq(super::text(text), super::text(text)));
    }
}
