#[cfg(target_os = "linux")]
use super::HOMES;
use super::homes_to_make;

#[cfg(target_os = "linux")]
fn function(name: &str) -> &'static str {
    let head = format!("\n{name}() {{\n");
    let start = HOMES
        .find(&head)
        .unwrap_or_else(|| panic!("no function {name} in speech-homes.sh"))
        + head.len();
    let end = HOMES[start..]
        .find("\n}\n")
        .unwrap_or_else(|| panic!("no end of the function {name}"));
    &HOMES[start..start + end]
}

/// Runs `call` with the functions `names` of the script. `stubs` replaces what they use. Gives the
/// success and the lines that the stubs wrote into `$home/calls`.
#[cfg(target_os = "linux")]
fn run_in_a_home(names: &[&str], stubs: &str, call: &str) -> (bool, Vec<String>) {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("seat"), SEAT).unwrap();
    let functions: String = names
        .iter()
        .map(|name| format!("{name}() {{\n{}\n}}\n", function(name)))
        .collect();
    let options = HOMES.lines().find(|l| l.starts_with("set -")).unwrap();
    let script = format!(
        "{options}\nexport home=$1\nseat=1 user=robot1 bin=/bin data=/data\n\
         seat_script=$home/seat\nsleep() {{ :; }}\n{functions}{stubs}{call}\n"
    );
    let output = std::process::Command::new("bash")
        .args(["-c", &script, "bash"])
        .arg(home.path())
        .output()
        .unwrap();
    let calls = std::fs::read_to_string(home.path().join("calls")).unwrap_or_default();
    (
        output.status.success(),
        calls.lines().map(str::to_owned).collect(),
    )
}

#[cfg(target_os = "linux")]
const SEAT: &str = r#"echo "seat $*" >>"$home/calls"
case "$2 ${!#}" in
start*) printf 'the app starts\n41\n' ;;
running*) echo no ;;
*" ${written_at:-never}")
    mkdir -p "$home/.cache/readwyn/lib/page-starts"
    echo '[1]' >"$home/.cache/readwyn/lib/page-starts/7.json"
    ;;
*ctrl+q) echo currently-reading >"$home/status" ;;
esac
"#;

#[cfg(target_os = "linux")]
const LIBRARY: &str = r#"
echo to-read >"$home/status"
pkill() { echo "pkill $*" >>"$home/calls"; }
sleep() { echo wait >>"$home/calls"; }
check() {
    case "$*" in
    libraries) echo '{"ok": [{"id": "x", "name": "Other"}, {"id": "lib", "name": "My library"}]}' ;;
    books)
        echo '{"ok": [{"id": 6, "title": "Emma", "status": "finished"},
            {"id": 7, "title": "The Keeper'"'"'s Almanac", "status": "'"$(cat "$home/status")"'"}]}'
        ;;
    *) echo "check $*" >>"$home/calls" ;;
    esac
}
"#;

#[cfg(target_os = "linux")]
#[test]
fn the_session_reads_the_book_keeps_its_page_starts_and_gives_it_its_old_status() {
    for written_at in ["Return", "Escape"] {
        let call = format!("export written_at={written_at}\nkeeper_session");
        let (done, mut calls) = run_in_a_home(&["book", "kept", "keeper_session"], LIBRARY, &call);
        assert!(done, "{written_at}: {calls:?}");
        let returned = calls.iter().position(|c| c.contains("keeper/3")).unwrap();
        let escaped = calls.iter().position(|c| c.contains("keeper/4")).unwrap();
        assert_eq!(
            escaped > returned + 1,
            written_at == "Escape",
            "the reader stays open until its file is there: {calls:?}"
        );
        calls.retain(|call| call != "wait");
        assert_eq!(
            calls,
            [
                "pkill -u robot1 -x ryn-check",
                "seat 1 start",
                "seat 1 type home/keeper/1 41 Keeper",
                "seat 1 key home/keeper/2 41 Return",
                "seat 1 key home/keeper/3 41 Return",
                "seat 1 key home/keeper/4 41 Escape",
                "seat 1 key home/keeper/5 41 ctrl+q",
                "seat 1 running",
                "seat 1 stop",
                "seat 1 up",
                "check set-status 7 to-read",
            ],
            "{written_at}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_session_without_the_page_starts_of_the_book_fails_the_home_and_stops_the_app() {
    let (done, calls) = run_in_a_home(
        &["book", "kept", "keeper_session"],
        LIBRARY,
        "keeper_session\necho saved >>\"$home/calls\"",
    );
    assert!(!done, "{calls:?}");
    assert_eq!(
        calls.last().map(String::as_str),
        Some("seat 1 stop"),
        "{calls:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn the_base_home_reads_the_keeper_s_almanac_once_after_its_books_and_voices() {
    let stubs = r#"
for name in fresh downloads calibre voices keeper_session; do
    eval "$name() { echo $name >>\"\$home/calls\"; }"
done
as_user() { :; }
book() { echo "$1"; }
check() { echo "check $1" >>"$home/calls"; }
"#;
    let (done, calls) = run_in_a_home(&["base"], stubs, "base");
    assert!(done, "{calls:?}");
    let at = |call: &str| calls.iter().position(|c| c == call);
    assert!(at("check import-into") < at("voices"), "{calls:?}");
    assert!(at("check add") < at("voices"), "{calls:?}");
    assert!(at("check import-into").is_some() && at("check add").is_some());
    assert_eq!(at("keeper_session"), Some(calls.len() - 1), "{calls:?}");
}

#[test]
fn the_home_of_the_other_computer_is_made_only_with_the_home_peer() {
    let homes = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        homes_to_make(&words)
    };
    assert_eq!(homes(&["1", "peer"]), Ok((vec![1], "peer".to_owned())));
    assert!(homes(&["1", "peerhome"]).is_err());
}
