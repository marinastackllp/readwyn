//! `linux ...`: the Linux check container `readwyn-linux-check` on the build server
//! (docs/platforms/vm-windows.md, "The Linux check container"). A part of the Windows work changes
//! shared code, so each part ends with the check that Linux still builds, lints, and passes
//! its tests. The container runs it, so the Mac does not.
//!
//! - `linux setup`: makes the container from Ubuntu 24.04 (`images:ubuntu/24.04`) and installs
//!   the build tools, the libraries that the app links against, and Rust of the version of
//!   the Mac.
//! - `linux sync`: sends the source tree, as `sync` does for the build VM.
//! - `linux build|clippy|test [CARGO-ARGS]` and `linux cargo SUB [ARGS]`.

use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{prepare_sync, scratch};

/// The tree in the container.
pub const TREE: &str = "/work/readwyn";
/// The list of the sums of the files of the tree in the container.
const SUMS_FILE: &str = "/work/readwyn.sums";
/// The image of the container.
const IMAGE: &str = "images:ubuntu/24.04";
const SETUP: &str = include_str!("../guest/linux-setup.sh");

/// The container: `READWYN_LINUX_CHECK`, else `readwyn-linux-check`.
pub fn container() -> String {
    std::env::var("READWYN_LINUX_CHECK").unwrap_or_else(|_| "readwyn-linux-check".into())
}

/// The lines of the files to remove, as paths below the tree.
pub fn removal_lines(remove: &[String]) -> String {
    remove
        .iter()
        .map(|path| format!("{TREE}/{path}\n"))
        .collect()
}

/// The tests that the container cannot run (`docs/platforms/vm-windows.md`, "The Linux check
/// container"). The tests of the Secret Service (`crates/ryn-secrets/tests/secret_service.rs`)
/// and the speech need a desktop session with D-Bus, a keyring, and speech-dispatcher: they run
/// in the Linux VM (`docs/platforms/linux.md`). The check of a
/// cover file without read permission needs a user other than root: the container runs as
/// root, and root reads every file. The budget of the stats of 60,000 books is set on the
/// Mac: the CPU of the server (2018) counts the first range in 985 ms in a debug build, the
/// Mac in 127 ms. The Mac and the Linux VMs of the Mac check it.
pub const SKIPPED_IN_THE_CONTAINER: [&str; 9] = [
    "a_secret_round_trips_through_the_secret_service",
    "a_secret_of_another_collection_is_found_through_the_secret_service",
    "a_locked_keyring_without_the_secret_asks_nothing_through_the_secret_service",
    "linux_has_voices_by_language_and_none_for_an_unknown_language",
    "the_linux_speech_ends_after_the_text_and_speak_returns",
    "the_muted_linux_speech_speaks_until_a_stop",
    "without_a_linux_voice_for_the_language_the_default_voice_speaks",
    "a_missing_cover_file_is_not_found_and_an_error_tells_no_detail",
    "a_library_of_60000_books_counts_each_range_in_less_than_100_ms",
];

/// The crates whose tests draw on the GPU. In a container or a VM without a GPU they draw
/// on the CPU (lavapipe, WARP) and take hours: `test` leaves them out unless they are named.
pub const GPU_CRATES: [&str; 4] = [
    "ryn-render3d",
    "ryn-render3d-demo",
    "ryn-scene3d",
    "ryn-library3d",
];

/// The default arguments of `test` for Windows: the workspace without [`GPU_CRATES`] and
/// without [`crate::xwin::NOT_FOR_WINDOWS`].
pub fn windows_test_args() -> Vec<String> {
    let mut args = crate::xwin::workspace_args(&[]);
    for name in GPU_CRATES {
        args.extend(["--exclude".to_owned(), name.to_owned()]);
    }
    args
}

/// The default arguments of each cargo command: the crates of `docs/platforms/linux.md`, "Tests of
/// the business logic on Linux", for `test`; the whole workspace for the others.
pub fn default_args(sub: &str) -> Vec<String> {
    let mut args: Vec<&str> = vec!["--workspace"];
    match sub {
        "test" => {
            for name in ["ryn-ui", "ryn-ui-layout", "ryn-app"]
                .into_iter()
                .chain(GPU_CRATES)
            {
                args.extend(["--exclude", name]);
            }
            args.extend(["--no-fail-fast", "--"]);
            for name in SKIPPED_IN_THE_CONTAINER {
                args.extend(["--skip", name]);
            }
        }
        "clippy" => args.push("--all-targets"),
        _ => {}
    }
    args.into_iter().map(str::to_owned).collect()
}

/// A command of bash: each argument in single quotes.
pub fn bash_line(program: &str, args: &[String]) -> String {
    let mut out = program.to_owned();
    for arg in args {
        out.push(' ');
        out.push('\'');
        out.push_str(&arg.replace('\'', r"'\''"));
        out.push('\'');
    }
    out
}

pub(crate) fn bash(incus: &Incus, vm: &str, script: &str) -> Result<i32> {
    incus.exec(
        vm,
        Some("/"),
        &[("HOME", "/root")],
        &["bash", "-lc", script],
    )
}

pub fn run(incus: &Incus, args: &[String], toolchain: &str) -> Result<i32> {
    let vm = container();
    match args.split_first() {
        Some((sub, _)) if sub == "setup" => setup(incus, &vm, toolchain),
        Some((sub, _)) if sub == "sync" => sync(incus, &vm).map(|_| 0),
        Some((sub, rest)) if sub == "cargo" => match rest.split_first() {
            Some((cargo_sub, cargo_args)) => cargo(incus, &vm, cargo_sub, cargo_args.to_vec()),
            None => Err("usage: readwyn-windows linux cargo SUB [ARGS]".into()),
        },
        Some((sub, rest)) if ["build", "clippy", "test"].contains(&sub.as_str()) => {
            let args = if rest.is_empty() {
                default_args(sub)
            } else {
                rest.to_vec()
            };
            cargo(incus, &vm, sub, args)
        }
        _ => Err("usage: readwyn-windows linux setup|sync|build|clippy|test|cargo [ARGS]".into()),
    }
}

fn setup(incus: &Incus, vm: &str, toolchain: &str) -> Result<i32> {
    if incus.state(vm).is_none() {
        incus.run(&[
            "launch",
            IMAGE,
            &incus.name(vm),
            "-c",
            "limits.cpu=16",
            "-c",
            "limits.memory=24GiB",
        ])?;
        // The network of a new container comes up a moment after the start.
        std::thread::sleep(Duration::from_secs(10));
    } else if incus.state(vm).as_deref() != Some("Running") {
        incus.run(&["start", &incus.name(vm)])?;
    }
    let script = SETUP.replace("__TOOLCHAIN__", toolchain);
    let file = scratch()?.join("linux-setup.sh");
    std::fs::write(&file, script).map_err(|e| format!("{}: {e}", file.display()))?;
    incus.push(&file, vm, "/root/linux-setup.sh")?;
    bash(incus, vm, "bash /root/linux-setup.sh")
}

/// The bash script that makes the list of sums of the container ([`SUMS_FILE`]) again from
/// the files of the tree: the files of the list that exist, with their sums now. `tools/
/// readwyn-linux box` writes the same tree with rsync, so the list of the last sync of this
/// driver can be out of date. A file that the list names and that is gone leaves the list.
pub fn real_sums_script() -> String {
    format!(
        "if [ -f {SUMS_FILE} ]; then cd {TREE} && cut -d' ' -f2- {SUMS_FILE} | tr '\\n' '\\0' \
         | xargs -0 -r sha256sum -- 2>/dev/null \
         | sed -E 's/^([0-9a-f]{{64}})  /\\1 /' > {SUMS_FILE}.real; \
         mv {SUMS_FILE}.real {SUMS_FILE}; fi; true"
    )
}

pub(crate) fn sync(incus: &Incus, vm: &str) -> Result<()> {
    let code = bash(incus, vm, &real_sums_script())?;
    if code != 0 {
        return Err(format!(
            "the list of sums of the container ended with {code}"
        ));
    }
    let Some(prepared) = prepare_sync(incus, vm, SUMS_FILE, removal_lines)? else {
        return Ok(());
    };
    incus.push(&prepared.tar, vm, "/work/sync.tar")?;
    incus.push(&prepared.remove, vm, "/work/sync-remove.txt")?;
    let code = bash(
        incus,
        vm,
        &format!(
            "set -e; mkdir -p {TREE}; tar -xmf /work/sync.tar -C {TREE}; \
             xargs -r -d '\\n' rm -f -- < /work/sync-remove.txt; \
             rm -f /work/sync.tar /work/sync-remove.txt"
        ),
    )?;
    if code != 0 {
        return Err(format!("the unpack in the container ended with {code}"));
    }
    // The list goes last: after a failed sync, the next one sends the files again.
    incus.push(&prepared.sums, vm, SUMS_FILE)?;
    Ok(())
}

/// A `sync` comes first: the container is a slot of a pool, and the last command in it can
/// have been of another checkout. The private files of the tree come next
/// ([`crate::private::to_container`]).
pub(crate) fn cargo(incus: &Incus, vm: &str, sub: &str, args: Vec<String>) -> Result<i32> {
    sync(incus, vm)?;
    let private = crate::private::to_container(incus, vm)?;
    let mut all = vec![sub.to_owned()];
    all.extend(args);
    run_job(incus, vm, &cargo_script(&all, &private))
}

/// The script of a cargo command in the tree of the container. The command gets the folder
/// `private` of the private files of the tree in the variable `READWYN_PRIVATE`.
pub fn cargo_script(words: &[String], private: &str) -> String {
    format!(
        "cd {TREE} && CARGO_TERM_COLOR=never RUST_TEST_THREADS={} {}={private} {}",
        crate::test_threads(),
        ryn_test_rules::private::VARIABLE,
        bash_line("cargo", words)
    )
}

/// The folder of the jobs in the container.
const JOBS: &str = "/work/jobs";

/// The bash command that starts `command` as the job `id`, apart from the exec: its
/// output goes to `/work/jobs/<id>.log`, then its status to `<id>.done`. An exec of an
/// hour breaks when the connection to the server drops; the job goes on
/// (`docs/platforms/vm-windows.md`, "A long exec").
pub fn job_start(id: &str, command: &str) -> String {
    let inner = job_body(
        command,
        &format!("{JOBS}/{id}.log"),
        &format!("{JOBS}/{id}.done"),
    );
    format!(
        "mkdir -p {JOBS} && rm -f {JOBS}/{id}.done {JOBS}/{id}.log && setsid nohup bash -c '{}' < /dev/null > /dev/null 2>&1 &",
        inner.replace('\'', r"'\''")
    )
}

/// The bash text of a job: `command` in a subshell, so that an `exit` of the command ends
/// only the subshell and each of its lines writes to `log`; then its status goes to `done`.
pub fn job_body(command: &str, log: &str, done: &str) -> String {
    format!("( {command}\n) > {log} 2>&1; echo $? > {done}")
}

/// Runs `command` in the container as a job, waits for it, prints its output, and returns
/// its status.
pub(crate) fn run_job(incus: &Incus, vm: &str, command: &str) -> Result<i32> {
    run_job_output(incus, vm, command).map(|(status, _)| status)
}

/// [`run_job`], which also returns the output of the job.
pub(crate) fn run_job_output(incus: &Incus, vm: &str, command: &str) -> Result<(i32, String)> {
    let id = format!("ryn-job-{}", std::process::id());
    crate::job::start_with_retries(
        || bash(incus, vm, &job_start(&id, command)),
        || matches!(bash(incus, vm, &format!("test -e {JOBS}/{id}.log")), Ok(0)),
        Duration::from_secs(10),
    )?;
    let dir = scratch()?.join(vm);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let done = dir.join(format!("{id}.done"));
    let _ = std::fs::remove_file(&done);
    let start = std::time::Instant::now();
    let status = loop {
        std::thread::sleep(Duration::from_secs(15));
        // A pull that fails (the connection dropped) is a try that found nothing.
        if incus
            .pull(vm, &format!("{JOBS}/{id}.done"), &done)
            .unwrap_or(false)
        {
            break std::fs::read_to_string(&done)
                .ok()
                .and_then(|t| crate::job::parse_status(&t));
        }
        if start.elapsed() > Duration::from_secs(12 * 3600) {
            return Err(format!("the job {id} of {vm} did not end in 12 hours"));
        }
    };
    let log = dir.join(format!("{id}.log"));
    let mut output = String::new();
    if incus
        .pull(vm, &format!("{JOBS}/{id}.log"), &log)
        .unwrap_or(false)
    {
        output = String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
        print!("{output}");
    }
    let status = status.ok_or_else(|| format!("the job {id} wrote no status"))?;
    Ok((status, output))
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
