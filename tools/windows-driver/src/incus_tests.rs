use super::*;

#[test]
fn the_parts_join_in_order_into_the_file() {
    assert_eq!(part_name("C:/work/a.tar", 2), "C:/work/a.tar.part2");
    let script = join_script("C:/work/a.tar", 3);
    assert!(script.contains(r"[IO.File]::Create('C:\work\a.tar')"));
    assert!(script.contains("$i -lt 3"));
    assert!(script.contains(r#"'C:\work\a.tar' + ".part$i""#));
}

#[test]
fn the_parts_of_a_linux_file_join_with_cat() {
    assert_eq!(
        join_bash("/work/a.tar", 2),
        "set -e; cat '/work/a.tar.part0' '/work/a.tar.part1' > '/work/a.tar'; rm -f '/work/a.tar.part0' '/work/a.tar.part1'"
    );
}

#[test]
fn a_pushed_file_is_checked_by_its_size() {
    assert_eq!(
        size_check_bash("/work/a.tar", 1234),
        "test \"$(stat -c %s '/work/a.tar')\" = 1234"
    );
    assert_eq!(
        size_check_script("C:/work/a.tar", 1234),
        "if ((Get-Item -LiteralPath 'C:\\work\\a.tar').Length -ne 1234) { exit 3 }\nexit 0"
    );
}

#[test]
fn an_error_of_the_connection_is_not_an_error_of_the_script() {
    for text in [
        "Error: Post \"https://203.0.113.1:8443/1.0/instances/vm/exec\": EOF\n",
        "Error: Get \"https://203.0.113.1:8443/1.0\": EOF\n",
        "Error: Lost connection to the event listener: websocket: close 1006\n",
        "Error: unexpected EOF\n",
        "Error: read tcp 192.0.2.1:1->203.0.113.1:8443: read: connection reset by peer\n",
        "Error: Unable to connect to: 203.0.113.1:8443 (context cancelled)\n",
        "Error: dial vsock vm(3275223150):8443: connect: connection timed out\n",
        "Error: VM agent isn't currently running\n",
        "Error: Failed to connect to the agent\n",
        "Error: Failed getting instance SFTP connection: dial vsock vm(3189100406):8443: connect: connection reset by peer\n",
    ] {
        assert!(is_connection_error(text), "{text}");
    }
    assert!(!is_connection_error("cargo : error: could not compile\n"));
    assert!(!is_connection_error("Error: the script failed\n"));
}

#[test]
fn the_silence_of_an_agent_counts_only_while_incus_says_that_it_does_not_run() {
    let mut silent = Duration::ZERO;
    for _ in 0..4 {
        silent = next_silence(silent, Some(false));
    }
    assert!(silent < SILENT_EXEC);
    assert_eq!(next_silence(silent, Some(true)), Duration::ZERO);
    assert_eq!(next_silence(silent, None), Duration::ZERO);
    let mut silent = Duration::ZERO;
    while silent < SILENT_EXEC {
        silent = next_silence(silent, Some(false));
    }
    assert_eq!(silent, SILENT_EXEC);
}

#[test]
fn a_pull_that_fails_says_that_the_file_is_missing_only_if_it_is_missing() {
    assert_eq!(pulled(true, ""), Ok(true));
    assert_eq!(pulled(false, "Error: file does not exist\n"), Ok(false));
    for text in [
        "Error: Get \"https://203.0.113.1:8443/1.0/instances/vm\": connection reset by peer\n",
        "Error: Failed getting instance SFTP connection: Instance is not running\n",
        "",
    ] {
        assert!(pulled(false, text).is_err(), "{text}");
    }
}
