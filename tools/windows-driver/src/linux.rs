use std::time::{Duration, Instant};

use crate::incus::{ANSWER_LIMIT, Incus, Result};
use crate::job::{LOOK_PAUSE, Silence, on_silence};
use crate::{instance_scratch, prepare_sync};

pub const TREE: &str = "/work/readwyn";
const SUMS_FILE: &str = "/work/readwyn.sums";
const IMAGE: &str = "images:ubuntu/24.04";
const SETUP: &str = include_str!("../guest/linux-setup.sh");

pub fn container() -> String {
    std::env::var("READWYN_LINUX_CHECK").unwrap_or_else(|_| "readwyn-linux-check".into())
}

pub fn removal_lines(remove: &[String]) -> String {
    remove
        .iter()
        .map(|path| format!("{TREE}/{path}\n"))
        .collect()
}

/// The tests of the Secret Service and the speech need a desktop session with D-Bus, a keyring, and
/// speech-dispatcher.
/// The check of a cover file without read permission needs a user other than root: the container
/// runs as root.
/// The CPU of the server (2018) counts the first range of the 60,000 books in 985 ms in a debug
/// build, the Mac in 127 ms.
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

/// In a container or a VM without a GPU, their tests draw on the CPU (lavapipe, WARP) and take
/// hours.
pub const GPU_CRATES: [&str; 4] = [
    "ryn-render3d",
    "ryn-render3d-demo",
    "ryn-scene3d",
    "ryn-library3d",
];

pub fn windows_test_args() -> Vec<String> {
    let mut args = crate::xwin::workspace_args(&[]);
    for name in GPU_CRATES {
        args.extend(["--exclude".to_owned(), name.to_owned()]);
    }
    args
}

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
    let file = instance_scratch(vm)?.join("linux-setup.sh");
    std::fs::write(&file, script).map_err(|e| format!("{}: {e}", file.display()))?;
    incus.push(&file, vm, "/root/linux-setup.sh")?;
    bash(incus, vm, "bash /root/linux-setup.sh")
}

/// `tools/readwyn-linux box` writes the same tree, so the list of the last sync can be out of date.
/// The list keeps its old paths: the sync also sends files that git ignores (`sync::CACHE`).
pub fn real_sums_script() -> String {
    format!(
        r#"set -e
[ -d {TREE} ] || exit 0
cd {TREE}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git init -q --bare "$work/git"
git --git-dir="$work/git" --work-tree=. ls-files --others --exclude-standard -z > "$work/paths"
if [ -f {SUMS_FILE} ]; then cut -d' ' -f2- {SUMS_FILE} | tr '\n' '\0' >> "$work/paths"; fi
sort -zu "$work/paths" | xargs -0 -r sha256sum -- 2>/dev/null \
    | sed -E 's/^([0-9a-f]{{64}})  /\1 /' > {SUMS_FILE}.real
mv {SUMS_FILE}.real {SUMS_FILE}"#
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

/// The container is a slot of a pool: the last command in it can have been of another checkout.
pub(crate) fn cargo(incus: &Incus, vm: &str, sub: &str, args: Vec<String>) -> Result<i32> {
    sync(incus, vm)?;
    let private = crate::private::to_container(incus, vm)?;
    let mut all = vec![sub.to_owned()];
    all.extend(args);
    run_job(incus, vm, &cargo_script(&all, &private))
}

pub fn cargo_script(words: &[String], private: &str) -> String {
    format!(
        "cd {TREE} && CARGO_TERM_COLOR=never RUST_TEST_THREADS={} {}={private} {}",
        crate::test_threads(),
        ryn_test_rules::private::VARIABLE,
        bash_line("cargo", words)
    )
}

const JOBS: &str = "/work/jobs";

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

pub fn job_body(command: &str, log: &str, done: &str) -> String {
    format!("( {command}\n) > {log} 2>&1; echo $? > {done}")
}

/// The command line of each shell of the job holds the path of its `.done` file. The brackets keep
/// this script from finding itself.
pub fn job_lives_script(id: &str) -> String {
    format!("pgrep -f '/{id}[.]done' > /dev/null; case $? in 0) echo lives ;; 1) echo gone ;; esac")
}

pub(crate) fn run_job(incus: &Incus, vm: &str, command: &str) -> Result<i32> {
    run_job_output(incus, vm, command).map(|(status, _)| status)
}

pub(crate) fn run_job_output(incus: &Incus, vm: &str, command: &str) -> Result<(i32, String)> {
    let id = format!("ryn-job-{}", std::process::id());
    crate::job::start_with_retries(
        || bash(incus, vm, &job_start(&id, command)),
        || matches!(bash(incus, vm, &format!("test -e {JOBS}/{id}.log")), Ok(0)),
        Duration::from_secs(10),
    )?;
    let dir = instance_scratch(vm)?;
    let done = dir.join(format!("{id}.done"));
    let _ = std::fs::remove_file(&done);
    let start = Instant::now();
    let mut heard = Instant::now();
    let mut gone = false;
    let status = loop {
        std::thread::sleep(LOOK_PAUSE);
        let pulled = incus.pull(vm, &format!("{JOBS}/{id}.done"), &done);
        if pulled == Ok(true) {
            break std::fs::read_to_string(&done)
                .ok()
                .and_then(|t| crate::job::parse_status(&t));
        }
        let mut question = incus.command(&[
            "exec",
            &incus.name(vm),
            "--",
            "bash",
            "-c",
            &job_lives_script(&id),
        ]);
        let answer = ryn_incus::output_within(&mut question, ANSWER_LIMIT);
        // The job can write its status between the pull and the question: only the next pull proves
        // that the status is missing.
        let gone_before = gone;
        gone = pulled == Ok(false) && answer.as_ref().is_some_and(|a| a.starts_with(b"gone"));
        if gone && gone_before {
            break None;
        }
        if answer.is_some() && pulled.is_ok() {
            heard = Instant::now();
        } else if on_silence(heard.elapsed(), 0, false) == Silence::GiveUp {
            return Err(format!(
                "{vm} gave no answer about the job {id} for {} s",
                heard.elapsed().as_secs()
            ));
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
