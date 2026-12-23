use super::*;

#[test]
fn the_downloads_are_pinned_and_checked_before_they_are_used() {
    let script = fetch_script();
    assert!(script.contains(ORT_SHA256), "{script}");
    assert!(script.contains(SDK_SHA256), "{script}");
    assert!(script.contains("sha256sum -c"), "{script}");
    assert!(
        script.contains("runtimes/win-x64/native/onnxruntime.dll"),
        "{script}"
    );
    assert!(script.contains(&format!("'{SDK_BIN}/*'")), "{script}");
}

#[test]
fn the_vm_gets_the_app_and_the_command_line_program() {
    let programs = programs();
    assert!(
        programs[0].ends_with("/release/readwyn.exe"),
        "{programs:?}"
    );
    // `CLI` of `tools/make-windows-packages/src/stage.rs`.
    assert!(
        programs[1].ends_with("/release/readwyn-cli.exe"),
        "{programs:?}"
    );
}

#[test]
fn the_package_takes_onnx_runtime_where_the_packager_looks() {
    // `ONNXRUNTIME_DIR` of `tools/make-windows-packages/src/stage.rs`.
    assert_eq!(ort_dir(), "/work/readwyn/.tools/windows/onnxruntime");
}

#[test]
fn the_build_leaves_out_espeak_only_without_listening() {
    let with = build_command(true);
    assert!(with.contains("'espeak-build'"), "{with}");
    assert!(with.contains("'ryn-make-windows-packages'"), "{with}");
    assert!(with.contains("'ryn-cli-launcher'"), "{with}");
    assert!(with.contains("+crt-static"), "{with}");
    assert!(!build_command(false).contains("'espeak-build'"));
    // The app is compiled with the build that About Readwyn shows.
    assert!(with.contains("export READWYN_BUILD="), "{with}");
}

#[test]
fn the_vm_packs_with_the_release_program_and_the_tools_of_the_container() {
    let script = pack_script(&["--test".to_owned()]);
    assert!(
        script.contains(r"$env:CARGO_TARGET_DIR = 'C:\var\target-windows\x86_64-pc-windows-msvc'"),
        "{script}"
    );
    assert!(
        script.contains(
            "READWYN_WINDOWS_SDK_BIN = 'C:\\var\\cache\\readwyn-windows\\sdk-buildtools-"
        ),
        "{script}"
    );
    assert!(
        script.contains(r"C:\var\target-windows-static\x86_64-pc-windows-msvc\release\ryn-make-windows-packages.exe"),
        "{script}"
    );
    assert!(script.contains("'--test'"), "{script}");
}

/// Runs the job of the container in bash, with its folders in a temporary folder and with
/// the shell functions `stubs` in place of the programs. Returns its status and the programs
/// that it called.
#[cfg(unix)]
fn run_job_with(stubs: &str) -> (Option<i32>, String) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let calls = dir.path().join("calls");
    std::fs::create_dir(dir.path().join("tree")).unwrap();
    let job = build_command(true)
        .replace(CACHE, &format!("{root}/cache"))
        .replace(linux::TREE, &format!("{root}/tree"));
    let status = std::process::Command::new("bash")
        .args(["-c", &format!("{stubs}\n{job}")])
        .env("CALLS", &calls)
        .status()
        .unwrap();
    (
        status.code(),
        std::fs::read_to_string(&calls).unwrap_or_default(),
    )
}

#[cfg(unix)]
#[test]
fn a_download_that_fails_or_has_another_sum_ends_the_job_before_the_unpack() {
    for curl in [
        // `curl -fsSL -o FILE URL`
        r#"echo "other bytes" > "$3""#,
        "return 22",
    ] {
        let (status, calls) = run_job_with(&format!(
            r#"cargo() {{ :; }}
curl() {{ echo curl >> "$CALLS"; {curl}; }}
unzip() {{ echo unzip >> "$CALLS"; }}"#
        ));
        assert_eq!(calls, "curl\n", "{curl}");
        assert_ne!(status, Some(0), "{curl}");
    }
}

#[cfg(unix)]
#[test]
fn an_unpack_that_fails_ends_the_job() {
    let (status, calls) = run_job_with(
        r#"cargo() { :; }
curl() { echo curl >> "$CALLS"; }
sha256sum() { cat > /dev/null; }
unzip() { echo unzip >> "$CALLS"; return 9; }"#,
    );
    assert_eq!(calls, "curl\nunzip\n");
    assert_eq!(status, Some(9));
}

#[cfg(unix)]
#[test]
fn a_build_that_fails_ends_the_job_with_its_status() {
    let (status, calls) = run_job_with(
        r#"cargo() { echo "$1" >> "$CALLS"; [[ $1 == xwin ]] || return 7; }
curl() { echo curl >> "$CALLS"; }"#,
    );
    assert_eq!(calls, "xwin\nbuild\n");
    assert_eq!(status, Some(7));
}
