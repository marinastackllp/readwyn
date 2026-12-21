//! `ryn-linux-box`: the driver of the Linux desktop VM of the build server
//! (docs/platforms/vm-linux.md, "The VM on the build server").
//!
//! The Mac holds the source tree and runs this driver. A build container of the server
//! builds the app and the capture binary. The desktop VM runs them in its X11 session,
//! in a system language of the command line, and `ryn-vnc` captures the screens through
//! a forward of the SSH master connection. The driver reaches the server only through
//! the `incus` client and that master. `tools/readwyn-linux box` builds and starts it.
//! `ryn-linux-box speech` runs the speech checks (`speech.rs`, `tools/readwyn-linux speech`).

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

/// The image of the desktop VM: Ubuntu 24.04 LTS with GNOME.
const VM_IMAGE: &str = "images:ubuntu/24.04/desktop";
/// The image of the build container.
const BUILD_IMAGE: &str = "images:ubuntu/24.04";
/// The source tree in the build container: the tree of `tools/readwyn-windows linux` too, so a
/// work container keeps one tree and one `target`.
pub const TREE: &str = "/work/readwyn";
/// The binaries of `build` in the VM.
pub const BIN_DIR: &str = "/opt/readwyn";
/// The binaries of `build` in the build container, before the copy.
const STAGE: &str = "/tmp/readwyn-box-out";
/// The port of x11vnc in the VM.
pub const VNC_PORT: u16 = 5900;
/// The ports of the copy of the binaries from the build container to the VM: each copy takes
/// one port of this range (`CopyRun`).
const COPY_PORTS: (u16, u16) = (7070, 8070);
const SETUP_VM: &str = include_str!("../guest/setup-vm.sh");
const SETUP_BUILD: &str = include_str!("../guest/setup-build.sh");
/// The build of espeak-ng for the tests in the tree of a work container: `espeak-build
/// container` (`docs/platforms/vm-linux.md`, "The tools of the work container"). It is
/// espeak-ng 1.52.0, the version that the apps carry, with the data of every language. The
/// espeak-ng of Ubuntu is older than the pinned version and gives other pinyin for Mandarin
/// ([`cargo_words`]).
const ESPEAK: &str = ".tools/espeak/out";
/// The temporary folder of a run of tests in a work container (`TMPDIR`): a folder of the
/// tmpfs `/dev/shm`. The root of a work container is ZFS, and each sync of a file of the
/// tests (a log, a cache, a temporary file) waits for the disk of the server. On
/// 2026-12-19 the run of the gate took 205 s with this folder and 275 s on ZFS, one after
/// the other at a load of 58 to 85, with the same 11,217 tests passed. The run leaves files
/// of some tests (326 MB), and a tmpfs holds them in memory: the command empties the folder
/// before the run and after it ([`container_script`]).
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

/// The user of the desktop session of the VM.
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

fn config() -> Result<Config> {
    // The tree of the run, not of the build (`ryn_test_rules::tree`).
    let repo = ryn_test_rules::tree::root().map_err(|e| format!("the repository: {e}"))?;
    Ok(Config {
        vm: std::env::var("READWYN_LINUX_BOX").unwrap_or_else(|_| "readwyn-linux-desktop".into()),
        build: std::env::var("READWYN_LINUX_BUILD")
            .unwrap_or_else(|_| "readwyn-linux-build".into()),
        // The images of Incus with a desktop have the user `ubuntu` with auto-login.
        user: User {
            name: "ubuntu".into(),
            id: 1000,
        },
        repo,
    })
}

/// The options before the command of `run` and `capture`: `--language L` and `--wait`.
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

/// The pool of `dc-lease` of the work containers, which build.
pub const WORK_POOL: &str = "readwyn-linux";
/// The pool of `dc-lease` of the desktop VM, which runs the app.
pub const DESKTOP_POOL: &str = "readwyn-linux-desktop";

/// The pools whose lease a command needs, in the order of the claims: the work container
/// first, so that no two holders wait for each other. `tools/readwyn-linux box` reads them
/// with `ryn-linux-box pools COMMAND...`. `build` takes the lease of the desktop VM itself,
/// only for its last step `install` ([`install_under_lease`]), so the VM waits for no build.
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
        // `strangers image` builds the app; the other commands of the strangers lease the
        // VMs of their seats themselves (`strangers::lease_command`).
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
    let config = config()?;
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
            // Run `down` after each check: the server belongs to no single project.
            if incus.state(vm).as_deref() == Some("Running") {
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
            // The container builds its own tree: send the checkout first, so a command never
            // runs on the tree of another holder or of an older sync. If the sync fails, the
            // command stops. A script that runs `sync` and then `cargo` must also stop if `sync`
            // fails: else the `cargo` checks an old tree and passes.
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
            let opts = options(rest)?;
            let locale = opts.language.as_deref().map(Locale::parse).transpose()?;
            let out = opts.rest.first().map_or_else(
                || config.repo.join("target/linux-box-captures"),
                PathBuf::from,
            );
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
        // rsync starts its other end with `RSH HOST COMMAND...` (`sync`).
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

/// Makes the build container from the image if it does not exist (16 CPUs, 24 GiB: the size
/// of a work container of the pool), and runs `guest/setup-build.sh` in it. Then it builds
/// [`ESPEAK`] in the container with `cargo run -p espeak-build -- container
/// /work/readwyn/.tools` (`docs/reading/listening.md`, "Text to sounds").
fn setup_build(incus: &Incus, config: &Config) -> Result<()> {
    let build = &config.build;
    if incus.state(build).is_none() {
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
    let script = SETUP_BUILD.replace("__TOOLCHAIN__", &mac_toolchain()?);
    incus.sh_ok(build, None, &script)?;
    // espeak-ng of the pinned version and its data, for the tests (`cargo_words`), in
    // `.tools/` of the tree, which the sync keeps.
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

/// The size of the desktop VM: its vCPUs, its memory in GiB, and its root disk in GiB. The table
/// of the instances of `docs/platforms/vm-linux.md`, "The VM on the build server", gives the
/// size of the VMs of the pool, and `vm_launch_words` makes a VM of that size.
const VM_SIZE: (u32, u32, u32) = (8, 8, 30);

/// The words of `incus launch` for the desktop VM `name`: the image, and the size of
/// [`VM_SIZE`].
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

/// Makes the desktop VM from the image if it does not exist (`vm_launch_words`), and runs
/// `guest/setup-vm.sh` in it.
fn setup_vm(incus: &Incus, config: &Config) -> Result<()> {
    let vm = &config.vm;
    if incus.state(vm).is_none() {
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

/// The version of Rust of this Mac (`rustc --version`).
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

/// The excludes of rsync for the paths that git ignores (`git ls-files --others --ignored
/// --exclude-standard --directory -z`): each anchored at the root of the tree, a folder with
/// its `/`. The sync then sends what `tools/readwyn-windows linux` sends: the files of git.
pub fn ignored_excludes(listed: &[u8]) -> Vec<String> {
    listed
        .split(|b| *b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| !p.is_empty())
        .flat_map(|p| ["--exclude".to_owned(), format!("/{p}")])
        .collect()
}

/// The words of `box cargo REST`. A `nextest run` takes the profile `container` unless it
/// names a profile: the default profile runs the tests that a work container cannot pass
/// (the comment of the profile `container` in `.config/nextest.toml`). A run of tests gets
/// the words of [`test_run_words`], and the espeak-ng of [`ESPEAK`]: `READWYN_ESPEAK`
/// (`.tools/espeak/out/container/espeak-ng`) and `READWYN_ESPEAK_DATA` (`.tools/espeak/out`),
/// so the tests of espeak-ng do not use the espeak-ng of the system: the espeak-ng 1.51 of
/// Ubuntu 24.04 gives other pinyin for Mandarin. Its temporary files go to [`TEST_TMP`].
///
/// The command runs as root (the profile `container` starts the tests that check for the
/// superuser as the user `nobody`), without a D-Bus session, voices, or a GPU, and without the tools of
/// the Mac in `.tools/` (`tools/fetch-tools`): the sync leaves out `.tools/` of the checkout, and
/// the container has only the tools that `box setup build` puts there (espeak-ng) and the tools
/// that a person copies in (`docs/platforms/vm-linux.md`, "The tools of the work container"). So
/// the tests that need one of them fail there (the comment of the profile `container` in
/// `.config/nextest.toml`), and the tests that wait fixed times can fail under the load of the
/// server. Leave out the four 3D crates and `ryn-convert` (`--exclude`), and compare a failure with
/// a run of the same tests on `main`, in a worktree of its own.
fn cargo_words(rest: &[String]) -> Vec<String> {
    let mut words = vec!["cargo".to_owned()];
    words.extend(rest.iter().cloned());
    let names_a_profile = rest
        .iter()
        .any(|w| w == "--profile" || w.starts_with("--profile="));
    let run = words
        .windows(2)
        .position(|p| p[0] == "nextest" && p[1] == "run");
    if let (Some(at), false) = (run, names_a_profile) {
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
                format!("TMPDIR={TEST_TMP}"),
            ],
        );
    }
    words
}

/// The script of `box cargo` in the build container for the words of [`cargo_words`]. Each
/// command gets the folder `private` of the private files of the tree ([`private::work_folder`])
/// in the variable `READWYN_PRIVATE`: a test or a tool finds them there, also a test that
/// runs as the user `nobody`. A
/// run of tests (its words start with `env`) gets an empty [`TEST_TMP`] before it, which
/// every user can write (mode 1777: the profile `container` starts some tests as the user
/// `nobody`, `.config/nextest.toml`). The script empties the folder again after the run and
/// exits with the status of the run.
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
        "rm -rf {TEST_TMP} && mkdir -m 1777 -p {TEST_TMP} && {command}; code=$?; \
         rm -rf {TEST_TMP}; exit $code"
    )
}

/// The subcommand of the words of `cargo`: the first word that is not an option, the value
/// of an option of cargo, or a toolchain (`+nightly`).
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

/// The words `cargo …` of a run of tests (`cargo test`, `cargo nextest run`) with the rules
/// against a check that ran nothing (`docs/build-and-test.md`, "Checks that ran nothing"):
/// `RYN_REQUIRE_ALL=1` in the environment, so that a test that skips fails, and, for
/// `nextest run`, `--no-tests=fail` unless the words name `--no-tests`: nextest then fails
/// a run that ran no test, for example a filter that matches nothing. Other words stay.
pub fn test_run_words(mut words: Vec<String>) -> Vec<String> {
    let rest = words.get(1..).unwrap_or_default();
    let run = words
        .windows(2)
        .position(|p| p[0] == "nextest" && p[1] == "run");
    if run.is_none() && cargo_subcommand(rest) != Some("test") {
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

/// Sends the source tree to the build container with rsync, without `target/` and
/// `.git`, and then the private files that the tree needs ([`sync_private`]). This driver
/// is the remote shell of rsync (`rsh`).
///
/// The build container is a work container of a pool: the trees of other checkouts were
/// there before, and its `target/` is warm. rsync compares the files by their sums and keeps
/// the times of the container (no `-t`): a file that changes gets the time of the sync, so
/// cargo builds it again, also when the time of the file of this checkout is older than the
/// last build (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases").
/// macOS has openrsync (protocol 29), so the sync uses only `-rl`, `--checksum`, `--delete`,
/// `--exclude`, and `-e`.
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
    // The server can cut the connection of rsync: it runs again, up to three times, and
    // sends only what is still missing.
    let mut status = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(10));
        }
        let done = Command::new("rsync")
            // No `-t`: a changed file gets the time of the sync, so that cargo sees it
            // also when its edit is older than the last build of the container. The checksum
            // finds the changed files.
            // `.tools/` of the container holds the tools of the tests (epubcheck): a
            // worktree has none, and the sync must not delete them.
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

/// Sends the private files of the tree to the build container, if the container does not
/// hold the files of that commit (`docs/build-and-test.md`, "The private files"). The files
/// come from the store of this machine: `ryn_test_rules::private::fetch` brings them there
/// first, if they are missing. A machine without access to the private repository cannot
/// run the gate, so the error names the cause.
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

/// The options of `build` and `install`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    /// `--release`: the profile `release`, not `dev`.
    pub release: bool,
    /// `--capture`: only the capture binary of `ryn-ui`, not the app. The captures of loop
    /// C need no link of `readwyn`; the binary of the app in the VM stays as it was.
    pub capture_only: bool,
}

/// Reads the options of `build` (`--release`, `--capture`) or `install` (`--capture`).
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

/// The script of the build container that builds the binaries of `options` and puts them,
/// without their debug information, with their `SHA256SUMS`, into [`STAGE`]. A release build
/// reads the developer knobs (the feature `knobs`), as a debug build does: the captures and the
/// checks in the VM give the app knobs, for example `RYN_LANGUAGE` (`docs/build-and-test.md`,
/// "The developer knobs").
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

/// `sync`, then builds the app (`readwyn` of `ryn-app`) and the capture binary of
/// `ryn-ui` in the build container, or with `--capture` only the capture binary, and copies
/// them, without their debug information (`objcopy --strip-debug`), into [`BIN_DIR`] of the
/// VM (`install`). The captures of loop C (`docs/build-and-test.md`, "The loops of a task")
/// need no link of the app: with `--capture`, the app in the VM stays as it was.
fn build(incus: &Incus, config: &Config, rest: &[String]) -> Result<i32> {
    let options = build_options(rest)?;
    sync(incus, config)?;
    let code = incus.sh(&config.build, None, &build_script(options))?;
    if code != 0 {
        return Ok(code);
    }
    install_under_lease(incus, config, options.capture_only)
}

/// True if the lease tool `dc-lease` is on the PATH. Without it, the commands run without a
/// lease (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases").
pub fn dc_lease_on_path() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join("dc-lease").is_file()))
}

/// The step `install` of `build`. `build` holds only the lease of the work container
/// ([`pools`]): if `dc-lease` is on the PATH, as for `tools/readwyn-linux box`, this driver
/// runs `install` again under the lease of the desktop VM, so the VM waits for no build.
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

/// The copies that one command tries before it fails: a copy fails if its stream did not
/// come whole, or if the unpack or the check of the files in the VM failed. A stream
/// through `nc` ended early in about 4 copies of 10 ("zstd: unexpected end of file").
pub const COPY_ATTEMPTS: u32 = 3;

/// What one copy carries from the build container to the VM ([`CopyRun`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyFiles {
    /// The folder of the build container that holds the entries.
    pub from: String,
    /// The files and folders of `from` that the stream packs.
    pub entries: Vec<String>,
    /// The folder of the VM that gets the entries.
    pub into: String,
    /// The script that the VM runs in `into` after the unpack, for example a check of the
    /// sums of the files. A status other than 0 fails the copy.
    pub after: String,
}

impl CopyFiles {
    /// The binaries of `build`: from [`STAGE`] into [`BIN_DIR`], with a check of their sums.
    pub fn binaries() -> CopyFiles {
        CopyFiles::binaries_of(false)
    }

    /// The binaries of `build`, or with `capture_only` of `build --capture`: only the
    /// capture binary and its sum.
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

/// One copy from the build container to the VM. Its port and the names of its files are
/// its own: a copy of an older run can still run in the container or in the VM (a timeout
/// that kills this driver does not end the commands of `incus exec`), and it must not take
/// or cut the stream of this copy.
pub struct CopyRun {
    pub port: u16,
    /// The start of the names of the files of this copy in `/tmp`: the stream and the pid
    /// file.
    pub tag: String,
    pub files: CopyFiles,
}

impl CopyRun {
    /// The copy `attempt` (from 1) of the driver with the process id `pid`, started at
    /// `seconds` after the epoch. Each attempt has its own port and tag.
    pub fn new(pid: u32, seconds: u64, attempt: u32, files: CopyFiles) -> CopyRun {
        let span = u32::from(COPY_PORTS.1 - COPY_PORTS.0);
        // `span` is 1000, so the offset fits into u16.
        let offset = pid.wrapping_add(attempt.saturating_sub(1)) % span;
        let port = COPY_PORTS.0 + u16::try_from(offset).unwrap_or(0);
        CopyRun {
            port,
            tag: format!("readwyn-copy-{pid}-{seconds}-{attempt}"),
            files,
        }
    }

    /// In the container: ends the server of each older copy (its process group, from its
    /// pid file), then packs the stream of the entries as one file and prints its SHA-256
    /// sum.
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

    /// In the container: serves the stream to each reader, at most 5 times of 3 minutes.
    /// It runs in its own process group, whose id is in its pid file: [`Self::stop_script`]
    /// ends the group. `timeout --foreground` keeps `nc` in that group: a plain `timeout`
    /// makes a group of its own, and the end of the server left `nc` listening.
    pub fn serve_script(&self) -> String {
        format!(
            r#"setsid -w bash -c 'echo $$ >/tmp/{tag}.pid; for _ in 1 2 3 4 5; do timeout --foreground 180 nc -N -l {port} </tmp/{tag}.tar.zst || true; done'"#,
            tag = self.tag,
            port = self.port
        )
    }

    /// In the container, after the copy: ends the server and removes its files.
    pub fn stop_script(&self) -> String {
        format!(
            r#"kill -TERM -- -"$(cat /tmp/{tag}.pid 2>/dev/null)" 2>/dev/null || true
rm -f /tmp/{tag}.pid /tmp/{tag}.tar.zst"#,
            tag = self.tag
        )
    }

    /// In the VM: ends each older reader, reads the stream until its sum is `sum` (at most
    /// 30 reads), then unpacks it into the folder of the files and runs their check.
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

/// Ends the processes of each older copy, from their pid files, and removes their files: a
/// copy whose driver a timeout killed goes on in the container and in the VM. A server is
/// a process group (`setsid`); a reader is one shell. The stream of the older form of the
/// copy (`/tmp/readwyn-binaries.tar.zst`) goes too.
const STOP_OLD_COPIES: &str = r#"for pid_file in /tmp/readwyn-copy-*.pid; do
    [[ -e "$pid_file" ]] || continue
    pid=$(cat "$pid_file" 2>/dev/null || true)
    if [[ "$pid" =~ ^[0-9]+$ ]]; then
        kill -TERM -- "-$pid" 2>/dev/null || kill -TERM "$pid" 2>/dev/null || true
    fi
done
rm -f /tmp/readwyn-copy-* /tmp/readwyn-binaries.tar.zst"#;

/// The SHA-256 sum in the output of `sha256sum`: the first word of 64 hex digits.
pub fn stream_sum(output: &str) -> Option<String> {
    output
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

/// Runs `copy` with the attempts 1, 2, … until it succeeds, at most `attempts` times. Each
/// failed attempt goes to `failed`. The error names the count and the error of the last
/// attempt.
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

/// Copies `files` from the build container `build` into the VM `vm`, over the network of
/// the server, not through this Mac: the container packs one zstd tar stream and serves it
/// with `nc -l`, the VM reads it with `nc` until its SHA-256 sum is the sum of the
/// container, then unpacks it and runs the check of the files. If a copy fails, the
/// driver makes a new copy, at most [`COPY_ATTEMPTS`] times. A stream of some hundred MB
/// through this Mac ended with an i/o timeout of the Incus API. The VM side runs as `user`
/// (root without one).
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

/// One attempt of [`copy_into_vm`].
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
    // The server of the stream ends with the copy, whatever its result.
    let _ = incus.sh(build, None, &run.stop_script());
    let _ = from.wait();
    match into? {
        0 => Ok(()),
        code => Err(format!("the copy into the VM failed ({code})")),
    }
}

/// Copies the binaries of the last `build` from the build container into [`BIN_DIR`] of
/// the VM ([`copy_into_vm`]), and checks their sums there.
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

/// Copies the files (names separated by spaces, with their `SHA256SUMS`) of the folder
/// `stage` of the build container into [`BIN_DIR`] of the VM, and checks their sums there,
/// as `install` does (`strangers image`).
pub fn install_files(incus: &Incus, config: &Config, stage: &str, files: &str) -> Result<i32> {
    let files = CopyFiles {
        from: stage.to_owned(),
        entries: files.split_whitespace().map(str::to_owned).collect(),
        ..CopyFiles::binaries()
    };
    copy_into_vm(incus, &config.build, &config.vm, Some(&config.user), &files).map(|()| 0)
}

/// Runs a command in the desktop session of the VM as a unit `readwyn-run` of the systemd
/// user manager, with the variables of the locale. With `wait`, the unit gets the output
/// of this terminal and the driver waits for its end.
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

/// The script that ends the unit `readwyn-run` of the last run, then runs `words`. A
/// process that outlived the main process of the unit (a restart of the app) stays in the
/// group of the inactive unit, and `stop` leaves it: `kill` ends it. The script waits up
/// to 10 s until the unit is gone, so that `systemd-run` can use the name again.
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

/// The words of `systemd-run` that start `command` as the unit `readwyn-run`.
fn unit_words(locale: Option<&Locale>, wait: bool, command: &[String]) -> Vec<String> {
    let mut words: Vec<String> = [
        "systemd-run",
        "--user",
        "--unit=readwyn-run",
        "--collect",
        "--quiet",
        // "Restart now" starts a new process of the app: the default kill mode would end
        // it with the old one (`docs/platforms/vm-linux.md`, "A restart in a unit").
        "--property=KillMode=process",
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

/// True once the X11 session of the user runs: its login session, its X authority, and
/// GNOME Shell without the failure screen of GNOME. Waits up to `limit`.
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
        if incus.sh_test(&config.vm, None, &script) {
            return true;
        }
        if start.elapsed() > limit {
            return false;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// The screen of the macOS captures, 1600 × 1200, on the first output of the X server.
/// The virtio GPU of the VM has no 1600 × 1200 in its list, so the mode is made with `cvt`
/// and `xrandr --newmode` at each attempt of `capture` if the output does not list it. A
/// mode of `xrandr` lasts until the next session.
pub fn screen_mode(incus: &Incus, config: &Config) -> Result<()> {
    screen_size(incus, config, 1600, 1200)
}

/// The screen of `width` × `height` on the first output of the X server, as `screen_mode`.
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

/// The VNC password of the VM (made by the setup).
pub fn vnc_password(incus: &Incus, vm: &str) -> Result<String> {
    let password = incus.sh_output(vm, None, "cat /etc/readwyn/vnc.txt")?;
    let password = password.trim().to_owned();
    if password.is_empty() {
        return Err("the VM has no VNC password; run setup".into());
    }
    Ok(password)
}

/// `ryn-vnc`, built next to this driver (`tools/readwyn-linux box` builds both).
pub fn vnc_client() -> Result<PathBuf> {
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let client = me.with_file_name("ryn-vnc");
    if client.exists() {
        Ok(client)
    } else {
        Err(format!("no {}; build ryn-vnc", client.display()))
    }
}

/// Runs `ryn-vnc do` with the actions on the screen of the VM. Each word of `box do` is one
/// argument: `do move 961 265 click 1`, not `do "move 961 265"`. The name of the Enter key
/// is `enter`.
fn vnc_do(incus: &Incus, config: &Config, actions: &[String]) -> Result<i32> {
    incus.up(&config.vm, Duration::from_secs(300))?;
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

/// Copies the files of a folder of this Mac into a folder of the VM, as one tar stream.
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
