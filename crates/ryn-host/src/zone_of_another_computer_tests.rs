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

#[test]
fn a_computer_whose_zone_has_no_name_sends_its_rule() {
    const SENT: &str = "RYN_ZONE_TEST_SENT";
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(local_zone_name(), std::env::var(SENT).ok());
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let copied = folder.path().join("localtime");
    std::fs::copy("/usr/share/zoneinfo/America/Los_Angeles", &copied).unwrap();
    let rule = Path::new("PST8PDT,M3.2.0,M11.1.0");
    for (system, sent) in [
        (rule, rule),
        (&copied, rule),
        (Path::new("<+0545>-5:45"), Path::new("<+0545>-5:45")),
        (Path::new("Europe/Berlin"), Path::new("Europe/Berlin")),
    ] {
        passes_in_a_child(
            "a_computer_whose_zone_has_no_name_sends_its_rule",
            &[("TZ", system), (SENT, sent)],
        );
    }
}

#[test]
fn a_server_counts_in_the_rule_that_a_client_sends() {
    if std::env::var_os(CHILD).is_none() {
        return passes_in_a_child(
            "a_server_counts_in_the_rule_that_a_client_sends",
            &[("TZ", Path::new("UTC"))],
        );
    }
    const JULY: i64 = JANUARY + 181 * 86_400;
    let west = zone(Some("PST8PDT,M3.2.0,M11.1.0"));
    assert_eq!(west.offset(JANUARY), -28_800);
    assert_eq!(west.offset(JULY), -25_200);
    let change = west.next_change(JANUARY).unwrap();
    assert_eq!(
        (west.offset(change - 1), west.offset(change)),
        (-28_800, -25_200)
    );
    assert_eq!(zone(Some("<+0545>-5:45")).offset(JULY), 20_700);
}

#[test]
fn the_next_change_of_a_rule_is_later_at_the_end_of_a_year() {
    for rule in [
        "EST5EDT,0/0,J365/25",
        "XXX-2<+01>-1,0/0,J365/23",
        "AAA0BBB,M3.2.0,365",
    ] {
        let zone = zone(Some(rule));
        // Each rule changes at a full hour.
        for hour in -25..=25 {
            for second in -2..=2 {
                let utc = JANUARY + hour * 3600 + second;
                let change = zone.next_change(utc);
                assert!(
                    change.is_none_or(|change| change > utc),
                    "{rule}: {change:?} at {utc}"
                );
            }
        }
    }
}
