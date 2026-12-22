//! The host role: runs on the build server. It builds the app that ships, takes a VM of a
//! pool under the lease of `dc-lease`, installs the app and the guest, runs the guest for
//! each journey, and keeps the records in `target/journeys/<run>/<os>/`.
//!
//! - Linux: a work container (`tools/readwyn-linux box cargo`) builds `readwyn`,
//!   `readwyn-cli`, and the programs beside the guest ([`GUEST_PROGRAMS`]: `ryn-journeys`,
//!   and `ryn-server` and `ryn-check` of the other computer) each in its own cargo run, and
//!   stages the content of the deb at the paths of the deb (the `assets` of
//!   `crates/ryn-app/Cargo.toml`). The desktop VM of the pool `readwyn-linux-desktop` gets
//!   that content, and the programs in `/usr/local/bin`. The guest runs as the desktop user
//!   through `incus exec`.
//! - macOS: the VM of the pool `readwyn-macos` builds `tools/make-app --sandbox` itself and
//!   installs it in `/Applications`. The guest runs as a launchd job in the session of the
//!   user, with the Accessibility and Screen Recording permissions of TCC.
//!
//! Each call of `incus`, `orchard`, and the guest has a deadline: no run holds a lease
//! without an end. A machine that fails gives "not run", and the runs before it keep their
//! results.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ryn_api::child::{ChildError, run as run_child};
use ryn_api::command_line::shell_word;
use ryn_incus::Incus;

use crate::guest::{JOURNEY_LIMIT, Verdict};
use crate::journey::{Journey, Result};
use crate::{journey_files, take_option};

/// The pools of the lease tool `dc-lease`. The guide of `dc-lease` is outside this repository
/// (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases").
const LINUX_BUILD_POOL: &str = "readwyn-linux";
const LINUX_DESKTOP_POOL: &str = "readwyn-linux-desktop";
const MACOS_POOL: &str = ryn_land::lease::MACOS_POOL;

/// The tree of the repository in a work container (`tools/linux-driver`, `TREE`).
const WORK_TREE: &str = "/work/readwyn";

/// The user of the desktop session of the Linux VM: the images with a desktop have the
/// user `ubuntu` with auto-login.
const LINUX_USER: &str = "ubuntu";
const LINUX_UID: &str = "1000";

/// The time that a desktop VM has to show its desktop session after its start. On
/// 2026-12-18 a stopped Linux VM answered `incus exec` after 16 s, and its desktop session
/// was ready after 141 s.
const SESSION_LIMIT: Duration = Duration::from_secs(300);

/// The deadline of a build: a cargo run in the work container, or the build in the macOS
/// VM. The first build of ONNX Runtime on macOS takes about 25 minutes.
const BUILD_LIMIT: Duration = Duration::from_secs(3600);

/// The deadline of one call of `incus` or `orchard` that is no build and no guest: a copy,
/// a question, an install.
const CALL_LIMIT: Duration = Duration::from_secs(600);

/// The time that one run of the guest has, above the limit of a journey: the empty home,
/// the copy of the record, and the start of the job.
const GUEST_MARGIN: Duration = Duration::from_secs(300);

/// The folder in the macOS VM whose build state a new tree of a checkout starts from: its
/// `target` folder (a clone) and its `.tools` folder (a link).
const MAC_SHARED: &str = "journeys";

/// The folder of the tree of this checkout in the macOS VM, under the home folder.
fn mac_tree() -> String {
    mac_tree_of(&repo())
}

/// The folder of the tree of the checkout `repo` in the macOS VM: `journeys-tree-` and the
/// name of the checkout folder, as `dc-lease` names the holder. Each checkout has its own
/// tree: in one tree, a send of another checkout changes files without a change of their
/// time, and cargo kept the build of the other checkout (macOS, 2026-12-18).
fn mac_tree_of(repo: &Path) -> String {
    let name: String = repo
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("journeys-tree-{name}")
}

/// The script of the VM that makes the tree `tree`. Its `target` folder starts as an APFS
/// clone of the one of [`MAC_SHARED`] (`cp -c`: no copy of the blocks), so the dependencies
/// do not build again; after that, only the builds of this checkout change it. A shared
/// `target` folder is not enough: cargo keys a crate of the workspace by its path in the
/// workspace, not by the path of the workspace. Its `.tools` folder (the ONNX Runtime
/// build) is a link: no cargo build writes it.
///
/// The files of a new tree start as an APFS clone of the tree of the newest send of another
/// checkout (or of [`MAC_SHARED`]). If the VM has neither, the tree of the macOS check of
/// `tools/land` (`~/readwyn-check/tree`) is the source. The clone leaves out the folders of
/// a build. The sync then removes the files that this tree does not have and sends only
/// the changed files. A send of the whole tree (7,385 files, 286 MB)
/// did not end in 600 s on 2026-12-19. The file `target/.journeys-seeded` marks the clone.
///
/// At each send, the script writes the marker of the tree
/// (`ryn_land::macos::space::TREE_USE`): the time, the computer `host`, and the checkout
/// `checkout`. The cleanup before a build removes a tree whose checkout is gone or whose
/// last send is older than 24 hours (`ryn_land::macos::space`).
fn mac_tree_script(tree: &str, checkout: &Path, host: &str) -> String {
    let skip = ["target", "target.part", ".tools"].join("|");
    format!(
        "mkdir -p ~/{tree} ~/{MAC_SHARED}/.tools\n\
         [ -e ~/{tree}/.tools ] || [ -L ~/{tree}/.tools ] || ln -s ~/{MAC_SHARED}/.tools ~/{tree}/.tools\n\
         if [ ! -e ~/{tree}/target ]; then\n\
         \x20   rm -rf ~/{tree}/target.part\n\
         \x20   if [ -d ~/{MAC_SHARED}/target ]; then cp -c -R ~/{MAC_SHARED}/target ~/{tree}/target.part; else mkdir ~/{tree}/target.part; fi\n\
         \x20   mv ~/{tree}/target.part ~/{tree}/target\n\
         fi\n\
         if [ ! -e ~/{tree}/target/.journeys-seeded ]; then\n\
         \x20   for c in $(ls -dt ~/journeys-tree-*/Cargo.toml ~/{MAC_SHARED}/Cargo.toml 2>/dev/null) ~/readwyn-check/tree/Cargo.toml; do\n\
         \x20       [ -f \"$c\" ] || continue\n\
         \x20       seed=${{c%/Cargo.toml}}\n\
         \x20       [ \"$seed\" = \"$HOME/{tree}\" ] && continue\n\
         \x20       for f in \"$seed\"/* \"$seed\"/.[!.]*; do\n\
         \x20           case \"${{f##*/}}\" in {skip}) continue;; esac\n\
         \x20           [ -e \"$f\" ] && cp -c -R \"$f\" ~/{tree}/\n\
         \x20       done\n\
         \x20       break\n\
         \x20   done\n\
         \x20   touch ~/{tree}/target/.journeys-seeded\n\
         fi\n\
         printf '%s %s %s\\n' \"$(date +%s)\" {host} {checkout} > ~/{tree}/{mark}\n",
        host = shell_word(host),
        checkout = shell_word(&checkout.to_string_lossy()),
        mark = ryn_land::macos::space::TREE_USE,
    )
}

/// The time of a hold of the macOS VM for one run until the guest ends: the start of the VM,
/// the stamp, the e-reader, the job, and the guest. Each call gets what is left
/// (`crate::batch::Deadline`). With the four calls of `CLEANUP_LIMIT` after it, one hold
/// lasts less than 20 minutes (`docs/platforms/vm-macos.md`).
const RUN_WORK_LIMIT: Duration = Duration::from_secs(17 * 60);

/// The deadline of each call after the guest of a run hold: the bootout of the job, the
/// archive of the record, its unpack, and the removal of the e-reader. They run also after
/// `RUN_WORK_LIMIT`, so that no job of the guest and no copy of the e-reader stays.
const CLEANUP_LIMIT: Duration = Duration::from_secs(30);

/// The file of the verdict of a run, which the step under the lease writes for the first
/// step.
const VERDICT_FILE: &str = "verdict.txt";

/// The options of `run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOptions {
    pub system: String,
    pub ids: Vec<String>,
    pub fault: Option<String>,
    pub repeat: u32,
    /// The language of the system and of the app, if not the one of each journey.
    pub language: Option<String>,
    /// The size of the screen of the Linux VM (`1024x768`), if not the size of its snapshot.
    pub screen: Option<String>,
    /// The longest wait for a slot of the Linux desktop VM after the build; without it, the
    /// run waits in the queue until a slot is free.
    pub slot_wait: Option<Duration>,
    /// `--save-home DIR`: after a passing run, the saved home goes to `DIR/<system>/<build>/`
    /// (`crate::home::keep`).
    pub save_home: Option<PathBuf>,
    /// `--homes DIR`: the list of the saved homes, [`crate::home::LIST`] if not given.
    pub homes: Option<PathBuf>,
}

/// Parses `linux|macos [ID...] [--fault NAME] [--repeat N] [--language L] [--screen WxH]
/// [--slot-wait SECONDS] [--save-home DIR] [--homes DIR]`.
pub fn run_options(args: &[String]) -> Result<RunOptions> {
    let mut args = args.to_vec();
    let fault = take_option(&mut args, "--fault")?;
    let language = take_option(&mut args, "--language")?;
    if let Some(language) = &language
        && !ryn_text::languages().contains(&language.as_str())
    {
        return Err(format!(
            "no language {language:?} in locales/: {}",
            ryn_text::languages().join(" ")
        ));
    }
    let repeat = match take_option(&mut args, "--repeat")? {
        Some(n) => n
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| format!("--repeat takes a number above 0, not {n:?}"))?,
        None => 1,
    };
    let screen = take_option(&mut args, "--screen")?;
    if let Some(screen) = &screen
        && screen_size(screen).is_none()
    {
        return Err(format!("--screen takes WIDTHxHEIGHT, not {screen:?}"));
    }
    let slot_wait = match take_option(&mut args, "--slot-wait")? {
        Some(n) => Some(
            n.parse::<u64>()
                .ok()
                .filter(|n| *n > 0)
                .map(Duration::from_secs)
                .ok_or_else(|| format!("--slot-wait takes seconds above 0, not {n:?}"))?,
        ),
        None => None,
    };
    let save_home = take_option(&mut args, "--save-home")?.map(PathBuf::from);
    let homes = take_option(&mut args, "--homes")?.map(PathBuf::from);
    let Some((system, ids)) = args.split_first() else {
        return Err("run needs linux or macos".into());
    };
    if system != "linux" && system != "macos" {
        return Err(format!("run linux or run macos, not {system:?}"));
    }
    if screen.is_some() && system != "linux" {
        return Err("--screen sets the screen of the Linux VM only".into());
    }
    if slot_wait.is_some() && system != "linux" {
        return Err("--slot-wait is the wait for the Linux desktop VM only".into());
    }
    // The macOS VM gets the list of the tree with the tree (`mac_install_script`).
    if homes.is_some() && system != "linux" {
        return Err(format!(
            "--homes is for Linux: macOS reads {}/macos of the tree",
            crate::home::LIST
        ));
    }
    if let Some(option) = ids.iter().find(|a| a.starts_with('-')) {
        return Err(format!("unknown option {option}"));
    }
    Ok(RunOptions {
        system: system.clone(),
        ids: ids.to_vec(),
        fault,
        repeat,
        language,
        screen,
        slot_wait,
        save_home,
        homes,
    })
}

/// The width and the height of `WIDTHxHEIGHT`, each above 0.
fn screen_size(text: &str) -> Option<(u32, u32)> {
    let (width, height) = text.split_once('x')?;
    let width = width.parse::<u32>().ok().filter(|w| *w > 0)?;
    let height = height.parse::<u32>().ok().filter(|h| *h > 0)?;
    Some((width, height))
}

/// The root of the repository.
fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

/// The journey files of `ids`, or every journey file. With a fault, only the journeys that
/// have it.
fn chosen(ids: &[String], fault: Option<&str>) -> Result<Vec<(Journey, PathBuf)>> {
    let mut chosen = Vec::new();
    for path in journey_files()? {
        let journey = Journey::read(&path)?;
        let wanted = ids.is_empty() || ids.contains(&journey.id);
        let has_fault = fault.is_none_or(|f| journey.faults.contains_key(f));
        if wanted && has_fault {
            chosen.push((journey, path));
        }
    }
    for id in ids {
        if !chosen.iter().any(|(j, _)| &j.id == id) {
            return Err(format!("no journey {id:?} (with that fault)"));
        }
    }
    if chosen.is_empty() {
        return Err("no journey to run".into());
    }
    Ok(chosen)
}

/// `run`: the first call builds, then runs itself again under the lease of the VM with
/// `--inside` (the step that needs the VM). An error: the machine is wrong.
pub fn run_command(args: &[String]) -> Result<Verdict> {
    let mut args = args.to_vec();
    let inside = take_option(&mut args, "--inside")?;
    let part = take_option(&mut args, "--part")?;
    let options = run_options(&args)?;
    let journeys = chosen(&options.ids, options.fault.as_deref())?;
    let (journeys, empty) = expand(journeys, &options)?;
    // Each journey on saved homes has an empty list: the run needs no build and no VM.
    if journeys.is_empty() {
        let run = run_folder(&options.system)?;
        let mut tally = Tally::default();
        tally.passed_without_homes(&empty);
        return Ok(tally.finish(&run));
    }
    match (options.system.as_str(), inside) {
        ("linux", None) => {
            let run = run_folder("linux")?;
            let begin = Instant::now();
            // A release build or a package that fails is a fault of the tree, not of the
            // machine: the run fails, and its line names the build.
            if let Err(e) = build_linux(&run) {
                let ids: Vec<&str> = journeys.iter().map(|(j, _)| j.id.as_str()).collect();
                println!("{}", build_failure(&ids, &e, &run));
                return Ok(Verdict::Fail);
            }
            eprintln!("build: {:.0} s", begin.elapsed().as_secs_f64());
            under_lease(DC_LEASE, LINUX_DESKTOP_POOL, &args, &run, options.slot_wait)
        }
        ("linux", Some(run)) => inside_lease(Path::new(&run), |run| {
            linux_vm(&options, &journeys, &empty, run)
        }),
        // One hold of the VM for the build, then one for each run (`crate::batch`).
        ("macos", None) => {
            // A signal ends the batch after the release of the hold (`crate::batch::hold`).
            #[cfg(unix)]
            ryn_land::signals::install();
            let run = run_folder("macos")?;
            crate::batch::batch(&options, &journeys, &empty, &run, &mut |part| {
                crate::batch::hold(MACOS_POOL, &repo(), &args, &run, part)
            })
        }
        ("macos", Some(run)) => {
            let part = crate::batch::Part::parse(part.as_deref().unwrap_or("build"))?;
            crate::batch::inside(Path::new(&run), |run| {
                mac_vm(&options, &journeys, run, &part)
            })
        }
        _ => Err("run linux or run macos".into()),
    }
}

/// The label and the PASS line of a journey on saved homes whose list is empty.
pub type EmptyList = (String, String);

/// The runs of a run: each journey and its file.
pub type Runs = Vec<(Journey, PathBuf)>;

/// The runs of `journeys`: a journey with a `home` section runs once for each saved home of
/// the system (`crate::home::listed`), and the others once. Also the label and the PASS
/// line of each journey on saved homes whose list is empty: it says so, and it is no NOT
/// RUN.
pub fn expand(
    journeys: Vec<(Journey, PathBuf)>,
    options: &RunOptions,
) -> Result<(Runs, Vec<EmptyList>)> {
    let root = options
        .homes
        .clone()
        .unwrap_or_else(|| repo().join(crate::home::LIST));
    let mut runs = Vec::new();
    let mut empty = Vec::new();
    for (journey, path) in journeys {
        let Some(home) = &journey.home else {
            runs.push((journey, path));
            continue;
        };
        let listed = crate::home::listed(&root, &options.system)?;
        if listed.is_empty() {
            empty.push((
                label(&journey, options, 1),
                format!(
                    "PASS {} in 0.0 s: {} ({})",
                    journey.id,
                    crate::home::NO_HOME,
                    root.join(&options.system).display()
                ),
            ));
        }
        for saved in listed {
            let mut one = journey.clone();
            one.home = Some(crate::home::Seed {
                values: home.values.clone(),
                saved: Some(saved),
            });
            runs.push((one, path.clone()));
        }
    }
    Ok((runs, empty))
}

/// The arguments of the saved homes of the guest for one run: `--home` with the folder of
/// the home in the VM (`at`), and `--save-home` with the folder `home` of the record.
fn home_args(
    journey: &Journey,
    at: Option<&str>,
    record: &str,
    options: &RunOptions,
) -> Vec<String> {
    let mut args = Vec::new();
    if let (Some(_), Some(at)) = (journey.saved_home(), at) {
        args.extend(["--home".to_owned(), at.to_owned()]);
    }
    if options.save_home.is_some() {
        args.extend(["--save-home".to_owned(), format!("{record}/home")]);
    }
    args
}

/// Keeps the saved home of a passing run (`crate::home::keep`), if the run saves one, and
/// gives the line of the run with the place of the home.
fn keep_home(
    options: &RunOptions,
    verdict: Verdict,
    local: &Path,
    line: String,
) -> (Verdict, String) {
    let Some(root) = &options.save_home else {
        return (verdict, line);
    };
    if verdict != Verdict::Pass {
        return (verdict, line);
    }
    match crate::home::keep(&local.join("home"), root) {
        Ok(to) => (verdict, format!("{line}; the home is in {}", to.display())),
        Err(e) => (
            Verdict::Fail,
            format!("{line}; the saved home was not kept: {e}"),
        ),
    }
}

/// The FAIL line of a failed release build or package of a Linux run: `build: FAIL <ids> at
/// step "the release build and the package": <error>`, then the other lines of the error,
/// and the line `record: <run>` (the run folder holds [`BUILD_ERROR`]).
fn build_failure(ids: &[&str], error: &str, run: &Path) -> String {
    let mut lines = error.lines();
    let first = lines.next().unwrap_or("no error");
    let mut out = format!(
        "build: FAIL {} at step \"the release build and the package\": {first}",
        ids.join(" ")
    );
    for line in lines {
        out.push_str("\n  ");
        out.push_str(line);
    }
    out.push_str(&format!("\n  record: {}", run.display()));
    out
}

/// The file of the run folder of a Linux run with the whole standard error of the failed
/// step of its build: the error of the FAIL line keeps only its last lines.
pub const BUILD_ERROR: &str = "build-error.log";

/// A new record folder of a run: `target/journeys/<seconds since 1970>-<process id>/<os>/`.
/// The process id keeps apart two runs that start in the same second: each has its own
/// answer file of a hold (`crate::batch`).
fn run_folder(system: &str) -> Result<PathBuf> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let folder = repo()
        .join("target/journeys")
        .join(format!("{seconds}-{}", std::process::id()))
        .join(system);
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder)
}

/// The program of the leases.
const DC_LEASE: &str = "dc-lease";

/// Runs this program again with `args` and `--inside RUN` under the lease of `pool` of the
/// program `dc_lease`, and reads the verdict that it wrote. No verdict: `dc-lease` or the
/// step under the lease failed, and the machine is wrong. With `slot_wait`, the run first
/// takes a slot within that time ([`claim_within`]).
fn under_lease(
    dc_lease: &str,
    pool: &str,
    args: &[String],
    run: &Path,
    slot_wait: Option<Duration>,
) -> Result<Verdict> {
    if let Some(limit) = slot_wait {
        claim_within(dc_lease, pool, limit)?;
    }
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let status = Command::new(dc_lease)
        .args(["run", pool, "--repo"])
        .arg(repo())
        .arg("--")
        .arg(me)
        .arg("run")
        .args(args)
        .arg("--inside")
        .arg(run)
        .status()
        .map_err(|e| format!("dc-lease: {e}"))?;
    if ryn_land::lease::closed_after(status.code(), dc_lease, pool) {
        return Err(closed_note(pool));
    }
    let verdict = std::fs::read_to_string(run.join(VERDICT_FILE))
        .ok()
        .and_then(|text| Verdict::of_summary(&format!("{} ", text.trim())));
    verdict.ok_or_else(|| format!("dc-lease run {pool}: {status}, and the run wrote no verdict"))
}

/// Takes a slot of `pool` for the checkout with `dc-lease claim` within `limit`: the
/// `dc-lease run` that follows keeps that slot. An error: no slot within `limit` (the wait
/// in the queue ends), the owner closed the pool ([`closed_note`]), or the claim failed.
fn claim_within(dc_lease: &str, pool: &str, limit: Duration) -> Result<()> {
    let mut claim = Command::new(dc_lease);
    claim.args(["claim", pool, "--repo"]).arg(repo());
    match run_child(&mut claim, None, limit) {
        Ok(done) if done.status.success() => Ok(()),
        Ok(done) if ryn_land::lease::closed_after(done.status.code(), dc_lease, pool) => {
            Err(closed_note(pool))
        }
        Ok(done) => Err(format!(
            "dc-lease claim {pool}: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr).trim()
        )),
        Err(ChildError::TimedOut(_)) => Err(format!(
            "{} {pool} within {} s (dc-lease status {pool})",
            ryn_land::journey::NO_SLOT,
            limit.as_secs()
        )),
        Err(e) => Err(format!("dc-lease claim {pool}: {e}")),
    }
}

/// The step under the lease: runs `work`, and writes its verdict for [`under_lease`].
fn inside_lease(run: &Path, work: impl FnOnce(&Path) -> Result<Verdict>) -> Result<Verdict> {
    let verdict = work(run).unwrap_or_else(|e| {
        println!("NOT RUN: {e}");
        Verdict::NotRun
    });
    let path = run.join(VERDICT_FILE);
    std::fs::write(&path, format!("{}\n", verdict.word()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(verdict)
}

/// The error of a command whose pool `pool` the owner closed (`ryn_land::lease::closed_after`):
/// the run makes no other claim.
fn closed_note(pool: &str) -> String {
    format!(
        "{}: no claim again (dc-lease status {pool})",
        ryn_land::lease::owner_closed(pool)
    )
}

/// Runs `command` with `input` for at most `limit`, and gives its standard output. An
/// error says `what` failed, with the last lines of its standard error.
fn call(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
    what: &str,
) -> Result<Vec<u8>> {
    call_under(None, command, input, limit, what, None)
}

/// [`call`] of a command under the lease of a pool: `lease` is the program `dc-lease` and the
/// pool (`dc-lease run`, or a wrapper that passes its status through). A close of the pool
/// (`ryn_land::lease::closed_after`) gives [`closed_note`]. With `keep`, a command that
/// fails also writes its whole standard error into that file.
fn call_under(
    lease: Option<(&str, &str)>,
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
    what: &str,
    keep: Option<&Path>,
) -> Result<Vec<u8>> {
    match run_child(command, input, limit) {
        Ok(done) if done.status.success() => Ok(done.stdout),
        Ok(done)
            if lease.is_some_and(|(program, pool)| {
                ryn_land::lease::closed_after(done.status.code(), program, pool)
            }) =>
        {
            let pool = lease.map(|(_, pool)| pool).unwrap_or_default();
            Err(format!("{what}: {}", closed_note(pool)))
        }
        Ok(done) => {
            let stderr = String::from_utf8_lossy(&done.stderr);
            if let Some(file) = keep
                && let Err(e) = std::fs::write(file, format!("{what}: {}\n{stderr}", done.status))
            {
                eprintln!("{}: {e}", file.display());
            }
            let tail: Vec<&str> = stderr.lines().rev().take(20).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            Err(format!("{what}: {}\n{}", done.status, tail.join("\n")))
        }
        Err(ChildError::TimedOut(_)) => Err(format!("{what}: no end in {} s", limit.as_secs())),
        Err(e) => Err(format!("{what}: {e}")),
    }
}

/// The binaries of the app that ships, built in the work container.
const APP_BUILDS: [(&str, &str); 2] = [("ryn-app", "readwyn"), ("ryn-cli-launcher", "readwyn-cli")];

/// The programs that go beside the guest in the VM: the guest, and the programs of the
/// other computer of a journey (`crate::server`). Each package builds in its own cargo
/// run, so that no feature of the runner reaches the app (`docs/journeys.md`, "How to
/// run a journey").
pub const GUEST_PROGRAMS: [(&str, &str); 3] = [
    ("ryn-journeys", "ryn-journeys"),
    ("ryn-headless", "ryn-server"),
    ("ryn-client", "ryn-check"),
];

/// The archive of the content of the deb in the work container.
const LINUX_ROOT: &str = "target/journeys-root.tgz";

/// Builds the release binaries in a work container (`tools/readwyn-linux box cargo`, which
/// sends the tree first), stages the content of the deb there, and copies the archive of
/// that content and the guest into `run/bin` under the lease of the work container. A
/// failed step writes its whole standard error into [`BUILD_ERROR`] of `run`.
fn build_linux(run: &Path) -> Result<()> {
    let repo = repo();
    let keep = run.join(BUILD_ERROR);
    for (package, binary) in APP_BUILDS.iter().chain(&GUEST_PROGRAMS) {
        let mut cargo = Command::new(repo.join("tools/readwyn-linux"));
        cargo.args([
            "box",
            "cargo",
            "build",
            "--release",
            "-p",
            package,
            "--bin",
            binary,
        ]);
        call_under(
            Some((DC_LEASE, LINUX_BUILD_POOL)),
            &mut cargo,
            None,
            BUILD_LIMIT,
            &format!("the build of {binary}"),
            Some(&keep),
        )?;
    }
    let cargo_toml = std::fs::read_to_string(repo.join("crates/ryn-app/Cargo.toml"))
        .map_err(|e| format!("crates/ryn-app/Cargo.toml: {e}"))?;
    let assets = deb_assets(&cargo_toml)?;
    let bin = run.join("bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("{}: {e}", bin.display()))?;
    let mut script = format!(
        "set -e\n\
         incus exec \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD\" -- bash -c {}\n\
         incus file pull \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD{WORK_TREE}/{LINUX_ROOT}\" '{bin}/'\n",
        shell_word(&stage_script(&assets)),
        bin = bin.display()
    );
    for (_, program) in GUEST_PROGRAMS {
        script.push_str(&format!(
            "incus file pull \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD{WORK_TREE}/target/release/{program}\" '{bin}/'\n",
            bin = bin.display()
        ));
    }
    let mut lease = Command::new(DC_LEASE);
    lease
        .args(["run", LINUX_BUILD_POOL, "--repo"])
        .arg(&repo)
        .args(["--", "bash", "-c", &script]);
    call_under(
        Some((DC_LEASE, LINUX_BUILD_POOL)),
        &mut lease,
        None,
        BUILD_LIMIT,
        "the stage of the deb content",
        Some(&keep),
    )?;
    Ok(())
}

/// The `assets` of `[package.metadata.deb]`: source, target, and mode of each file.
pub fn deb_assets(cargo_toml: &str) -> Result<Vec<(String, String, String)>> {
    let start = cargo_toml
        .find("[package.metadata.deb]")
        .ok_or("no [package.metadata.deb]")?;
    let rest = &cargo_toml[start..];
    let list = rest.find("assets = [").ok_or("no assets of the deb")?;
    let mut assets = Vec::new();
    for line in rest[list..].lines().skip(1) {
        let line = line.trim();
        if line == "]" {
            return Ok(assets);
        }
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
        let [source, target, mode] = parts.as_slice() else {
            return Err(format!("an asset of the deb that is no triple: {line}"));
        };
        assets.push((
            (*source).to_owned(),
            (*target).to_owned(),
            (*mode).to_owned(),
        ));
    }
    Err("the assets of the deb have no end".into())
}

/// The script of the work container that stages the files of the deb as
/// `tools/make-linux-packages` does, and packs them at their paths in [`LINUX_ROOT`].
/// espeak-ng is the build of the container (`espeak-build container`), not the build of
/// `zig cc`.
pub fn stage_script(assets: &[(String, String, String)]) -> String {
    let mut script = format!(
        "set -e\n\
         export PATH=/root/.cargo/bin:$PATH\n\
         cd {WORK_TREE}\n\
         sysroot=.tools/linux-sysroot/x86_64\n\
         [ -f $sysroot/onnxruntime/libonnxruntime.so ] || cargo run -q --release -p ryn-fetch-linux-sysroot -- --root .tools/linux-sysroot x86_64 >&2\n\
         [ -x .tools/espeak/out/container/espeak-ng ] || cargo run -q --release -p espeak-build -- container {WORK_TREE}/.tools >&2\n\
         stage=target/linux-packages\n\
         mkdir -p $stage/onnxruntime $stage/espeak-ng $stage/app\n\
         cp $sysroot/onnxruntime/libonnxruntime.so $sysroot/onnxruntime/LICENSE $sysroot/onnxruntime/ThirdPartyNotices.txt $stage/onnxruntime/\n\
         cp .tools/espeak/out/container/espeak-ng .tools/espeak/out/COPYING .tools/espeak/out/SOURCE.txt $stage/espeak-ng/\n\
         for file in com.readwyn.Readwyn.desktop com.readwyn.Readwyn.metainfo.xml; do\n\
         \x20   cargo run -q --release -p ryn-language-declarations -- linux linux/app/$file $stage/app/$file >&2\n\
         done\n\
         root=target/journeys-root\n\
         rm -rf $root\n"
    );
    for (source, target, mode) in assets {
        // cargo-deb reads `target/release/` in the target folder of the workspace, and
        // the other sources from the folder of the package.
        let source = if source.starts_with("target/release/") {
            source.clone()
        } else {
            normalize(&format!("crates/ryn-app/{source}"))
        };
        let target = if target.ends_with('/') {
            let name = source.rsplit('/').next().unwrap_or_default();
            format!("{target}{name}")
        } else {
            target.clone()
        };
        script.push_str(&format!(
            "install -D -m {mode} {} $root/{}\n",
            shell_word(&source),
            shell_word(&target)
        ));
    }
    script.push_str(&format!("tar -C $root -czf {LINUX_ROOT} .\n"));
    script
}

/// A relative path without its `..` parts.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// The environment of the desktop session of the Linux VM.
fn session_env() -> Vec<String> {
    let run = format!("/run/user/{LINUX_UID}");
    vec![
        format!("HOME=/home/{LINUX_USER}"),
        format!("XDG_RUNTIME_DIR={run}"),
        format!("DBUS_SESSION_BUS_ADDRESS=unix:path={run}/bus"),
        "DISPLAY=:0".to_owned(),
        format!("XAUTHORITY={run}/gdm/Xauthority"),
        "PATH=/usr/local/bin:/usr/bin:/bin".to_owned(),
    ]
}

/// The new sessions of `gdm3` that a Linux run tries while the screen is black.
const SESSION_RESTARTS: u32 = 3;

/// The time that a desktop session has to draw something on the screen.
const DRAW_LIMIT: Duration = Duration::from_secs(60);

/// Waits for the desktop session of the user in the VM `name`, for at most
/// [`SESSION_LIMIT`]: its login, its X authority, and a GNOME Shell other than `old`.
/// Returns the process ID of that GNOME Shell.
fn wait_session(incus: &Incus, name: &str, vm: &str, old: Option<&str>) -> Result<String> {
    let ready = format!(
        "loginctl list-sessions --no-legend | grep -q ' {LINUX_USER} ' && test -f /run/user/{LINUX_UID}/gdm/Xauthority && pgrep -u {LINUX_UID} -x gnome-shell"
    );
    crate::wait::until(SESSION_LIMIT, Duration::from_secs(2), || {
        let shell = incus_call(incus, &["exec", name, "--", "bash", "-c", &ready])
            .map(|out| String::from_utf8_lossy(&out).trim().to_owned())
            .map_err(|_| format!("the VM {vm} shows no desktop session"))?;
        if shell.is_empty() || old == Some(shell.as_str()) {
            return Err(format!("the VM {vm} shows no new desktop session"));
        }
        Ok(shell)
    })
}

/// Makes sure that the screen of the session in the VM `name` draws something
/// (`ryn-journeys screen`). After the start of a VM, a session of GNOME can stay black
/// (`docs/platforms/vm-linux.md`, "Black captures of the desktop VM"), and a new session of
/// `gdm3` draws. `shell` is the GNOME Shell of the session. A screen that stays black after
/// [`SESSION_RESTARTS`] new sessions is a wrong machine: the run does not run.
fn wake(incus: &Incus, name: &str, vm: &str, mut shell: String) -> Result<()> {
    let mut check: Vec<String> = vec![
        "exec".into(),
        name.into(),
        "--user".into(),
        LINUX_UID.into(),
    ];
    for setting in session_env() {
        check.extend(["--env".into(), setting]);
    }
    check.extend(["--".into(), "ryn-journeys".into(), "screen".into()]);
    let check: Vec<&str> = check.iter().map(String::as_str).collect();
    let mut restarts = 0;
    loop {
        let drawn = crate::wait::until(DRAW_LIMIT, Duration::from_secs(2), || {
            incus_call(incus, &check).map(|_| ())
        });
        let Err(reason) = drawn else {
            return Ok(());
        };
        if restarts == SESSION_RESTARTS {
            return Err(format!(
                "{vm}: {reason}, also after {SESSION_RESTARTS} new sessions of gdm3"
            ));
        }
        restarts += 1;
        eprintln!("{vm}: {reason}: a new session of gdm3");
        incus_call(incus, &["exec", name, "--", "systemctl", "restart", "gdm3"])?;
        shell = wait_session(incus, name, vm, Some(&shell))?;
    }
}

/// `incus ARGS` with the deadline of a call.
fn incus_call(incus: &Incus, args: &[&str]) -> Result<Vec<u8>> {
    let what = format!(
        "incus {}",
        args.iter().take(3).copied().collect::<Vec<_>>().join(" ")
    );
    call(&mut incus.command(args), None, CALL_LIMIT, &what)
}

/// The arguments of the guest for one run.
fn guest_args(file: &str, record: &str, options: &RunOptions) -> Vec<String> {
    let mut args = vec![
        "guest".to_owned(),
        file.to_owned(),
        "--record".to_owned(),
        record.to_owned(),
    ];
    if let Some(fault) = &options.fault {
        args.extend(["--fault".to_owned(), fault.clone()]);
    }
    if let Some(language) = &options.language {
        args.extend(["--language".to_owned(), language.clone()]);
    }
    args
}

/// The folder in the Linux VM of the saved homes of the runs.
const LINUX_HOMES: &str = "/tmp/journeys-home";

/// Puts the saved home of a run of `journey` into the Linux VM `name`, and gives its folder
/// there; `None` for a journey that does not start on a saved home.
fn push_home(incus: &Incus, name: &str, journey: &Journey) -> Result<Option<String>> {
    let Some(saved) = journey.saved_home() else {
        return Ok(None);
    };
    let args = linux_user_exec(
        name,
        &format!("rm -rf {LINUX_HOMES} && mkdir -p {LINUX_HOMES}"),
    );
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    incus_call(incus, &refs)?;
    let from = saved.folder.display().to_string();
    incus_call(
        incus,
        &[
            "file",
            "push",
            "-r",
            "--uid",
            LINUX_UID,
            "--gid",
            LINUX_UID,
            &from,
            &format!("{name}{LINUX_HOMES}/"),
        ],
    )?;
    let folder = saved
        .folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Some(format!("{LINUX_HOMES}/{folder}")))
}

/// Takes the e-reader of a run of `journey` away after the run, whatever its result, in at
/// most `limit` (`crate::device::unstage`). The verdict of the run stays: a removal that
/// fails is a line of the output, and the stage of the next run removes the copy again.
fn unstage(journey: &Journey, system: &str, vm: &str, limit: Duration) {
    if journey.device.is_some()
        && let Err(e) = crate::device::unstage(system, vm, limit)
    {
        eprintln!("{}: {e}", journey.id);
    }
}

/// Starts the desktop VM `vm` (incus name `name`) if it does not run, and waits for its
/// desktop session. Returns the process ID of its GNOME Shell.
fn start_vm(incus: &Incus, name: &str, vm: &str) -> Result<String> {
    let list = incus_call(incus, &["list", name, "--format", "json"])?;
    let list: serde_json::Value =
        serde_json::from_slice(&list).map_err(|e| format!("incus list: {e}"))?;
    let running = ryn_incus::find(&list, vm).is_some_and(|i| i["status"] == "Running");
    if !running {
        // The VM can be on its way up after the reset of the lease: a start then says that
        // it already runs.
        match incus_call(incus, &["start", name]) {
            Err(e) if !e.contains("already running") => return Err(e),
            _ => {}
        }
    }
    wait_session(incus, name, vm, None)
}

/// The step of a Linux run under the lease of the desktop VM: start the VM, install, and
/// run the guest for each journey and each repeat.
fn linux_vm(
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    empty: &[(String, String)],
    run: &Path,
) -> Result<Verdict> {
    let vm = std::env::var("READWYN_LINUX_BOX")
        .map_err(|_| "no READWYN_LINUX_BOX: run under dc-lease")?;
    let incus = Incus::new()?;
    let name = incus.name(&vm);
    let begin = Instant::now();
    // The words `VM_START` mark a VM that did not start: the journey step of `tools/land`
    // reads them as a reason of the machine (`ryn_land::journey::MACHINE_REASONS`).
    let not_started = |e: String| format!("{}: {e}", ryn_land::journey::VM_START);
    let shell = start_vm(&incus, &name, &vm).map_err(not_started)?;
    eprintln!("VM start: {:.0} s", begin.elapsed().as_secs_f64());
    let begin = Instant::now();
    install_linux(&incus, &name, run)?;
    wake(&incus, &name, &vm, shell).map_err(not_started)?;
    let old_screen = match &options.screen {
        Some(size) => Some(set_screen(&incus, &name, size)?),
        None => None,
    };
    let guest_folder = format!("/home/{LINUX_USER}/journeys");
    incus_call(
        &incus,
        &[
            "exec",
            &name,
            "--user",
            LINUX_UID,
            "--",
            "mkdir",
            "-p",
            &guest_folder,
        ],
    )?;
    for (journey, path) in journeys {
        let from = path.display().to_string();
        let target = format!("{name}{guest_folder}/{}.json", journey.id);
        incus_call(
            &incus,
            &[
                "file", "push", "--uid", LINUX_UID, "--gid", LINUX_UID, &from, &target,
            ],
        )?;
    }
    eprintln!("install: {:.0} s", begin.elapsed().as_secs_f64());
    let mut tally = Tally::default();
    tally.passed_without_homes(empty);
    'rounds: for round in 1..=options.repeat {
        for (journey, _) in journeys {
            let label = label(journey, options, round);
            let local = run.join(&label);
            // A journey without a `device` starts without an e-reader.
            let staged = match &journey.device {
                Some(device) => {
                    crate::device::stage("linux", &vm, device, crate::device::STAGE_LIMIT)
                }
                None => crate::device::unstage("linux", &vm, crate::device::STAGE_LIMIT),
            };
            if let Err(e) = staged {
                unstage(journey, "linux", &vm, crate::device::STAGE_LIMIT);
                tally.add(
                    &label,
                    Verdict::NotRun,
                    &crate::batch::not_run_summary(&journey.id, &e),
                    &local,
                );
                continue;
            }
            let record = format!("/tmp/journeys/{label}");
            let file = format!("{guest_folder}/{}.json", journey.id);
            let at = match push_home(&incus, &name, journey) {
                Ok(at) => at,
                Err(e) => {
                    unstage(journey, "linux", &vm, crate::device::STAGE_LIMIT);
                    tally.add(
                        &label,
                        Verdict::NotRun,
                        &crate::batch::not_run_summary(&journey.id, &e),
                        &local,
                    );
                    continue;
                }
            };
            let mut guest = guest_args(&file, &record, options);
            guest.extend(home_args(journey, at.as_deref(), &record, options));
            let guest: Vec<String> = guest.iter().map(|a| shell_word(a)).collect();
            let args = linux_user_exec(
                &name,
                &format!("rm -rf {record}; exec ryn-journeys {}", guest.join(" ")),
            );
            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            let limit = JOURNEY_LIMIT + GUEST_MARGIN;
            let (verdict, line, hung) = match run_child(&mut incus.command(&refs), None, limit) {
                Ok(done) => {
                    let line = String::from_utf8_lossy(&done.stdout).trim().to_owned();
                    let line = line.lines().last().unwrap_or_default().to_owned();
                    let verdict = Verdict::of_summary(&line).unwrap_or_else(|| {
                        Verdict::of_exit_status(done.status.code().unwrap_or(-1))
                    });
                    let _ = std::fs::create_dir_all(&local);
                    let _ = std::fs::write(local.join("guest.err"), &done.stderr);
                    (verdict, line, false)
                }
                Err(ChildError::TimedOut(_)) => (
                    Verdict::NotRun,
                    crate::batch::not_run_summary(
                        &journey.id,
                        &format!("the guest gave no answer in {} s", limit.as_secs()),
                    ),
                    true,
                ),
                Err(e) => (
                    Verdict::NotRun,
                    crate::batch::not_run_summary(&journey.id, &format!("incus: {e}")),
                    false,
                ),
            };
            let (verdict, line) = if options.fault.is_some() && !hung {
                let args = linux_user_exec(&name, "exec ryn-journeys leftovers");
                let refs: Vec<&str> = args.iter().map(String::as_str).collect();
                let check =
                    incus_call(&incus, &refs).map(|out| String::from_utf8_lossy(&out).into_owned());
                after_leftovers(verdict, line, &journey.id, check)
            } else {
                (verdict, line)
            };
            let source = format!("{name}{record}");
            let pulled = if verdict == Verdict::Pass && options.save_home.is_none() {
                std::fs::create_dir_all(&local)
                    .map_err(|e| format!("{}: {e}", local.display()))
                    .and_then(|()| {
                        incus_call(
                            &incus,
                            &[
                                "file",
                                "pull",
                                &format!("{source}/steps.md"),
                                &local.display().to_string(),
                            ],
                        )
                    })
            } else {
                incus_call(
                    &incus,
                    &["file", "pull", "-r", &source, &run.display().to_string()],
                )
            };
            let line = match pulled {
                Ok(_) => line,
                Err(e) => format!("{line} (no record: {e})"),
            };
            let (verdict, line) = keep_home(options, verdict, &local, line);
            tally.add(&label, verdict, &line, &local);
            unstage(journey, "linux", &vm, crate::device::STAGE_LIMIT);
            if hung {
                // The guest or the VM hangs: the other runs would hang too. The processes
                // of the guest and of the app in this VM end.
                let _ = incus_call(
                    &incus,
                    &[
                        "exec",
                        &name,
                        "--",
                        "pkill",
                        "-KILL",
                        "-u",
                        LINUX_UID,
                        "-x",
                        "ryn-journeys",
                    ],
                );
                let _ = incus_call(
                    &incus,
                    &[
                        "exec", &name, "--", "pkill", "-KILL", "-u", LINUX_UID, "-x", "readwyn",
                    ],
                );
                break 'rounds;
            }
        }
    }
    if let Some(old) = old_screen
        && let Err(e) = set_screen(&incus, &name, &old)
    {
        eprintln!("{vm}: the screen keeps {:?}: {e}", options.screen);
    }
    Ok(tally.finish(run))
}

/// Sets the size of the screen of the session in the VM `name` to `size` (`1024x768`, a
/// mode of `xrandr`), and gives the size before. The app takes its window from the screen
/// at its start (`crates/ryn-ui/src/lib.rs`, `window_size`), so a smaller screen gives a
/// narrower window.
fn set_screen(incus: &Incus, name: &str, size: &str) -> Result<String> {
    let args = linux_user_exec(name, &screen_script(size));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = incus_call(incus, &refs)?;
    let old = String::from_utf8_lossy(&out).trim().to_owned();
    if screen_size(&old).is_none() {
        return Err(format!("xrandr gave no size before, but {old:?}"));
    }
    eprintln!("screen: {old} became {size}");
    Ok(old)
}

/// The script of [`set_screen`]: prints the size of the screen, sets `size`, and fails if
/// the screen did not take it.
fn screen_script(size: &str) -> String {
    let size = shell_word(size);
    let current = r"xrandr --current | sed -n 's/.* current \([0-9]*\) x \([0-9]*\),.*/\1x\2/p'";
    format!(
        "set -e\nold=$({current})\nxrandr -s {size}\n[ \"$({current})\" = {size} ]\necho \"$old\"\n"
    )
}

/// The arguments of `incus` that run `script` with `bash` in the VM `name` as the desktop
/// user, in the environment of the session.
fn linux_user_exec(name: &str, script: &str) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "exec".into(),
        name.into(),
        "--user".into(),
        LINUX_UID.into(),
        "--group".into(),
        LINUX_UID.into(),
        "--cwd".into(),
        format!("/home/{LINUX_USER}"),
    ];
    for setting in session_env() {
        args.push("--env".into());
        args.push(setting);
    }
    args.extend(["--".into(), "bash".into(), "-c".into(), script.into()]);
    args
}

/// The verdict and the line of a run with a fault after `ryn-journeys leftovers` in the
/// VM (`check`: its output, or the error of the call). A run that left state that the
/// check could not remove, or a check that failed, is `NOT RUN`: the next run would start
/// on a wrong machine. State that the check removed stays in the line. A `NOT RUN` line
/// of the journey `id` has the form of `crate::batch::not_run_summary`.
pub fn after_leftovers(
    verdict: Verdict,
    line: String,
    id: &str,
    check: Result<String>,
) -> (Verdict, String) {
    let not_run = |why: String| (Verdict::NotRun, crate::batch::not_run_summary(id, &why));
    let answer = match check {
        Ok(out) => out.lines().last().unwrap_or_default().trim().to_owned(),
        Err(e) => {
            return not_run(format!(
                "the check of the leftovers failed: {e}; the run: {line}"
            ));
        }
    };
    if answer == "clean" {
        (verdict, line)
    } else if let Some(removed) = answer.strip_prefix("removed: ") {
        (
            verdict,
            format!("{line} (the check of the leftovers removed: {removed})"),
        )
    } else if let Some(left) = answer.strip_prefix("left: ") {
        not_run(format!("the run left in the VM: {left}; the run: {line}"))
    } else {
        not_run(format!(
            "the check of the leftovers gave {answer:?}; the run: {line}"
        ))
    }
}

/// Installs the content of the deb at its paths and the guest in the VM, as root, and
/// gives the system the menu entry, the MIME type, the icons, and the udev rule, as the
/// scripts of the package do.
fn install_linux(incus: &Incus, name: &str, run: &Path) -> Result<()> {
    let bin = run.join("bin");
    let root = bin.join("journeys-root.tgz").display().to_string();
    incus_call(
        incus,
        &[
            "file",
            "push",
            &root,
            &format!("{name}/tmp/journeys-root.tgz"),
        ],
    )?;
    for (_, program) in GUEST_PROGRAMS {
        let from = bin.join(program).display().to_string();
        incus_call(
            incus,
            &[
                "file",
                "push",
                "--mode",
                "0755",
                &from,
                &format!("{name}/usr/local/bin/{program}"),
            ],
        )?;
    }
    let script = format!(
        "set -e\n\
        {}\
        tar -xzf /tmp/journeys-root.tgz -C / --no-same-owner\n\
        rm -f /tmp/journeys-root.tgz\n\
        if command -v update-mime-database >/dev/null; then update-mime-database /usr/share/mime; fi\n\
        if command -v update-desktop-database >/dev/null; then update-desktop-database -q /usr/share/applications; fi\n\
        if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q -f /usr/share/icons/hicolor; fi\n\
        if command -v udevadm >/dev/null; then udevadm control --reload-rules; fi\n",
        crate::vm::mark_script()
    );
    incus_call(incus, &["exec", name, "--", "bash", "-c", &script])?;
    Ok(())
}

/// The name of the record of one run: `<id>[-<build>][-<fault>][-<language>][-<screen>]-<round>`,
/// with the build of the saved home of a journey on saved homes.
pub fn label(journey: &Journey, options: &RunOptions, round: u32) -> String {
    let fault = options
        .fault
        .as_ref()
        .map(|f| format!("-{f}"))
        .unwrap_or_default();
    let language = options
        .language
        .as_ref()
        .map(|l| format!("-{l}"))
        .unwrap_or_default();
    let screen = options
        .screen
        .as_ref()
        .map(|s| format!("-{s}"))
        .unwrap_or_default();
    format!("{}{fault}{language}{screen}-{round}", journey.run_id())
}

/// The results of the runs of a run.
#[derive(Default)]
pub struct Tally {
    passed: u32,
    failed: Vec<String>,
    not_run: Vec<String>,
    /// A guest wrote no outcome: the machine is wrong, and the batch ends.
    hung: bool,
}

impl Tally {
    pub fn add(&mut self, label: &str, verdict: Verdict, line: &str, record: &Path) {
        println!("{}", Tally::shown(label, line));
        self.count(label, verdict);
        if verdict != Verdict::Pass {
            println!("  record: {}", record.display());
        }
    }

    /// The line that `add` prints: the label and the last line of `line`.
    pub fn shown(label: &str, line: &str) -> String {
        let last = line.lines().last().unwrap_or("no answer of the guest");
        format!("{label}: {last}")
    }

    /// Adds the PASS line of each journey on saved homes whose list is empty
    /// ([`expand`]).
    pub fn passed_without_homes(&mut self, empty: &[(String, String)]) {
        for (label, line) in empty {
            println!("{}", Tally::shown(label, line));
            self.count(label, Verdict::Pass);
        }
    }

    /// Counts a run whose line another step printed.
    pub fn count(&mut self, label: &str, verdict: Verdict) {
        match verdict {
            Verdict::Pass => self.passed += 1,
            Verdict::Fail => self.failed.push(label.to_owned()),
            Verdict::NotRun => self.not_run.push(label.to_owned()),
        }
    }

    /// The summary line, and the verdict of the run: a failure if a run failed, else "not
    /// run" if a run did not run.
    pub fn finish(&self, run: &Path) -> Verdict {
        let total = self.passed as usize + self.failed.len() + self.not_run.len();
        println!(
            "{total} runs: {} PASS, {} FAIL, {} NOT RUN; records in {}",
            self.passed,
            self.failed.len(),
            self.not_run.len(),
            run.display()
        );
        self.verdict()
    }

    /// The verdict of the runs: a failure if a run failed, else "not run" if a run did not
    /// run.
    fn verdict(&self) -> Verdict {
        if !self.failed.is_empty() {
            Verdict::Fail
        } else if !self.not_run.is_empty() {
            Verdict::NotRun
        } else {
            Verdict::Pass
        }
    }
}

/// `orchard ssh vm VM SCRIPT`, with `input` on its standard input, for at most `limit`.
fn mac_shell_for(vm: &str, script: &str, input: Option<&[u8]>, limit: Duration) -> Result<Vec<u8>> {
    let mut command = Command::new("orchard");
    command.args(["ssh", "vm", vm, script]);
    call(
        &mut command,
        input,
        limit,
        &format!("orchard ssh vm {vm} ({})", first_line(script)),
    )
}

/// `orchard ssh vm VM SCRIPT` with the deadline of a call.
fn mac_shell(vm: &str, script: &str, input: Option<&[u8]>) -> Result<Vec<u8>> {
    mac_shell_for(vm, script, input, CALL_LIMIT)
}

fn first_line(script: &str) -> &str {
    script
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default()
}

/// The files of the tree that a build needs: the tracked files and the new files that git
/// does not ignore, with the hash of their content.
fn tree_sums(scratch: &Path) -> Result<Vec<(String, String)>> {
    let repo = repo();
    let mut list = Command::new("git");
    list.arg("-C").arg(&repo).args([
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ]);
    let list = call(&mut list, None, CALL_LIMIT, "git ls-files")?;
    let paths: Vec<String> = list
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| repo.join(p).is_file())
        .collect();
    let text: String = paths.iter().map(|p| format!("{p}\n")).collect();
    let _ = scratch;
    let mut hash = Command::new("git");
    hash.arg("-C")
        .arg(&repo)
        .args(["hash-object", "--no-filters", "--stdin-paths"]);
    let out = call(
        &mut hash,
        Some(text.as_bytes()),
        CALL_LIMIT,
        "git hash-object",
    )?;
    let sums: Vec<String> = String::from_utf8_lossy(&out)
        .lines()
        .map(str::to_owned)
        .collect();
    if sums.len() != paths.len() {
        return Err("git hash-object gave another number of hashes".into());
    }
    Ok(sums.into_iter().zip(paths).collect())
}

/// Sends the files of the tree that differ in the tree of this checkout in the macOS VM
/// ([`mac_tree`]). The VM hashes its own files: a hash of the last send is wrong if a send
/// stopped half way.
fn mac_sync(vm: &str, scratch: &Path) -> Result<()> {
    let tree = mac_tree();
    let host = ryn_land::macos::space::host_name();
    mac_shell(vm, &mac_tree_script(&tree, &repo(), &host), None)?;
    let sums = tree_sums(scratch)?;
    // The removal comes before the hashes and the send. On the volume of the VM, which does
    // not tell the case of a letter, a rename of `Foo.rs` to `foo.rs` with the same content
    // sends nothing; a later removal of the listed `Foo.rs` would remove the only copy.
    mac_prune(vm, &tree, &sums)?;
    let paths: String = sums.iter().map(|(_, p)| format!("{p}\n")).collect();
    let old = mac_shell(vm, &mac_sums_script(&tree), Some(paths.as_bytes()))?;
    let old: std::collections::BTreeSet<String> = String::from_utf8_lossy(&old)
        .lines()
        .map(str::to_owned)
        .collect();
    let lines: Vec<String> = sums.iter().map(|(h, p)| format!("{h} {p}")).collect();
    let changed: Vec<&str> = sums
        .iter()
        .zip(&lines)
        .filter(|(_, line)| !old.contains(*line))
        .map(|((_, p), _)| p.as_str())
        .collect();
    let gone = gone_paths(&old, &sums);
    eprintln!(
        "sync: {} of {} files changed, {} gone",
        changed.len(),
        sums.len(),
        gone.len()
    );
    if !gone.is_empty() {
        let list: Vec<u8> = gone.iter().flat_map(|p| p.bytes().chain([0])).collect();
        mac_shell(
            vm,
            &format!("cd ~/{tree} && xargs -0 rm -f --"),
            Some(&list),
        )?;
    }
    if !changed.is_empty() {
        let list: Vec<u8> = changed.iter().flat_map(|p| p.bytes().chain([0])).collect();
        let mut tar = Command::new("tar");
        tar.arg("-C")
            .arg(repo())
            .args(["-czf", "-", "--null", "-T", "-"]);
        let archive = call(
            &mut tar,
            Some(&list),
            CALL_LIMIT,
            "tar of the changed files",
        )?;
        mac_shell(vm, &mac_untar_script(&tree), Some(&archive))?;
    }
    Ok(())
}

/// The paths of the last send (`old`, lines of `hash path`) that this tree does not have.
/// The tree of another session can have a file that this tree has not, for example a new
/// crate: with it, the workspace of `crates/*` did not build. The VM removes each path in
/// `~/journeys`, so a path that is empty, starts with `/`, or has a `..` part is left out: a
/// broken line of the file of sums never removes a file outside the tree.
fn gone_paths(old: &std::collections::BTreeSet<String>, sums: &[(String, String)]) -> Vec<String> {
    let here: std::collections::BTreeSet<&str> = sums.iter().map(|(_, p)| p.as_str()).collect();
    old.iter()
        .filter_map(|line| line.split_once(' ').map(|(_, path)| path))
        .filter(|path| in_the_tree(path) && !here.contains(path))
        .map(str::to_owned)
        .collect()
}

/// True if `path` names a file inside the tree: not empty, not from `/`, and no `..` part.
fn in_the_tree(path: &str) -> bool {
    !path.is_empty() && !path.starts_with('/') && !path.split('/').any(|part| part == "..")
}

/// The script of the VM that reads paths, one on each line, and writes `HASH PATH` for each
/// path that is a file of the tree `tree`, in the form of `tree_sums`.
fn mac_sums_script(tree: &str) -> String {
    format!(
        "mkdir -p ~/{tree} && cd ~/{tree} || exit 1\n\
         list=$(mktemp)\n\
         while IFS= read -r p; do [ -f \"$p\" ] && printf '%s\\n' \"$p\"; done > \"$list\"\n\
         git hash-object --no-filters --stdin-paths < \"$list\" | paste -d ' ' - \"$list\"\n\
         rm -f \"$list\" .journeys-sums\n"
    )
}

/// The script that unpacks the changed files in the tree `tree` of the macOS VM. Each file
/// gets the time of the unpack (`-m`), not its time here: a file older than the last build
/// of the tree would leave that build in place (2026-12-18: `ryn-cli` did not find a
/// constant of the new `ryn-knobs`).
fn mac_untar_script(tree: &str) -> String {
    format!("mkdir -p ~/{tree} && tar xzmf - -C ~/{tree}")
}

/// Removes each file of the tree `tree` in the macOS VM that the tree of this checkout does
/// not have: a file of an earlier send (a file that this commit deleted or never had) must
/// not reach the build of this tree. The paths that git ignores stay: the build folder
/// `target`, `.tools`, and the other outputs of a build.
fn mac_prune(vm: &str, tree: &str, sums: &[(String, String)]) -> Result<()> {
    let listed = mac_shell(vm, &mac_files_script(tree), None)?;
    let stale = stale_files(&repo(), &listed, sums)?;
    if !stale.is_empty() {
        eprintln!(
            "sync: {} files that the tree does not have removed",
            stale.len()
        );
        let list: Vec<u8> = stale.iter().flat_map(|p| p.bytes().chain([0])).collect();
        mac_shell(vm, &mac_remove_script(tree), Some(&list))?;
    }
    Ok(())
}

/// The script of the VM that lists the files of the tree `tree`, each path after `./` and
/// before a NUL, without the large folders that git ignores (`target`, `.tools`).
fn mac_files_script(tree: &str) -> String {
    format!(
        "cd ~/{tree} 2>/dev/null || exit 0\n\
         find . \\( -path ./target -o -path ./.tools \\) -prune -o -type f -print0\n"
    )
}

/// The script of the VM that removes the files of the tree `tree` whose paths it reads, each
/// before a NUL.
fn mac_remove_script(tree: &str) -> String {
    format!("cd ~/{tree} && xargs -0 rm -f --")
}

/// The files of the list of the VM (`mac_files_script`) that are not in the tree of the
/// hashes `sums` and that git does not ignore in the repository `repo`.
fn stale_files(repo: &Path, listed: &[u8], sums: &[(String, String)]) -> Result<Vec<String>> {
    let tree: std::collections::BTreeSet<&str> = sums.iter().map(|(_, p)| p.as_str()).collect();
    let extra: Vec<String> = listed
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let p = String::from_utf8_lossy(p);
            p.strip_prefix("./").unwrap_or(&p).to_owned()
        })
        .filter(|p| !tree.contains(p.as_str()))
        .collect();
    if extra.is_empty() {
        return Ok(extra);
    }
    let list: Vec<u8> = extra.iter().flat_map(|p| p.bytes().chain([0])).collect();
    // `git check-ignore` ends with 1 if it ignores no path of the list.
    let mut check = Command::new("sh");
    check
        .args([
            "-c",
            "git -C \"$1\" check-ignore -z --no-index --stdin; [ $? -le 1 ]",
            "sh",
        ])
        .arg(repo);
    let ignored = call(&mut check, Some(&list), CALL_LIMIT, "git check-ignore")?;
    let ignored: std::collections::BTreeSet<&[u8]> = ignored.split(|b| *b == 0).collect();
    Ok(extra
        .into_iter()
        .filter(|p| !ignored.contains(p.as_bytes()))
        .collect())
}

/// The path of `PATH` for a build in the macOS VM: cargo, Homebrew, and the tools of the
/// first ONNX Runtime build (CMake and a Python of 3.10 or later; `docs/journeys.md`,
/// "Settled facts").
const MAC_PATH: &str =
    "$HOME/journeys-venv/bin:$HOME/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin";

/// The guest in the macOS VM: a signed copy that keeps the permissions of TCC.
const MAC_GUEST: &str = "/Users/admin/journeys-guest/ryn-journeys";

/// The cargo runs of the programs beside the guest in the macOS VM, each on its own.
pub fn mac_guest_builds() -> String {
    GUEST_PROGRAMS
        .iter()
        .map(|(package, binary)| format!("cargo build --release -p {package} --bin {binary} >&2"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// The folder of the guest in the macOS VM.
fn mac_guest_folder() -> String {
    Path::new(MAC_GUEST)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// The script that installs the app and the guest in the macOS VM, as root.
pub fn mac_install_script() -> String {
    let programs: Vec<&str> = GUEST_PROGRAMS.iter().map(|(_, program)| *program).collect();
    let programs = programs.join(" ");
    let mark = shell_word(&crate::vm::mark_script());
    let tree = mac_tree();
    let homes = crate::home::LIST;
    format!(
        r#"set -e
cd ~/{tree}
# The marker of a journeys VM: the guest refuses to run without it (`vm.rs`).
sudo sh -c {mark}
sudo rm -rf /Applications/Readwyn.app
sudo ditto target/dist/Readwyn.app /Applications/Readwyn.app
# Each ad hoc signature makes the Keychain items of the last build unreadable.
while security delete-generic-password -s readwyn >/dev/null 2>&1; do :; done
mkdir -p "$(dirname {MAC_GUEST})"
# The guest and the programs of the other computer, beside it.
for program in {programs}; do
    cp target/release/$program "$(dirname {MAC_GUEST})/$program.new"
    codesign -s - -f "$(dirname {MAC_GUEST})/$program.new" 2>/dev/null
    mv -f "$(dirname {MAC_GUEST})/$program.new" "$(dirname {MAC_GUEST})/$program"
done
cp -R tools/journeys/journeys/. "$(dirname {MAC_GUEST})/"
# The saved homes of the journeys on saved homes (`crate::home`).
rm -rf "$(dirname {MAC_GUEST})/homes"
mkdir -p "$(dirname {MAC_GUEST})/homes"
[ ! -d {homes}/macos ] || cp -R {homes}/macos/. "$(dirname {MAC_GUEST})/homes/"
# The guest reads the tree of the app, posts keys, shoots the screen, and reads the
# container of the app.
for service in kTCCServiceAccessibility kTCCServiceScreenCapture kTCCServiceSystemPolicyAllFiles kTCCServicePostEvent; do
    sudo sqlite3 '/Library/Application Support/com.apple.TCC/TCC.db' "insert or replace into access (service, client, client_type, auth_value, auth_reason, auth_version, flags) values ('$service', '{MAC_GUEST}', 1, 2, 4, 1, 0);"
done
sudo launchctl kickstart -k system/com.apple.tccd.system
launchctl kickstart -k gui/$(id -u)/com.apple.tccd
# macOS asks again each month before a capture that bypasses the window picker. The
# dates far ahead keep the question away; replayd reads them when it starts.
approvals="$HOME/Library/Group Containers/group.com.apple.replayd/ScreenCaptureApprovals.plist"
mkdir -p "$(dirname "$approvals")"
[ -f "$approvals" ] || plutil -create xml1 "$approvals"
plutil -remove '{MAC_GUEST}' "$approvals" 2>/dev/null || true
plutil -insert '{MAC_GUEST}' -dictionary "$approvals"
for key in kScreenCaptureApprovalLastAlerted kScreenCaptureApprovalLastUsed kScreenCapturePrivacyHintDate; do
    plutil -insert "{MAC_GUEST}.$key" -date 3024-01-01T00:00:00Z "$approvals"
done
launchctl kickstart -k gui/$(id -u)/com.apple.replayd
"#
    )
}

/// The launchd job of one run of the guest in the session of the user (`gui/501`): a job
/// there has the window server, and TCC asks no question of it.
fn mac_job_script(label: &str, args: &[String], record: &str) -> String {
    let args: String = std::iter::once(MAC_GUEST.to_owned())
        .chain(args.iter().cloned())
        .map(|a| format!("<string>{a}</string>"))
        .collect();
    format!(
        r#"set -e
rm -rf {record}; mkdir -p {record}
cat > /tmp/journeys-{label}.plist <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>com.readwyn.journeys.{label}</string>
<key>ProgramArguments</key><array>{args}</array>
<key>StandardOutPath</key><string>{record}/guest.out</string>
<key>StandardErrorPath</key><string>{record}/guest.err</string>
<key>RunAtLoad</key><true/>
</dict></plist>
PLIST
sudo launchctl bootout gui/501/com.readwyn.journeys.{label} 2>/dev/null || true
sudo launchctl bootstrap gui/501 /tmp/journeys-{label}.plist
"#
    )
}

/// The step of a macOS run under the lease of the VM, for one part of the batch
/// (`crate::batch`): send the tree, build, and install; or run the guest as a launchd job
/// for one journey and one repeat.
fn mac_vm(
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    run: &Path,
    part: &crate::batch::Part,
) -> Result<crate::batch::Answer> {
    let vm = std::env::var("READWYN_VM").map_err(|_| "no READWYN_VM: run under dc-lease")?;
    let deadline = if *part == crate::batch::Part::Build {
        crate::batch::Deadline::NONE
    } else {
        crate::batch::Deadline::after(RUN_WORK_LIMIT)
    };
    let begin = Instant::now();
    crate::wait::until(deadline.left(SESSION_LIMIT), Duration::from_secs(5), || {
        let limit = deadline.left(CALL_LIMIT);
        mac_shell_for(&vm, "pgrep -x Dock >/dev/null", None, limit).map(|_| ())
    })?;
    eprintln!("VM start: {:.0} s", begin.elapsed().as_secs_f64());
    let guest_folder = mac_guest_folder();
    let stamp = || {
        let script = crate::batch::stamp_script(&guest_folder);
        mac_shell_for(&vm, &script, None, deadline.left(CALL_LIMIT))
    };
    if *part != crate::batch::Part::Build {
        if !crate::batch::same_stamp(run, &stamp()?) {
            return Ok(crate::batch::Answer::Stale);
        }
        return mac_run(vm.clone(), options, journeys, run, part, deadline);
    }
    let begin = Instant::now();
    // The cleanup before the build (`ryn_land::macos::space`): this hold has the lease. The
    // tree of this checkout stays: `mac_sync` writes its marker after the cleanup.
    use ryn_land::macos::space::{Space, Where, make_space};
    let space = make_space(
        &Where::vm_over_orchard_ssh(),
        &[mac_tree()],
        &mut |script| {
            // A refusal of the guard exits with 3: its output keeps its reason.
            let mut command = Command::new("orchard");
            command.args(["ssh", "vm", &vm, script]);
            let what = format!("orchard ssh vm {vm} (the cleanup)");
            match run_child(&mut command, None, CALL_LIMIT) {
                Ok(done) => ryn_land::macos::space::answer(
                    done.status.success(),
                    String::from_utf8_lossy(&done.stdout).into_owned(),
                    || format!("{what}: {}", done.status),
                ),
                Err(ChildError::TimedOut(_)) => {
                    Err(format!("{what}: no end in {} s", CALL_LIMIT.as_secs()))
                }
                Err(e) => Err(format!("{what}: {e}")),
            }
        },
    );
    match space {
        Space::Enough { note, .. } => {
            if let Some(note) = note {
                eprintln!("disk: {note}");
            }
        }
        Space::Short { why, .. } | Space::Refused { why } => return Err(why),
    }
    mac_sync(&vm, run)?;
    // The app and the guest build in two cargo runs (`tools/make-app` runs its own).
    let build = format!(
        "set -e; export PATH=\"{MAC_PATH}\"; cd ~/{}; tools/make-app --sandbox >&2; {}",
        mac_tree(),
        mac_guest_builds()
    );
    mac_shell_for(&vm, &build, None, BUILD_LIMIT)?;
    eprintln!("build: {:.0} s", begin.elapsed().as_secs_f64());
    let begin = Instant::now();
    mac_shell(&vm, &mac_install_script(), None)?;
    eprintln!("install: {:.0} s", begin.elapsed().as_secs_f64());
    crate::batch::keep_stamp(run, &stamp()?)?;
    Ok(crate::batch::Answer::Built)
}

/// One run of the guest in the macOS VM: the journey and the round of `part`. Each call
/// until the end of the guest ends by `deadline`. Each call after it has `CLEANUP_LIMIT`:
/// the bootout of the job, the archive of the record, its unpack, and the removal of the
/// e-reader. If the stage of the e-reader or the start of the job fails, the e-reader goes
/// away, and the run is NOT RUN.
fn mac_run(
    vm: String,
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    run: &Path,
    part: &crate::batch::Part,
    deadline: crate::batch::Deadline,
) -> Result<crate::batch::Answer> {
    let guest_folder = mac_guest_folder();
    let mut tally = Tally::default();
    'rounds: for round in 1..=options.repeat {
        for (journey, _) in journeys {
            if !part.covers(round, &journey.run_id()) {
                continue;
            }
            let label = label(journey, options, round);
            let local = run.join(&label);
            // A journey without a `device` starts without an e-reader.
            let staged = match &journey.device {
                Some(device) => {
                    crate::device::stage("macos", &vm, device, deadline.left(CALL_LIMIT))
                }
                None => crate::device::unstage("macos", &vm, deadline.left(CALL_LIMIT)),
            };
            if let Err(e) = staged {
                unstage(journey, "macos", &vm, CLEANUP_LIMIT);
                tally.add(
                    &label,
                    Verdict::NotRun,
                    &crate::batch::not_run_summary(&journey.id, &e),
                    &local,
                );
                continue;
            }
            let record = format!("/tmp/journeys/{label}");
            let file = format!("{guest_folder}/{}.json", journey.id);
            let mut args = guest_args(&file, &record, options);
            // The install copies the list of the tree beside the guest.
            let at = journey
                .saved_home()
                .map(|saved| format!("{guest_folder}/homes/{}", saved.build));
            args.extend(home_args(journey, at.as_deref(), &record, options));
            let job = mac_job_script(&label, &args, &record);
            let bootout = || {
                let script = format!(
                    "sudo launchctl bootout gui/501/com.readwyn.journeys.{label} 2>/dev/null; true"
                );
                let _ = mac_shell_for(&vm, &script, None, CLEANUP_LIMIT);
            };
            if let Err(e) = mac_shell_for(&vm, &job, None, deadline.left(CALL_LIMIT)) {
                bootout();
                unstage(journey, "macos", &vm, CLEANUP_LIMIT);
                let why = format!("the job of the guest did not start: {e}");
                let line = crate::batch::not_run_summary(&journey.id, &why);
                tally.add(&label, Verdict::NotRun, &line, &local);
                continue;
            }
            let done = format!("cat {record}/outcome.txt 2>/dev/null; true");
            let limit = deadline.left(JOURNEY_LIMIT + GUEST_MARGIN);
            let waited = crate::wait::until(limit, Duration::from_secs(1), || {
                let out = mac_shell_for(&vm, &done, None, deadline.left(CALL_LIMIT))?;
                let line = String::from_utf8_lossy(&out).trim().to_owned();
                if line.is_empty() {
                    Err("the guest runs".to_owned())
                } else {
                    Ok(line)
                }
            });
            bootout();
            let (verdict, line, hung) = match waited {
                Ok(line) => (
                    Verdict::of_summary(&line).unwrap_or(Verdict::NotRun),
                    line,
                    false,
                ),
                Err(e) => (
                    Verdict::NotRun,
                    crate::batch::not_run_summary(
                        &journey.id,
                        &format!("the guest wrote no outcome: {e}"),
                    ),
                    true,
                ),
            };
            let (verdict, line) = if options.fault.is_some() && !hung {
                // In the run hold: the time that is left (`RUN_WORK_LIMIT`).
                let leftovers = format!("{guest_folder}/ryn-journeys leftovers");
                let check = mac_shell_for(&vm, &leftovers, None, deadline.left(CALL_LIMIT))
                    .map(|out| String::from_utf8_lossy(&out).into_owned());
                after_leftovers(verdict, line, &journey.id, check)
            } else {
                (verdict, line)
            };
            let files = if verdict == Verdict::Pass && options.save_home.is_none() {
                "steps.md"
            } else {
                "."
            };
            let pulled = std::fs::create_dir_all(&local)
                .map_err(|e| format!("{}: {e}", local.display()))
                .and_then(|()| {
                    mac_shell_for(
                        &vm,
                        &format!(
                            "COPYFILE_DISABLE=1 tar --no-xattrs --no-mac-metadata -czf - -C {record} {files}"
                        ),
                        None,
                        CLEANUP_LIMIT,
                    )
                })
                .and_then(|archive| {
                    let mut untar = Command::new("tar");
                    untar.arg("-xzf").arg("-").arg("-C").arg(&local);
                    call(&mut untar, Some(&archive), CLEANUP_LIMIT, "tar")
                });
            let line = match pulled {
                Ok(_) => line,
                Err(e) => format!("{line} (no record: {e})"),
            };
            let (verdict, line) = keep_home(options, verdict, &local, line);
            tally.add(&label, verdict, &line, &local);
            unstage(journey, "macos", &vm, CLEANUP_LIMIT);
            if hung {
                tally.hung = true;
                break 'rounds;
            }
        }
    }
    if tally.hung {
        return Ok(crate::batch::Answer::Stop);
    }
    Ok(crate::batch::Answer::Ran(tally.verdict()))
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
