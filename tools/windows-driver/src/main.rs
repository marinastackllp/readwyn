//! `ryn-windows`: the driver of the Windows builds and the Windows VMs of the build server.

mod boards;
mod capture;
mod devices;
#[allow(dead_code, reason = "the build script of GPUI uses the rest")]
#[path = "../../../vendor/gpui/build_fxc.rs"]
mod fxc;
mod incus;
mod job;
mod lease;
mod linux;
mod package;
mod private;
mod ps;
mod send;
mod shaders;
mod strangers;
mod sync;
mod testvm;
mod wintest;
mod xwin;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use incus::{Incus, Result};

const IMAGE: &str = "windows-11";
const TREE: &str = r"C:\work\readwyn";

const USAGE: &str = "usage: readwyn-windows COMMAND [ARGS]

Builds (in a Linux work container, for x86_64-pc-windows-msvc):
  build [CARGO-ARGS]    cargo build of --workspace without the packages of
                        NOT_FOR_WINDOWS (tools/windows-driver/src/xwin.rs), then
                        ARGS; ARGS with -p, --package, --workspace, --exclude, or
                        --manifest-path before -- replace the default
  clippy [CARGO-ARGS]   cargo clippy, as build, with --all-targets in the default:
                        clippy --keep-going -- -D warnings
  fmt                   cargo fmt --all --check
  cargo SUB [ARGS]      any cargo command, with the target of Windows for a build
  test [CARGO-ARGS] [-- TEST-ARGS]
                        build the test binaries (default: the workspace without the crates
                        that draw on the GPU) and run them in the Windows VM; with --no-run,
                        only build them
  linux setup|sync|build|clippy|test|cargo [ARGS]
                        the same container for Linux: the check that Linux still builds
  shaders               run fxc.exe in the Windows VM on the HLSL files of GPUI, and copy
                        its output to vendor/gpui/src/platform/windows/shaders_dxbc.rs if
                        the release build of gpui in the container finds another one there

The Windows VM (READWYN_WIN_VM):
  fresh                 make the VM again from the image
  up | down             start or stop the VM
  sync                  send the source tree to the container and to the VM
  push-test [FILE...]   send the tree, the helper ryn-win-session.exe, and each FILE (a path
                        in the Windows target folder of the container, for example
                        debug/deps/window-<hash>.exe) to the VM, and print their paths there
  vcredist              install the Visual C++ runtime in the VM (the tests, the window tests,
                        and the captures need it; a check of the package must not have it)
  run COMMAND...        run a command in the desktop session of the VM and wait
                        (RUN_TIMEOUT seconds, default 3600)
  shot [PATH]           a PNG of the screen of the VM (default shot.png)
  do ACTION...          mouse and keyboard actions in the VM (ryn-win-session do)
  capture [--language L] [OUT]
                        the captures of the screens of the app (THEMES, SCREENS; default OUT
                        target/windows-captures), in the language L of locales/ (ta, zh-Hant)
  boards [--dark] W H BOARD...  render boards of design/quire/ with Edge in the VM into
                        target/boards/windows/
  package [ARGS]        build the release program, espeak-ng, and the packager in the container,
                        and make the MSIX package in the VM (ARGS of ryn-make-windows-packages:
                        --test, --without-listening)
  package-test          copy the packages of `package` to C:\\work\\package of the VM and trust
                        the test certificate there
  kobo [upload|detach]  give the VM a clone of the Kobo image (~/kobo/kobo.img, KOBO_IMAGE) as
                        a USB disk; upload copies the image to the server once; detach removes it
  kindle [upload|detach] the same for the Kindle image (~/kindle/kindle.img, KINDLE_IMAGE)
  exec SCRIPT           run a PowerShell script text in the VM, as SYSTEM
  ip                    print the address of the VM
  strangers seat|act|free
                        a stranger of the user manual in the VM; `strangers`
                        alone prints its commands";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = strangers::freed(&args) {
        println!("the seat of {code} is freed");
        return;
    }
    let code = match under_leases(&args).and_then(|done| match done {
        Some(code) => {
            if code == 0
                && strangers::releases(&args)
                && let Ok(repo) = repo().canonicalize()
            {
                lease::release(&repo);
            }
            Ok(code)
        }
        None => run(&args),
    }) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("readwyn-windows: {e}");
            1
        }
    };
    std::process::exit(code);
}

pub(crate) fn win_vm() -> String {
    std::env::var("READWYN_WIN_VM").unwrap_or_else(|_| "readwyn-win-1".into())
}

fn run_limit() -> Duration {
    let seconds = std::env::var("RUN_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3600);
    Duration::from_secs(seconds)
}

fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

fn scratch() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("ryn-windows");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

fn instance_scratch(instance: &str) -> Result<PathBuf> {
    let dir = scratch()?.join(instance);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

pub const BUILD_POOL: &str = "readwyn-linux";

pub fn uses_container(command: &str) -> bool {
    matches!(
        command,
        "linux"
            | "build"
            | "clippy"
            | "fmt"
            | "cargo"
            | "test"
            | "sync"
            | "push-test"
            | "capture"
            | "boards"
            | "package"
            | "shaders"
    )
}

pub fn missing_pools(
    command: &str,
    rest: &[String],
    held: impl Fn(&str) -> bool,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    let builds = uses_container(command) || (command == "strangers" && strangers::builds(rest));
    if builds && !held("DC_LEASE_READWYN_LINUX") {
        out.push(BUILD_POOL);
    }
    if uses_vm(command, rest) && !held("DC_LEASE_READWYN_WINDOWS") {
        out.push(lease::POOL);
    }
    out
}

fn under_leases(args: &[String]) -> Result<Option<i32>> {
    let Some((command, rest)) = args.split_first() else {
        return Ok(None);
    };
    let pools = missing_pools(command, rest, |name| std::env::var_os(name).is_some());
    let on_path = std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join("dc-lease").is_file()));
    if pools.is_empty() || !on_path {
        return Ok(None);
    }
    let repo = repo()
        .canonicalize()
        .map_err(|e| format!("the repository: {e}"))?;
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let mut line: Vec<std::ffi::OsString> = Vec::new();
    for pool in pools {
        line.extend(["dc-lease", "run", pool, "--repo"].map(Into::into));
        line.push(repo.clone().into_os_string());
        line.push("--".into());
    }
    line.push(me.into_os_string());
    line.extend(args.iter().map(Into::into));
    let status = Command::new(&line[0])
        .args(&line[1..])
        .status()
        .map_err(|e| format!("dc-lease: {e}"))?;
    Ok(Some(status.code().unwrap_or(1)))
}

pub fn uses_vm(command: &str, rest: &[String]) -> bool {
    match command {
        "linux" | "build" | "clippy" | "fmt" | "cargo" => false,
        "test" => !rest
            .iter()
            .take_while(|a| *a != "--")
            .any(|a| a == "--no-run"),
        _ => true,
    }
}

fn run(args: &[String]) -> Result<i32> {
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return Ok(2);
    };
    let incus = Incus::new()?;
    let makes_new = command == "fresh" || (command == "strangers" && strangers::builds(rest));
    if uses_vm(command, rest) && !makes_new {
        lease::prepare(&incus)?;
    }
    match command.as_str() {
        "linux" => linux::run(&incus, rest, &host_toolchain()?),
        "build" => windows_cargo(&incus, "build", rest, &xwin::workspace_args(&[])),
        "clippy" => windows_cargo(
            &incus,
            "clippy",
            rest,
            &xwin::workspace_args(&["--all-targets"]),
        ),
        "fmt" => {
            let container = linux::container();
            linux::sync(&incus, &container)?;
            linux::cargo(
                &incus,
                &container,
                "fmt",
                ["--all", "--check"].map(String::from).to_vec(),
            )
        }
        "cargo" => match rest.split_first() {
            Some((sub, args)) => windows_cargo(&incus, sub, args, &[]),
            None => Err("usage: readwyn-windows cargo SUBCOMMAND [ARGS]".into()),
        },
        "test" => test(&incus, rest),
        "sync" => {
            prepare_container(&incus)?;
            send_to_vm(&incus, Vec::new())
        }
        "push-test" => push_test(&incus, rest),
        "capture" => {
            let args = capture::arguments(rest)?;
            let binary = build_capture(&incus)?;
            capture::capture(
                &incus,
                &repo(),
                Path::new(&args.out),
                args.language.as_deref(),
                &binary,
            )
        }
        "boards" => {
            prepare_container(&incus)?;
            send_to_vm(&incus, Vec::new())?;
            boards::render(&incus, &repo(), rest)
        }
        "package" => package::package(&incus, rest),
        "shaders" => shaders::shaders(&incus),
        "package-test" => package::package_test(&incus),
        "kobo" | "kindle" => {
            let device = if command == "kobo" {
                devices::KOBO
            } else {
                devices::KINDLE
            };
            match rest.first().map(String::as_str) {
                None => devices::attach(&incus, &device, &win_vm()),
                Some("detach") => devices::detach(&incus, &device, &win_vm()),
                Some("upload") => devices::upload(&incus, &device),
                Some(_) => Err(format!("usage: readwyn-windows {command} [upload|detach]")),
            }
        }
        "up" => up(&incus, &win_vm()).map(|()| 0),
        "down" => {
            let vm = win_vm();
            if incus.state(&vm)?.as_deref() == Some("Running") {
                incus.run(&["stop", &incus.name(&vm)])?;
            }
            Ok(0)
        }
        "exec" => {
            let script = rest.join(" ");
            incus.ps(&win_vm(), &script, &scratch()?)
        }
        "fresh" => testvm::fresh(&incus),
        "vcredist" => testvm::vcredist(&incus),
        "strangers" => strangers::run(&incus, rest),
        "run" => testvm::run_in_session(&incus, &win_vm(), &testvm::cmd_line(rest), run_limit()),
        "shot" => testvm::shot(
            &incus,
            Path::new(rest.first().map_or("shot.png", String::as_str)),
        ),
        "do" => {
            let mut words = vec![testvm::helper(), "do".to_string()];
            words.extend(rest.iter().cloned());
            testvm::run_in_session(&incus, &win_vm(), &testvm::cmd_line(&words), run_limit())
        }
        "ip" => {
            let ip = incus.ipv4(&win_vm()).ok_or("the VM has no address")?;
            println!("{ip}");
            Ok(0)
        }
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

fn host_toolchain() -> Result<String> {
    let out = Command::new("rustc")
        .arg("--version")
        .output()
        .map_err(|e| format!("rustc: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .nth(1)
        .filter(|v| v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .map(str::to_string)
        .ok_or_else(|| format!("no version in `{}`", text.trim()))
}

pub(crate) fn holder_files() -> Result<(PathBuf, Vec<String>)> {
    let root = repo()
        .canonicalize()
        .map_err(|e| format!("the repository: {e}"))?;
    let out = Command::new("git")
        .current_dir(&root)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err("git ls-files failed".into());
    }
    let mut files = sync::tree_files(&root, &out.stdout);
    files.extend(sync::cache_files(&root));
    Ok((root, files))
}

pub(crate) struct Prepared {
    pub tar: PathBuf,
    pub remove: PathBuf,
    pub sums: PathBuf,
}

pub(crate) fn prepare_sync(
    incus: &Incus,
    vm: &str,
    sums_guest: &str,
    removal: impl Fn(&[String]) -> String,
) -> Result<Option<Prepared>> {
    let (root, files) = holder_files()?;
    let mut new = sync::Sums::new();
    for path in &files {
        let sum = sync::file_sum(&root.join(path)).map_err(|e| format!("{path}: {e}"))?;
        new.insert(path.clone(), sum);
    }
    let dir = instance_scratch(vm)?;
    let old_file = dir.join("old.sums");
    let old = if incus.pull(vm, sums_guest, &old_file)? {
        sync::parse_sums(&std::fs::read_to_string(&old_file).unwrap_or_default())
    } else {
        sync::Sums::new()
    };
    let plan = sync::plan(&old, &new);
    eprintln!(
        "sync: {} files to send, {} to remove",
        plan.send.len(),
        plan.remove.len()
    );
    if plan.send.is_empty() && plan.remove.is_empty() {
        return Ok(None);
    }
    let tar_path = dir.join("sync.tar");
    {
        let file =
            std::fs::File::create(&tar_path).map_err(|e| format!("{}: {e}", tar_path.display()))?;
        let mut builder = tar::Builder::new(std::io::BufWriter::new(file));
        builder.follow_symlinks(true);
        for path in &plan.send {
            builder
                .append_path_with_name(root.join(path), path)
                .map_err(|e| format!("{path}: {e}"))?;
        }
        builder.into_inner().map_err(|e| format!("tar: {e}"))?;
    }
    let remove_path = dir.join("remove.txt");
    std::fs::write(&remove_path, removal(&plan.remove)).map_err(|e| e.to_string())?;
    let sums_path = dir.join("new.sums");
    std::fs::write(&sums_path, sync::render_sums(&new)).map_err(|e| e.to_string())?;
    Ok(Some(Prepared {
        tar: tar_path,
        remove: remove_path,
        sums: sums_path,
    }))
}

const TEST_THREADS: &str = "4";

pub(crate) fn test_threads() -> String {
    std::env::var("RUST_TEST_THREADS").unwrap_or_else(|_| TEST_THREADS.into())
}

pub(crate) fn prepare_container(incus: &Incus) -> Result<String> {
    let container = linux::container();
    linux::sync(incus, &container)?;
    let code = linux::bash(incus, &container, &xwin::setup_script())?;
    if code != 0 {
        return Err(format!(
            "the setup of the Windows builds in {container} ended with {code}"
        ));
    }
    Ok(container)
}

fn windows_cargo(incus: &Incus, sub: &str, rest: &[String], default: &[String]) -> Result<i32> {
    let container = prepare_container(incus)?;
    let args = args_or_default(rest, default);
    linux::run_job(incus, &container, &xwin::cargo_command(sub, &args, false))
}

const SELECTIONS: [&str; 6] = [
    "-p",
    "--package",
    "--workspace",
    "--all",
    "--exclude",
    "--manifest-path",
];

pub fn args_or_default(rest: &[String], default: &[String]) -> Vec<String> {
    let selects = rest.iter().take_while(|a| *a != "--").any(|a| {
        SELECTIONS.iter().any(|s| {
            a == s
                || a.strip_prefix(s).is_some_and(|value| {
                    (*s == "-p" && !value.is_empty()) || value.starts_with('=')
                })
        })
    });
    if selects {
        rest.to_vec()
    } else {
        default.iter().chain(rest).cloned().collect()
    }
}

pub(crate) fn send_to_vm(incus: &Incus, extra: Vec<String>) -> Result<i32> {
    send_to_vm_with(incus, extra, &[])
}

/// The copy removes each other file from a folder of `complete` (a path of the container that ends
/// with `/`).
fn send_to_vm_with(incus: &Incus, extra: Vec<String>, complete: &[&str]) -> Result<i32> {
    let (_, files) = holder_files()?;
    let tree = format!("{}/", linux::TREE);
    let mut all: Vec<String> = files.iter().map(|f| format!("{tree}{f}")).collect();
    all.extend(extra);
    let mut roots = vec![tree.as_str()];
    roots.extend(complete);
    let vm = win_vm();
    up(incus, &vm)?;
    send::send(incus, &linux::container(), &vm, &all, &roots)?;
    Ok(0)
}

pub(crate) fn send_to_vm_with_private(
    incus: &Incus,
    container: &str,
    mut extra: Vec<String>,
) -> Result<String> {
    let folder = private::to_container(incus, container)?;
    extra.extend(private::files(incus, container, &folder)?);
    send_to_vm_with(incus, extra, &[&private::root()])?;
    Ok(xwin::vm_path(&folder))
}

pub(crate) fn up(incus: &Incus, vm: &str) -> Result<()> {
    if incus.state(vm)?.as_deref() != Some("Running") {
        incus.run(&["start", &incus.name(vm)])?;
    }
    if incus.wait_agent(vm, Duration::from_secs(600)).is_ok() {
        return Ok(());
    }
    eprintln!("the agent of {vm} stays silent: restart of the VM");
    incus.run(&["restart", "--force", &incus.name(vm)])?;
    incus.wait_agent(vm, Duration::from_secs(600))
}

fn helper_in_container() -> String {
    format!(
        "{}/{}/debug/ryn-win-session.exe",
        xwin::STATIC_TARGET_DIR,
        xwin::TARGET
    )
}

fn build_helper(incus: &Incus, container: &str) -> Result<()> {
    let args = ["-p".to_owned(), "ryn-win-session".to_owned()];
    match linux::run_job(incus, container, &xwin::cargo_command("build", &args, true))? {
        0 => Ok(()),
        code => Err(format!("the build of the helper ended with {code}")),
    }
}

pub fn container_file(file: &str) -> String {
    let file = file.replace('\\', "/");
    if file.starts_with('/') {
        file
    } else {
        format!(
            "{}/{}/{}",
            xwin::TARGET_DIR,
            xwin::TARGET,
            file.trim_start_matches("./")
        )
    }
}

fn push_test(incus: &Incus, rest: &[String]) -> Result<i32> {
    let container = prepare_container(incus)?;
    build_helper(incus, &container)?;
    let files: Vec<String> = rest.iter().map(|f| container_file(f)).collect();
    let mut extra = vec![helper_in_container()];
    extra.extend(files.iter().cloned());
    send_to_vm(incus, extra)?;
    for file in files {
        println!("{}", xwin::vm_path(&file));
    }
    Ok(0)
}

fn build_tests(
    incus: &Incus,
    container: &str,
    cargo_args: &[String],
) -> Result<Vec<xwin::Artifact>> {
    let list = format!("/work/jobs/tests-{}.tsv", std::process::id());
    let code = linux::run_job(
        incus,
        container,
        &xwin::test_build_command(cargo_args, &list),
    )?;
    if code != 0 {
        return Err(format!("the build of the tests ended with {code}"));
    }
    let local = scratch()?.join(container).join("tests.tsv");
    if let Some(parent) = local.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if !incus.pull(container, &list, &local)? {
        return Err("no list of the test binaries".into());
    }
    let text = std::fs::read_to_string(&local).map_err(|e| e.to_string())?;
    Ok(xwin::parse_artifacts(&text))
}

pub fn split_test_args(rest: &[String]) -> (Vec<String>, Vec<String>, bool) {
    let (cargo, test) = match rest.iter().position(|a| a == "--") {
        Some(at) => (rest[..at].to_vec(), rest[at + 1..].to_vec()),
        None => (rest.to_vec(), Vec::new()),
    };
    let no_run = cargo.iter().any(|a| a == "--no-run");
    let mut cargo: Vec<String> = cargo.into_iter().filter(|a| a != "--no-run").collect();
    if cargo.is_empty() {
        cargo = linux::windows_test_args();
    }
    (cargo, test, no_run)
}

fn test(incus: &Incus, rest: &[String]) -> Result<i32> {
    let (cargo_args, test_args, no_run) = split_test_args(rest);
    let container = prepare_container(incus)?;
    let artifacts = build_tests(incus, &container, &cargo_args)?;
    if no_run {
        return Ok(0);
    }
    let programs: Vec<String> = artifacts.iter().map(|a| a.executable.clone()).collect();
    let vm = win_vm();
    up(incus, &vm)?;
    // Before the copy: a program that an earlier run left running locks its file.
    if incus.ps(&vm, &wintest::reset_script(), &scratch()?)? != 0 {
        return Err("the reset of the test run failed".into());
    }
    let private = send_to_vm_with_private(incus, &container, programs)?;
    testvm::ensure_vcredist(incus, &vm)?;
    let plan_file = scratch()?.join(&vm).join("plan.tsv");
    std::fs::write(&plan_file, wintest::plan(&artifacts)).map_err(|e| e.to_string())?;
    incus.push(
        &plan_file,
        &vm,
        &format!("{}/plan.tsv", wintest::DIR.replace('\\', "/")),
    )?;
    let status = job::run_resumable(
        incus,
        &vm,
        wintest::JOB,
        &wintest::runner_script(&wintest::test_args(&test_args), &test_threads(), &private),
    )?;
    let local = scratch()?.join(&vm).join(wintest::VERDICT);
    let _ = std::fs::remove_file(&local);
    let guest = format!("{}/{}", wintest::DIR.replace('\\', "/"), wintest::VERDICT);
    if !(0..3).any(|_| incus.pull(&vm, &guest, &local).unwrap_or(false)) {
        return Err(format!("the test run wrote no {}", wintest::VERDICT));
    }
    let text = std::fs::read(&local).map_err(|e| format!("{}: {e}", local.display()))?;
    let (code, line) = wintest::verdict(status, &String::from_utf8_lossy(&text));
    println!("{line}");
    Ok(code)
}

fn build_capture(incus: &Incus) -> Result<String> {
    let container = prepare_container(incus)?;
    build_helper(incus, &container)?;
    let args = ["-p", "ryn-ui", "--test", "capture"].map(String::from);
    let artifacts = build_tests(incus, &container, &args)?;
    let binary = artifacts
        .iter()
        .find(|a| a.test && wintest::label(&a.executable).starts_with("capture-"))
        .map(|a| a.executable.clone())
        .ok_or("no capture binary")?;
    send_to_vm(incus, vec![binary.clone(), helper_in_container()])?;
    Ok(xwin::vm_path(&binary))
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;

#[cfg(all(test, unix))]
#[path = "main_fake_incus_tests.rs"]
mod fake_incus_tests;
