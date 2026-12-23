use std::path::Path;
use std::process::Command;

use super::*;

const CHILD: &str = "RYN_ZONE_TEST_CHILD";
const JANUARY: i64 = 1_767_225_600;

fn passes_in_a_child(name: &str, variables: &[(&str, &Path)]) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg(format!("zone::of_another_computer_tests::{name}"))
        .env(CHILD, "1")
        .envs(variables.iter().copied())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout) + String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && text.contains("1 passed"),
        "{text}"
    );
}

#[test]
fn a_server_without_the_old_names_of_zones_counts_in_the_zone_of_a_windows_client() {
    if std::env::var_os(CHILD).is_none() {
        let zones = tempfile::tempdir().unwrap();
        std::fs::copy("/usr/share/zoneinfo/UTC", zones.path().join("UTC")).unwrap();
        return passes_in_a_child(
            "a_server_without_the_old_names_of_zones_counts_in_the_zone_of_a_windows_client",
            &[("TZDIR", zones.path()), ("TZ", Path::new("UTC"))],
        );
    }
    let offsets = [
        "America/Buenos_Aires",
        "America/Godthab",
        "America/Indianapolis",
        "Asia/Calcutta",
        "Asia/Katmandu",
        "Asia/Rangoon",
        "Europe/Kiev",
    ]
    .map(|name| (name, zone(Some(name)).offset(JANUARY)));
    assert_eq!(
        offsets,
        [
            ("America/Buenos_Aires", -10_800),
            ("America/Godthab", -7_200),
            ("America/Indianapolis", -18_000),
            ("Asia/Calcutta", 19_800),
            ("Asia/Katmandu", 20_700),
            ("Asia/Rangoon", 23_400),
            ("Europe/Kiev", 7_200),
        ]
    );
    assert_eq!(zone(Some("Nowhere/Nothing")).offset(JANUARY), 0);
}
