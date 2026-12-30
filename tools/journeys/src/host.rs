use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ryn_api::child::{ChildError, Finished, run as run_child};
use ryn_api::command_line::shell_word;
use ryn_incus::Incus;
use ryn_land::macos::BUILD_ENDED;

use crate::guest::{JOURNEY_LIMIT, Verdict};
use crate::journey::{Journey, Result};
use crate::{journey_files, take_option};

const LINUX_BUILD_POOL: &str = "readwyn-linux";
const LINUX_DESKTOP_POOL: &str = "readwyn-linux-desktop";
const MACOS_POOL: &str = ryn_land::lease::MACOS_POOL;

/// The same folder as `TREE` of `tools/linux-driver`.
const WORK_TREE: &str = "/work/readwyn";

const LINUX_USER: &str = "ubuntu";
const LINUX_UID: &str = "1000";

/// The desktop session of a stopped Linux VM was ready after 141 s.
const SESSION_LIMIT: Duration = Duration::from_secs(300);

/// The first build of ONNX Runtime on macOS takes about 25 minutes.
const BUILD_LIMIT: Duration = Duration::from_secs(3600);

const CALL_LIMIT: Duration = Duration::from_secs(600);

const GUEST_MARGIN: Duration = Duration::from_secs(300);

const MAC_SHARED: &str = "journeys";

fn mac_tree() -> String {
    mac_tree_of(&repo())
}

/// Each checkout has its own tree: in one tree, a send of another checkout changes files without a
/// change of their time, and cargo keeps the old build.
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

/// The `target` folder is an APFS clone, not a shared folder: cargo keys a crate of the workspace
/// by its path in the workspace, not by the path of the workspace.
/// The files of a new tree also start as a clone, so that the sync sends only the changed files: a
/// send of the whole tree (286 MB) did not end in 600 s.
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

const RUN_WORK_LIMIT: Duration = Duration::from_secs(17 * 60);

/// The cleanup calls run also after `RUN_WORK_LIMIT`, so that no job of the guest and no copy of
/// the e-reader stays.
const CLEANUP_LIMIT: Duration = Duration::from_secs(30);

const VERDICT_FILE: &str = "verdict.txt";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOptions {
    pub system: String,
    pub ids: Vec<String>,
    pub fault: Option<String>,
    pub repeat: u32,
    pub language: Option<String>,
    pub screen: Option<String>,
    pub slot_wait: Option<Duration>,
    pub save_home: Option<PathBuf>,
    pub homes: Option<PathBuf>,
}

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

fn screen_size(text: &str) -> Option<(u32, u32)> {
    let (width, height) = text.split_once('x')?;
    let width = width.parse::<u32>().ok().filter(|w| *w > 0)?;
    let height = height.parse::<u32>().ok().filter(|h| *h > 0)?;
    Some((width, height))
}

fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

fn chosen(ids: &[String], fault: Option<&str>) -> Result<Vec<(Journey, PathBuf)>> {
    let mut chosen = Vec::new();
    for path in journey_files()? {
        let id = path.file_stem().unwrap_or_default().to_string_lossy();
        if !ids.is_empty() && !ids.iter().any(|wanted| *wanted == id) {
            continue;
        }
        let journey = Journey::read(&path)?;
        if fault.is_none_or(|f| journey.faults.contains_key(f)) {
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

pub fn run_command(args: &[String]) -> Result<Verdict> {
    let mut args = args.to_vec();
    let inside = take_option(&mut args, "--inside")?;
    let part = take_option(&mut args, "--part")?;
    let options = run_options(&args)?;
    let journeys = chosen(&options.ids, options.fault.as_deref())?;
    let (journeys, empty) = expand(journeys, &options)?;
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
            let ids: Vec<&str> = journeys.iter().map(|(j, _)| j.id.as_str()).collect();
            let built = built_under(DC_LEASE, BUILD_LIMIT, &ids, &run, || {
                build_linux(&run, &journeys)
            })?;
            if built != Verdict::Pass {
                return Ok(built);
            }
            eprintln!("build: {:.0} s", begin.elapsed().as_secs_f64());
            under_lease(DC_LEASE, LINUX_DESKTOP_POOL, &args, &run, options.slot_wait)
        }
        ("linux", Some(run)) => inside_lease(Path::new(&run), |run| {
            linux_vm(&options, &journeys, &empty, run)
        }),
        ("macos", None) => {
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

pub type EmptyList = (String, String);

pub type Runs = Vec<(Journey, PathBuf)>;

pub fn expand(
    journeys: Vec<(Journey, PathBuf)>,
    options: &RunOptions,
) -> Result<(Runs, Vec<EmptyList>)> {
    if let Some(named) = &options.homes
        && !named.join(&options.system).is_dir()
    {
        return Err(format!(
            "--homes {}: no folder {} in it",
            named.display(),
            options.system
        ));
    }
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

fn after_pull(
    options: &RunOptions,
    verdict: Verdict,
    local: &Path,
    line: String,
    pulled: Result<Vec<u8>>,
) -> (Verdict, String) {
    let whole = pulled.is_ok();
    let line = match pulled {
        Ok(_) => line,
        Err(e) => format!("{line} (no record: {})", crate::batch::one_line(&e)),
    };
    let Some(root) = &options.save_home else {
        return (verdict, line);
    };
    if verdict != Verdict::Pass {
        return (verdict, line);
    }
    if !whole {
        return (
            Verdict::Fail,
            format!("{line}; the saved home was not kept"),
        );
    }
    match crate::home::keep(&local.join("home"), root) {
        Ok(to) => (verdict, format!("{line}; the home is in {}", to.display())),
        Err(e) => (
            Verdict::Fail,
            format!("{line}; the saved home was not kept: {e}"),
        ),
    }
}

pub fn build_failure(ids: &[&str], error: &str, run: &Path) -> String {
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

pub const BUILD_ERROR: &str = "build-error.log";

fn keep_error(file: &Path, whole: &str) {
    if let Err(e) = std::fs::write(file, whole) {
        eprintln!("{}: {e}", file.display());
    }
}

fn shown_error(whole: &str) -> String {
    let (head, rest) = whole.split_once('\n').unwrap_or((whole, ""));
    let lines: Vec<&str> = rest.lines().collect();
    let tail = &lines[lines.len().saturating_sub(20)..];
    format!("{head}\n{}", tail.join("\n"))
}

pub fn kept_error(run: &Path) -> String {
    let file = run.join(BUILD_ERROR);
    std::fs::read_to_string(&file).map_or_else(
        |e| format!("{}: {e}", file.display()),
        |whole| shown_error(&whole),
    )
}

/// The process ID keeps apart two runs that start in the same second.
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

const DC_LEASE: &str = "dc-lease";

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

fn closed_note(pool: &str) -> String {
    format!(
        "{}: no claim again (dc-lease status {pool})",
        ryn_land::lease::owner_closed(pool)
    )
}

fn call(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
    what: &str,
) -> Result<Vec<u8>> {
    call_under(None, command, input, limit, what, None).map_err(CallError::text)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CallError {
    Machine(String),
    Failed(String),
}

impl CallError {
    fn text(self) -> String {
        match self {
            CallError::Machine(text) | CallError::Failed(text) => text,
        }
    }
}

impl From<String> for CallError {
    fn from(text: String) -> CallError {
        CallError::Failed(text)
    }
}

fn call_under(
    lease: Option<(&str, &str)>,
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
    what: &str,
    keep: Option<&Path>,
) -> std::result::Result<Vec<u8>, CallError> {
    match run_child(command, input, limit) {
        Ok(done) if done.status.success() => Ok(done.stdout),
        Ok(done)
            if lease.is_some_and(|(program, pool)| {
                ryn_land::lease::closed_after(done.status.code(), program, pool)
            }) =>
        {
            let pool = lease.map(|(_, pool)| pool).unwrap_or_default();
            Err(CallError::Machine(format!("{what}: {}", closed_note(pool))))
        }
        Ok(done) if lease.is_some() && done.status.code() == Some(OTHER_CONTAINER) => {
            Err(CallError::Machine(format!(
                "{what}: the container does not hold the build of this run"
            )))
        }
        Ok(done) => {
            let stderr = String::from_utf8_lossy(&done.stderr);
            let whole = format!("{what}: {}\n{stderr}", done.status);
            if let Some(file) = keep {
                keep_error(file, &whole);
            }
            Err(shown_error(&whole).into())
        }
        Err(ChildError::TimedOut(_)) => {
            Err(format!("{what}: no end in {} s", limit.as_secs()).into())
        }
        Err(e) => Err(format!("{what}: {e}").into()),
    }
}

const LAUNCHER: (&str, &str) = ("ryn-cli-launcher", "readwyn-cli");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppBuild {
    Ships,
    Check,
}

impl AppBuild {
    pub fn of(journey: &Journey) -> AppBuild {
        if journey.book_source.is_some() {
            AppBuild::Check
        } else {
            AppBuild::Ships
        }
    }

    pub fn each_of(journeys: &[(Journey, PathBuf)]) -> Vec<AppBuild> {
        let builds = journeys.iter().map(|(journey, _)| AppBuild::of(journey));
        let builds: std::collections::BTreeSet<AppBuild> = builds.collect();
        builds.into_iter().collect()
    }

    fn word(self) -> &'static str {
        match self {
            AppBuild::Ships => "ships",
            AppBuild::Check => "check",
        }
    }

    fn cargo_args(self) -> &'static [&'static str] {
        match self {
            AppBuild::Ships => &[],
            AppBuild::Check => &["--features", "knobs"],
        }
    }

    fn linux_root(self) -> String {
        format!("journeys-root-{}.tgz", self.word())
    }

    fn mac_args(self) -> &'static str {
        match self {
            AppBuild::Ships => "--sandbox",
            AppBuild::Check => "--sandbox --knobs",
        }
    }

    fn mac_folder(self) -> &'static str {
        match self {
            AppBuild::Ships => "target/dist",
            AppBuild::Check => "target/dist-knobs",
        }
    }
}

/// Each package builds in its own cargo run, so that no feature of the runner reaches the app.
pub const GUEST_PROGRAMS: [(&str, &str); 3] = [
    ("ryn-journeys", "ryn-journeys"),
    ("ryn-headless", "ryn-server"),
    ("ryn-client", "ryn-check"),
];

type Program = (&'static str, &'static str);

pub fn guest_programs(journeys: &[(Journey, PathBuf)]) -> Vec<Program> {
    let mut programs = GUEST_PROGRAMS.to_vec();
    if journeys.iter().any(|(j, _)| j.book_source.is_some()) {
        programs.push((crate::book_source::PUBLISH, crate::book_source::PUBLISH));
    }
    programs
}

const LINUX_ROOT: &str = "target/journeys-root.tgz";

const OTHER_CONTAINER: i32 = 76;

fn built_under(
    dc_lease: &str,
    slot_wait: Duration,
    ids: &[&str],
    run: &Path,
    build: impl FnOnce() -> std::result::Result<(), CallError>,
) -> Result<Verdict> {
    claim_within(dc_lease, LINUX_BUILD_POOL, slot_wait)?;
    match build() {
        Ok(()) => Ok(Verdict::Pass),
        Err(CallError::Machine(e)) => Err(e),
        Err(CallError::Failed(e)) => {
            println!("{}", build_failure(ids, &e, run));
            Ok(Verdict::Fail)
        }
    }
}

fn build_linux(run: &Path, journeys: &[(Journey, PathBuf)]) -> std::result::Result<(), CallError> {
    let repo = repo();
    let programs = guest_programs(journeys);
    let cargo_toml = std::fs::read_to_string(repo.join("crates/ryn-app/Cargo.toml"))
        .map_err(|e| format!("crates/ryn-app/Cargo.toml: {e}"))?;
    let stage = stage_script(&deb_assets(&cargo_toml)?);
    let bin = run.join("bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("{}: {e}", bin.display()))?;
    mark_linux_build(DC_LEASE, run)?;
    for (package, binary) in std::iter::once(&LAUNCHER).chain(&programs) {
        cargo_linux(run, package, binary, &[])?;
    }
    for build in AppBuild::each_of(journeys) {
        // Both builds of the app have one path, so the stage of a build comes before the next one.
        cargo_linux(run, "ryn-app", "readwyn", build.cargo_args())?;
        let script = format!(
            "incus exec \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD\" -- bash -c {}\n\
             incus file pull \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD{WORK_TREE}/{LINUX_ROOT}\" '{}'\n",
            shell_word(&stage),
            bin.join(build.linux_root()).display()
        );
        in_linux_build(DC_LEASE, run, &script, "the stage of the deb content")?;
    }
    let mut script = String::new();
    for (_, program) in programs {
        script.push_str(&format!(
            "incus file pull \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD{WORK_TREE}/target/release/{program}\" '{bin}/'\n",
            bin = bin.display()
        ));
    }
    in_linux_build(DC_LEASE, run, &script, "the programs of the guest")
}

fn build_mark(run: &Path) -> String {
    let id = run.parent().and_then(Path::file_name).unwrap_or_default();
    format!("/var/tmp/journeys-build-{}", id.to_string_lossy())
}

fn mark_linux_build(dc_lease: &str, run: &Path) -> std::result::Result<(), CallError> {
    let script = format!(
        "incus exec \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD\" -- touch {}",
        shell_word(&build_mark(run))
    );
    leased_script(dc_lease, run, &script, "the mark of the build")
}

fn cargo_linux(
    run: &Path,
    package: &str,
    binary: &str,
    features: &[&str],
) -> std::result::Result<(), CallError> {
    let mut cargo = Command::new(repo().join("tools/readwyn-linux"));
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
    cargo.args(features);
    call_under(
        Some((DC_LEASE, LINUX_BUILD_POOL)),
        &mut cargo,
        None,
        BUILD_LIMIT,
        &format!("the build of {binary}"),
        Some(&run.join(BUILD_ERROR)),
    )?;
    Ok(())
}

/// The lease can end between two calls, and the next call then gets another container, with the
/// programs of its snapshot.
fn in_linux_build(
    dc_lease: &str,
    run: &Path,
    script: &str,
    what: &str,
) -> std::result::Result<(), CallError> {
    let script = format!(
        "set -e\n\
         incus exec \"$READWYN_INCUS_REMOTE:$READWYN_LINUX_BUILD\" -- test -f {} || exit {OTHER_CONTAINER}\n\
         {script}",
        shell_word(&build_mark(run))
    );
    leased_script(dc_lease, run, &script, what)
}

fn leased_script(
    dc_lease: &str,
    run: &Path,
    script: &str,
    what: &str,
) -> std::result::Result<(), CallError> {
    let mut lease = Command::new(dc_lease);
    lease
        .args(["run", LINUX_BUILD_POOL, "--repo"])
        .arg(repo())
        .args(["--", "bash", "-c", script]);
    call_under(
        Some((dc_lease, LINUX_BUILD_POOL)),
        &mut lease,
        None,
        BUILD_LIMIT,
        what,
        Some(&run.join(BUILD_ERROR)),
    )?;
    Ok(())
}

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

pub fn stage_script(assets: &[(String, String, String)]) -> String {
    let mut script = format!(
        "set -e\n\
         export PATH=/root/.cargo/bin:$PATH\n\
         cd {WORK_TREE}\n\
         sysroot=.tools/linux-sysroot/x86_64\n\
         cargo run -q --release -p ryn-fetch-linux-sysroot -- --root .tools/linux-sysroot --onnxruntime x86_64 >&2\n\
         cargo run -q --release -p espeak-build -- container {WORK_TREE}/.tools >&2\n\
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
        // cargo-deb reads `target/release/` in the target folder of the workspace, and the other
        // sources from the folder of the package.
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

const SESSION_RESTARTS: u32 = 3;

const DRAW_LIMIT: Duration = Duration::from_secs(60);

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

/// After the start of a VM, a session of GNOME can stay black, and a new session of `gdm3` draws.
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

/// A new session of GNOME starts in its overview, in which no window is active: a journey then
/// finds no open dialog.
fn close_overview(incus: &Incus, name: &str, vm: &str) -> Result<()> {
    let overview = |method: &str, value: &str| {
        format!(
            "gdbus call --session --dest org.gnome.Shell --object-path /org/gnome/Shell \
             --method org.freedesktop.DBus.Properties.{method} org.gnome.Shell OverviewActive {value}"
        )
    };
    // The start of the session can open the overview after the first close.
    let script = format!(
        "{} && sleep 2 && {} | grep -q false",
        overview("Set", "'<false>'"),
        overview("Get", "")
    );
    let args = linux_user_exec(name, &script);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    crate::wait::until(DRAW_LIMIT, Duration::from_secs(1), || {
        incus_call(incus, &args)
            .map(|_| ())
            .map_err(|e| format!("{vm}: the overview of GNOME stays open: {e}"))
    })
}

fn incus_call(incus: &Incus, args: &[&str]) -> Result<Vec<u8>> {
    let what = format!(
        "incus {}",
        args.iter().take(3).copied().collect::<Vec<_>>().join(" ")
    );
    call(&mut incus.command(args), None, CALL_LIMIT, &what)
}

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

const LINUX_HOMES: &str = "/tmp/journeys-home";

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

fn unstage(journey: &Journey, system: &str, vm: &str, limit: Duration) {
    if journey.device.is_some()
        && let Err(e) = crate::device::unstage(system, vm, limit)
    {
        eprintln!("{}: {e}", journey.id);
    }
}

fn start_vm(incus: &Incus, name: &str, vm: &str) -> Result<String> {
    let list = incus_call(incus, &["list", name, "--format", "json"])?;
    let list: serde_json::Value =
        serde_json::from_slice(&list).map_err(|e| format!("incus list: {e}"))?;
    let running = ryn_incus::find(&list, vm).is_some_and(|i| i["status"] == "Running");
    if !running {
        // The VM can be on its way up after the reset of the lease.
        match incus_call(incus, &["start", name]) {
            Err(e) if !e.contains("already running") => return Err(e),
            _ => {}
        }
    }
    wait_session(incus, name, vm, None)
}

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
    let not_started = |e: String| format!("{}: {e}", ryn_land::journey::VM_START);
    let shell = start_vm(&incus, &name, &vm).map_err(not_started)?;
    eprintln!("VM start: {:.0} s", begin.elapsed().as_secs_f64());
    let begin = Instant::now();
    install_linux(&incus, &name, run, journeys)?;
    wake(&incus, &name, &vm, shell).map_err(not_started)?;
    close_overview(&incus, &name, &vm).map_err(not_started)?;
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
    let mut installed = None;
    'rounds: for round in 1..=options.repeat {
        for (journey, _) in journeys {
            let label = label(journey, options, round);
            let local = run.join(&label);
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
            let build = AppBuild::of(journey);
            if installed != Some(build) {
                install_linux_app(&incus, &name, run, build)?;
                installed = Some(build);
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
                    let (verdict, line) = guest_result(&journey.id, &done);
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
            let (verdict, line) = after_pull(options, verdict, &local, line, pulled);
            tally.add(&label, verdict, &line, &local);
            unstage(journey, "linux", &vm, crate::device::STAGE_LIMIT);
            if hung {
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

fn screen_script(size: &str) -> String {
    let size = shell_word(size);
    let current = r"xrandr --current | sed -n 's/.* current \([0-9]*\) x \([0-9]*\),.*/\1x\2/p'";
    format!(
        "set -e\nold=$({current})\nxrandr -s {size}\n[ \"$({current})\" = {size} ]\necho \"$old\"\n"
    )
}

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

/// The `incus` client also ends with status 1 if it loses the connection: only the line of the
/// guest gives a verdict.
fn guest_result(id: &str, done: &Finished) -> (Verdict, String) {
    let stdout = String::from_utf8_lossy(&done.stdout);
    let line = stdout.trim().lines().last().unwrap_or_default();
    if let Some(verdict) = Verdict::of_summary(line) {
        return (verdict, line.to_owned());
    }
    let stderr = String::from_utf8_lossy(&done.stderr);
    let error = stderr.trim().lines().last().unwrap_or("no error text");
    let why = format!("the guest printed no result: {}: {error}", done.status);
    (Verdict::NotRun, crate::batch::not_run_summary(id, &why))
}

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

fn install_linux(
    incus: &Incus,
    name: &str,
    run: &Path,
    journeys: &[(Journey, PathBuf)],
) -> Result<()> {
    let bin = run.join("bin");
    for (_, program) in guest_programs(journeys) {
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
    let script = format!("set -e\n{}", crate::vm::mark_script());
    incus_call(incus, &["exec", name, "--", "bash", "-c", &script])?;
    Ok(())
}

fn install_linux_app(incus: &Incus, name: &str, run: &Path, build: AppBuild) -> Result<()> {
    let root = build.linux_root();
    let from = run.join("bin").join(&root).display().to_string();
    incus_call(
        incus,
        &["file", "push", &from, &format!("{name}/tmp/{root}")],
    )?;
    let script = linux_app_script(build);
    incus_call(incus, &["exec", name, "--", "bash", "-c", &script])?;
    Ok(())
}

fn linux_app_script(build: AppBuild) -> String {
    let root = build.linux_root();
    format!(
        "set -e\n\
        tar -xzf /tmp/{root} -C / --no-same-owner\n\
        rm -f /tmp/{root}\n\
        if command -v update-mime-database >/dev/null; then update-mime-database /usr/share/mime; fi\n\
        if command -v update-desktop-database >/dev/null; then update-desktop-database -q /usr/share/applications; fi\n\
        if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q -f /usr/share/icons/hicolor; fi\n\
        if command -v udevadm >/dev/null; then udevadm control --reload-rules; fi\n"
    )
}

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

#[derive(Default)]
pub struct Tally {
    passed: u32,
    failed: Vec<String>,
    not_run: Vec<String>,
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

    pub fn shown(label: &str, line: &str) -> String {
        let line = crate::batch::one_line(line);
        if line.is_empty() {
            return format!("{label}: no answer of the guest");
        }
        format!("{label}: {line}")
    }

    pub fn passed_without_homes(&mut self, empty: &[(String, String)]) {
        for (label, line) in empty {
            println!("{}", Tally::shown(label, line));
            self.count(label, Verdict::Pass);
        }
    }

    pub fn count(&mut self, label: &str, verdict: Verdict) {
        match verdict {
            Verdict::Pass => self.passed += 1,
            Verdict::Fail => self.failed.push(label.to_owned()),
            Verdict::NotRun => self.not_run.push(label.to_owned()),
        }
    }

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

fn mac_shell(vm: &str, script: &str, input: Option<&[u8]>) -> Result<Vec<u8>> {
    mac_shell_for(vm, script, input, CALL_LIMIT)
}

fn first_line(script: &str) -> &str {
    script
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default()
}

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

/// The VM hashes its own files: a hash of the last send is wrong if a send stopped half way.
fn mac_sync(vm: &str, scratch: &Path) -> Result<()> {
    let tree = mac_tree();
    let host = ryn_land::macos::space::host_name();
    mac_shell(vm, &mac_tree_script(&tree, &repo(), &host), None)?;
    let sums = tree_sums(scratch)?;
    // The removal comes before the hashes and the send. The volume of the VM does not tell the case
    // of a letter: a rename of `Foo.rs` to `foo.rs` sends nothing, and a later removal of `Foo.rs`
    // would remove the only copy.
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
        mac_shell(vm, &mac_remove_script(&tree), Some(&list))?;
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

fn gone_paths(old: &std::collections::BTreeSet<String>, sums: &[(String, String)]) -> Vec<String> {
    let here: std::collections::BTreeSet<&str> = sums.iter().map(|(_, p)| p.as_str()).collect();
    old.iter()
        .filter_map(|line| line.split_once(' ').map(|(_, path)| path))
        .filter(|path| in_the_tree(path) && !here.contains(path))
        .map(str::to_owned)
        .collect()
}

fn in_the_tree(path: &str) -> bool {
    !path.is_empty() && !path.starts_with('/') && !path.split('/').any(|part| part == "..")
}

fn mac_sums_script(tree: &str) -> String {
    format!(
        "mkdir -p ~/{tree} && cd ~/{tree} || exit 1\n\
         list=$(mktemp)\n\
         while IFS= read -r p; do [ -f \"$p\" ] && printf '%s\\n' \"$p\"; done > \"$list\"\n\
         git hash-object --no-filters --stdin-paths < \"$list\" | paste -d ' ' - \"$list\"\n\
         rm -f \"$list\" .journeys-sums\n"
    )
}

/// Each file gets the time of the unpack (`-m`): a file older than the last build of the tree would
/// leave that build in place.
fn mac_untar_script(tree: &str) -> String {
    format!("mkdir -p ~/{tree} && tar xzmf - -C ~/{tree}")
}

fn mac_prune(vm: &str, tree: &str, sums: &[(String, String)]) -> Result<()> {
    let listed = mac_shell(vm, &mac_files_script(tree), None)?;
    let stale = stale_files(&repo(), &listed, sums)?;
    if !stale.is_empty() {
        eprintln!(
            "sync: {} files that the tree does not have removed",
            stale.len()
        );
    }
    let list: Vec<u8> = stale.iter().flat_map(|p| p.bytes().chain([0])).collect();
    mac_shell(vm, &mac_remove_script(tree), Some(&list))?;
    Ok(())
}

fn mac_files_script(tree: &str) -> String {
    format!(
        "cd ~/{tree} 2>/dev/null || exit 0\n\
         find . \\( -path ./target -o -path ./.tools \\) -prune -o -type f -print0\n"
    )
}

fn mac_remove_script(tree: &str) -> String {
    format!(
        "cd ~/{tree} 2>/dev/null || exit 0\n\
         xargs -0 rm -f -- || exit 1\n\
         {}\n",
        ryn_test_rules::tree::REMOVE_EMPTY_FOLDERS
    )
}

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

const MAC_PATH: &str =
    "$HOME/journeys-venv/bin:$HOME/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin";

const MAC_GUEST: &str = "/Users/admin/journeys-guest/ryn-journeys";

pub fn mac_guest_builds(programs: &[Program]) -> String {
    programs
        .iter()
        .map(|(package, binary)| format!("cargo build --release -p {package} --bin {binary} >&2"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn mac_guest_folder() -> String {
    Path::new(MAC_GUEST)
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// Each ad hoc signature makes the Keychain items of the last build unreadable.
fn mac_app_script(build: AppBuild) -> String {
    format!(
        r#"set -e
cd ~/{}
sudo rm -rf /Applications/Readwyn.app
sudo ditto {}/Readwyn.app /Applications/Readwyn.app
while security delete-generic-password -s readwyn >/dev/null 2>&1; do :; done
"#,
        mac_tree(),
        build.mac_folder()
    )
}

pub fn mac_install_script(programs: &[Program]) -> String {
    let programs: Vec<&str> = programs.iter().map(|(_, program)| *program).collect();
    let programs = programs.join(" ");
    let mark = shell_word(&crate::vm::mark_script());
    let tree = mac_tree();
    let homes = crate::home::LIST;
    format!(
        r#"set -e
cd ~/{tree}
# The marker of a journeys VM: the guest refuses to run without it (`vm.rs`).
sudo sh -c {mark}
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

/// A job in the session of the user (`gui/501`) has the window server, and TCC asks no question of
/// it.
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

const EACH_JOB: &str = ".*";

/// A job outlives the `orchard ssh` that started it. `launchctl bootout` returns before the process
/// ends, and `launchctl print` names the job until then.
fn mac_end_jobs_script(label: &str) -> String {
    format!(
        r#"for turn in $(seq 1 40); do
    jobs=$(sudo launchctl print gui/501 2>/dev/null | grep -o 'com\.readwyn\.journeys\.[A-Za-z0-9._-]*' | grep -x 'com\.readwyn\.journeys\.{label}' | sort -u)
    [ -n "$jobs" ] || exit 0
    printf '%s\n' "$jobs" | while IFS= read -r job; do
        sudo launchctl bootout "gui/501/$job" 2>/dev/null
    done
    sleep 0.5
done
echo "a journey still runs in the VM: $jobs" >&2
exit 1
"#
    )
}

/// In its own process group, so that a signal to the group of the run does not end it. The signal
/// can still end a new child before the child changes its group, so a second call follows.
fn mac_end_jobs(vm: &str, label: &str, limit: Duration) -> Result<()> {
    let deadline = crate::batch::Deadline::after(limit);
    let end = || {
        let mut command = Command::new("orchard");
        command.args(["ssh", "vm", vm, &mac_end_jobs_script(label)]);
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let what = format!("orchard ssh vm {vm} (the end of the journeys)");
        call(&mut command, None, deadline.left(limit), &what).map(|_| ())
    };
    end().or_else(|_| end())
}

/// `orchard ssh` also ends with 1 if the connection fails: only the last line of the script gives
/// the status of the build.
fn mac_build(vm: &str, run: &Path, journeys: &[(Journey, PathBuf)]) -> Result<bool> {
    let apps: String = AppBuild::each_of(journeys)
        .iter()
        .map(|build| format!("tools/make-app {}; ", build.mac_args()))
        .collect();
    let script = format!(
        "export PATH=\"{MAC_PATH}\"; cd ~/{} || exit 1; \
         (set -e; {apps}{}) 2>&1; echo \"{BUILD_ENDED}$?\"",
        mac_tree(),
        mac_guest_builds(&guest_programs(journeys))
    );
    let out = mac_shell_for(vm, &script, None, BUILD_LIMIT)?;
    let out = String::from_utf8_lossy(&out);
    let (text, status) = out
        .rsplit_once(BUILD_ENDED)
        .ok_or("the build in the macOS VM gave no status")?;
    let status = status.trim();
    if status != "0" {
        let whole = format!("the build in the macOS VM: exit status: {status}\n{text}");
        keep_error(&run.join(BUILD_ERROR), &whole);
    }
    Ok(status == "0")
}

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
    mac_end_jobs(&vm, EACH_JOB, deadline.left(CLEANUP_LIMIT))?;
    let guest_folder = mac_guest_folder();
    let stamp = || {
        let script = crate::batch::stamp_script(&guest_folder);
        mac_shell_for(&vm, &script, None, deadline.left(CALL_LIMIT))
    };
    if *part != crate::batch::Part::Build {
        if !crate::batch::same_stamp(run, &stamp()?) {
            return Ok(crate::batch::Answer::Stale);
        }
        let wanted = journeys
            .iter()
            .find(|(journey, _)| part.runs(&journey.run_id()))
            .map(|(journey, _)| AppBuild::of(journey));
        let installed = std::fs::read_to_string(run.join(INSTALLED)).unwrap_or_default();
        if let Some(build) = wanted.filter(|build| build.word() != installed) {
            mac_install_app(&vm, run, build)?;
            crate::batch::keep_stamp(run, &stamp()?)?;
        }
        return mac_run(vm.clone(), options, journeys, run, part, deadline);
    }
    let begin = Instant::now();
    // The tree of this checkout stays: `mac_sync` writes its marker after the cleanup.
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
    if !mac_build(&vm, run, journeys)? {
        return Ok(crate::batch::Answer::BuildFailed);
    }
    eprintln!("build: {:.0} s", begin.elapsed().as_secs_f64());
    let begin = Instant::now();
    mac_shell(&vm, &mac_install_script(&guest_programs(journeys)), None)?;
    if let Some(build) = AppBuild::each_of(journeys).first() {
        mac_install_app(&vm, run, *build)?;
    }
    eprintln!("install: {:.0} s", begin.elapsed().as_secs_f64());
    crate::batch::keep_stamp(run, &stamp()?)?;
    Ok(crate::batch::Answer::Built)
}

const INSTALLED: &str = "installed.txt";

/// The caller keeps the new stamp: the app is a part of it.
fn mac_install_app(vm: &str, run: &Path, build: AppBuild) -> Result<()> {
    mac_shell(vm, &mac_app_script(build), None)?;
    let file = run.join(INSTALLED);
    std::fs::write(&file, build.word()).map_err(|e| format!("{}: {e}", file.display()))
}

fn mac_run(
    vm: String,
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    run: &Path,
    part: &crate::batch::Part,
    deadline: crate::batch::Deadline,
) -> Result<crate::batch::Answer> {
    let covered = (1..=options.repeat).any(|round| {
        journeys
            .iter()
            .any(|(journey, _)| part.covers(round, &journey.run_id()))
    });
    if !covered {
        return Err(format!(
            "the part {} is no run of the journeys of the worktree: their files changed after the start",
            part.word()
        ));
    }
    let guest_folder = mac_guest_folder();
    let mut tally = Tally::default();
    'rounds: for round in 1..=options.repeat {
        for (journey, _) in journeys {
            if !part.covers(round, &journey.run_id()) {
                continue;
            }
            let label = label(journey, options, round);
            let local = run.join(&label);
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
            let at = journey
                .saved_home()
                .map(|saved| format!("{guest_folder}/homes/{}", saved.build));
            args.extend(home_args(journey, at.as_deref(), &record, options));
            let job = mac_job_script(&label, &args, &record);
            // Only its own job: after a signal, the VM can already have another holder.
            let bootout = || {
                if let Err(e) = mac_end_jobs(&vm, &label, CLEANUP_LIMIT) {
                    eprintln!("{label}: {e}");
                }
                ryn_land::signals::uninstall();
                if crate::batch::signalled() {
                    return Err(crate::batch::SIGNALLED.to_owned());
                }
                Ok(())
            };
            // Only while the job can run: no other call of a hold looks at the signal, and a hold
            // that goes on after it would outlive its lease.
            ryn_land::signals::install();
            if let Err(e) = mac_shell_for(&vm, &job, None, deadline.left(CALL_LIMIT)) {
                bootout()?;
                unstage(journey, "macos", &vm, CLEANUP_LIMIT);
                let why = format!("the job of the guest did not start: {e}");
                let line = crate::batch::not_run_summary(&journey.id, &why);
                tally.add(&label, Verdict::NotRun, &line, &local);
                continue;
            }
            let done = format!("cat {record}/outcome.txt 2>/dev/null; true");
            let limit = deadline.left(JOURNEY_LIMIT + GUEST_MARGIN);
            let waited = crate::wait::until(limit, Duration::from_secs(1), || {
                if crate::batch::signalled() {
                    return Ok(String::new());
                }
                let out = mac_shell_for(&vm, &done, None, deadline.left(CALL_LIMIT))?;
                let line = String::from_utf8_lossy(&out).trim().to_owned();
                if line.is_empty() {
                    Err("the guest runs".to_owned())
                } else {
                    Ok(line)
                }
            });
            bootout()?;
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
            let (verdict, line) = after_pull(options, verdict, &local, line, pulled);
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
