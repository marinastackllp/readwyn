use super::*;

#[test]
fn a_word_with_a_space_or_a_quote_goes_in_double_quotes() {
    let words = [
        "a.exe".to_string(),
        "two words".into(),
        "say \"hi\"".into(),
        "x&y".into(),
        String::new(),
    ];
    assert_eq!(
        cmd_line(&words),
        r#"a.exe "two words" "say ""hi""" "x&y" """#
    );
}

#[test]
fn the_helper_of_the_session_is_the_static_build_of_the_container() {
    assert_eq!(
        helper(),
        r"C:\var\target-windows-static\x86_64-pc-windows-msvc\debug\ryn-win-session.exe"
    );
}

/// The runtime comes from Microsoft: the VM checks the signature before it installs it.
#[test]
fn the_runtime_of_visual_c_installs_quietly_after_a_check_of_its_signature() {
    let script = vcredist_script();
    assert!(script.contains(REDIST_URL), "{script}");
    let check = script
        .find("Get-AuthenticodeSignature")
        .unwrap_or(usize::MAX);
    let install = script.find("/install /quiet /norestart").unwrap_or(0);
    assert!(check < install, "{script}");
    assert!(script.contains("O=Microsoft Corporation"), "{script}");
    assert!(HAS_VCREDIST.contains(r"VC\Runtimes\x64"), "{HAS_VCREDIST}");
}

#[test]
fn the_command_and_its_redirect_are_one_line_of_the_batch_file() {
    let script = session_script(r"a.exe C:\x", "7");
    // PowerShell binds `,` before `+`: without the parentheses the redirect is a line of
    // its own.
    assert!(script.contains(r"('a.exe C:\x' + ' > C:\work\runs\7.log 2>&1')"));
    // Each run has its own files: an app that a run started keeps the handle of its log.
    assert!(script.contains(r"echo %errorlevel% > C:\work\runs\7.done"));
}

#[test]
fn a_new_run_stops_the_run_before_it() {
    let script = session_script("a.exe", "7");
    let stop = script.find("Stop-ScheduledTask").unwrap();
    let start = script.find("Start-ScheduledTask").unwrap();
    assert!(stop < start);
}

#[test]
fn a_run_in_the_session_shows_no_console_window() {
    let script = session_script("whoami", "7");
    assert!(script.contains(
        r#"New-ScheduledTaskAction -Execute "conhost.exe" -Argument "--headless C:\work\runs\7.cmd""#
    ));
}

#[test]
fn the_package_check_trusts_the_test_certificate_of_the_machine() {
    let script = trust_script();
    assert!(script.contains(r"C:\work\package\readwyn-test.cer"));
    assert!(script.contains(r"Cert:\LocalMachine\TrustedPeople"));
}

/// `fresh` ends only after the start time of Windows stayed the same, and restarts a new VM
/// whose agent stays silent.
#[test]
fn a_new_vm_settles_after_its_own_restarts_and_a_silent_agent_restarts_it() {
    let short = STABLE - Duration::from_secs(1);
    assert_eq!(settle_step(short, None), Settle::Wait);
    assert_eq!(settle_step(STABLE, None), Settle::Done);
    assert_eq!(
        settle_step(STABLE, Some(Duration::from_secs(20))),
        Settle::Wait
    );
    assert_eq!(
        settle_step(Duration::ZERO, Some(SILENT_FRESH)),
        Settle::Restart
    );
}

/// A Windows VM runs the test binaries of the whole workspace: the size of the build VMs, and
/// a page file of 16 GB that the preparation sets.
#[test]
fn a_new_vm_has_the_memory_of_a_test_run() {
    assert_eq!(LIMITS, ["limits.cpu=8", "limits.memory=16GiB"]);
    assert!(PREPARE.contains("InitialSize = 16384"), "{PREPARE}");
    assert!(
        PREPARE.contains("AutomaticManagedPagefile = $false"),
        "{PREPARE}"
    );
}

#[test]
fn the_actions_of_do_end_with_a_capture_of_the_screen() {
    let words = ["move", "10", "20", "type", "two words"].map(String::from);
    assert_eq!(
        do_line(&words, r"C:\work\runs\shot-7.png"),
        r#"C:\var\target-windows-static\x86_64-pc-windows-msvc\debug\ryn-win-session.exe do move 10 20 type "two words" shot C:\work\runs\shot-7.png"#
    );
    // `shot` alone is a capture without input.
    assert!(do_line(&[], "s.png").ends_with("ryn-win-session.exe do shot s.png"));
}
