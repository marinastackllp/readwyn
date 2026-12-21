//! `ryn-windows`: the driver of the Windows builds and the Windows VMs of the build server
//! (docs/platforms/vm-windows.md).
//!
//! The checkout holds the source tree and runs this driver. A Linux work container of the
//! server builds every program for Windows with `cargo-xwin` ([`xwin`]), and a Windows VM
//! runs them: the tests, the app, the captures, and the steps of the package that need
//! Windows. The driver only sends commands through the `incus` client and waits for them.
//! `tools/readwyn-windows` builds and starts it.

mod boards;
mod capture;
mod devices;
// The calls of fxc.exe of the build script of GPUI: one file for the two.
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

/// The image of the build server: Windows 11 Enterprise Evaluation with the Incus agent.
const IMAGE: &str = "windows-11";
/// The source tree in the Windows VM: the tree of the container (`/work/readwyn`) on `C:`.
const TREE: &str = r"C:\work\readwyn";

const USAGE: &str = "usage: readwyn-windows COMMAND [ARGS]

Builds (in a Linux work container, for x86_64-pc-windows-msvc):
  build [CARGO-ARGS]    cargo build of --workspace without the packages of
                        NOT_FOR_WINDOWS (docs/platforms/windows.md, \"Builds\"), then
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
                        a stranger of the user manual in the VM (docs/platforms/vm-linux.md, \"A
                        Windows seat\"); `strangers` alone prints its commands";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match under_leases(&args).and_then(|done| match done {
        Some(code) => {
            // The checkout took the lease for this command: a command that leaves the VM
            // to the next holder ends it at once.
            if strangers::releases(&args)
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

/// The Windows VM: `READWYN_WIN_VM`, which the lease sets, else `readwyn-win-1`.
pub(crate) fn win_vm() -> String {
    std::env::var("READWYN_WIN_VM").unwrap_or_else(|_| "readwyn-win-1".into())
}

/// How long `run` waits: `RUN_TIMEOUT` seconds, default 3600.
fn run_limit() -> Duration {
    let seconds = std::env::var("RUN_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3600);
    Duration::from_secs(seconds)
}

/// The root of the repository of the run, not of the build (`ryn_test_rules::tree`).
fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

fn scratch() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("ryn-windows");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

/// The pool of the Linux work containers, which build.
pub const BUILD_POOL: &str = "readwyn-linux";

/// True if `command` (with its arguments) uses a Linux work container: each command that
/// builds, and each command that sends the tree to the VM, which takes it from the
/// container.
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

/// The pools of the leases that `command` needs and that the caller does not hold yet:
/// `dc-lease run` sets `DC_LEASE_<POOL>` for the command that it runs (`unleased` if the
/// caller named an instance), so a driver that runs under a lease does not lease again.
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

/// Runs this driver again under the leases that the command needs (`docs/platforms/vm-linux.md`, "The build server: the
/// connection and the leases"): the lease of the container around the lease of the VM. `None` if the driver
/// holds them, or if `dc-lease` is not on the `PATH`.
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

/// True if `command` (with its arguments) uses the Windows VM. The builds use only the
/// container, and `test --no-run` only builds.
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
    // `fresh` and `strangers seat` make the VM new: nothing of the last holder is left.
    let makes_new = command == "fresh" || (command == "strangers" && strangers::builds(rest));
    if uses_vm(command, rest) && !makes_new {
        lease::prepare(&incus)?;
    }
    match command.as_str() {
        "linux" => linux::run(&incus, rest, &mac_toolchain()?),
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
            if incus.state(&vm).as_deref() == Some("Running") {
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

/// The version of Rust of this machine (`rustc --version`), for the container: the lints
/// of the two systems are then the same.
fn mac_toolchain() -> Result<String> {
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

/// The files of the holder, relative to the root of the checkout: the files of
/// `git ls-files --cached --others --exclude-standard` and [`sync::cache_files`].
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

/// The files of a sync that must go to a guest: the tar file of the changed files, the list
/// of the files to remove, and the new list of the sums, which goes last.
pub(crate) struct Prepared {
    pub tar: PathBuf,
    pub remove: PathBuf,
    pub sums: PathBuf,
}

/// Compares the files of [`holder_files`] with the list of the sums in the guest
/// (`sums_guest`), and writes the files of [`Prepared`]. `removal` gives the lines of the
/// files to remove. `None` if nothing changed.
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
    // A folder of each instance: syncs of two instances can run at one time.
    let dir = scratch()?.join(vm);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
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

/// The test threads of a test binary in the build VM.
const TEST_THREADS: &str = "4";

/// The test threads of a test binary in the VM or the container: `RUST_TEST_THREADS` of
/// this machine, else [`TEST_THREADS`] (docs/platforms/vm-windows.md, "The timing tests").
pub(crate) fn test_threads() -> String {
    std::env::var("RUST_TEST_THREADS").unwrap_or_else(|_| TEST_THREADS.into())
}

/// Sends the tree of the holder to the container, and gives the container the tools of
/// the Windows builds ([`xwin::setup_script`]).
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

/// `cargo SUB ARGS` for Windows in the container. Without ARGS, the default arguments.
fn windows_cargo(incus: &Incus, sub: &str, rest: &[String], default: &[String]) -> Result<i32> {
    let container = prepare_container(incus)?;
    let args = args_or_default(rest, default);
    linux::run_job(incus, &container, &xwin::cargo_command(sub, &args, false))
}

/// The options of cargo that select the packages of a build.
const SELECTIONS: [&str; 6] = [
    "-p",
    "--package",
    "--workspace",
    "--all",
    "--exclude",
    "--manifest-path",
];

/// The cargo arguments of a build command: `rest` if it selects the packages (an option of
/// [`SELECTIONS`] before `--`), else `default` and then `rest` (`clippy --keep-going -- -D
/// warnings`: the workspace without `NOT_FOR_WINDOWS`, for the detector `windows-clippy` of
/// `tools/repair`).
pub fn args_or_default(rest: &[String], default: &[String]) -> Vec<String> {
    let selects = rest.iter().take_while(|a| *a != "--").any(|a| {
        SELECTIONS.iter().any(|s| {
            a == s
                || a.strip_prefix(s).is_some_and(|value| {
                    // `-pNAME` and `--package=NAME`; `--all-targets` selects no package.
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

/// Sends the tree of the holder and `extra` (paths of the container) to the Windows VM.
/// The tree of the VM then holds only the files of the holder.
pub(crate) fn send_to_vm(incus: &Incus, extra: Vec<String>) -> Result<i32> {
    send_to_vm_with(incus, extra, &[])
}

/// As [`send_to_vm`]. Each folder of `complete` (a path of the container that ends with
/// `/`) then holds in the VM only its files of `extra`.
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

/// Sends the tree of the holder, `extra`, and the private files of the tree (the test books)
/// to the Windows VM. Returns the folder of the private files in the VM.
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

/// Starts the VM if it does not run, and waits for its agent. An agent that stays silent
/// comes back only with a new start of the VM (docs/platforms/vm-windows.md, "A silent agent").
pub(crate) fn up(incus: &Incus, vm: &str) -> Result<()> {
    if incus.state(vm).as_deref() != Some("Running") {
        incus.run(&["start", &incus.name(vm)])?;
    }
    if incus.wait_agent(vm, Duration::from_secs(600)).is_ok() {
        return Ok(());
    }
    eprintln!("the agent of {vm} stays silent: restart of the VM");
    incus.run(&["restart", "--force", &incus.name(vm)])?;
    incus.wait_agent(vm, Duration::from_secs(600))
}

/// The helper of the session, built with the C runtime inside, in the container: its path
/// there.
fn helper_in_container() -> String {
    format!(
        "{}/{}/debug/ryn-win-session.exe",
        xwin::STATIC_TARGET_DIR,
        xwin::TARGET
    )
}

/// Builds the helper of the session ([`testvm::helper`]) in the container.
fn build_helper(incus: &Incus, container: &str) -> Result<()> {
    let args = ["-p".to_owned(), "ryn-win-session".to_owned()];
    match linux::run_job(incus, container, &xwin::cargo_command("build", &args, true))? {
        0 => Ok(()),
        code => Err(format!("the build of the helper ended with {code}")),
    }
}

/// The path in the container of a FILE of `push-test`: an absolute path stays, and a
/// relative path is in the Windows target folder (`debug/deps/<name>.exe`).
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

/// `push-test`: the tree, the helper, and each FILE into the VM. Prints the path of each
/// FILE in the VM.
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

/// Builds the test binaries of `cargo test CARGO-ARGS` in the container, and lists them.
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

/// The cargo arguments and the arguments of the test binaries of `test ARGS`: the words
/// before and after the first `--`. Without cargo arguments, the workspace without the
/// crates that draw on the GPU ([`linux::windows_test_args`]).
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

/// `test`: builds the test binaries in the container and runs them in the VM.
fn test(incus: &Incus, rest: &[String]) -> Result<i32> {
    let (cargo_args, test_args, no_run) = split_test_args(rest);
    let container = prepare_container(incus)?;
    let artifacts = build_tests(incus, &container, &cargo_args)?;
    if no_run {
        return Ok(0);
    }
    let programs: Vec<String> = artifacts.iter().map(|a| a.executable.clone()).collect();
    let private = send_to_vm_with_private(incus, &container, programs)?;
    let vm = win_vm();
    testvm::ensure_vcredist(incus, &vm)?;
    let plan_file = scratch()?.join(&vm).join("plan.tsv");
    std::fs::write(&plan_file, wintest::plan(&artifacts)).map_err(|e| e.to_string())?;
    if incus.ps(&vm, &wintest::reset_script(), &scratch()?)? != 0 {
        return Err("the reset of the test run failed".into());
    }
    incus.push(
        &plan_file,
        &vm,
        &format!("{}/plan.tsv", wintest::DIR.replace('\\', "/")),
    )?;
    let status = job::run_resumable(
        incus,
        &vm,
        &wintest::runner_script(&wintest::test_args(&test_args), &test_threads(), &private),
    )?;
    // The job records the exit code of each binary. The driver judges the run with the
    // rule of `ryn_test_rules::log` on the blocks of the job (docs/build-and-test.md,
    // "Checks that ran nothing").
    let local = scratch()?.join(&vm).join(wintest::VERDICT);
    let _ = std::fs::remove_file(&local);
    let guest = format!("{}/{}", wintest::DIR.replace('\\', "/"), wintest::VERDICT);
    // A pull that fails (the connection dropped) is tried again.
    if !(0..3).any(|_| incus.pull(&vm, &guest, &local).unwrap_or(false)) {
        return Err(format!("the test run wrote no {}", wintest::VERDICT));
    }
    let text = std::fs::read(&local).map_err(|e| format!("{}: {e}", local.display()))?;
    let (code, line) = wintest::verdict(status, &String::from_utf8_lossy(&text));
    println!("{line}");
    Ok(code)
}

/// Builds the capture binary of `ryn-ui` and the helper in the container, and sends them
/// with the tree to the VM. Returns the path of the capture binary in the VM.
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
