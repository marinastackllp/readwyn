use super::*;
use serde_json::json;
use std::io::Cursor;

#[test]
fn a_page_gives_the_name_of_its_screenshot() {
    assert_eq!(shot_name("/", 375, "light"), "index-375-light.png");
    assert_eq!(
        shot_name("/download/", 1440, "dark"),
        "download-1440-dark.png"
    );
    assert_eq!(
        shot_name("/blog/import-calibre-library/", 375, "dark"),
        "blog-import-calibre-library-375-dark.png"
    );
    assert_eq!(
        shot_name("download", 375, "light"),
        "download-375-light.png"
    );
    assert_eq!(shot_name("/blog", 375, "light"), "blog-375-light.png");
}

#[test]
fn a_screenshot_in_parts_numbers_each_part_from_the_top() {
    assert_eq!(part_name("index-375-light.png", 0), "index-375-light-0.png");
    assert_eq!(part_name("index-375-light.png", 2), "index-375-light-2.png");
}

#[test]
fn the_address_of_a_page_has_one_slash_after_the_base() {
    assert_eq!(
        page_url("http://127.0.0.1:8760", "/download/"),
        "http://127.0.0.1:8760/download/"
    );
    assert_eq!(
        page_url("http://127.0.0.1:8760", "download/"),
        "http://127.0.0.1:8760/download/"
    );
}

#[test]
fn a_tall_page_is_taken_in_parts_of_8000_px() {
    assert_eq!(clips(0), Vec::<(i64, i64)>::new());
    assert_eq!(clips(812), vec![(0, 812)]);
    assert_eq!(clips(8000), vec![(0, 8000)]);
    assert_eq!(clips(20_000), vec![(0, 8000), (8000, 8000), (16_000, 4000)]);
}

#[test]
fn a_narrow_width_is_a_phone_and_a_wide_width_a_desktop() {
    assert_eq!(
        viewport(375),
        json!({"width": 375, "height": 812, "deviceScaleFactor": 1, "mobile": true})
    );
    assert_eq!(
        viewport(1440),
        json!({"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": false})
    );
}

fn state() -> State {
    State {
        loaded: true,
        scroll_width: 375,
        width: 375,
        height: 2400,
        missing: Vec::new(),
        wide: Vec::new(),
        images: 3,
        scheme: "light".into(),
    }
}

#[test]
fn the_line_of_a_screenshot_has_the_keys_and_values_of_the_node_check() {
    // site-check.mjs printed `{ page, width, scheme, ok, ...state, shot }`: the width and the
    // scheme of the state replace the asked ones at their first places.
    let mut s = state();
    s.width = 360;
    s.scroll_width = 360;
    let line = line("/", "light", &s, &["index-375-light.png".to_string()]);
    assert_eq!(
        line,
        r#"{"page":"/","width":360,"scheme":"light","ok":true,"loaded":true,"scrollWidth":360,"height":2400,"missing":[],"wide":[],"images":3,"shot":"index-375-light.png"}"#
    );
    let parts = ["a-0.png".to_string(), "a-1.png".to_string()];
    assert!(super::line("/", "light", &s, &parts).ends_with(r#""shot":"a-0.png a-1.png"}"#));
}

#[test]
fn a_page_fails_if_it_scrolls_misses_an_image_stands_out_or_has_the_wrong_scheme() {
    assert!(state().ok("light"));
    let mut s = state();
    s.loaded = false;
    assert!(!s.ok("light"));
    let mut s = state();
    s.scroll_width = 376;
    assert!(!s.ok("light"));
    let mut s = state();
    s.missing.push("http://127.0.0.1:8760/a.webp".into());
    assert!(!s.ok("light"));
    let mut s = state();
    s.wide.push("pre.code 412".into());
    assert!(!s.ok("light"));
    assert!(!state().ok("dark"));
    let line: serde_json::Value = serde_json::from_str(&line("/", "dark", &state(), &[])).unwrap();
    assert_eq!(line["ok"], false);
    assert_eq!(line["shot"], "");
}

#[test]
fn the_probe_gives_a_state() {
    let s: State = serde_json::from_str(
        r#"{"loaded":true,"scrollWidth":1440,"width":1440,"height":5000,"missing":[],"wide":["div.x 1500"],"images":0,"scheme":"dark"}"#,
    )
    .unwrap();
    assert_eq!(s.width, 1440);
    assert_eq!(s.wide, vec!["div.x 1500".to_string()]);
    assert_eq!(s.scheme, "dark");
}

/// The messages of a pipe: each JSON message ends with a NUL byte.
fn pipe(messages: &[serde_json::Value]) -> Cursor<Vec<u8>> {
    let mut bytes = Vec::new();
    for message in messages {
        bytes.extend(message.to_string().into_bytes());
        bytes.push(0);
    }
    Cursor::new(bytes)
}

#[test]
fn a_call_writes_one_message_with_a_nul_and_returns_its_result() {
    let mut cdp = Cdp::new(
        pipe(&[
            json!({"method": "Page.frameStartedLoading", "params": {}, "sessionId": "S"}),
            json!({"id": 1, "result": {"targetInfos": []}}),
            json!({"id": 2, "result": {"frameId": "F"}, "sessionId": "S"}),
        ]),
        Vec::new(),
    );
    assert_eq!(
        cdp.call("Target.getTargets", json!({}), None).unwrap(),
        json!({"targetInfos": []})
    );
    assert_eq!(
        cdp.call("Page.navigate", json!({"url": "about:blank"}), Some("S"))
            .unwrap(),
        json!({"frameId": "F"})
    );
    let written = String::from_utf8(cdp.to.clone()).unwrap();
    let sent: Vec<serde_json::Value> = written
        .split_terminator('\0')
        .map(|m| serde_json::from_str(m).unwrap())
        .collect();
    assert_eq!(
        sent,
        vec![
            json!({"id": 1, "method": "Target.getTargets", "params": {}}),
            json!({"id": 2, "method": "Page.navigate", "params": {"url": "about:blank"}, "sessionId": "S"}),
        ]
    );
}

#[test]
fn an_error_of_chrome_is_an_error_of_the_call() {
    let mut cdp = Cdp::new(
        pipe(&[json!({"id": 1, "error": {"code": -32000, "message": "Cannot navigate"}})]),
        Vec::new(),
    );
    assert_eq!(
        cdp.call("Page.navigate", json!({}), Some("S")).unwrap_err(),
        "Page.navigate: Cannot navigate"
    );
}

#[test]
fn an_event_that_came_with_a_reply_is_kept_for_its_wait() {
    let mut cdp = Cdp::new(
        pipe(&[
            json!({"method": "Page.loadEventFired", "params": {"timestamp": 1}, "sessionId": "OTHER"}),
            json!({"method": "Page.loadEventFired", "params": {"timestamp": 2}, "sessionId": "S"}),
            json!({"id": 1, "result": {}}),
            json!({"method": "Page.loadEventFired", "params": {"timestamp": 3}, "sessionId": "S"}),
        ]),
        Vec::new(),
    );
    cdp.forget_events();
    cdp.call("Page.navigate", json!({}), Some("S")).unwrap();
    assert_eq!(
        cdp.wait_event("Page.loadEventFired", "S").unwrap(),
        json!({"timestamp": 2})
    );
    assert_eq!(
        cdp.wait_event("Page.loadEventFired", "S").unwrap(),
        json!({"timestamp": 3})
    );
}

#[test]
fn a_closed_pipe_ends_the_check() {
    let mut cdp = Cdp::new(pipe(&[]), Vec::new());
    assert!(cdp.call("Target.getTargets", json!({}), None).is_err());
    assert!(cdp.wait_event("Page.loadEventFired", "S").is_err());
}
