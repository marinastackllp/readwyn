use super::*;
use serde_json::json;

#[derive(Default)]
struct FakeScreen {
    acts: Vec<(String, Kind, Action)>,
    failures_left: u32,
}

impl Screen for FakeScreen {
    fn act(&mut self, seat: &SeatFile, action: &Action) -> Result<Vec<u8>> {
        self.acts.push((seat.vm.clone(), seat.kind, action.clone()));
        if self.failures_left > 0 {
            self.failures_left -= 1;
            return Err("The computer did not answer. Try `look`.".into());
        }
        Ok(b"png".to_vec())
    }
}

fn seats(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-stranger-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("S1.json"),
        json!({"vm": "stranger-vm-1", "out": dir.join("out-1")}).to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.join("W1.json"),
        json!({"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a", "out": dir.join("out-w")})
            .to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.join("F1.json"),
        json!({"vm": "stranger-vm-2", "out": dir.join("out-2"), "freed": true}).to_string(),
    )
    .unwrap();
    dir
}

fn call(server: &mut Server<FakeScreen>, id: u64, tool: &str, args: Value) -> Value {
    let line = json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": {"name": tool, "arguments": args}
    });
    let out = server.handle(&line.to_string()).unwrap();
    let reply: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(reply["id"], id);
    reply["result"].clone()
}

fn text(result: &Value) -> String {
    result["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .to_owned()
}

#[test]
fn initialize_answers_with_the_version_of_the_client_and_the_tools_capability() {
    let mut server = Server::new(FakeScreen::default(), seats("init"), 500);
    let out = server
        .handle(r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#)
        .unwrap();
    let reply: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(reply["result"]["protocolVersion"], "2025-06-18");
    assert!(reply["result"]["capabilities"]["tools"].is_object());
    assert!(
        server
            .handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none()
    );
}

#[test]
fn the_tools_are_the_screen_the_mouse_the_keyboard_and_the_writing() {
    let mut server = Server::new(FakeScreen::default(), seats("list"), 500);
    let out = server
        .handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
        .unwrap();
    let reply: Value = serde_json::from_str(&out).unwrap();
    let names: Vec<&str> = reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "start",
            "look",
            "click",
            "move",
            "drag",
            "scroll",
            "key",
            "type",
            "wait",
            "note_confusion",
            "write_chapter",
            "finish"
        ]
    );
}

#[test]
fn an_action_before_start_is_refused() {
    let mut server = Server::new(FakeScreen::default(), seats("before"), 500);
    let result = call(&mut server, 2, "click", json!({"x": 1, "y": 1}));
    assert_eq!(result["isError"], true);
    assert!(text(&result).contains("start"));
}

#[test]
fn start_takes_the_seat_of_its_code_once() {
    let dir = seats("start");
    let mut server = Server::new(FakeScreen::default(), dir.clone(), 500);
    let result = call(&mut server, 3, "start", json!({"code": "S9"}));
    assert_eq!(result["isError"], true);
    let result = call(&mut server, 4, "start", json!({"code": "S1"}));
    assert_ne!(result["isError"], true, "{result}");
    assert_eq!(result["content"][1]["type"], "image");
    assert_eq!(result["content"][1]["mimeType"], "image/png");
    let mut other = Server::new(FakeScreen::default(), dir, 500);
    let result = call(&mut other, 5, "start", json!({"code": "S1"}));
    assert_eq!(result["isError"], true);
}

#[test]
fn a_new_seat_of_a_freed_code_starts_again() {
    let repo = tempfile::tempdir().unwrap();
    let seats = super::super::folder(repo.path()).join("seats");
    for (code, kind) in [("r1-a", "linux"), ("r1-w", "windows")] {
        let seat = json!({
            "kind": kind, "vm": "vm-1", "remote": "remote-a", "out": repo.path().join(code)
        });
        for turn in ["the first seat", "the seat after the free"] {
            ryn_incus::seat::write_new(&seats, code, &seat).unwrap();
            let mut server = Server::new(FakeScreen::default(), seats.clone(), 500);
            let result = call(&mut server, 1, "start", json!({"code": code}));
            assert_ne!(result["isError"], true, "{turn} of {code}: {result}");
            let mut other = Server::new(FakeScreen::default(), seats.clone(), 500);
            let result = call(&mut other, 1, "start", json!({"code": code}));
            assert_eq!(result["isError"], true, "{turn} of {code}: two strangers");
            super::super::mark_freed(repo.path(), code).unwrap();
        }
    }
}

#[test]
fn after_a_first_look_that_failed_start_works_again() {
    let screen = FakeScreen {
        failures_left: 1,
        ..FakeScreen::default()
    };
    let mut server = Server::new(screen, seats("look-failed"), 500);
    let result = call(&mut server, 1, "start", json!({"code": "S1"}));
    assert_eq!(result["isError"], true);
    let result = call(&mut server, 2, "start", json!({"code": "S1"}));
    assert_ne!(result["isError"], true, "{result}");
    let result = call(&mut server, 3, "look", json!({}));
    assert!(text(&result).contains("1 of 500"), "{result}");
}

#[test]
fn after_a_record_that_did_not_open_start_works_again() {
    let dir = seats("record-failed");
    let out = dir.join("out-1");
    std::fs::write(&out, "").unwrap();
    let mut server = Server::new(FakeScreen::default(), dir, 500);
    let result = call(&mut server, 1, "start", json!({"code": "S1"}));
    assert_eq!(result["isError"], true);
    std::fs::remove_file(&out).unwrap();
    let result = call(&mut server, 2, "start", json!({"code": "S1"}));
    assert_ne!(result["isError"], true, "{result}");
}

#[test]
fn an_action_goes_to_the_screen_of_the_seat_and_counts() {
    let mut server = Server::new(FakeScreen::default(), seats("act"), 500);
    let result = call(&mut server, 1, "start", json!({"code": "S1"}));
    assert!(text(&result).contains("Linux"), "{result}");
    let result = call(&mut server, 2, "click", json!({"x": 10, "y": 20}));
    assert_ne!(result["isError"], true, "{result}");
    assert!(text(&result).contains("1 of 500"));
    let (vm, kind, action) = server.screen.acts.last().unwrap();
    assert_eq!(vm, "stranger-vm-1");
    assert_eq!(*kind, Kind::Linux);
    assert_eq!(
        *action,
        Action::Click {
            x: 10,
            y: 20,
            button: input::Button::Left,
            count: 1,
            modifiers: vec![],
        }
    );
}

#[test]
fn a_windows_seat_shows_a_windows_computer_with_the_same_tools() {
    let mut server = Server::new(FakeScreen::default(), seats("windows"), 500);
    let result = call(&mut server, 1, "start", json!({"code": "W1"}));
    assert_ne!(result["isError"], true, "{result}");
    assert!(text(&result).contains("Windows"), "{result}");
    assert!(text(&result).contains("1280 × 800"), "{result}");
    let (vm, kind, action) = server.screen.acts.last().unwrap();
    assert_eq!((vm.as_str(), *kind), ("readwyn-win-1", Kind::Windows));
    assert_eq!(*action, Action::Look);
    let result = call(&mut server, 2, "key", json!({"keys": "ctrl+f"}));
    assert!(text(&result).contains("1 of 500"), "{result}");
    assert_eq!(server.screen.acts.last().unwrap().1, Kind::Windows);
}

#[test]
fn a_freed_seat_cannot_be_taken() {
    let mut server = Server::new(FakeScreen::default(), seats("freed"), 500);
    let result = call(&mut server, 1, "start", json!({"code": "F1"}));
    assert_eq!(result["isError"], true);
    assert!(server.screen.acts.is_empty());
}

#[test]
fn the_screen_of_an_action_is_chosen_by_the_kind_of_the_seat() {
    let mut screen = ByKind {
        linux: FakeScreen::default(),
        windows: FakeScreen::default(),
    };
    let seat = |kind: Kind, vm: &str| SeatFile {
        kind,
        vm: vm.into(),
        remote: None,
        out: PathBuf::from("/r"),
        holder: None,
        freed: false,
    };
    screen
        .act(&seat(Kind::Linux, "readwyn-stranger-a"), &Action::Look)
        .unwrap();
    screen
        .act(&seat(Kind::Windows, "readwyn-win-2"), &Action::Look)
        .unwrap();
    screen
        .act(
            &seat(Kind::Windows, "readwyn-win-2"),
            &Action::Wait { seconds: 1 },
        )
        .unwrap();
    assert_eq!(screen.linux.acts.len(), 1);
    assert_eq!(screen.linux.acts[0].0, "readwyn-stranger-a");
    assert_eq!(screen.windows.acts.len(), 2);
    assert!(screen.windows.acts.iter().all(|a| a.0 == "readwyn-win-2"));
}

#[test]
fn after_the_limit_an_action_is_refused() {
    let mut server = Server::new(FakeScreen::default(), seats("limit"), 2);
    call(&mut server, 1, "start", json!({"code": "S1"}));
    call(&mut server, 2, "look", json!({}));
    call(&mut server, 3, "look", json!({}));
    let result = call(&mut server, 4, "look", json!({}));
    assert_eq!(result["isError"], true);
    assert!(text(&result).contains("finish"));
}

#[test]
fn a_bad_argument_is_an_error_that_costs_no_action() {
    let mut server = Server::new(FakeScreen::default(), seats("bad"), 500);
    call(&mut server, 1, "start", json!({"code": "S1"}));
    let result = call(&mut server, 2, "click", json!({"x": 99999, "y": 1}));
    assert_eq!(result["isError"], true);
    let result = call(&mut server, 3, "look", json!({}));
    assert!(text(&result).contains("1 of 500"));
}

#[test]
fn notes_chapters_and_finish_go_to_the_record_of_the_seat() {
    let dir = seats("write");
    let mut server = Server::new(FakeScreen::default(), dir.clone(), 500);
    call(&mut server, 1, "start", json!({"code": "S1"}));
    call(&mut server, 2, "look", json!({}));
    let result = call(
        &mut server,
        3,
        "note_confusion",
        json!({"what_i_did": "a", "what_i_expected": "b", "what_happened": "c"}),
    );
    assert_ne!(result["isError"], true, "{result}");
    call(
        &mut server,
        4,
        "write_chapter",
        json!({"markdown": "# Hello"}),
    );
    call(&mut server, 5, "finish", json!({"summary": "done"}));
    let out = dir.join("out-1");
    assert!(out.join("confusion.jsonl").exists());
    assert!(out.join("chapter.md").exists());
    assert!(out.join("summary.md").exists());
    let result = call(&mut server, 6, "look", json!({}));
    assert_eq!(result["isError"], true);
}

#[test]
fn an_unknown_method_is_a_json_rpc_error() {
    let mut server = Server::new(FakeScreen::default(), seats("unknown"), 500);
    let out = server
        .handle(r#"{"jsonrpc":"2.0","id":7,"method":"resources/list"}"#)
        .unwrap();
    let reply: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(reply["error"]["code"], -32601);
}
