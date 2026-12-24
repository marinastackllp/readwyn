use super::*;
use serde_json::json;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;

fn answer(scores: [i64; 8], notes: &str) -> Value {
    let mut map = Map::new();
    for (part, score) in PARTS.iter().zip(scores) {
        map.insert(part.to_string(), json!(score));
    }
    map.insert("notes".into(), json!(notes));
    Value::Object(map)
}

#[test]
fn the_answer_is_the_json_object_in_the_result_of_the_cli() {
    let stdout = json!({
        "type": "result",
        "result": "Here it is:\n```json\n{\"light\": 7, \"notes\": \"a {b} c\"}\n```\nDone."
    })
    .to_string();
    assert_eq!(
        parse_answer(&stdout).unwrap(),
        json!({"light": 7, "notes": "a {b} c"})
    );
}

#[test]
fn an_answer_without_an_object_is_an_error() {
    let stdout = json!({"result": "I cannot see the image."}).to_string();
    assert!(parse_answer(&stdout).is_err());
    assert!(parse_answer("not json").is_err());
}

#[test]
fn the_median_of_an_odd_number_of_runs_is_the_middle_score() {
    assert_eq!(median(&[7.0, 9.0, 8.0]).unwrap(), 8);
    assert_eq!(median(&[5.0]).unwrap(), 5);
}

#[test]
fn the_median_of_an_even_number_of_runs_rounds_the_mean_of_the_middle_down() {
    assert_eq!(median(&[7.0, 8.0]).unwrap(), 7);
    assert_eq!(median(&[6.0, 9.0, 7.0, 5.0]).unwrap(), 6);
    assert_eq!(median(&[7.5, 7.5, 9.0]).unwrap(), 7);
}

#[test]
fn no_runs_have_no_median() {
    assert!(median(&[]).is_err());
}

#[test]
fn an_entry_takes_the_median_of_each_part_and_the_notes_of_the_lowest_run() {
    let answers = vec![
        answer([8, 8, 8, 8, 8, 8, 8, 8], "high"),
        answer([6, 7, 7, 7, 7, 7, 7, 7], "low"),
        answer([7, 7, 7, 7, 7, 7, 7, 6], "low too, but later"),
    ];
    let entry = entry(&answers).unwrap();
    assert_eq!(entry["light"], json!(7));
    assert_eq!(entry["photo"], json!(7));
    assert_eq!(entry["notes"], json!("low"));
}

#[test]
fn an_entry_without_notes_has_empty_notes() {
    let mut a = answer([8; 8], "");
    a.as_object_mut().unwrap().remove("notes");
    assert_eq!(entry(&[a]).unwrap()["notes"], json!(""));
}

#[test]
fn an_answer_without_a_part_is_an_error() {
    let mut a = answer([8; 8], "");
    a.as_object_mut().unwrap().remove("windows");
    assert!(entry(&[a]).is_err());
}

fn scores(light: i64, photo: i64) -> Value {
    let mut a = answer([8; 8], "n");
    a["light"] = json!(light);
    a["photo"] = json!(photo);
    a
}

#[test]
fn check_fails_a_part_more_than_one_below_its_baseline() {
    let new = json!({"b": scores(6, 7), "a": scores(7, 8)});
    let baseline = json!({"a": scores(8, 8), "b": scores(8, 8)});
    let report = check(new.as_object().unwrap(), baseline.as_object().unwrap()).unwrap();
    assert_eq!(report.failures, vec!["b: light 6, baseline 8".to_string()]);
    assert_eq!(report.at_target, 13);
    assert_eq!(
        report.summary(2),
        "2 screenshots, 1 failures; 13 of 16 parts at the target of 8"
    );
}

#[test]
fn check_without_a_baseline_entry_only_counts() {
    let new = json!({"a": scores(1, 1)});
    let report = check(new.as_object().unwrap(), &Map::new()).unwrap();
    assert!(report.failures.is_empty());
    assert_eq!(report.at_target, 6);
}

#[test]
fn the_json_is_written_as_the_recorded_scores_are() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let path = root.join("crates/ryn-scene3d/realism/scores.json");
    let text = std::fs::read_to_string(path).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(dumps(&value), text.trim_end_matches('\n'));
}

#[test]
fn the_json_sorts_keys_and_escapes_non_ascii() {
    let value =
        json!({"b": [1, 2.5, true, null], "a": {}, "c": [], "d": "é \u{1F600} \"q\"\n\u{7f}"});
    assert_eq!(
        dumps(&value),
        "{\n \"a\": {},\n \"b\": [\n  1,\n  2.5,\n  true,\n  null\n ],\n \"c\": [],\n \
         \"d\": \"\\u00e9 \\ud83d\\ude00 \\\"q\\\"\\n\\u007f\"\n}"
    );
}

#[test]
fn floats_are_written_as_python_writes_them() {
    for (x, s) in [
        (7.0, "7.0"),
        (7.25, "7.25"),
        (-0.0, "-0.0"),
        (1e16, "1e+16"),
        (1.5e17, "1.5e+17"),
        (123456789012345.6, "123456789012345.6"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (2.5e-123, "2.5e-123"),
    ] {
        assert_eq!(py_float(x), s, "{x}");
    }
}

#[test]
fn the_query_of_a_commons_title_is_url_encoded_as_a_form() {
    assert_eq!(
        query_url("File:Mount Angel Abbey Library (3).jpg"),
        "https://commons.wikimedia.org/w/api.php?action=query&titles=File%3AMount+Angel+Abbey+Library+%283%29.jpg\
         &prop=imageinfo&iiprop=url&iiurlwidth=1600&format=json"
    );
    assert!(query_url("Göteborg/a~b_c.d-e").contains("titles=G%C3%B6teborg%2Fa~b_c.d-e&"));
}

#[test]
fn the_thumbnail_is_the_first_image_of_the_first_page() {
    let reply =
        json!({"query": {"pages": {"123": {"imageinfo": [{"thumburl": "https://x/y.jpg"}]}}}});
    assert_eq!(thumb_url(&reply).unwrap(), "https://x/y.jpg");
    assert!(thumb_url(&json!({"query": {"pages": {"-1": {"missing": ""}}}})).is_err());
}

fn two_references() -> Vec<Value> {
    vec![
        json!({"file": "ref-01.jpg", "commons_title": "one"}),
        json!({"file": "ref-02.jpg", "commons_title": "two"}),
    ]
}

#[test]
fn a_sheet_without_each_reference_photograph_is_an_error_that_names_the_missing_ones() {
    let refs = tempfile::tempdir().unwrap();
    let (one, two) = (
        refs.path().join("ref-01.jpg"),
        refs.path().join("ref-02.jpg"),
    );
    std::fs::write(&one, "photo").unwrap();
    let error = reference_photographs(&two_references(), refs.path()).unwrap_err();
    assert!(error.contains("ref-02.jpg"), "{error}");
    assert!(!error.contains("ref-01.jpg"), "{error}");
    std::fs::write(&two, "photo").unwrap();
    assert_eq!(
        reference_photographs(&two_references(), refs.path()),
        Ok(vec![one, two])
    );
}

type Answer = (&'static str, usize, &'static str);

fn commons(photograph: fn(&str) -> Answer) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let thumbs = address.clone();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let mut client = client.unwrap();
            let request: Vec<String> = BufReader::new(&client)
                .lines()
                .map_while(std::io::Result::ok)
                .take_while(|line| !line.is_empty())
                .collect();
            let path = request[0].split(' ').nth(1).unwrap();
            let (status, length, body) = match path.strip_prefix("/query/") {
                Some(title) => {
                    let url = format!("{thumbs}/thumb/{title}");
                    let page = json!({"imageinfo": [{"thumburl": url}]});
                    let body = json!({"query": {"pages": {"1": page}}}).to_string();
                    ("200 OK", body.len(), body)
                }
                None => {
                    let (status, length, body) = photograph(path.trim_start_matches("/thumb/"));
                    (status, length, body.to_owned())
                }
            };
            write!(
                client,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            )
            .unwrap();
            if body.len() < length {
                let _ = client.read(&mut [0]);
            }
        }
    });
    address
}

#[test]
fn a_fetch_that_commons_limits_downloads_the_other_photographs_and_fails() {
    let address = commons(|name| match name {
        "one" => ("429 Too Many Requests", 0, ""),
        _ => ("200 OK", 5, "photo"),
    });
    let refs = tempfile::tempdir().unwrap();
    let fetched = fetch_with(
        &UreqClient::allowing_plain_http(),
        &two_references(),
        refs.path(),
        |title| format!("{address}/query/{title}"),
        |_| {},
    );
    assert!(!refs.path().join("ref-01.jpg").exists());
    assert_eq!(
        std::fs::read_to_string(refs.path().join("ref-02.jpg")).unwrap(),
        "photo"
    );
    let error = fetched.unwrap_err();
    assert!(error.contains("ref-01.jpg"), "{error}");
    assert!(!error.contains("ref-02.jpg"), "{error}");
}

#[test]
fn a_fetch_ends_with_an_error_if_commons_stops_sending() {
    let address = commons(|_| ("200 OK", 100, "part"));
    let (send, result) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let refs = tempfile::tempdir().unwrap();
        let fetched = fetch_with(
            &UreqClient::build(false, Duration::from_millis(300)),
            &two_references(),
            refs.path(),
            |title| format!("{address}/query/{title}"),
            |_| {},
        );
        let _ = send.send((fetched, refs.path().join("ref-01.jpg").exists()));
    });
    let (fetched, saved) = result
        .recv_timeout(Duration::from_secs(30))
        .expect("the fetch never ends");
    let error = fetched.unwrap_err();
    assert!(error.contains("/thumb/one"), "{error}");
    assert!(!saved);
}

#[test]
fn the_runs_default_to_three() {
    assert_eq!(runs(None).unwrap(), 3);
    assert_eq!(runs(Some("1")).unwrap(), 1);
    assert!(runs(Some("x")).is_err());
}

#[test]
fn a_shot_keeps_its_extension_in_the_folder() {
    assert_eq!(shot_name(Path::new("a/b/hall-day.png")), "shot.png");
    assert_eq!(shot_name(Path::new("a/b/hall-day")), "shot");
}

#[cfg(unix)]
#[test]
fn ask_runs_the_cli_in_the_folder_and_reads_its_answer() {
    let dir = tempfile::tempdir().unwrap();
    let fake = dir.path().join("claude");
    ryn_test_rules::script::write(
        &fake,
        "#!/bin/sh\nfor a; do last=\"$a\"; done\n\
         printf '{\"result\":\"{\\\\\"light\\\\\": 9, \\\\\"notes\\\\\": \\\\\"%s %s\\\\\"}\"}' \"$(basename \"$PWD\")\" \"$last\"\n",
    );
    let folder = dir.path().join("work");
    std::fs::create_dir(&folder).unwrap();
    let answer = ask_with(fake.as_os_str(), &folder, "shot.png", "sonnet").unwrap();
    assert_eq!(answer, json!({"light": 9, "notes": "work sonnet"}));
    assert_eq!(
        std::fs::read_to_string(folder.join("mcp.json")).unwrap(),
        r#"{"mcpServers":{}}"#
    );
}

#[test]
fn the_prompt_names_the_reference_sheet_and_the_shot() {
    let prompt = prompt("RUBRIC", "shot.png");
    assert_eq!(
        prompt,
        "RUBRIC\n\nRead the image references.jpg in this folder: it holds the reference photographs. \
         Then read the image shot.png in this folder: it is the screenshot to score. \
         Answer with the JSON object only."
    );
}

#[test]
fn the_judge_is_one_exact_model_and_the_usage_names_it() {
    assert!(MODEL.starts_with("claude-") && MODEL.ends_with(|c: char| c.is_ascii_digit()));
    let main = include_str!("main.rs");
    assert!(main.contains(&format!("the pinned judge, {MODEL}")));
}
