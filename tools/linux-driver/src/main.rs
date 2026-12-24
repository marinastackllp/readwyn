//! `ryn-linux-box`: the driver of the Linux desktop VM of the build server.

mod capture;
mod fonts;
mod incus;
mod locale;
mod shell;
mod speech;
mod ssh;
mod strangers;
mod watch;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use incus::{Incus, Result};
use locale::Locale;
use ryn_test_rules::private;

const VM_IMAGE: &str = "images:ubuntu/24.04/desktop";
const BUILD_IMAGE: &str = "images:ubuntu/24.04";
pub const TREE: &str = "/work/readwyn";
pub const BIN_DIR: &str = "/opt/readwyn";
const STAGE: &str = "/tmp/readwyn-box-out";
pub const VNC_PORT: u16 = 5900;
const COPY_PORTS: (u16, u16) = (7070, 8070);
const SETUP_VM: &str = include_str!("../guest/setup-vm.sh");
const SETUP_BUILD: &str = include_str!("../guest/setup-build.sh");
/// The espeak-ng of Ubuntu is older than the pinned version and gives other pinyin for Mandarin.
const ESPEAK: &str = ".tools/espeak/out";
/// A tmpfs: on the ZFS root of a work container, each sync of a file waits for the disk (275 s for
/// the tests of the gate, 205 s here).
const TEST_TMP: &str = "/dev/shm/readwyn-tests";
const USAGE: &str = "usage: readwyn-linux box COMMAND [ARGS]

  setup [vm|build]      make the desktop VM readwyn-linux-desktop and the build container
                        readwyn-linux-build, and set them up (default both)
  up | down             start or stop the desktop VM
  sync                  send the source tree to the build container
  build [--release] [--capture]
                        sync, build the app and the capture binary of ryn-ui in the build
                        container, and copy them into /opt/readwyn of the VM; --capture
                        builds and copies only the capture binary; --release builds
                        with the developer knobs (the feature knobs)
  install [--capture]   copy the binaries of the last build into the VM again
  cargo SUB [ARGS]      any cargo command in the tree of the build container
  watch [CARGO-ARGS]    start bacon in the build container: `cargo check CARGO-ARGS` on each
                        change of the tree; `watch stop` ends it
  check                 sync, then print the run of the watcher that the sync started
  run [--language L] [--wait] COMMAND...
                        run a command in the desktop session with the system language L;
                        --wait waits for its end and shows its output
  log                   the last lines of the log of `run`
  exec SCRIPT           run a bash script in the VM as root
  capture [--language L] [OUT]
                        the captures of the screens (THEMES, SCREENS, KEEP,
                        RYN_COMIC_PAGES; default OUT target/linux-box-captures)
  fonts                 the fonts of each script that the VM has
  fonts hide|show SCRIPT
                        move the fonts of a script out of the font folders of the VM, or
                        back (tamil, japanese, simplified-chinese, traditional-chinese,
                        korean)
  shot [PATH]           a PNG of the screen of the VM (default shot.png)
  do ACTION...          ryn-vnc actions on the screen of the VM
  ip                    print the address of the VM

  READWYN_LINUX_BOX names another VM, READWYN_LINUX_BUILD another build container.";

#[derive(Clone)]
pub struct User {
    pub name: String,
    pub id: u32,
}

impl User {
    pub fn home(&self) -> String {
        format!("/home/{}", self.name)
    }
}

#[derive(Clone)]
pub struct Config {
    pub vm: String,
    pub build: String,
    pub user: User,
    pub repo: PathBuf,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("readwyn-linux box: {e}");
            1
        }
    };
    std::process::exit(code);
}

fn config() -> Config {
    Config {
        vm: std::env::var("READWYN_LINUX_BOX").unwrap_or_else(|_| "readwyn-linux-desktop".into()),
        build: std::env::var("READWYN_LINUX_BUILD")
            .unwrap_or_else(|_| "readwyn-linux-build".into()),
        user: User {
            name: "ubuntu".into(),
            id: 1000,
        },
        repo: ryn_test_rules::tree::tool_root(),
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub language: Option<String>,
    pub wait: bool,
    pub rest: Vec<String>,
}

pub fn options(args: &[String]) -> Result<Options> {
    let mut out = Options::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--language" {
            out.language = Some(args.get(i + 1).ok_or("--language needs a value")?.clone());
            i += 2;
        } else if let Some(value) = arg.strip_prefix("--language=") {
            out.language = Some(value.to_owned());
            i += 1;
        } else if arg == "--wait" {
            out.wait = true;
            i += 1;
        } else if arg == "--" {
            i += 1;
            break;
        } else {
            break;
        }
    }
    out.rest = args[i..].to_vec();
    Ok(out)
}

const CAPTURE_USAGE: &str = "usage: readwyn-linux box capture [--language L] [OUT]";

fn capture_options(args: &[String]) -> Result<(Option<String>, Option<PathBuf>)> {
    let opts = options(args)?;
    let out = match opts.rest.as_slice() {
        [] => None,
        [out] if !out.starts_with('-') => Some(PathBuf::from(out)),
        _ => return Err(CAPTURE_USAGE.into()),
    };
    if opts.wait {
        return Err(CAPTURE_USAGE.into());
    }
    Ok((opts.language, out))
}

pub const WORK_POOL: &str = "readwyn-linux";
pub const DESKTOP_POOL: &str = "readwyn-linux-desktop";

/// In the order of the claims: the work container first, so that no two holders wait for each
/// other. `build` claims the desktop VM itself, for its last step.
pub fn pools(args: &[String]) -> &'static [&'static str] {
    const WORK: &[&str] = &[WORK_POOL];
    const DESKTOP: &[&str] = &[DESKTOP_POOL];
    const BOTH: &[&str] = &[WORK_POOL, DESKTOP_POOL];
    let Some((command, rest)) = args.split_first() else {
        return &[];
    };
    match command.as_str() {
        "sync" | "cargo" | "build" | "watch" | "check" => WORK,
        "up" | "down" | "run" | "log" | "exec" | "capture" | "fonts" | "shot" | "do" | "ip" => {
            DESKTOP
        }
        "install" => BOTH,
        // The other commands of the strangers lease the VMs of their seats themselves.
        "strangers" => match rest.first().map(String::as_str) {
            Some("image") => WORK,
            _ => &[],
        },
        "setup" => match rest.first().map(String::as_str) {
            Some("build") => WORK,
            Some("vm") => DESKTOP,
            _ => BOTH,
        },
        _ => &[],
    }
}

fn run(args: &[String]) -> Result<i32> {
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return Ok(2);
    };
    if command == "pools" {
        println!("{}", pools(rest).join(" "));
        return Ok(0);
    }
    if command == "speech" {
        return speech::run(rest);
    }
    let incus = Incus::new()?;
    let config = config();
    let vm = &config.vm;
    match command.as_str() {
        "setup" => {
            let part = rest.first().map(String::as_str).unwrap_or("all");
            if matches!(part, "all" | "build") {
                setup_build(&incus, &config)?;
            }
            if matches!(part, "all" | "vm") {
                setup_vm(&incus, &config)?;
            }
            Ok(0)
        }
        "up" => {
            incus.up(vm, Duration::from_secs(300))?;
            if !session_ready(&incus, &config, Duration::from_secs(180)) {
                return Err("the desktop session did not start".into());
            }
            Ok(0)
        }
        "down" => {
            if incus.state(vm)?.as_deref() == Some("Running") {
                incus.run(&["stop", &incus.name(vm)])?;
            }
            Ok(0)
        }
        "sync" => sync(&incus, &config).map(|_| 0),
        "build" => build(&incus, &config, rest),
        "watch" => watch::watch(&incus, &config, rest),
        "check" => watch::check(&incus, &config),
        "install" => install(&incus, &config, build_options(rest)?.capture_only),
        "cargo" => {
            if rest.is_empty() {
                return Err("usage: readwyn-linux box cargo SUBCOMMAND [ARGS]".into());
            }
            // Without the sync, the command can run on the tree of another holder of the container.
            sync(&incus, &config)?;
            let private = private::work_folder(&config.repo)?;
            incus.sh(
                &config.build,
                None,
                &container_script(&cargo_words(rest), &private),
            )
        }
        "run" => {
            let opts = options(rest)?;
            if opts.rest.is_empty() {
                return Err(
                    "usage: readwyn-linux box run [--language L] [--wait] COMMAND...".into(),
                );
            }
            let locale = opts.language.as_deref().map(Locale::parse).transpose()?;
            incus.up(vm, Duration::from_secs(300))?;
            if let Some(locale) = &locale {
                incus.sh_ok(vm, None, &locale::generate_script(locale))?;
            }
            run_in_session(&incus, &config, locale.as_ref(), opts.wait, &opts.rest)
        }
        "log" => {
            incus.up(vm, Duration::from_secs(300))?;
            incus.sh(
                vm,
                Some(&config.user),
                "journalctl --user -u readwyn-run -n 100 --no-pager",
            )
        }
        "exec" => {
            incus.up(vm, Duration::from_secs(300))?;
            incus.sh(vm, None, &rest.join(" "))
        }
        "capture" => {
            let (language, out) = capture_options(rest)?;
            let locale = language.as_deref().map(Locale::parse).transpose()?;
            let out = out.unwrap_or_else(|| config.repo.join("target/linux-box-captures"));
            capture::capture(&incus, &config, locale.as_ref(), &out)
        }
        "fonts" => {
            incus.up(vm, Duration::from_secs(300))?;
            match (rest.first().map(String::as_str), rest.get(1)) {
                (None, _) => {
                    let all: Vec<String> =
                        fonts::SCRIPTS.iter().map(fonts::status_script).collect();
                    incus.sh(vm, None, &all.join("\n"))
                }
                (Some("hide"), Some(name)) => {
                    incus.sh(vm, None, &fonts::hide_script(fonts::script(name)?))
                }
                (Some("show"), Some(name)) => {
                    incus.sh(vm, None, &fonts::show_script(fonts::script(name)?))
                }
                _ => Err("usage: readwyn-linux box fonts [hide|show SCRIPT]".into()),
            }
        }
        "shot" => {
            let path = rest.first().map_or("shot.png", String::as_str);
            let code = vnc_do(&incus, &config, &["capture".to_owned(), path.to_owned()])?;
            if code == 0 {
                println!("{path}");
            }
            Ok(code)
        }
        "do" => vnc_do(&incus, &config, rest),
        "strangers" => strangers::run(&config, rest),
        "ip" => {
            incus.up(vm, Duration::from_secs(300))?;
            println!("{}", incus.ipv4(vm).ok_or("the VM has no address")?);
            Ok(0)
        }
        "rsh" => match rest.split_first() {
            Some((host, words)) => {
                let status = Command::new("incus")
                    .args(["exec", &incus.name(host), "-T", "--"])
                    .args(words)
                    .status()
                    .map_err(|e| format!("incus: {e}"))?;
                Ok(status.code().unwrap_or(1))
            }
            None => Err("usage: ryn-linux-box rsh HOST COMMAND...".into()),
        },
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

fn setup_build(incus: &Incus, config: &Config) -> Result<()> {
    let build = &config.build;
    if incus.state(build)?.is_none() {
        incus.run(&[
            "launch",
            BUILD_IMAGE,
            &incus.name(build),
            "-c",
            "limits.cpu=16",
            "-c",
            "limits.memory=24GiB",
        ])?;
    }
    incus.up(build, Duration::from_secs(300))?;
    let script = SETUP_BUILD.replace("__TOOLCHAIN__", &host_toolchain()?);
    incus.sh_ok(build, None, &script)?;
    sync(incus, config)?;
    incus.sh_ok(
        build,
        None,
        &format!(
            "export PATH=/root/.cargo/bin:$PATH && cd {TREE} && \
             cargo run -q -p espeak-build -- container {TREE}/.tools"
        ),
    )
}

const VM_SIZE: (u32, u32, u32) = (8, 8, 30);

fn vm_launch_words(name: &str) -> Vec<String> {
    let (cpus, memory, disk) = VM_SIZE;
    let mut words: Vec<String> = ["launch", VM_IMAGE, name, "--vm"]
        .map(str::to_owned)
        .to_vec();
    words.extend([
        "-c".to_owned(),
        format!("limits.cpu={cpus}"),
        "-c".to_owned(),
        format!("limits.memory={memory}GiB"),
        "-d".to_owned(),
        format!("root,size={disk}GiB"),
    ]);
    words
}

fn setup_vm(incus: &Incus, config: &Config) -> Result<()> {
    let vm = &config.vm;
    if incus.state(vm)?.is_none() {
        let words = vm_launch_words(&incus.name(vm));
        incus.run(&words.iter().map(String::as_str).collect::<Vec<_>>())?;
    }
    incus.up(vm, Duration::from_secs(600))?;
    let script = SETUP_VM
        .replace("__USER__", &config.user.name)
        .replace("__PORT__", &VNC_PORT.to_string())
        .replace("__BIN_DIR__", BIN_DIR);
    incus.sh_ok(vm, None, &script)?;
    if !session_ready(incus, config, Duration::from_secs(180)) {
        return Err("the desktop session did not start after the setup".into());
    }
    screen_mode(incus, config)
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

pub fn ignored_excludes(listed: &[u8]) -> Vec<String> {
    listed
        .split(|b| *b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| !p.is_empty())
        .flat_map(|p| ["--exclude".to_owned(), format!("/{p}")])
        .collect()
}

/// The default profile of nextest runs tests that a work container cannot pass.
fn cargo_words(rest: &[String]) -> Vec<String> {
    let mut words = vec!["cargo".to_owned()];
    words.extend(rest.iter().cloned());
    let names_a_profile = rest
        .iter()
        .any(|w| w == "--profile" || w.starts_with("--profile="));
    if let (Some(at), false) = (nextest_run(&words), names_a_profile) {
        words.splice(
            at + 2..at + 2,
            ["--profile".to_owned(), "container".to_owned()],
        );
    }
    let mut words = test_run_words(words);
    if words.first().is_some_and(|w| w == "env") {
        words.splice(
            2..2,
            [
                format!(
                    "{}={TREE}/{ESPEAK}/container/espeak-ng",
                    ryn_knobs::ESPEAK.name()
                ),
                format!("{}={TREE}/{ESPEAK}", ryn_knobs::ESPEAK_DATA.name()),
            ],
        );
    }
    words
}

/// Mode 1777: the profile `container` starts some tests as the user `nobody`.
fn container_script(words: &[String], private: &str) -> String {
    let command = format!(
        "cd {TREE} && export {}={private} && {}",
        private::VARIABLE,
        shell::join(words)
    );
    if words.first().is_none_or(|w| w != "env") {
        return command;
    }
    format!(
        "for old in {TEST_TMP}/*; do \
           kill -0 \"${{old##*/}}\" 2>/dev/null || rm -rf \"$old\"; \
         done; \
         export TMPDIR={TEST_TMP}/$$ && rm -rf $TMPDIR && mkdir -m 1777 -p $TMPDIR && {command}; \
         code=$?; rm -rf $TMPDIR; exit $code"
    )
}

fn cargo_subcommand(rest: &[String]) -> Option<&str> {
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        if matches!(word.as_str(), "--config" | "-Z" | "-C" | "--color") {
            words.next();
        } else if !word.starts_with('-') && !word.starts_with('+') {
            return Some(word.as_str());
        }
    }
    None
}

fn nextest_run(words: &[String]) -> Option<usize> {
    words
        .windows(2)
        .position(|p| p[0] == "nextest" && matches!(p[1].as_str(), "run" | "r"))
}

pub fn test_run_words(mut words: Vec<String>) -> Vec<String> {
    let rest = words.get(1..).unwrap_or_default();
    let run = nextest_run(&words);
    if run.is_none() && !matches!(cargo_subcommand(rest), Some("test" | "t")) {
        return words;
    }
    let names_no_tests = rest
        .iter()
        .any(|w| w == "--no-tests" || w.starts_with("--no-tests="));
    if let (Some(at), false) = (run, names_no_tests) {
        words.insert(at + 2, "--no-tests=fail".to_owned());
    }
    words.splice(
        0..0,
        [
            "env".to_owned(),
            format!("{}=1", ryn_test_rules::REQUIRE_ALL),
        ],
    );
    words
}

/// macOS has openrsync (protocol 29), so use only `-rl`, `--checksum`, `--delete`, `--exclude`, and
/// `-e`.
pub fn sync(incus: &Incus, config: &Config) -> Result<()> {
    incus.up(&config.build, Duration::from_secs(300))?;
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let mut source = config.repo.to_string_lossy().into_owned();
    source.push('/');
    let ignored = Command::new("git")
        .current_dir(&config.repo)
        .args([
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !ignored.status.success() {
        return Err("git ls-files failed".into());
    }
    let mut status = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(10));
        }
        let done = Command::new("rsync")
            // No `-t`: a changed file gets the time of the sync, so that cargo sees it also when
            // its edit is older than the last build.
            // `.tools/` of the container holds the tools of the tests, which a worktree does not
            // have.
            .args([
                "-rl",
                "--checksum",
                "--delete",
                "--exclude",
                "/target/",
                "--exclude",
                ".git",
                "--exclude",
                "/.tools/",
            ])
            .args(ignored_excludes(&ignored.stdout))
            .arg("-e")
            .arg(format!("{} rsh", me.display()))
            .arg(&source)
            .arg(format!("{}:{TREE}/", config.build))
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("rsync: {e}"))?;
        status = Some(done);
        if done.success() {
            break;
        }
    }
    let status = status.ok_or("rsync did not run")?;
    if !status.success() {
        return Err(format!("rsync failed: {status}"));
    }
    sync_private(incus, config, &me)
}

fn sync_private(incus: &Incus, config: &Config, me: &Path) -> Result<()> {
    let folder = private::work_folder(&config.repo)?;
    if incus.sh_test(&config.build, None, &private::work_present_script(&folder)) {
        return Ok(());
    }
    let mut source = private::fetch(&config.repo)?.to_string_lossy().into_owned();
    source.push('/');
    let status = Command::new("rsync")
        .args(["-rl", "--delete", "-e"])
        .arg(format!("{} rsh", me.display()))
        .arg(&source)
        .arg(format!("{}:{folder}.partial/", config.build))
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("rsync: {e}"))?;
    if !status.success() {
        return Err(format!("rsync of the private files failed: {status}"));
    }
    incus.sh_ok(&config.build, None, &private::work_done_script(&folder))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub release: bool,
    pub capture_only: bool,
}

pub fn build_options(rest: &[String]) -> Result<BuildOptions> {
    let mut options = BuildOptions::default();
    for word in rest {
        match word.as_str() {
            "--release" => options.release = true,
            "--capture" => options.capture_only = true,
            other => return Err(format!("unknown option of build: {other}")),
        }
    }
    Ok(options)
}

pub fn build_script(options: BuildOptions) -> String {
    let (flag, dir) = if options.release {
        ("--release --features knobs", "release")
    } else {
        ("", "debug")
    };
    let (app, stage_app, names) = if options.capture_only {
        (String::new(), String::new(), "ryn-capture")
    } else {
        (
            format!("cargo build {flag} -p ryn-app --bin readwyn\n"),
            format!("objcopy --strip-debug target/{dir}/readwyn {STAGE}/readwyn\n"),
            "readwyn ryn-capture",
        )
    };
    format!(
        r#"set -euo pipefail
cd {TREE}
{app}exe=$(cargo test {flag} -p ryn-ui --test capture --no-run --message-format=json-render-diagnostics |
    jq -r 'select(.reason == "compiler-artifact" and .executable and .target.name == "capture") | .executable' | tail -1)
[[ -n "$exe" ]] || {{ echo "no capture binary" >&2; exit 1; }}
mkdir -p {STAGE}
{stage_app}objcopy --strip-debug "$exe" {STAGE}/ryn-capture
cd {STAGE} && sha256sum {names} >SHA256SUMS
ls -l {STAGE}"#
    )
}

fn build(incus: &Incus, config: &Config, rest: &[String]) -> Result<i32> {
    let options = build_options(rest)?;
    sync(incus, config)?;
    let code = incus.sh(&config.build, None, &build_script(options))?;
    if code != 0 {
        return Ok(code);
    }
    install_under_lease(incus, config, options.capture_only)
}

pub fn dc_lease_on_path() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join("dc-lease").is_file()))
}

fn install_under_lease(incus: &Incus, config: &Config, capture_only: bool) -> Result<i32> {
    if !dc_lease_on_path() {
        return install(incus, config, capture_only);
    }
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let status = Command::new("dc-lease")
        .args(["run", DESKTOP_POOL, "--repo"])
        .arg(&config.repo)
        .arg("--")
        .arg(me)
        .arg("install")
        .args(capture_only.then_some("--capture"))
        .status()
        .map_err(|e| format!("dc-lease: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

/// A stream through `nc` ended early in about 4 copies of 10.
pub const COPY_ATTEMPTS: u32 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyFiles {
    pub from: String,
    pub entries: Vec<String>,
    pub into: String,
    pub after: String,
}

impl CopyFiles {
    pub fn binaries() -> CopyFiles {
        CopyFiles::binaries_of(false)
    }

    pub fn binaries_of(capture_only: bool) -> CopyFiles {
        let entries: &[&str] = if capture_only {
            &["ryn-capture", "SHA256SUMS"]
        } else {
            &["readwyn", "ryn-capture", "SHA256SUMS"]
        };
        CopyFiles {
            from: STAGE.to_owned(),
            entries: entries.iter().map(|e| (*e).to_owned()).collect(),
            into: BIN_DIR.to_owned(),
            after: format!(
                "sha256sum -c --quiet SHA256SUMS\necho \"the binaries are in {BIN_DIR}\""
            ),
        }
    }
}

/// The port and the tag are its own: a timeout that kills the driver does not end the commands of
/// `incus exec`, so an older copy can still run.
pub struct CopyRun {
    pub port: u16,
    pub tag: String,
    pub files: CopyFiles,
}

impl CopyRun {
    pub fn new(pid: u32, seconds: u64, attempt: u32, files: CopyFiles) -> CopyRun {
        let span = u32::from(COPY_PORTS.1 - COPY_PORTS.0);
        let offset = pid.wrapping_add(attempt.saturating_sub(1)) % span;
        let port = COPY_PORTS.0 + u16::try_from(offset).unwrap_or(0);
        CopyRun {
            port,
            tag: format!("readwyn-copy-{pid}-{seconds}-{attempt}"),
            files,
        }
    }

    pub fn pack_script(&self) -> String {
        format!(
            r#"set -euo pipefail
{STOP_OLD_COPIES}
cd {from}
tar --zstd -cf /tmp/{tag}.tar.zst {entries}
sha256sum /tmp/{tag}.tar.zst"#,
            from = shell::quote(&self.files.from),
            entries = shell::join(&self.files.entries),
            tag = self.tag
        )
    }

    /// A plain `timeout` makes its own process group, and the end of the server would leave `nc`
    /// listening.
    pub fn serve_script(&self) -> String {
        format!(
            r#"setsid -w bash -c 'echo $$ >/tmp/{tag}.pid; for _ in 1 2 3 4 5; do timeout --foreground 180 nc -N -l {port} </tmp/{tag}.tar.zst || true; done'"#,
            tag = self.tag,
            port = self.port
        )
    }

    pub fn stop_script(&self) -> String {
        format!(
            r#"kill -TERM -- -"$(cat /tmp/{tag}.pid 2>/dev/null)" 2>/dev/null || true
rm -f /tmp/{tag}.pid /tmp/{tag}.tar.zst"#,
            tag = self.tag
        )
    }

    pub fn receive_script(&self, address: &str, sum: &str) -> String {
        format!(
            r#"set -euo pipefail
{STOP_OLD_COPIES}
echo $$ >/tmp/{tag}.pid
stream=/tmp/{tag}.tar.zst
trap 'rm -f "$stream" /tmp/{tag}.pid' EXIT
whole=
for _ in $(seq 1 30); do
    if nc -d -w 60 {address} {port} >"$stream" && echo "{sum}  $stream" | sha256sum -c --quiet; then
        whole=1
        break
    fi
    sleep 2
done
[[ -n "$whole" ]] || {{ echo "the stream of the copy did not come whole" >&2; exit 1; }}
mkdir -p {into}
tar -C {into} --zstd -xf "$stream"
cd {into}
{after}"#,
            tag = self.tag,
            port = self.port,
            into = shell::quote(&self.files.into),
            after = self.files.after
        )
    }
}

const STOP_OLD_COPIES: &str = r#"for pid_file in /tmp/readwyn-copy-*.pid; do
    [[ -e "$pid_file" ]] || continue
    pid=$(cat "$pid_file" 2>/dev/null || true)
    if [[ "$pid" =~ ^[0-9]+$ ]]; then
        kill -TERM -- "-$pid" 2>/dev/null || kill -TERM "$pid" 2>/dev/null || true
    fi
done
rm -f /tmp/readwyn-copy-* /tmp/readwyn-binaries.tar.zst"#;

pub fn stream_sum(output: &str) -> Option<String> {
    output
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

pub fn with_attempts<T>(
    attempts: u32,
    mut copy: impl FnMut(u32) -> Result<T>,
    mut failed: impl FnMut(u32, &str),
) -> Result<T> {
    let mut last = String::from("no attempt ran");
    for attempt in 1..=attempts {
        match copy(attempt) {
            Ok(value) => return Ok(value),
            Err(e) => {
                failed(attempt, &e);
                last = e;
            }
        }
    }
    Err(format!(
        "the copy failed {attempts} times; the last time: {last}"
    ))
}

/// Not through this computer: a stream of some hundred MB ended with an i/o timeout of the Incus
/// API.
pub fn copy_into_vm(
    incus: &Incus,
    build: &str,
    vm: &str,
    user: Option<&User>,
    files: &CopyFiles,
) -> Result<()> {
    incus.up(build, Duration::from_secs(300))?;
    incus.up(vm, Duration::from_secs(300))?;
    let address = incus
        .ipv4(build)
        .ok_or("the build container has no address")?;
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    with_attempts(
        COPY_ATTEMPTS,
        |attempt| {
            let run = CopyRun::new(std::process::id(), seconds, attempt, files.clone());
            copy_once(incus, build, vm, user, &address, &run)
        },
        |attempt, e| {
            eprintln!("readwyn-linux: copy {attempt} of {COPY_ATTEMPTS} into the VM failed: {e}");
        },
    )
}

fn copy_once(
    incus: &Incus,
    build: &str,
    vm: &str,
    user: Option<&User>,
    address: &str,
    run: &CopyRun,
) -> Result<()> {
    let packed = incus.sh_output(build, None, &run.pack_script())?;
    let sum = stream_sum(&packed).ok_or("the container gave no sum of the stream")?;
    let mut from = incus
        .bash(build, None, &run.serve_script())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("incus exec: {e}"))?;
    let into = incus.sh(vm, user, &run.receive_script(address, &sum));
    let _ = incus.sh(build, None, &run.stop_script());
    let _ = from.wait();
    match into? {
        0 => Ok(()),
        code => Err(format!("the copy into the VM failed ({code})")),
    }
}

fn install(incus: &Incus, config: &Config, capture_only: bool) -> Result<i32> {
    copy_into_vm(
        incus,
        &config.build,
        &config.vm,
        Some(&config.user),
        &CopyFiles::binaries_of(capture_only),
    )
    .map(|()| 0)
}

pub fn install_files(incus: &Incus, config: &Config, stage: &str, files: &str) -> Result<i32> {
    let files = CopyFiles {
        from: stage.to_owned(),
        entries: files.split_whitespace().map(str::to_owned).collect(),
        ..CopyFiles::binaries()
    };
    copy_into_vm(incus, &config.build, &config.vm, Some(&config.user), &files).map(|()| 0)
}

fn run_in_session(
    incus: &Incus,
    config: &Config,
    locale: Option<&Locale>,
    wait: bool,
    command: &[String],
) -> Result<i32> {
    if !session_ready(incus, config, Duration::from_secs(180)) {
        return Err("the desktop session does not run".into());
    }
    let script = unit_script(&unit_words(locale, wait, command));
    incus.sh(&config.vm, Some(&config.user), &script)
}

/// `stop` leaves a process that outlived the main process of the unit (a restart of the app), so
/// `kill` ends it.
fn unit_script(words: &[String]) -> String {
    format!(
        "systemctl --user kill readwyn-run >/dev/null 2>&1; \
         systemctl --user stop readwyn-run >/dev/null 2>&1; \
         systemctl --user reset-failed readwyn-run >/dev/null 2>&1; \
         for i in $(seq 100); do \
           systemctl --user list-units --all --no-legend readwyn-run.service | grep -q . || break; \
           sleep 0.1; \
         done; {}",
        shell::join(words)
    )
}

fn unit_words(locale: Option<&Locale>, wait: bool, command: &[String]) -> Vec<String> {
    let mut words: Vec<String> = [
        "systemd-run",
        "--user",
        "--unit=readwyn-run",
        "--collect",
        "--quiet",
        // "Restart now" starts a new process of the app: the default kill mode would end it with
        // the old one.
        "--property=KillMode=process",
        "--expand-environment=no",
    ]
    .map(String::from)
    .to_vec();
    if wait {
        words.extend(["--pipe", "--wait"].map(String::from));
    }
    for (name, value) in locale.map(Locale::env).unwrap_or_default() {
        words.push(format!("--setenv={name}={value}"));
    }
    words.push("--".into());
    words.extend(command.iter().cloned());
    words
}

/// `gnome-session-f` is the failure screen of GNOME.
pub fn session_ready(incus: &Incus, config: &Config, limit: Duration) -> bool {
    let script = format!(
        "loginctl list-sessions --no-legend | grep -q ' {name} ' &&
         test -f /run/user/{id}/gdm/Xauthority &&
         pgrep -u {id} -x gnome-shell >/dev/null && ! pgrep -x gnome-session-f >/dev/null",
        name = config.user.name,
        id = config.user.id
    );
    let start = Instant::now();
    loop {
        if incus.answers(&config.vm, &script, limit) {
            return true;
        }
        if start.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

pub fn screen_mode(incus: &Incus, config: &Config) -> Result<()> {
    screen_size(incus, config, 1600, 1200)
}

pub fn screen_size(incus: &Incus, config: &Config, width: u32, height: u32) -> Result<()> {
    let script = r#"export DISPLAY=:0 XAUTHORITY=$XDG_RUNTIME_DIR/gdm/Xauthority
output=$(xrandr | awk '/ connected/ {print $1; exit}')
[[ -n "$output" ]] || { echo "no output of the X server" >&2; exit 1; }
if ! xrandr | grep -q '^ *__MODE__ '; then
    line=$(cvt __W__ __H__ 60 | sed -n 's/^Modeline "[^"]*" *//p')
    xrandr --newmode __MODE__ $line 2>/dev/null || true
    xrandr --addmode "$output" __MODE__
fi
for _ in $(seq 1 15); do
    xrandr --output "$output" --mode __MODE__ >/dev/null 2>&1 || true
    xrandr | grep -q "^$output connected[^0-9]*__MODE__+" && exit 0
    sleep 2
done
echo "the screen mode __MODE__ did not apply" >&2
exit 1"#
        .replace("__MODE__", &format!("{width}x{height}"))
        .replace("__W__", &width.to_string())
        .replace("__H__", &height.to_string());
    incus.sh_ok(&config.vm, Some(&config.user), &script)
}

pub fn vnc_password(incus: &Incus, vm: &str) -> Result<String> {
    let password = incus.sh_output(vm, None, "cat /etc/readwyn/vnc.txt")?;
    let password = password.trim().to_owned();
    if password.is_empty() {
        return Err("the VM has no VNC password; run setup".into());
    }
    Ok(password)
}

pub fn vnc_client() -> Result<PathBuf> {
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let client = me.with_file_name("ryn-vnc");
    if client.exists() {
        Ok(client)
    } else {
        Err(format!("no {}; build ryn-vnc", client.display()))
    }
}

fn vnc_do(incus: &Incus, config: &Config, actions: &[String]) -> Result<i32> {
    incus.up(&config.vm, Duration::from_secs(300))?;
    if !session_ready(incus, config, Duration::from_secs(180)) {
        eprintln!("the desktop session did not start");
    }
    let password = vnc_password(incus, &config.vm)?;
    let address = incus.ipv4(&config.vm).ok_or("the VM has no address")?;
    let forward = ssh::VncRoute::open(incus.remote(), &address, VNC_PORT)?;
    let status = Command::new(vnc_client()?)
        .arg("do")
        .arg(forward.server())
        .arg(&password)
        .args(actions)
        .status()
        .map_err(|e| format!("ryn-vnc: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

pub fn push_folder(
    incus: &Incus,
    vm: &str,
    user: Option<&User>,
    folder: &Path,
    target: &str,
) -> Result<()> {
    let mut from = Command::new("tar")
        .env("COPYFILE_DISABLE", "1")
        .arg("-C")
        .arg(folder)
        .args(["-cf", "-", "."])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("tar: {e}"))?;
    let pipe = from.stdout.take().ok_or("no output of tar")?;
    let target = shell::quote(target);
    let into = incus
        .bash(
            vm,
            user,
            &format!("mkdir -p {target} && tar -C {target} -xf -"),
        )
        .stdin(Stdio::from(pipe))
        .status()
        .map_err(|e| format!("incus exec: {e}"))?;
    let sent = from.wait().map_err(|e| format!("tar: {e}"))?;
    if sent.success() && into.success() {
        Ok(())
    } else {
        Err(format!("the copy of {} failed", folder.display()))
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;

#[cfg(all(test, unix))]
#[path = "main_answer_of_the_server_tests.rs"]
mod answer_of_the_server_tests;
