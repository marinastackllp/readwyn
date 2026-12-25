use super::*;

fn section(json: &str) -> Result<Section> {
    let section: Section = serde_json::from_str(json).map_err(|e| e.to_string())?;
    validate(&section)?;
    Ok(section)
}

#[test]
fn a_server_section_has_books_and_a_level_to_allow() {
    let shared = section(
        r#"{"books": [{"file": "a.epub", "title": "A", "author": "B"}], "allow": "reading"}"#,
    )
    .unwrap();
    assert_eq!(shared.books.len(), 1);
    assert_eq!(shared.allow.as_deref(), Some("reading"));
    assert!(
        section(r#"{"allow": "owner"}"#)
            .unwrap_err()
            .contains("guest, reading, or admin")
    );
    assert!(section(r#"{"port": 7313}"#).is_err());
    assert!(
        section(r#"{"books": [{"file": "a.epub", "title": "A"}, {"file": "b.epub", "copy_of": "a.epub"}]}"#)
            .unwrap_err()
            .contains("is a copy")
    );
    assert!(
        section(r#"{"books": [{"file": "a.epub"}]}"#)
            .unwrap_err()
            .contains("no title")
    );
}

#[test]
fn the_owner_finds_each_request_to_pair() {
    let devices = "4f1a\tRead\tSid's laptop\n\
                   9c2e\tasks to connect\treadwyn-vm\tpairing number 123 456\n\
                   77aa\tasks for Admin access\tSid's laptop\n";
    assert_eq!(requests(devices), vec![("9c2e", "123 456")]);
    assert!(requests("").is_empty());
}

#[test]
fn an_answer_of_ryn_check_with_an_error_fails() {
    assert!(check_answer("{\"command\":\"add\",\"ok\":{}}\n").is_ok());
    let error = check_answer("{\"command\":\"add\",\"error\":\"Io\",\"message\":\"no\"}\n");
    assert!(error.unwrap_err().contains("\"error\""));
    assert!(check_answer("not json").is_err());
}

#[test]
fn the_app_folder_of_the_server_is_in_its_own_home() {
    let home = Path::new("/tmp/ryn-journeys-server-1");
    let app = app_folder(home);
    assert!(app.starts_with(home));
    assert!(app.ends_with("readwyn"));
}

#[test]
fn the_address_of_the_other_computer_is_its_ip_and_its_port() {
    assert_eq!(ADDRESS, format!("{IP}:{PORT}"));
}

#[test]
fn the_alias_of_the_other_computer_is_found_in_lo0() {
    let lo0 = "lo0: flags=8049<UP,LOOPBACK,RUNNING,MULTICAST> mtu 16384\n\
               \tinet 127.0.0.1 netmask 0xff000000\n\
               \tinet 127.0.0.2 netmask 0xff000000\n";
    assert!(has_alias(lo0));
    assert!(!has_alias(
        "\tinet 127.0.0.1 netmask 0xff000000\n\tinet 127.0.0.20 netmask 0xff000000\n"
    ));
    let script = teardown_script();
    assert!(script.contains("pkill -x ryn-server"), "{script}");
    assert!(
        script.contains("find /tmp/ -maxdepth 1 -type d -name 'ryn-journeys-server-*'"),
        "{script}"
    );
}

#[test]
fn the_codes_of_a_server_section_have_a_level() {
    let shared = section(r#"{"code": "reading"}"#).unwrap();
    assert_eq!(shared.code.as_deref(), Some("reading"));
    let wrong = section(r#"{"code": "owner"}"#).unwrap_err();
    assert!(wrong.contains("the code of the server section"), "{wrong}");
}

#[test]
fn a_pairing_code_is_the_first_line_of_six_digits() {
    assert_eq!(
        pairing_code("482913\nThe code works for 10 minutes.\n").unwrap(),
        "482913"
    );
    assert!(pairing_code("4829\n").is_err());
    assert!(pairing_code("").is_err());
}

#[test]
fn the_answer_of_ryn_check_is_one_line_or_a_list() {
    let one = check_json("{\"command\":\"books\",\"ok\":[{\"id\":1}]}\n").unwrap();
    assert_eq!(one["ok"][0]["id"], 1);
    let two = check_json("{\"command\":\"books\",\"ok\":[]}\n{\"command\":\"state\",\"ok\":{}}\n")
        .unwrap();
    assert_eq!(two[1]["command"], "state");
    let failed = check_json("{\"command\":\"highlights\",\"error\":\"NotFound\"}\n").unwrap_err();
    assert!(failed.contains("highlights"), "{failed}");
    assert!(check_json("\n").is_err());
}

#[test]
fn an_add_that_adds_nothing_is_an_error() {
    assert!(added("{\"command\":\"add\",\"ok\":{\"added\":[1],\"duplicates\":[]}}\n").is_ok());
    let review =
        added("{\"command\":\"add\",\"ok\":{\"added\":[],\"review\":[{\"book\":{\"id\":1}}]}}\n")
            .unwrap_err();
    assert!(review.contains("added nothing"), "{review}");
}

#[test]
fn a_section_is_below_admin_only_if_no_level_is_admin() {
    for (json, below) in [
        (r#"{}"#, true),
        (r#"{"allow": "reading"}"#, true),
        (r#"{"code": "reading", "allow": "guest"}"#, true),
        (r#"{"allow": "admin"}"#, false),
        (r#"{"code": "admin"}"#, false),
        (r#"{"allow": "reading", "code": "admin"}"#, false),
    ] {
        assert_eq!(section(json).unwrap().below_admin(), below, "{json}");
    }
}

#[test]
fn the_cleanup_removes_a_home_in_a_folder_that_is_a_symlink() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    let home = real.join("ryn-journeys-server-1");
    let log = real.join("ryn-journeys-server.log");
    std::fs::create_dir_all(home.join("books")).unwrap();
    std::fs::write(&log, "").unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let script = remove_homes_script(&link.display().to_string());
    let done = Command::new("sh").args(["-c", &script]).output().unwrap();
    assert!(done.status.success(), "{done:?}");
    assert!(!home.exists(), "{script}");
    assert!(log.exists() && real.exists(), "{script}");
}
