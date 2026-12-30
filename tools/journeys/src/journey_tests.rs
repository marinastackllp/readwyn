use std::time::Duration;

use super::*;

fn journey(steps: &str, extra: &str) -> Result<Journey> {
    Journey::parse(&format!(
        r#"{{"id": "j", "about": "A test.", "steps": [{steps}]{extra}}}"#
    ))
}

const OPEN: &str = r#"{"name": "start", "start": {}}"#;
const PAGE: &str = r##"{"role": "button", "name": {"id": "reader-page-line", "args": {"page": "#", "total": "#"}}"##;

#[test]
fn each_journey_file_keeps_the_rules_of_the_journeys() {
    let files = crate::journey_files().unwrap();
    assert!(!files.is_empty());
    let mut faults = Vec::new();
    let mut journeys = Vec::new();
    for path in files {
        match Journey::read(&path) {
            Ok(journey) => {
                if path
                    .file_stem()
                    .is_none_or(|stem| stem != journey.id.as_str())
                {
                    faults.push(format!("{}: the id is not the file name", path.display()));
                }
                journeys.push(journey);
            }
            Err(e) => faults.push(format!("{}: {e}", path.display())),
        }
    }
    for journey in &journeys {
        let broken = [
            longer_than_its_limit(journey),
            does_not_list_the_e_reader(journey),
            page_button_during_the_way_back(&journey.steps),
            add_books_while_the_library_loads(journey),
        ];
        faults.extend(
            broken
                .iter()
                .flatten()
                .map(|e| format!("{}: {e}", journey.id)),
        );
    }
    faults.extend(books_not_read_once(&journeys));
    for language in ryn_text::languages() {
        faults.extend(crate::text::check_names(&journeys, language).err());
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// On a host with a load of 100, 738 steps of `book-source` took 600 s.
const BUSY_STEP: Duration = Duration::from_millis(813);

fn longer_than_its_limit(journey: &Journey) -> Option<String> {
    let time = BUSY_STEP * u32::try_from(journey.steps.len()).unwrap();
    (time > crate::guest::JOURNEY_LIMIT).then(|| {
        format!(
            "{} steps take {} s on a busy host",
            journey.steps.len(),
            time.as_secs()
        )
    })
}

fn books_not_read_once(journeys: &[Journey]) -> Option<String> {
    let mut read = Vec::new();
    for journey in journeys {
        if journey.id.starts_with("book-source") {
            read.extend(journey.steps.iter().filter_map(|step| {
                let title = step.name.strip_prefix("see the text (")?;
                assert!(matches!(step.verb, Verb::Select(_)), "{}", step.name);
                title.strip_suffix(')')
            }));
        }
    }
    let books: Vec<String> = (1..=104).map(crate::book_source::title).collect();
    let mut wrong: Vec<&str> = books
        .iter()
        .map(String::as_str)
        .filter(|title| read.iter().filter(|r| *r == title).count() != 1)
        .collect();
    wrong.extend(read.iter().filter(|r| !books.iter().any(|b| b == *r)));
    (!wrong.is_empty()).then(|| {
        format!(
            "the book-source journeys open {} books in the reader, and not once: {wrong:?}",
            read.len()
        )
    })
}

#[test]
fn the_verbs_and_the_names_read() {
    let j = journey(
        &format!(
            r##"{{"name": "add", "cli": {{"args": ["book", "add", "x"], "expect": [{{"pointer": "/added/0", "equals": 1}}]}}}},
            {OPEN},
            {{"name": "read", "press": {{"role": "button", "name": {{"id": "book-action-read-spoken", "args": {{"title": "T"}}}}}}}},
            {{"name": "page", "see": {PAGE}, "save": "page", "keep": {{"page": "number"}}}}}},
            {{"name": "turn", "key": {{"keys": "right", "times": 2}}, "limit": 20}},
            {{"name": "same", "see": {{"role": "button", "name": {{"saved": "page"}}}}}},
            {{"name": "title", "click": {{"role": "button", "name": {{"text": "T", "part": true}}, "nth": 2}}}},
            {{"name": "no title", "gone": {{"role": "button", "name": {{"text": "T", "part": true}}}}}},
            {{"name": "field", "focus": {{"role": "textfield", "name": {{"text": "Search"}}, "value": {{"text": "m", "part": true}}}}}},
            {{"name": "words", "type": {{"text": "moby"}}}},
            {{"name": "choose", "select": {{"keys": "shift-left", "times": 4, "text": {{"text": "moby"}}}}}},
            {{"name": "jobs", "wait": {{"cli": {{"args": ["jobs"], "expect": [{{"pointer": "/jobs", "equals": []}}]}}}}}},
            {{"name": "quit", "quit": {{}}, "checks": [{{"files": {{}}}}, {{"file": {{"path": "settings.json", "expect": [{{"pointer": "/x", "equals_saved": "number"}}]}}}}]}}"##
        ),
        "",
    )
    .unwrap();
    assert_eq!(j.language, "en");
    assert_eq!(j.steps.len(), 13);
    assert!(matches!(j.steps[0].verb, Verb::Cli(_)));
    let Verb::Press(target) = &j.steps[2].verb else {
        panic!("a press")
    };
    assert_eq!(target.role, "button");
    assert!(
        matches!(&target.name, Name::Message(m) if m.args["title"] == ArgValue::Text("T".into()))
    );
    assert!(matches!(&j.steps[4].verb, Verb::Key(k) if k.times == 2));
    assert_eq!(
        j.steps[4].deadline(Duration::from_secs(10)),
        Duration::from_secs(20)
    );
    assert!(matches!(&j.steps[5].verb, Verb::See(t) if matches!(&t.name, Name::Saved(_))));
    assert!(matches!(&j.steps[6].verb, Verb::Click(t) if t.nth == Some(2)));
    assert!(matches!(&j.steps[10].verb, Verb::Select(s) if s.times == 4));
    assert_eq!(j.steps[12].checks.len(), 2);
}

#[test]
fn a_step_has_one_verb_and_a_name() {
    let two = journey(r#"{"name": "x", "start": {}, "quit": {}}"#, "");
    assert!(two.unwrap_err().contains("one verb"));
    let none = journey(r#"{"name": "x"}"#, "");
    assert!(none.is_err());
    let unknown = journey(r#"{"name": "x", "jump": {}}"#, "");
    assert!(unknown.is_err());
    let nameless = journey(r#"{"start": {}}"#, "");
    assert!(nameless.unwrap_err().contains("name"));
    let misspelt = journey(
        &format!(r#"{OPEN}, {{"name": "p", "press": {{"rol": "button"}}}}"#),
        "",
    );
    assert!(misspelt.is_err());
}

#[test]
fn an_empty_target_or_name_is_an_error() {
    for target in [
        r#"{}"#,
        r#"{"role": "button"}"#,
        r#"{"name": {"text": "T"}}"#,
        r#"{"role": "", "name": {"text": "T"}}"#,
        r#"{"role": "button", "name": {"text": ""}}"#,
        r#"{"role": "button", "name": {"any": []}}"#,
        r#"{"role": "button", "name": {"text": "T"}, "nth": 0}"#,
        r#"{"role": "button", "name": {"text": "T"}, "keep": {"page": "p"}}"#,
    ] {
        let see = journey(&format!(r#"{OPEN}, {{"name": "s", "see": {target}}}"#), "");
        assert!(see.is_err(), "{target}");
    }
    let both = journey(
        &format!(
            r#"{OPEN}, {{"name": "p", "see": {{"role": "button", "name": {{"id": "a", "text": "b"}}}}}}"#
        ),
        "",
    );
    assert!(both.is_err());
}

#[test]
fn gone_needs_an_earlier_step_that_sees_the_control() {
    let alone = journey(&format!(r#"{OPEN}, {{"name": "g", "gone": {PAGE}}}}}"#), "");
    assert!(alone.unwrap_err().contains("gone needs an earlier step"));
    let seen = journey(
        &format!(r#"{OPEN}, {{"name": "s", "see": {PAGE}}}}}, {{"name": "g", "gone": {PAGE}}}}}"#),
        "",
    );
    assert!(seen.is_ok(), "{seen:?}");
}

#[test]
fn the_rules_of_the_order_hold() {
    let saved_late = journey(
        &format!(
            r#"{OPEN}, {{"name": "a", "see": {{"role": "button", "name": {{"saved": "page"}}}}}}"#
        ),
        "",
    );
    assert!(saved_late.unwrap_err().contains("before a step saves it"));
    let closed = journey(r#"{"name": "a", "key": {"keys": "right"}}"#, "");
    assert!(closed.unwrap_err().contains("closed"));
    let twice = journey(
        &format!(r#"{OPEN}, {{"name": "again", "start": {{}}}}"#),
        "",
    );
    assert!(twice.unwrap_err().contains("while it runs"));
    let open_check = journey(
        &format!(
            r#"{OPEN}, {{"name": "k", "key": {{"keys": "right"}}, "checks": [{{"files": {{}}}}]}}"#
        ),
        "",
    );
    assert!(open_check.unwrap_err().contains("while the app runs"));
    let same_name = journey(&format!(r#"{OPEN}, {{"name": "start", "quit": {{}}}}"#), "");
    assert!(same_name.unwrap_err().contains("two steps"));
    let two_tests = journey(
        r#"{"name": "c", "cli": {"args": ["books"], "expect": [{"pointer": "/a", "equals": 1, "above": 0}]}}"#,
        "",
    );
    assert!(two_tests.unwrap_err().contains("one test"));
    let saved_check = journey(
        &format!(
            r#"{OPEN}, {{"name": "q", "quit": {{}}, "checks": [{{"cli": {{"args": ["x"], "expect": [{{"pointer": "/a", "equals_saved": "size"}}]}}}}]}}"#
        ),
        "",
    );
    assert!(saved_check.unwrap_err().contains("before a step saves it"));
    let long = journey(
        &format!(r#"{OPEN}, {{"name": "k", "key": {{"keys": "a"}}, "limit": 900}}"#),
        "",
    );
    assert!(long.unwrap_err().contains("a limit is 1 to 300"));
    let outside = journey(
        &format!(
            r#"{OPEN}, {{"name": "q", "quit": {{}}, "checks": [{{"file": {{"path": "../x.json", "expect": []}}}}]}}"#
        ),
        "",
    );
    assert!(outside.unwrap_err().contains("in the app folder"));
}

#[test]
fn books_have_a_title_or_name_their_original() {
    let books = |list: &str| journey(OPEN, &format!(r#", "books": [{list}]"#));
    assert!(books(r#"{"file": "a.epub", "title": "A", "author": "B"}"#).is_ok());
    assert!(
        books(r#"{"file": "a.cbz", "format": "cbz", "title": "A", "author": "B", "chapters": 4}"#)
            .is_ok()
    );
    assert!(books(r#"{"file": "x.epub", "format": "broken"}"#).is_ok());
    assert!(
        books(r#"{"file": "a.epub", "title": "A", "author": "B"}, {"file": "b.epub", "copy_of": "a.epub"}"#)
            .is_ok()
    );
    assert!(
        books(r#"{"file": "a.epub", "title": "A"}"#)
            .unwrap_err()
            .contains("a title and an author")
    );
    assert!(
        books(r#"{"file": "b.epub", "copy_of": "a.epub"}"#)
            .unwrap_err()
            .contains("no book before it")
    );
    let copy_of_copy = books(
        r#"{"file": "a.epub", "title": "A", "author": "B"}, {"file": "b.epub", "copy_of": "a.epub"}, {"file": "c.epub", "copy_of": "b.epub"}"#,
    );
    assert!(copy_of_copy.unwrap_err().contains("name its original"));
    assert!(books(r#"{"file": "a.epub", "format": "djvu", "title": "A", "author": "B"}"#).is_err());
}

#[test]
fn a_fault_names_a_step_and_a_built_kind() {
    let k = journey(
        &format!(r#"{OPEN}, {{"name": "k", "key": {{"keys": "right"}}}}"#),
        r#", "faults": {"K": {"after": "start", "kind": "K"}, "W": {"during": "k", "kind": "K", "when": {"write": {}}}}"#,
    )
    .unwrap();
    assert_eq!(k.faults["K"].kind, FaultKind::K);
    assert_eq!(k.faults["W"].when, Some(Trigger::Write { path: None }));
    let nowhere = journey(OPEN, r#", "faults": {"K": {"after": "end", "kind": "K"}}"#);
    assert!(nowhere.unwrap_err().contains("names no step"));
    for kind in ["D", "N"] {
        let built = journey(
            OPEN,
            &format!(r#", "faults": {{"{kind}": {{"after": "start", "kind": "{kind}"}}}}"#),
        );
        assert!(built.is_ok(), "{kind}: {built:?}");
    }
    let e = journey(
        OPEN,
        r#", "faults": {"E": {"after": "start", "kind": "E"}}"#,
    );
    assert!(
        e.unwrap_err()
            .contains("the fault E needs a device section")
    );
    let both = journey(
        OPEN,
        r#", "faults": {"K": {"after": "start", "during": "start", "kind": "K"}}"#,
    );
    assert!(both.unwrap_err().contains("not both"));
    let no_condition = journey(
        &format!(r#"{OPEN}, {{"name": "k", "key": {{"keys": "right"}}}}"#),
        r#", "faults": {"K": {"during": "k", "kind": "K"}}"#,
    );
    assert!(no_condition.unwrap_err().contains("during needs when"));
    let waits = journey(
        &format!(r#"{OPEN}, {{"name": "s", "see": {PAGE}}}}}"#),
        r#", "faults": {"K": {"during": "s", "kind": "K", "when": {"write": {}}}}"#,
    );
    assert!(waits.unwrap_err().contains("only waits"));
    let closed = journey(
        &format!(r#"{OPEN}, {{"name": "q", "quit": {{}}}}"#),
        r#", "faults": {"K": {"after": "q", "kind": "K"}}"#,
    );
    assert!(closed.unwrap_err().contains("does not run after"));
    let restart = journey(
        OPEN,
        r#", "faults": {"K": {"after": "start", "kind": "K", "recover": [{"name": "again", "start": {}}]}}"#,
    );
    assert!(restart.unwrap_err().contains("starts the app itself"));
}

#[test]
fn the_parts_of_the_next_pieces_read_and_say_what_is_not_built() {
    let device = journey(
        &format!(r#"{OPEN}, {{"name": "c", "connect": {{}}}}"#),
        r#", "device": {"image": "kobo-libra-colour"}"#,
    );
    assert!(device.is_ok(), "{device:?}");
    let no_device = journey(&format!(r#"{OPEN}, {{"name": "c", "connect": {{}}}}"#), "");
    assert!(no_device.unwrap_err().contains("no device"));
    let unknown = journey(OPEN, r#", "device": {"image": "kobo-libra-2"}"#);
    assert!(unknown.unwrap_err().contains("no e-reader image"));
    let sql = journey(
        &format!(
            r#"{OPEN}, {{"name": "q", "quit": {{}}, "checks": [{{"device_sql": {{"sql": "select 1", "expect": [[1]]}}}}]}}"#
        ),
        r#", "device": {"image": "kobo-libra-colour"}"#,
    );
    assert!(sql.is_ok(), "{sql:?}");
    let server = journey(
        r#"{"name": "pair", "cli": {"args": ["pair", "{server}"]}}"#,
        r#", "server": {"books": [{"file": "a.epub", "title": "A", "author": "B"}]}"#,
    );
    assert!(server.is_ok(), "{server:?}");
    let no_server = journey(
        r#"{"name": "pair", "cli": {"args": ["pair", "{server}"]}}"#,
        "",
    );
    assert!(no_server.unwrap_err().contains("needs a server section"));
    let home = journey(OPEN, r#", "home": {"values": ["title"]}"#);
    assert!(home.is_ok(), "{home:?}");
    let on_home = journey(
        &format!(
            r#"{OPEN}, {{"name": "open", "press": {{"role": "button", "name": {{"saved": "title", "part": true}}}}}}"#
        ),
        r#", "home": {"values": ["title"]}"#,
    );
    assert!(on_home.is_ok(), "{on_home:?}");
    let no_value = journey(
        &format!(
            r#"{OPEN}, {{"name": "open", "press": {{"role": "button", "name": {{"saved": "title"}}}}}}"#
        ),
        r#", "home": {"values": []}"#,
    );
    assert!(no_value.unwrap_err().contains("before a step saves it"));
}

const SERVER: &str = r#", "server": {"code": "reading"}"#;

#[test]
fn the_placeholders_of_the_other_computer_need_its_section() {
    let typed = journey(
        &format!(
            r#"{OPEN}, {{"name": "address", "type": {{"text": "{{server}}"}}}},
            {{"name": "code", "type": {{"text": "{{server-code}}", "clears": true}}}}"#
        ),
        SERVER,
    )
    .unwrap();
    assert!(matches!(
        &typed.steps[2].verb,
        Verb::Type { clears: true, .. }
    ));
    let no_server = journey(
        &format!(r#"{OPEN}, {{"name": "address", "type": {{"text": "{{server}}"}}}}"#),
        "",
    );
    assert!(no_server.unwrap_err().contains("needs a server section"));
    let no_code = journey(
        r#"{"name": "pair", "cli": {"args": ["pair", "{server-code}"]}}"#,
        r#", "server": {"allow": "admin"}"#,
    );
    assert!(
        no_code
            .unwrap_err()
            .contains("{server-code} needs the code")
    );
}

#[test]
fn a_cut_of_the_network_needs_the_other_computer_and_ends_once() {
    let cut = r#"{"name": "cut", "cut_network": {}}"#;
    let restore = r#"{"name": "restore", "restore_network": {}}"#;
    let quit = r#"{"name": "quit", "quit": {}}"#;
    let held = journey(
        &format!(r#"{OPEN}, {cut}, {quit}, {{"name": "again", "start": {{}}}}, {restore}"#),
        SERVER,
    );
    assert!(held.is_ok(), "{held:?}");
    assert!(
        journey(&format!("{OPEN}, {cut}"), "")
            .unwrap_err()
            .contains("need a server section")
    );
    assert!(
        journey(&format!("{OPEN}, {restore}"), SERVER)
            .unwrap_err()
            .contains("needs a cut before it")
    );
    assert!(
        journey(
            &format!(r#"{OPEN}, {cut}, {{"name": "cut again", "cut_network": {{}}}}"#),
            SERVER
        )
        .unwrap_err()
        .contains("cut already")
    );
    let with_n = journey(
        &format!("{OPEN}, {cut}, {restore}"),
        r#", "server": {}, "faults": {"N": {"kind": "N", "after": "start"}}"#,
    );
    assert!(with_n.unwrap_err().contains("no fault N"));
}

const KOBO: &str = r#", "device": {"image": "kobo-libra-colour"}"#;

fn send_steps() -> String {
    format!(
        r#"{OPEN}, {{"name": "connect", "connect": {{}}}}, {{"name": "send", "press": {{"role": "menuitem", "name": {{"id": "book-send"}}}}}}, {{"name": "eject", "eject": {{}}}}, {{"name": "after", "key": {{"keys": "right"}}}}"#
    )
}

#[test]
fn a_fault_can_come_at_a_write_on_the_connected_e_reader() {
    let faults = |fault: &str| format!(r#"{KOBO}, "faults": {{"K": {fault}}}"#);
    let j = journey(
        &send_steps(),
        &faults(r#"{"kind": "K", "during": "send", "when": {"device_write": {"path": ".kobo"}}}"#),
    )
    .unwrap();
    assert_eq!(
        j.faults["K"].when,
        Some(Trigger::DeviceWrite {
            path: Some(".kobo".into())
        })
    );
    assert!(
        journey(
            &send_steps(),
            &faults(r#"{"kind": "K", "during": "send", "when": {"device_write": {}}}"#)
        )
        .is_ok()
    );
    let error = |fault: &str| journey(&send_steps(), &faults(fault)).unwrap_err();
    let e = error(r#"{"kind": "K", "during": "connect", "when": {"device_write": {}}}"#);
    assert!(e.contains("not connected during \"connect\""), "{e}");
    let e = error(r#"{"kind": "K", "during": "after", "when": {"device_write": {}}}"#);
    assert!(e.contains("not connected during \"after\""), "{e}");
    let e = error(r#"{"kind": "K", "during": "send", "when": {"device_write": {"path": "../x"}}}"#);
    assert!(e.contains("a folder of the e-reader"), "{e}");
    let e =
        error(r#"{"kind": "K", "during": "send", "when": {"device_write": {"path": "/Books"}}}"#);
    assert!(e.contains("a folder of the e-reader"), "{e}");
    let e =
        error(r#"{"kind": "K", "during": "send", "when": {"device_write": {"folder": "Books"}}}"#);
    assert!(e.contains("unknown field"), "{e}");
    let e = journey(
        &format!(r#"{OPEN}, {{"name": "k", "key": {{"keys": "right"}}}}"#),
        r#", "faults": {"K": {"kind": "K", "during": "k", "when": {"device_write": {}}}}"#,
    )
    .unwrap_err();
    assert!(e.contains("device_write needs a device section"), "{e}");
}

#[test]
fn a_fault_e_comes_while_the_e_reader_is_connected() {
    let faults = |fault: &str| format!(r#"{KOBO}, "faults": {{"E": {fault}}}"#);
    let j = journey(
        &send_steps(),
        &faults(r#"{"kind": "E", "during": "send", "when": {"device_write": {"path": "Books"}}}"#),
    )
    .unwrap();
    assert_eq!(j.faults["E"].kind, FaultKind::E);
    assert!(journey(&send_steps(), &faults(r#"{"kind": "E", "after": "send"}"#)).is_ok());
    assert!(
        journey(
            &send_steps(),
            &faults(r#"{"kind": "E", "during": "send", "when": {"write": {}}}"#)
        )
        .is_ok(),
        "E can come at a write of the library too"
    );
    let error = |fault: &str| journey(&send_steps(), &faults(fault)).unwrap_err();
    for step in ["start", "after"] {
        let e = error(&format!(r#"{{"kind": "E", "after": "{step}"}}"#));
        assert!(e.contains("the e-reader is not connected after"), "{e}");
    }
    let e = error(r#"{"kind": "E", "during": "connect", "when": {"write": {}}}"#);
    assert!(e.contains("not connected during \"connect\""), "{e}");
    let e = error(r#"{"kind": "E", "after": "send", "message": "no-such-message"}"#);
    assert!(e.contains("no-such-message"), "{e}");
    assert!(
        journey(
            &send_steps(),
            &faults(r#"{"kind": "E", "after": "send", "message": "fault-device-gone"}"#)
        )
        .is_ok()
    );
}

#[test]
fn the_placeholder_device_names_a_file_of_the_connected_e_reader() {
    let open = |file: &str| {
        format!(
            r#"{OPEN}, {{"name": "connect", "connect": {{}}}}, {{"name": "add", "press": {{"role": "button", "name": {{"id": "library-add-books"}}}}}}, {{"name": "choose", "open_file": {{"file": "{file}"}}}}"#
        )
    };
    let j = journey(&open("{device}/Keyes, Daniel/F.kepub.epub"), KOBO).unwrap();
    assert!(matches!(&j.steps[3].verb, Verb::OpenFile { file } if file.starts_with("{device}/")));
    assert!(journey(&open("a.epub"), KOBO).is_ok());
    let e = journey(
        &open("{device}/a.epub").replace(r#"{"name": "connect", "connect": {}}, "#, ""),
        "",
    )
    .unwrap_err();
    assert!(e.contains("{device} needs a device section"), "{e}");
    for file in ["/etc/passwd", "../a.epub", "{device}/../a.epub"] {
        let e = journey(&open(file), KOBO).unwrap_err();
        assert!(
            e.contains("open_file names a file of the Downloads folder"),
            "{file}: {e}"
        );
    }
    let before = format!(
        r#"{OPEN}, {{"name": "list", "cli": {{"args": ["book", "add", "{{device}}/a.epub"]}}}}, {{"name": "connect", "connect": {{}}}}"#
    );
    let e = journey(&before, KOBO).unwrap_err();
    assert!(e.contains("{device} needs the e-reader connected"), "{e}");
}

#[test]
fn a_fault_can_come_in_the_flush_of_the_queue() {
    let j = journey(
        &format!(
            r#"{OPEN}, {{"name": "cut", "cut_network": {{}}}}, {{"name": "restore", "restore_network": {{}}}}"#
        ),
        r#", "server": {}, "faults": {"K": {"kind": "K", "during": "restore", "when": {"write": {"path": "Offline"}}}}"#,
    )
    .unwrap();
    assert_eq!(
        j.faults["K"].when,
        Some(Trigger::Write {
            path: Some("Offline".into())
        })
    );
    let outside = journey(
        &format!(
            r#"{OPEN}, {{"name": "cut", "cut_network": {{}}}}, {{"name": "restore", "restore_network": {{}}}}"#
        ),
        r#", "server": {}, "faults": {"K": {"kind": "K", "during": "restore", "when": {"write": {"path": "../x"}}}}"#,
    );
    assert!(outside.unwrap_err().contains("a folder in the app folder"));
}

#[test]
fn the_checks_of_the_other_computer_and_of_the_queue_read() {
    let quit = r#"{"name": "quit", "quit": {}, "checks": [{"server": {"args": ["highlights", "1"], "expect": [{"pointer": "/ok/1", "present": false}]}}, {"queue_empty": {}}]}"#;
    let j = journey(&format!("{OPEN}, {quit}"), r#", "server": {}"#).unwrap();
    assert!(matches!(&j.steps[1].checks[0], Check::Server(call) if call.args[0] == "highlights"));
    assert_eq!(j.steps[1].checks[1], Check::QueueEmpty {});
    assert!(
        journey(&format!("{OPEN}, {quit}"), "")
            .unwrap_err()
            .contains("a server check needs a server section")
    );
    let empty = r#"{"name": "quit", "quit": {}, "checks": [{"server": {"args": []}}]}"#;
    assert!(
        journey(&format!("{OPEN}, {empty}"), r#", "server": {}"#)
            .unwrap_err()
            .contains("names a command")
    );
}

#[test]
fn a_wait_reads_the_other_computer_or_the_queue() {
    let steps = format!(
        r#"{OPEN}, {{"name": "sent", "wait": {{"queue_empty": {{}}}}, "limit": 90}},
        {{"name": "arrived", "wait": {{"server": {{"args": ["highlights", "1"], "expect": [{{"pointer": "/ok/0", "present": true}}]}}}}}}"#
    );
    let j = journey(&steps, r#", "server": {}"#).unwrap();
    assert_eq!(j.steps[1].verb, Verb::Wait(WaitFor::QueueEmpty {}));
    assert!(
        matches!(&j.steps[2].verb, Verb::Wait(WaitFor::Server(call)) if call.args[0] == "highlights")
    );
    assert!(
        journey(&steps, "")
            .unwrap_err()
            .contains("a server check needs a server section")
    );
}

#[test]
fn a_keys_name_has_keys() {
    let empty = journey(
        &format!(
            r#"{OPEN}, {{"name": "p", "press": {{"role": "button", "name": {{"keys": ""}}}}}}"#
        ),
        "",
    );
    assert!(empty.unwrap_err().contains("keys"));
    let keys = journey(
        &format!(
            r#"{OPEN}, {{"name": "p", "press": {{"role": "button", "name": {{"keys": "⌘F"}}}}}}"#
        ),
        "",
    );
    assert!(keys.is_ok(), "{keys:?}");
}

#[test]
fn the_calibre_library_is_one_folder_of_the_downloads_folder() {
    let ok = journey(OPEN, r#", "calibre": "Calibre Library""#).unwrap();
    assert_eq!(ok.calibre.as_deref(), Some("Calibre Library"));
    for wrong in ["", ".", "..", "a/b", "/home/u/Calibre Library", r"a\\b"] {
        let error = journey(OPEN, &format!(r#", "calibre": "{wrong}""#)).unwrap_err();
        assert!(
            error.contains("calibre names a folder of the Downloads folder"),
            "{wrong:?}: {error}"
        );
    }
    let book = r#", "books": [{"file": "lib", "title": "A", "author": "B"}], "calibre": "lib""#;
    let error = journey(OPEN, book).unwrap_err();
    assert!(
        error.contains("calibre and a book have the name"),
        "{error}"
    );
}

const EACH_FILE: &str = "SELECT path FROM files WHERE path NOT LIKE '.Spotlight-V100/%' AND path NOT LIKE '.fseventsd/%' ORDER BY path";

const LISTS_NOT_EACH_FILE: [&str; 2] = ["device-smoke", "device-smoke-kindle"];

fn lists_each_file(checks: &[Check]) -> bool {
    checks
        .iter()
        .any(|c| matches!(c, Check::DeviceSql { sql, .. } if sql == EACH_FILE))
}

fn does_not_list_the_e_reader(journey: &Journey) -> Option<String> {
    if journey.device.is_none() || LISTS_NOT_EACH_FILE.contains(&journey.id.as_str()) {
        return None;
    }
    let mut steps = journey.steps.iter().rev();
    let last_quit = steps.find(|s| matches!(s.verb, Verb::Quit {}));
    if !last_quit.is_some_and(|s| lists_each_file(&s.checks)) {
        return Some("the last quit does not list each file of the e-reader".to_owned());
    }
    let mut faults = journey.faults.iter();
    let (name, _) = faults.find(|(_, fault)| !lists_each_file(&fault.checks))?;
    Some(format!(
        "the fault run {name} does not list each file of the e-reader"
    ))
}

fn message_id(target: &Target) -> Option<&str> {
    match &target.name {
        Name::Message(message) => Some(&message.id),
        _ => None,
    }
}

fn page_button_during_the_way_back(steps: &[Step]) -> Option<String> {
    let mut way_back = false;
    for step in steps {
        match &step.verb {
            Verb::Press(t) if message_id(t) == Some("reader-contents-row-page") => way_back = true,
            Verb::Press(t)
                if matches!(
                    message_id(t),
                    Some("reader-stay-here" | "reader-back-to-place")
                ) =>
            {
                way_back = false;
            }
            Verb::Start {} | Verb::Quit {} => way_back = false,
            Verb::Press(t) | Verb::Click(t) | Verb::Focus(t) | Verb::See(t)
                if way_back && t.role == "button" && message_id(t) == Some("reader-page-line") =>
            {
                return Some(format!(
                    "{:?} wants the page button, which is text until \"Stay here\" or \"Back to\"",
                    step.name
                ));
            }
            _ => {}
        }
    }
    None
}

fn has_books_at_the_start(steps: &[Step]) -> bool {
    steps
        .iter()
        .take_while(|s| !matches!(s.verb, Verb::Start {}))
        .any(|s| match &s.verb {
            Verb::Cli(call) => {
                matches!(call.args.as_slice(), [a, b, ..] if a == "book" && b == "add")
            }
            _ => false,
        })
}

fn add_books_while_the_library_loads(journey: &Journey) -> Option<String> {
    let with_books = has_books_at_the_start(&journey.steps);
    let recovers = journey.faults.values().map(|f| &f.recover);
    let step = std::iter::once(&journey.steps)
        .chain(recovers)
        .find_map(|steps| add_books_too_early(steps, with_books))?;
    Some(format!(
        "{step:?} presses \"Add books\" of the toolbar, which leaves when the empty library shows \
         its welcome page: see \"library-welcome-import\" first"
    ))
}

/// `with_books`: the library has books at the start, so its toolbar stays when they load.
fn add_books_too_early(steps: &[Step], with_books: bool) -> Option<&str> {
    let mut stays = with_books;
    for step in steps {
        match &step.verb {
            Verb::Start {} => stays = with_books,
            Verb::Press(t) if message_id(t) == Some("settings-libraries-open-spoken") => {
                stays = false;
            }
            Verb::See(t)
                if matches!(
                    message_id(t),
                    Some("library-welcome-import" | "library-status-tab-spoken")
                ) =>
            {
                stays = true;
            }
            Verb::Press(t) | Verb::Click(t)
                if !stays && message_id(t) == Some("library-add-books") =>
            {
                return Some(&step.name);
            }
            _ => {}
        }
    }
    None
}

#[test]
fn a_fault_run_on_a_saved_home_uses_the_values_of_the_home() {
    let title = r#"{"role": "button", "name": {"saved": "title"}}"#;
    let on_home = |values: &str| {
        journey(
            &format!(r#"{OPEN}, {{"name": "see the title", "see": {title}}}"#),
            &format!(
                r#", "home": {{"values": [{values}]}}, "faults": {{"K": {{"kind": "K", "after": "see the title",
                "recover": [{{"name": "see it again", "see": {title}}}],
                "checks": [{{"file": {{"path": "x.json", "expect": [{{"pointer": "/t", "equals_saved": "title"}}]}}}}]}}}}"#
            ),
        )
    };
    let read = on_home(r#""title""#);
    assert!(read.is_ok(), "{read:?}");
    assert!(on_home("").is_err());
}

#[test]
fn a_key_that_is_twice_in_one_object_is_an_error() {
    let other = r#"{"role": "button", "name": {"text": "B"}}"#;
    let see = r#"{"role": "button", "name": {"text": "A"}}"#;
    let fault = r#"{"kind": "K", "after": "start"}"#;
    for (key, read) in [
        (
            "see",
            journey(
                &format!(r#"{OPEN}, {{"name": "both", "see": {see}, "see": {other}}}"#),
                "",
            ),
        ),
        (
            "checks",
            journey(
                &format!(
                    r#"{OPEN}, {{"name": "quit", "quit": {{}}, "checks": [{{"files": {{}}}}], "checks": []}}"#
                ),
                "",
            ),
        ),
        (
            "K",
            journey(
                OPEN,
                &format!(r#", "faults": {{"K": {fault}, "K": {fault}}}"#),
            ),
        ),
        (
            "total",
            journey(
                &format!(
                    r##"{OPEN}, {{"name": "page", "see": {{"role": "button", "name": {{"id": "reader-page-line",
                    "args": {{"page": "#", "total": "4", "total": "#"}}}}}}}}"##
                ),
                "",
            ),
        ),
    ] {
        let error = read.expect_err(key);
        assert!(error.contains(&format!("{key:?}")), "{key}: {error}");
    }
}

#[test]
fn a_step_on_a_control_that_leaves_is_found() {
    let press = |id: &str| {
        format!(r#"{{"name": "{id}", "press": {{"role": "button", "name": {{"id": "{id}"}}}}}}"#)
    };
    let steps = |list: &[String]| journey(&list.join(", "), "").unwrap();
    let (row, stay) = (press("reader-contents-row-page"), press("reader-stay-here"));
    let page = press("reader-page-line");
    let early = steps(&[OPEN.into(), row.clone(), page.clone()]);
    assert!(page_button_during_the_way_back(&early.steps).is_some());
    let late = steps(&[OPEN.into(), row, stay, page]);
    assert_eq!(page_button_during_the_way_back(&late.steps), None);

    let add = press("library-add-books");
    let welcome = r#"{"name": "welcome", "see": {"role": "button", "name": {"id": "library-welcome-import"}}}"#;
    let book = r#"{"name": "book", "cli": {"args": ["book", "add", "x"], "expect": [{"pointer": "/added/0", "equals": 1}]}}"#;
    let early = steps(&[OPEN.into(), add.clone()]);
    assert!(add_books_while_the_library_loads(&early).is_some());
    for ready in [
        [OPEN.into(), welcome.into(), add.clone()],
        [book.into(), OPEN.into(), add.clone()],
    ] {
        assert_eq!(add_books_while_the_library_loads(&steps(&ready)), None);
    }
}

#[test]
fn a_listing_of_the_e_reader_counts_only_on_the_last_quit() {
    let listing =
        format!(r#", "checks": [{{"device_sql": {{"sql": "{EACH_FILE}", "expect": [["a"]]}}}}]"#);
    let two_quits = |first: &str, last: &str| {
        let steps = format!(
            r#"{OPEN}, {{"name": "quit", "quit": {{}}{first}}},
            {{"name": "start again", "start": {{}}}}, {{"name": "quit again", "quit": {{}}{last}}}"#
        );
        journey(&steps, r#", "device": {"image": "kobo-libra-colour"}"#).unwrap()
    };
    assert_eq!(does_not_list_the_e_reader(&two_quits("", &listing)), None);
    for (first, last) in [(listing.as_str(), ""), ("", "")] {
        assert!(does_not_list_the_e_reader(&two_quits(first, last)).is_some());
    }
}
