//! The strangers that wrote the user manual (docs/platforms/vm-linux.md, "The strangers"):
//! the pool `readwyn-strangers` of desktop VMs with the app and the books of a new user, a
//! VM of the pool for each stranger (a seat) under the lease of a holder of its own, and
//! the MCP server of the agent type `stranger`.

mod input;
mod mcp;
mod record;
mod seat_file;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::json;

use crate::incus::{Incus, Result};
use crate::{BIN_DIR, Config, User, session_ready, shell};
use input::Action;
use ryn_incus::{Drive, again};
use seat_file::{Kind, SeatFile};

const USAGE: &str = "usage: readwyn-linux box strangers COMMAND [ARGS]

  image                 build the release app in a work container, then for each VM of the
                        pool readwyn-strangers: restore its snapshot clean, install the app
                        as the package does, the books of the user, and the calibre
                        library, stop it, and make its snapshot clean again
  seat CODE OUT         take a VM of the pool through a holder of its own, restore its
                        snapshot clean, start it, and plug in clones of the Kobo and the
                        Kindle images as USB drives; the stranger that starts with CODE
                        writes into the folder OUT
  shot CODE PATH        a PNG of the screen of the VM of a seat
  free CODE             stop the VM of a seat, delete the clones of its drives, and end the
                        lease of its holder; for a Windows seat,
                        `tools/readwyn-windows strangers free CODE`
  list                  the VMs of the pool
  round ROUND           run each pending stranger of .strangers/rounds/ROUND/order.txt, at most
                        the number of the file `pool` of the round at one time (default 2)
  agent PROMPT OUT [CODE]
                        run one stranger: claude with the agent of tools/linux-driver/strangers/stranger.md
                        and the prompt of the file PROMPT, from an empty folder outside the
                        repository; its JSON result goes to the file OUT; with the CODE of a
                        Linux seat, under the lease of the holder of the seat
  mcp                   the MCP server of a stranger (tools/linux-driver/strangers/stranger.md), for a
                        Linux seat and for a Windows seat (tools/readwyn-windows strangers seat)

  READWYN_STRANGERS_BUILD names the build container (default: the work container of the
  lease), STRANGERS_CALIBRE the calibre library of the image (default ~/kobo/Calibre
  Library), STRANGERS_MEMORY another memory size of a seat (for example 3GiB).";

/// The prefix of the names of the VMs of the pool: `readwyn-stranger-1` and
/// `readwyn-stranger-2`.
const SEAT_PREFIX: &str = "readwyn-stranger-";
/// The pool of `dc-lease` of the VMs of the strangers.
pub const STRANGERS_POOL: &str = "readwyn-strangers";
/// The variable of the pool that names the slot (the VM) of a lease.
pub const SLOT_VARIABLE: &str = "READWYN_STRANGER_SEAT";
/// The variable that `dc-lease run` sets to the slot of the pool, or to `unleased`: a
/// command of a seat that has it runs in its slot, else it runs itself under the lease.
const LEASED_VARIABLE: &str = "DC_LEASE_READWYN_STRANGERS";

/// The program of the leases of [`STRANGERS_POOL`] for one command of the driver, and the
/// mark of a close of the pool that a command of `dc-lease` found. After the mark, no seat,
/// no free, and no image claims the pool again, and a round starts no other code. The
/// clones of a round share the mark.
#[derive(Debug, Clone)]
pub struct Leases {
    /// `dc-lease`, or `None` if it is not on the `PATH`: then each command of a seat runs
    /// without a lease ([`lease_command`]).
    program: Option<String>,
    closed: Arc<AtomicBool>,
}

impl Leases {
    /// The leases of the `PATH`.
    pub fn of_path() -> Leases {
        Leases::of(crate::dc_lease_on_path().then(|| "dc-lease".to_owned()))
    }

    fn of(program: Option<String>) -> Leases {
        Leases {
            program,
            closed: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The note of the owner if `code`, the exit status of a command of `dc-lease`, says
    /// that the owner closed [`STRANGERS_POOL`] (`ryn_land::lease::closed_after`): it sets
    /// the mark.
    fn closed_by(&self, code: Option<i32>) -> Option<String> {
        let program = self.program.as_deref()?;
        ryn_land::lease::closed_after(code, program, STRANGERS_POOL).then(|| {
            self.closed.store(true, Ordering::Relaxed);
            closed_note()
        })
    }

    /// The note of the owner if a command found [`STRANGERS_POOL`] closed.
    fn closed(&self) -> Option<String> {
        self.closed.load(Ordering::Relaxed).then(closed_note)
    }
}

/// The note of a closed [`STRANGERS_POOL`].
fn closed_note() -> String {
    format!(
        "{}: do not retry (dc-lease status {STRANGERS_POOL})",
        ryn_land::lease::owner_closed(STRANGERS_POOL)
    )
}
/// The number of holders, and of VMs of the pool: at most 2 strangers run at one time.
pub const HOLDERS: usize = 2;
/// The snapshot of a VM of the pool that each seat starts from.
const CLEAN: &str = "clean";
/// The number of actions of a stranger.
pub const LIMIT: u32 = 500;
/// The model of a stranger. The JSON result of `claude` names it in `modelUsage`.
pub const MODEL: &str = "claude-opus-5-6";
/// The custom block volumes of the images, and the names of their devices in a seat.
const DRIVES: [(&str, &str); 2] = [("readwyn-kobo", "kobo"), ("readwyn-kindle", "kindle")];
const SETUP_IMAGE: &str = include_str!("../guest/strangers-image.sh");

/// The books of the user (`tools/linux-driver/strangers/books.json`): the folder of the
/// home that each goes to, and its file in the private files (`ryn_test_rules::private`).
/// The Windows seats take the same list (`tools/windows-driver/src/strangers.rs`).
const BOOKS: &str = include_str!("../strangers/books.json");

/// The pairs of [`BOOKS`]: the folder of the home, and the file of the private files.
pub fn books() -> Result<Vec<(String, String)>> {
    let folders: std::collections::BTreeMap<String, Vec<String>> =
        serde_json::from_str(BOOKS).map_err(|e| format!("strangers/books.json: {e}"))?;
    Ok(folders
        .into_iter()
        .flat_map(|(folder, files)| files.into_iter().map(move |f| (folder.clone(), f)))
        .collect())
}

/// The files of the deb package that the image installs, from the repository.
const PACKAGE_FILES: [&str; 12] = [
    "linux/app/com.readwyn.Readwyn.desktop",
    "linux/app/com.readwyn.Readwyn.metainfo.xml",
    "linux/app/com.readwyn.Readwyn.xml",
    "design/brand/linux/readwyn.svg",
    "design/brand/linux/readwyn-16.png",
    "design/brand/linux/readwyn-24.png",
    "design/brand/linux/readwyn-32.png",
    "design/brand/linux/readwyn-48.png",
    "design/brand/linux/readwyn-64.png",
    "design/brand/linux/readwyn-128.png",
    "design/brand/linux/readwyn-256.png",
    "design/brand/linux/readwyn-512.png",
];

/// The folder of the seats and the records of the strangers. Git ignores it.
pub fn folder(repo: &Path) -> PathBuf {
    repo.join(".strangers")
}

/// The VMs of the pool `readwyn-strangers`: the slots of its lease.
pub fn slots() -> Vec<String> {
    (1..=HOLDERS).map(|n| format!("{SEAT_PREFIX}{n}")).collect()
}

/// `vm` if it is a VM of the pool. A command of a seat acts only on a VM of the pool: it
/// never makes, deletes, or changes another instance.
pub fn pool_slot(vm: &str) -> Result<&str> {
    if slots().iter().any(|s| s == vm) {
        Ok(vm)
    } else {
        Err(format!("`{vm}` is not a VM of the pool {STRANGERS_POOL}"))
    }
}

fn valid_code(code: &str) -> Result<()> {
    if !code.is_empty()
        && code.len() <= 24
        && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        Ok(())
    } else {
        Err(format!(
            "`{code}` is not a code: letters, digits, and dashes"
        ))
    }
}

/// The configuration of the strangers: the build container of `READWYN_STRANGERS_BUILD`,
/// else the work container of the lease (`READWYN_LINUX_BUILD`).
fn base_config(config: &Config) -> Config {
    Config {
        vm: config.vm.clone(),
        build: std::env::var("READWYN_STRANGERS_BUILD").unwrap_or_else(|_| config.build.clone()),
        user: User {
            name: config.user.name.clone(),
            id: config.user.id,
        },
        repo: config.repo.clone(),
    }
}

/// The configuration of the strangers for the VM `vm` of the pool.
fn slot_config(base: &Config, vm: &str) -> Config {
    Config {
        vm: vm.to_owned(),
        ..base.clone()
    }
}

pub fn run(config: &Config, args: &[String]) -> Result<i32> {
    let base = base_config(config);
    let leases = Leases::of_path();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // A command of a seat runs itself again under the lease of the holder of the seat
    // (`lease_command`); under the lease, it acts on the slot of the lease. The MCP server,
    // a stranger, and a round take the remote of each seat when they need it: a Windows
    // seat names its own.
    match words.as_slice() {
        ["image"] => image_pool(&leases, &strangers_incus()?, &base),
        ["image", vm] => image_slot(&strangers_incus()?, &base, vm).map(|_| 0),
        ["seat", code, out] if leased() => seat_in_slot(&base, code, Path::new(out)).map(|_| 0),
        ["seat", code, out] => seat(&leases, &base, code, Path::new(out)).map(|_| 0),
        ["shot", code, path] => {
            valid_code(code)?;
            let seat =
                read_seat(&base.repo, code).ok_or_else(|| format!("{code} has no seat file"))?;
            if seat.kind != Kind::Linux {
                return Err(format!("{code} is not a Linux seat"));
            }
            let incus = match &seat.remote {
                Some(remote) => Incus::named(remote),
                None => strangers_incus()?,
            };
            let png = linux_capture(&incus, &seat.vm, "true", 0)?;
            std::fs::write(path, png).map_err(|e| format!("{path}: {e}"))?;
            println!("{path}");
            Ok(0)
        }
        ["free", code] if leased() => clean_slot(code).map(|_| 0),
        ["free", code] => free_seat(&leases, &base, code),
        ["list"] => {
            let incus = strangers_incus()?;
            let remote = format!("{}:", incus.remote());
            incus.run(&[
                "list",
                &remote,
                SEAT_PREFIX,
                "-c",
                "ns4",
                "--format",
                "compact",
            ])?;
            Ok(0)
        }
        ["round", name] => round(&leases, &base, name),
        ["agent", prompt, out] => agent(&base.repo, Path::new(prompt), Path::new(out)),
        ["agent", prompt, out, code] if leased() => {
            agent_in_slot(&base, Path::new(prompt), Path::new(out), code)
        }
        ["agent", prompt, out, code] => {
            agent_of_seat(&leases, &base, Path::new(prompt), Path::new(out), code)
        }
        ["mcp"] => serve(&base.repo).map(|_| 0),
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

/// Builds the release app in the build container, without its debug information, into
/// [`STAGE`]. `image_slot` copies it into [`BIN_DIR`] of each VM of the pool over the
/// network of the server.
fn build(incus: &Incus, base: &Config) -> Result<i32> {
    crate::sync(incus, base)?;
    let script = format!(
        r#"set -euo pipefail
cd {tree}
cargo build --release -p ryn-app --bin readwyn
mkdir -p {stage}
objcopy --strip-debug target/release/readwyn {stage}/readwyn
cd {stage} && sha256sum readwyn >SHA256SUMS
ls -l {stage}"#,
        tree = crate::TREE,
        stage = STAGE
    );
    incus.sh(&base.build, None, &script)
}

/// The binary of the build of `strangers image` in the build container, before the copies.
const STAGE: &str = "/tmp/readwyn-strangers-out";

/// Pushes one file of this Mac to a path of the VM, owned by the user.
fn push_file(incus: &Incus, vm: &str, from: &Path, to: &str) -> Result<()> {
    let target = format!("{}{to}", incus.name(vm));
    let status = Command::new("incus")
        .args([
            "file",
            "push",
            "--create-dirs",
            "--uid",
            "1000",
            "--gid",
            "1000",
        ])
        .arg(from)
        .arg(&target)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("incus file push: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("the copy of {} failed", from.display()))
    }
}

/// The folder of ONNX Runtime of the Linux packages: `.tools/linux-sysroot/x86_64/
/// onnxruntime` of this checkout or of the main checkout of the repository.
fn onnxruntime(repo: &Path) -> Result<PathBuf> {
    let relative = ".tools/linux-sysroot/x86_64/onnxruntime/libonnxruntime.so";
    let mut roots = vec![repo.to_owned()];
    if let Ok(out) = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(repo)
        .output()
    {
        let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        if let Some(main) = common.parent() {
            roots.push(main.to_owned());
        }
    }
    roots
        .iter()
        .map(|r| r.join(relative))
        .find(|p| p.exists())
        .ok_or_else(|| "no ONNX Runtime for x86_64; run tools/fetch-linux-sysroot x86_64".into())
}

/// Sets up the VM `base.vm` of the pool: the app as the deb package installs it, the books
/// in the home of the user, and the calibre library. Then stops the VM, so that its
/// snapshot `clean` is of a stopped VM.
fn image(incus: &Incus, base: &Config) -> Result<()> {
    let vm = &base.vm;
    incus.up(vm, Duration::from_secs(300))?;
    let package = "/tmp/readwyn-package";
    for file in PACKAGE_FILES {
        let from = base.repo.join(file);
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        push_file(incus, vm, &from, &format!("{package}/{name}"))?;
    }
    push_file(
        incus,
        vm,
        &onnxruntime(&base.repo)?,
        &format!("{package}/libonnxruntime.so"),
    )?;
    let script = SETUP_IMAGE
        .replace("__USER__", &base.user.name)
        .replace("__BIN_DIR__", BIN_DIR)
        .replace("__PACKAGE__", package);
    incus.sh_ok(vm, None, &script)?;
    let home = base.user.home();
    // The books are private files: they come from the store of this machine, which the
    // fetch fills first if they are missing.
    let private = ryn_test_rules::private::fetch(&base.repo)?;
    for (folder, file) in books()? {
        let from = private.join(&file);
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        push_file(incus, vm, &from, &format!("{home}/{folder}/{name}"))?;
    }
    let calibre = std::env::var("STRANGERS_CALIBRE").map_or_else(
        |_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("kobo/Calibre Library"),
        PathBuf::from,
    );
    crate::push_folder(
        incus,
        vm,
        Some(&base.user),
        &calibre,
        &format!("{home}/Calibre Library"),
    )?;
    incus.sh_ok(
        vm,
        None,
        &format!(
            "chown -R {0}:{0} {1} && sync",
            base.user.name,
            shell::quote(&home)
        ),
    )?;
    incus.run(&["stop", &incus.name(vm)])
}

/// `strangers image`: builds the app in the build container, then makes the image of each
/// VM of the pool in turn ([`image_slot`]), under a lease of the holder `seat-1` that
/// prefers that VM. A VM that another holder holds keeps its old image: run `strangers
/// image` again when it is free. No seat of this checkout may be in use.
fn image_pool(leases: &Leases, incus: &Incus, base: &Config) -> Result<i32> {
    let seated = reserved_codes(&base.repo);
    if !seated.is_empty() {
        return Err(format!(
            "the seats of {} are in use: free them first",
            seated.join(", ")
        ));
    }
    let code = build(incus, base)?;
    if code != 0 {
        return Ok(code);
    }
    let holder = holder_name(0);
    let dir = holder_repo(&base.repo, &holder)?;
    let mut failed = Vec::new();
    for vm in slots() {
        // A claim keeps the VM that the holder holds: the lease ends first, so that the
        // claim of this run prefers `vm`.
        release(leases, &dir);
        let words = vec!["image".to_owned(), vm.clone()];
        let status = lease_command(leases, &base.repo, &holder, Some(&vm), &words)?
            .status()
            .map_err(|e| format!("dc-lease: {e}"))?;
        release(leases, &dir);
        if let Some(note) = leases.closed_by(status.code()) {
            return Err(note);
        }
        if !status.success() {
            failed.push(vm);
        }
    }
    if failed.is_empty() {
        println!("a new snapshot {CLEAN} of each VM of the pool");
        Ok(0)
    } else {
        eprintln!(
            "no new image of {}: run `strangers image` again",
            failed.join(", ")
        );
        Ok(1)
    }
}

/// `strangers image VM` under the lease of the VM: restores the snapshot `clean` if the VM
/// has one, so that nothing of a stranger stays, copies the app of [`STAGE`] into
/// [`BIN_DIR`] of the VM, sets the VM up ([`image`]), and makes its snapshot `clean` again.
fn image_slot(incus: &Incus, base: &Config, vm: &str) -> Result<()> {
    let vm = pool_slot(vm)?;
    let held = leased_slot()?;
    if held != vm {
        return Err(format!(
            "the lease holds {held}, not {vm}: another holder has {vm}"
        ));
    }
    if has_snapshot(incus, vm, CLEAN)? {
        again(
            "the restore of the snapshot clean",
            || false,
            || run_words(incus, &restore_words(incus, vm)),
        )?;
    }
    let config = slot_config(base, vm);
    crate::install_files(incus, &config, STAGE, "readwyn SHA256SUMS")?;
    image(incus, &config)?;
    again(
        "the snapshot clean",
        || false,
        || run_words(incus, &snapshot_words(incus, vm)),
    )?;
    println!("{vm}: a new snapshot {CLEAN}");
    Ok(())
}

/// The name of a holder: `seat-1` or `seat-2`.
pub fn holder_name(index: usize) -> String {
    format!("seat-{}", index + 1)
}

/// The folder of a holder. A lease of `dc-lease` belongs to a git checkout and gives it one
/// VM of a pool, so each seat that runs at one time needs a checkout of its own: the holder
/// is a git repository without files (docs/platforms/vm-linux.md, "The pool and the holders").
pub fn holder_dir(repo: &Path, holder: &str) -> PathBuf {
    folder(repo).join("holders").join(holder)
}

/// The folder of a holder, as a git repository: `git init` makes it the first time.
fn holder_repo(repo: &Path, holder: &str) -> Result<PathBuf> {
    let dir = holder_dir(repo, holder);
    if !dir.join(".git").exists() {
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let status = Command::new("git")
            .args(["init", "-q"])
            .arg(&dir)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("git init: {e}"))?;
        if !status.success() {
            return Err(format!("git init {} failed", dir.display()));
        }
    }
    Ok(dir)
}

/// The VM of a holder without the lease tool: `seat-N` uses `readwyn-stranger-N`.
pub fn unleased_slot(holder: &str) -> Option<String> {
    (0..HOLDERS)
        .position(|i| holder_name(i) == holder)
        .and_then(|i| slots().into_iter().nth(i))
}

/// The reservation file of the holder `index`: the code of the seat that uses the holder.
fn reservation(repo: &Path, index: usize) -> PathBuf {
    folder(repo)
        .join("holders")
        .join(format!("{}.code", holder_name(index)))
}

/// The code of the reservation of each holder, `None` for a free holder.
fn reservations(repo: &Path) -> Vec<Option<String>> {
    (0..HOLDERS)
        .map(|i| {
            std::fs::read_to_string(reservation(repo, i))
                .ok()
                .map(|t| t.trim().to_owned())
        })
        .collect()
}

/// The holder of `code` among the reservations `taken` (by holder): the holder that the
/// code has, else the first free holder. A reservation that is being written (empty) is
/// taken.
pub fn holder_for(code: &str, taken: &[Option<String>]) -> Option<usize> {
    taken
        .iter()
        .position(|t| t.as_deref() == Some(code))
        .or_else(|| taken.iter().position(Option::is_none))
}

/// Reserves a holder for `code` ([`holder_for`]) until the free of its seat. A new
/// reservation file is made only if it does not exist (`create_new`), so two seats that
/// start at one time, in one process or in two, never get the same holder. If a code
/// holds each holder, one more seat fails: free a seat first.
pub fn reserve(repo: &Path, code: &str) -> Result<String> {
    let dir = folder(repo).join("holders");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for _ in 0..=HOLDERS {
        let taken = reservations(repo);
        let index = holder_for(code, &taken).ok_or_else(|| {
            format!("the {HOLDERS} holders of the strangers are in use: free a seat first")
        })?;
        if taken.get(index).and_then(Option::as_deref) == Some(code) {
            return Ok(holder_name(index));
        }
        let file = reservation(repo, index);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
        {
            Ok(mut handle) => {
                handle
                    .write_all(code.as_bytes())
                    .map_err(|e| format!("{}: {e}", file.display()))?;
                return Ok(holder_name(index));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", file.display())),
        }
    }
    Err("the holders changed while this seat chose one: try again".into())
}

/// The holder that `code` reserved, if any.
pub fn reserved_holder(repo: &Path, code: &str) -> Option<String> {
    reservations(repo)
        .iter()
        .position(|t| t.as_deref() == Some(code))
        .map(holder_name)
}

/// The codes that hold a holder, in the order of the holders.
pub fn reserved_codes(repo: &Path) -> Vec<String> {
    reservations(repo)
        .into_iter()
        .flatten()
        .filter(|c| !c.is_empty())
        .collect()
}

/// Ends the reservation of `holder` if `code` holds it.
pub fn unreserve(repo: &Path, holder: &str, code: &str) {
    for index in 0..HOLDERS {
        let file = reservation(repo, index);
        if holder_name(index) == holder
            && std::fs::read_to_string(&file).is_ok_and(|t| t.trim() == code)
        {
            let _ = std::fs::remove_file(&file);
        }
    }
}

/// The words of `dc-lease` that run `program strangers ARGS` under the lease of the holder
/// in `dir`: `dc-lease run` claims a VM of the pool (or keeps the VM of the holder), names
/// it in [`SLOT_VARIABLE`], and renews the lease while the command runs.
pub fn lease_run_words(dir: &Path, program: &Path, args: &[String]) -> Vec<String> {
    let mut words: Vec<String> = vec![
        "run".into(),
        STRANGERS_POOL.into(),
        "--repo".into(),
        dir.display().to_string(),
        "--".into(),
        program.display().to_string(),
        "strangers".into(),
    ];
    words.extend(args.iter().cloned());
    words
}

/// The words of `dc-lease` that keep the VM of the holder in `dir` without a wait in the
/// queue: the claim exits with 75 if the holder has no VM and none is free.
pub fn claim_words(dir: &Path) -> Vec<String> {
    vec![
        "claim".into(),
        STRANGERS_POOL.into(),
        "--no-wait".into(),
        "--repo".into(),
        dir.display().to_string(),
    ]
}

/// The words of `dc-lease` that end the lease of the holder in `dir`.
pub fn release_words(dir: &Path) -> Vec<String> {
    vec![
        "release".into(),
        STRANGERS_POOL.into(),
        "--repo".into(),
        dir.display().to_string(),
    ]
}

/// True if this process runs under a lease of the pool (or as its stand-in without the
/// lease tool): a command of a seat then acts on [`leased_slot`].
fn leased() -> bool {
    std::env::var(LEASED_VARIABLE).is_ok_and(|v| !v.is_empty())
}

/// The VM of the lease of this process.
fn leased_slot() -> Result<String> {
    std::env::var(SLOT_VARIABLE)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("no VM of the pool {STRANGERS_POOL}: {SLOT_VARIABLE} is not set"))
}

/// The command that runs this program with `strangers ARGS` under the lease of `holder`
/// (`dc-lease run`, [`lease_run_words`]). `prefer` names the VM that the claim takes if it
/// is free. Without `dc-lease` on the PATH, the command runs without a lease, on `prefer`
/// or on the VM of the number of the holder ([`unleased_slot`]). The command does not take
/// [`SLOT_VARIABLE`] and `LEASED_VARIABLE` from the caller: a variable of the caller must
/// not choose the VM.
fn lease_command(
    leases: &Leases,
    repo: &Path,
    holder: &str,
    prefer: Option<&str>,
    args: &[String],
) -> Result<Command> {
    let dir = holder_repo(repo, holder)?;
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let mut command = if let Some(program) = &leases.program {
        let mut command = Command::new(program);
        command
            .args(lease_run_words(&dir, &me, args))
            .env_remove(LEASED_VARIABLE);
        match prefer {
            Some(vm) => command.env(SLOT_VARIABLE, vm),
            None => command.env_remove(SLOT_VARIABLE),
        };
        command
    } else {
        let vm = prefer
            .map(str::to_owned)
            .or_else(|| unleased_slot(holder))
            .ok_or_else(|| format!("the holder {holder} has no VM of the pool"))?;
        let mut command = Command::new(&me);
        command
            .arg("strangers")
            .args(args)
            .env(LEASED_VARIABLE, "unleased")
            .env(SLOT_VARIABLE, vm);
        command
    };
    command.stdin(Stdio::null());
    Ok(command)
}

/// `dc-lease claim --no-wait` for the holder in `dir`: true if the holder holds a VM after
/// it (also without `dc-lease`), false if it has none and none is free. A closed pool
/// gives the note of the owner, and after the mark of a close the claim does not run.
fn claim_now(leases: &Leases, dir: &Path) -> Result<bool> {
    let Some(program) = &leases.program else {
        return Ok(true);
    };
    if let Some(note) = leases.closed() {
        return Err(note);
    }
    let out = Command::new(program)
        .args(claim_words(dir))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("dc-lease: {e}"))?;
    if let Some(note) = leases.closed_by(out.status.code()) {
        return Err(note);
    }
    match out.status.code() {
        Some(0) => Ok(true),
        Some(ryn_land::lease::NO_FREE_SLOT) => Ok(false),
        _ => Err(format!(
            "dc-lease claim: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// Ends the lease of the holder in `dir` (`dc-lease release`). Without `dc-lease`, there is
/// no lease.
fn release(leases: &Leases, dir: &Path) {
    let Some(program) = &leases.program else {
        return;
    };
    let status = Command::new(program)
        .args(release_words(dir))
        .stdin(Stdio::null())
        .status();
    if !status.is_ok_and(|s| s.success()) {
        eprintln!(
            "lease: the release of {STRANGERS_POOL} for {} failed; the lease ends 10 minutes after the last command",
            dir.display()
        );
    }
}

/// Runs `incus WORDS`.
fn run_words(incus: &Incus, words: &[String]) -> Result<()> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    incus.run(&words)
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

/// The words of `incus` that restore the snapshot `clean` of a VM of the pool.
pub fn restore_words(incus: &Incus, vm: &str) -> Vec<String> {
    strings(&["snapshot", "restore", &incus.name(vm), CLEAN])
}

/// The words of `incus` that make the snapshot `clean` of a VM, in place of the old one.
pub fn snapshot_words(incus: &Incus, vm: &str) -> Vec<String> {
    strings(&["snapshot", "create", &incus.name(vm), CLEAN, "--reuse"])
}

/// The words of `incus` that stop a VM of the pool at once: the next seat restores it.
pub fn stop_words(incus: &Incus, vm: &str) -> Vec<String> {
    strings(&["stop", &incus.name(vm), "--force"])
}

/// The clone of the volume of a drive for the VM `vm`.
pub fn drive_clone(vm: &str, device: &str) -> String {
    format!("{vm}-{device}")
}

/// The drive `device` of the VM `vm`: a clone of the image volume `volume`, plugged in as
/// a USB disk (`ryn_incus::drive`).
pub fn drive<'a>(incus: &'a Incus, vm: &str, volume: &str, device: &str) -> Drive<'a> {
    Drive {
        incus,
        vm: vm.to_owned(),
        device: device.to_owned(),
        volume: volume.to_owned(),
        clone: drive_clone(vm, device),
    }
}

/// True if the list of the names of the snapshots of an instance (one on each line) has
/// `name`.
pub fn has_snapshot_in(list: &str, name: &str) -> bool {
    list.lines().any(|line| line.trim() == name)
}

/// True if the VM has the snapshot `name`. A dropped call is tried again.
fn has_snapshot(incus: &Incus, vm: &str, name: &str) -> Result<bool> {
    let mut last = String::new();
    for _ in 0..3 {
        let out = Command::new("incus")
            .args([
                "snapshot",
                "list",
                &incus.name(vm),
                "--format",
                "csv",
                "--columns",
                "n",
            ])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("incus: {e}"))?;
        if out.status.success() {
            return Ok(has_snapshot_in(&String::from_utf8_lossy(&out.stdout), name));
        }
        last = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        std::thread::sleep(Duration::from_secs(5));
    }
    Err(format!("the snapshots of {vm}: {last}"))
}

/// The mean brightness of the screen of a seat (0 to 65535), on the standard output.
const BRIGHTNESS: &str = r#"export DISPLAY=:0 XAUTHORITY=$XDG_RUNTIME_DIR/gdm/Xauthority
import -silent -window root /tmp/seat-brightness.png && identify -format '%[mean]' /tmp/seat-brightness.png"#;

/// The mean under which a screen is dark: the black screen of a seat had 85.6667, a
/// desktop has more than 10000.
const DARK: f64 = 2000.0;

/// True if the mean brightness `text` (of [`BRIGHTNESS`]) is a dark screen.
pub fn dark(text: &str) -> bool {
    text.trim().parse::<f64>().is_ok_and(|mean| mean < DARK)
}

/// Makes sure that the screen of a seat draws the desktop. The session of a seat can paint
/// one dark colour, also at the right mode; a new session draws it. While the screen is
/// dark, it restarts `gdm3`, waits for the session, and sets the screen again: at most three
/// times.
fn wake(incus: &Incus, config: &Config, width: u32, height: u32) -> Result<()> {
    for _ in 0..4 {
        let mean = incus
            .sh_output(&config.vm, Some(&config.user), BRIGHTNESS)
            .unwrap_or_default();
        if !mean.trim().is_empty() && !dark(&mean) {
            return Ok(());
        }
        if dark(&mean) {
            eprintln!(
                "{}: a dark screen ({}), a new session",
                config.vm,
                mean.trim()
            );
            let _ = incus.sh(&config.vm, None, "systemctl restart gdm3");
            std::thread::sleep(Duration::from_secs(15));
            if !session_ready(incus, config, Duration::from_secs(300)) {
                continue;
            }
            let _ = crate::screen_size(incus, config, width, height);
        }
        std::thread::sleep(Duration::from_secs(5));
    }
    Err(format!("the screen of {} stays dark", config.vm))
}

/// `strangers seat CODE OUT`: reserves a holder for the code ([`reserve`]), then runs
/// itself under the lease of the holder ([`lease_command`]): the lease gives a VM of the
/// pool, and [`seat_in_slot`] makes it the seat. A code whose seat is not freed gets no
/// second seat.
fn seat(leases: &Leases, base: &Config, code: &str, out: &Path) -> Result<()> {
    valid_code(code)?;
    if let Some(seat) = read_seat(&base.repo, code)
        && !seat.freed
    {
        return Err(format!(
            "{code} has a seat on {}; run `strangers free {code}` first",
            seat.vm
        ));
    }
    let holder = reserve(&base.repo, code)?;
    let out = std::path::absolute(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let words = vec![
        "seat".to_owned(),
        code.to_owned(),
        out.display().to_string(),
    ];
    let status = lease_command(leases, &base.repo, &holder, None, &words)?
        .status()
        .map_err(|e| format!("dc-lease: {e}"))?;
    if let Some(note) = leases.closed_by(status.code()) {
        return Err(note);
    }
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "the seat of {code} on the holder {holder} ended with {status}"
        ))
    }
}

/// The seat of a code in the VM of the lease of its holder: restores the snapshot `clean`
/// of the VM, starts it, waits for its desktop session and a screen that is not black, sets
/// the screen to 1280 × 800, plugs in clones of the Kobo and the Kindle images as USB
/// drives, and writes `.strangers/seats/<CODE>.json` with the VM and the holder. It never
/// makes or deletes a VM. Each seat starts with the first run of the app, because the seat
/// restores the snapshot `clean`. The
/// drives are ZFS clones of the volumes `readwyn-kobo` and `readwyn-kindle`
/// (`docs/platforms/vm-windows.md`, "Kobo and Kindle").
fn seat_in_slot(base: &Config, code: &str, out: &Path) -> Result<()> {
    valid_code(code)?;
    let vm = leased_slot()?;
    let vm = pool_slot(&vm)?.to_owned();
    let incus = strangers_incus()?;
    let holder = reserve(&base.repo, code)?;
    if !has_snapshot(&incus, &vm, CLEAN)? {
        return Err(format!(
            "{vm} has no snapshot {CLEAN}; run `strangers image`"
        ));
    }
    again(
        "the restore of the snapshot clean",
        || false,
        || run_words(&incus, &restore_words(&incus, &vm)),
    )?;
    // The snapshot has no drives. A clone that an older seat of this VM left goes.
    unplug_drives(&incus, &vm)?;
    // Other projects use the memory of the server too: `STRANGERS_MEMORY=3GiB` gives
    // smaller seats, and a pool of 2 runs fewer at one time.
    if let Ok(memory) = std::env::var("STRANGERS_MEMORY") {
        let limit = format!("limits.memory={memory}");
        again(
            "the memory",
            || false,
            || incus.run(&["config", "set", &incus.name(&vm), &limit]),
        )?;
    }
    again(
        "the start",
        || false,
        || incus.up(&vm, Duration::from_secs(300)),
    )?;
    let config = slot_config(base, &vm);
    if !session_ready(&incus, &config, Duration::from_secs(300)) {
        return Err(format!("the desktop session of {vm} did not start"));
    }
    let (width, height) = (input::WIDTH as u32, input::HEIGHT as u32);
    again(
        "the screen mode",
        || false,
        || crate::screen_size(&incus, &config, width, height),
    )?;
    wake(&incus, &config, width, height)?;
    for (volume, device) in DRIVES {
        let drive = drive(&incus, &vm, volume, device);
        if !drive.has_volume() {
            eprintln!("no volume {volume}: the seat has no {device}");
            continue;
        }
        drive.insert()?;
    }
    std::thread::sleep(Duration::from_secs(10));
    let seats = folder(&base.repo).join("seats");
    std::fs::create_dir_all(&seats).map_err(|e| format!("{}: {e}", seats.display()))?;
    let out = std::path::absolute(out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let file = seats.join(format!("{code}.json"));
    let text = SeatFile {
        kind: Kind::Linux,
        vm: vm.clone(),
        remote: Some(incus.remote().to_owned()),
        out: out.clone(),
        holder: Some(holder.clone()),
        freed: false,
    }
    .to_json()
    .to_string();
    std::fs::write(&file, format!("{text}\n")).map_err(|e| format!("{}: {e}", file.display()))?;
    println!(
        "{code}: {vm} (holder {holder}), record in {}",
        out.display()
    );
    Ok(())
}

/// Unplugs the drives of a VM of the pool and deletes their clones.
fn unplug_drives(incus: &Incus, vm: &str) -> Result<()> {
    for (volume, device) in DRIVES {
        drive(incus, vm, volume, device).remove()?;
    }
    Ok(())
}

/// The seat file of a code, if it exists and reads.
fn read_seat(repo: &Path, code: &str) -> Option<SeatFile> {
    let file = folder(repo).join("seats").join(format!("{code}.json"));
    std::fs::read(file)
        .ok()
        .and_then(|bytes| seat_file::parse(&bytes).ok())
}

/// The driver of the Windows VMs, relative to the repository. A Windows seat runs each step
/// in its VM through it, under the lease of the checkout (docs/platforms/vm-linux.md, "A Windows
/// seat").
const WINDOWS_DRIVER: &str = "tools/readwyn-windows";

/// The program of the Windows driver: the build of `tools/readwyn-windows` (`ryn-windows`
/// of the target folder), else the wrapper, which builds it. An action does not build: a
/// tree that does not compile while a stranger works must not stop the stranger.
fn windows_driver(repo: &Path) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join("target"));
    let program = target.join("release").join("ryn-windows");
    if program.is_file() {
        program
    } else {
        repo.join(WINDOWS_DRIVER)
    }
}

/// `strangers free CODE`: a Windows seat goes back to the pool through the Windows driver
/// (`tools/readwyn-windows strangers free CODE`), and a Linux seat goes back to the pool
/// `readwyn-strangers` ([`free`]).
fn free_seat(leases: &Leases, base: &Config, code: &str) -> Result<i32> {
    valid_code(code)?;
    match read_seat(&base.repo, code) {
        Some(seat) if seat.kind == Kind::Windows => {
            let mut command = Command::new(windows_driver(&base.repo));
            command
                .args(["strangers", "free", code])
                .env("READWYN_WIN_VM", &seat.vm);
            if let Some(remote) = &seat.remote {
                command.env("READWYN_INCUS_REMOTE", remote);
            }
            let status = command
                .stdin(Stdio::null())
                .status()
                .map_err(|e| format!("{WINDOWS_DRIVER}: {e}"))?;
            Ok(status.code().unwrap_or(1))
        }
        _ => free(leases, base, code).map(|_| 0),
    }
}

/// The free of a Linux seat. The holder of the seat keeps the VM of its lease without a
/// wait in the queue (`dc-lease claim --no-wait`), and its VM goes back to the pool under
/// that lease ([`clean_slot`]). Then the lease ends (`dc-lease release`), the holder is
/// free for the next code, and the seat file gets `"freed": true`. If the holder lost its
/// VM to another holder, the claim gives it another free VM or none: the VM of the other
/// holder stays as it is. The VM is never deleted. After the mark of a close of the pool,
/// the free makes no claim: the seat stays, for a free after the pool opens.
fn free(leases: &Leases, base: &Config, code: &str) -> Result<()> {
    valid_code(code)?;
    let seat = read_seat(&base.repo, code);
    let reserved = reserved_holder(&base.repo, code);
    if seat.as_ref().is_some_and(|s| s.freed) && reserved.is_none() {
        println!("the seat of {code} is freed");
        return Ok(());
    }
    let holder = reserved.or_else(|| seat.as_ref().and_then(|s| s.holder.clone()));
    let Some(holder) = holder else {
        eprintln!("{code} holds no VM of the pool");
        return mark_freed(&base.repo, code);
    };
    let dir = holder_repo(&base.repo, &holder)?;
    let holds = claim_now(leases, &dir);
    let cleaned = match holds {
        Ok(true) => {
            let words = vec!["free".to_owned(), code.to_owned()];
            lease_command(leases, &base.repo, &holder, None, &words).and_then(|mut command| {
                let status = command.status().map_err(|e| format!("dc-lease: {e}"))?;
                if let Some(note) = leases.closed_by(status.code()) {
                    Err(note)
                } else if status.success() {
                    Ok(())
                } else {
                    Err(format!("the free of the VM of {code} ended with {status}"))
                }
            })
        }
        Ok(false) => {
            eprintln!("the holder {holder} of {code} holds no VM of the pool: no VM to free");
            Ok(())
        }
        Err(e) => Err(e),
    };
    release(leases, &dir);
    cleaned?;
    unreserve(&base.repo, &holder, code);
    mark_freed(&base.repo, code)
}

/// `strangers free CODE` under the lease of the holder: stops the VM of the lease, unplugs
/// its drives, and deletes their clones. The next seat restores the snapshot `clean`.
fn clean_slot(code: &str) -> Result<()> {
    valid_code(code)?;
    let vm = leased_slot()?;
    let vm = pool_slot(&vm)?;
    let incus = strangers_incus()?;
    again(
        "the stop of the VM",
        || incus.state(vm).as_deref() != Some("Running"),
        || run_words(&incus, &stop_words(&incus, vm)),
    )?;
    unplug_drives(&incus, vm)?;
    println!("{code}: {vm} is free");
    Ok(())
}

/// Writes `"freed": true` into the seat file of a code, if it has one.
fn mark_freed(repo: &Path, code: &str) -> Result<()> {
    let file = folder(repo).join("seats").join(format!("{code}.json"));
    if let Ok(bytes) = std::fs::read(&file) {
        let mut seat: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or(json!({}));
        seat["freed"] = json!(true);
        std::fs::write(&file, format!("{seat}\n"))
            .map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

/// The agent of a stranger process, for `claude --agents`: the body of
/// `tools/linux-driver/strangers/stranger.md` as its prompt, and only the tools of the server `computer`.
pub fn agent_definition(text: &str) -> Result<serde_json::Value> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("the agent file has no frontmatter")?;
    let end = rest
        .find("\n---\n")
        .ok_or("the frontmatter of the agent file has no end")?;
    let body = rest[end + 5..].trim();
    Ok(json!({"stranger": {
        "description": "A new user of a computer",
        "prompt": body,
        "tools": ["mcp__computer__*"],
        "omitClaudeMd": true,
    }}))
}

/// The arguments of `claude` for a stranger. The process starts in an empty folder outside
/// the repository, loads only the settings of that folder (none), no auto-memory, no
/// CLAUDE.md or AGENTS.md, and no MCP server other than `computer`: no instruction or
/// memory of the repository, and no connected account of the owner.
///
/// Without these arguments and the desk, a `claude -p` process with `--agent stranger`
/// loads the global `~/.claude/CLAUDE.md` (it names Readwyn and the build server), the
/// connectors of the claude.ai account with the addresses of the owner, and the
/// auto-memory, and its environment names the worktree. `omitClaudeMd` of the agent file
/// does not apply to the agent of the process.
pub fn claude_args(agents: &Path, mcp: &Path, prompt: &str) -> Vec<String> {
    let settings = json!({
        "autoMemoryEnabled": false,
        "claudeMdExcludes": ["**/CLAUDE.md", "**/AGENTS.md"],
    });
    let mut args: Vec<String> = ["-p", "--model", MODEL, "--agent", "stranger", "--agents"]
        .map(String::from)
        .to_vec();
    args.push(agents.display().to_string());
    args.extend(["--setting-sources", "project", "--settings"].map(String::from));
    args.push(settings.to_string());
    args.extend(["--strict-mcp-config", "--mcp-config"].map(String::from));
    args.push(mcp.display().to_string());
    args.extend(
        [
            "--allowedTools",
            "mcp__computer__*",
            "--max-turns",
            "1500",
            "--output-format",
            "json",
        ]
        .map(String::from),
    );
    args.push(prompt.to_owned());
    args
}

/// The empty folder where a stranger process starts (`STRANGERS_DESK`, default
/// `~/.cache/strangers-desk`). Its parent holds the files of the agent and the server.
fn desk() -> Result<PathBuf> {
    let desk = match std::env::var("STRANGERS_DESK") {
        Ok(path) => PathBuf::from(path),
        Err(_) => PathBuf::from(std::env::var("HOME").map_err(|_| "no HOME")?)
            .join(".cache/strangers-desk"),
    };
    std::fs::create_dir_all(&desk).map_err(|e| format!("{}: {e}", desk.display()))?;
    Ok(desk)
}

/// Runs one stranger: `claude` with the prompt of the file `prompt`, from the desk. The
/// JSON result of `claude` goes to the file `out`.
fn agent(repo: &Path, prompt: &Path, out: &Path) -> Result<i32> {
    let desk = desk()?;
    let parent = desk.parent().ok_or("the desk has no parent")?;
    let file = repo.join("tools/linux-driver/strangers/stranger.md");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let agents = parent.join("strangers-agents.json");
    std::fs::write(&agents, agent_definition(&text)?.to_string())
        .map_err(|e| format!("{}: {e}", agents.display()))?;
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let mcp = parent.join("strangers-mcp.json");
    let servers = json!({"mcpServers": {"computer": {
        "type": "stdio",
        "command": me,
        "args": ["strangers", "mcp"],
    }}});
    std::fs::write(&mcp, servers.to_string()).map_err(|e| format!("{}: {e}", mcp.display()))?;
    let text = std::fs::read_to_string(prompt).map_err(|e| format!("{}: {e}", prompt.display()))?;
    let output = std::fs::File::create(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let status = Command::new("claude")
        .args(claude_args(&agents, &mcp, text.trim()))
        .current_dir(&desk)
        .stdin(Stdio::null())
        .stdout(output)
        .status()
        .map_err(|e| format!("claude: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

/// `strangers agent PROMPT OUT CODE`: the stranger of a Linux seat runs under the lease of
/// the holder of the seat, so that the lease of its VM stays while the stranger works
/// (`dc-lease run` renews it). The stranger of a Windows seat runs as [`agent`]: each of
/// its actions takes the lease of the checkout.
///
/// The lease ends 10 minutes after the end of the last command of the holder: start the
/// stranger at once after its seat, as `strangers round` does. A stranger of a Linux seat
/// that runs without CODE holds no lease, and after 10 minutes another holder can take its
/// VM.
fn agent_of_seat(
    leases: &Leases,
    base: &Config,
    prompt: &Path,
    out: &Path,
    code: &str,
) -> Result<i32> {
    valid_code(code)?;
    let seat = read_seat(&base.repo, code).ok_or_else(|| format!("{code} has no seat file"))?;
    if seat.kind == Kind::Windows {
        return agent(&base.repo, prompt, out);
    }
    if seat.freed {
        return Err(format!("the seat of {code} is freed"));
    }
    let holder = seat
        .holder
        .ok_or_else(|| format!("the seat of {code} names no holder"))?;
    let absolute = |path: &Path| {
        std::path::absolute(path)
            .map(|p| p.display().to_string())
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let words = vec![
        "agent".to_owned(),
        absolute(prompt)?,
        absolute(out)?,
        code.to_owned(),
    ];
    let status = lease_command(leases, &base.repo, &holder, None, &words)?
        .status()
        .map_err(|e| format!("dc-lease: {e}"))?;
    if let Some(note) = leases.closed_by(status.code()) {
        return Err(note);
    }
    Ok(status.code().unwrap_or(1))
}

/// The stranger of a Linux seat under the lease of its holder: it starts only if the lease
/// still holds the VM of the seat. A holder that lost its VM gets another VM, which is not
/// the seat.
fn agent_in_slot(base: &Config, prompt: &Path, out: &Path, code: &str) -> Result<i32> {
    valid_code(code)?;
    let vm = leased_slot()?;
    let seat = read_seat(&base.repo, code).ok_or_else(|| format!("{code} has no seat file"))?;
    if seat.vm != vm {
        return Err(format!(
            "the lease holds {vm}, not {} of the seat of {code}: the seat is lost; free it and seat {code} again",
            seat.vm
        ));
    }
    agent(&base.repo, prompt, out)
}

/// The folder of the record of a stranger of a round: the code without the round.
pub fn code_folder(dir: &Path, round: &str, code: &str) -> PathBuf {
    let name = code
        .strip_prefix(round)
        .and_then(|c| c.strip_prefix('-'))
        .unwrap_or(code);
    dir.join(name)
}

/// The codes of `order.txt` of the folder of a round whose record has no `state.json`.
pub fn pending(dir: &Path, round: &str) -> Result<Vec<String>> {
    let file = dir.join("order.txt");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .filter(|c| !code_folder(dir, round, c).join("state.json").exists())
        .map(str::to_owned)
        .collect())
}

/// The number of strangers that run at one time: the file `pool` of the round (at most
/// [`HOLDERS`], the VMs of the pool), default 2. The file is read before each start, so a
/// round can shrink or grow while it runs.
fn pool_size(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("pool"))
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(2)
        .min(HOLDERS)
}

/// The remote of the strangers: `READWYN_INCUS_REMOTE` (the lease of a pool sets it), else
/// `READWYN_STRANGERS_REMOTE`. The strangers never take the default remote of the client,
/// so that no seat goes to a server by chance (docs/platforms/vm-linux.md, "The strangers").
pub fn remote_of(lease: Option<String>, own: Option<String>) -> Result<String> {
    lease
        .filter(|r| !r.is_empty())
        .or(own.filter(|r| !r.is_empty()))
        .ok_or_else(|| "set READWYN_STRANGERS_REMOTE to the Incus remote of the strangers".into())
}

/// The client of the remote of the strangers ([`remote_of`]).
pub fn strangers_incus() -> Result<Incus> {
    let remote = remote_of(
        std::env::var("READWYN_INCUS_REMOTE").ok(),
        std::env::var("READWYN_STRANGERS_REMOTE").ok(),
    )?;
    Ok(Incus::named(&remote))
}

/// Runs one stranger of a round: its seat (a second try after a failure), the stranger
/// with the prompt `<code>.prompt.md` under the lease of the holder of the seat, and the
/// free of the seat.
fn run_stranger(
    leases: &Leases,
    base: &Config,
    dir: &Path,
    round: &str,
    code: &str,
) -> Result<String> {
    let out = code_folder(dir, round, code);
    let mut seated = Err(String::new());
    for _ in 0..2 {
        seated = seat(leases, base, code, &out);
        // A closed pool: no free and no second seat claims it again.
        if seated.is_ok() || leases.closed().is_some() {
            break;
        }
        let _ = free(leases, base, code);
    }
    seated.map_err(|e| format!("{code}: the seat failed: {e}"))?;
    let prompt = dir.join(format!("{code}.prompt.md"));
    let status = agent_of_seat(leases, base, &prompt, &out.join("agent.json"), code);
    let freed = free(leases, base, code);
    let state = std::fs::read_to_string(out.join("state.json")).unwrap_or_default();
    let status = status?;
    freed?;
    Ok(format!("{code}: claude exit {status}, {}", state.trim()))
}

/// `strangers round ROUND`: runs each pending code of `.strangers/rounds/ROUND/order.txt`,
/// at most `pool` at one time, and prints one line when each ends. A round, `shot`, and
/// `list` take only Linux seats: a Windows seat has no calibre library. A stranger that saw
/// only a black screen never saw Readwyn: a new stranger takes its area.
fn round(leases: &Leases, base: &Config, round: &str) -> Result<i32> {
    round_with(
        leases,
        base,
        round,
        Duration::from_secs(30),
        Duration::from_secs(20),
    )
}

/// [`round`] with the pause `start` after the start of each stranger, and the pause `wait`
/// between two looks for a free place.
fn round_with(
    leases: &Leases,
    base: &Config,
    round: &str,
    start: Duration,
    wait: Duration,
) -> Result<i32> {
    valid_code(round)?;
    let dir = folder(&base.repo).join("rounds").join(round);
    let codes = pending(&dir, round)?;
    println!("round {round}: {} strangers", codes.len());
    let mut running: Vec<std::thread::JoinHandle<()>> = Vec::new();
    'codes: for code in codes {
        loop {
            // A closed pool: the codes left keep their place for the next round. A stranger
            // that ended set the mark before its end.
            running.retain(|h| !h.is_finished());
            if let Some(note) = leases.closed() {
                println!("round {round}: stopped before {code}: {note}");
                break 'codes;
            }
            if running.len() < pool_size(&dir) {
                break;
            }
            std::thread::sleep(wait);
        }
        valid_code(&code)?;
        let (leases, base, dir, round) =
            (leases.clone(), base.clone(), dir.clone(), round.to_owned());
        running.push(std::thread::spawn(move || {
            match run_stranger(&leases, &base, &dir, &round, &code) {
                Ok(line) => println!("{line}"),
                Err(e) => println!("{e}"),
            }
        }));
        std::thread::sleep(start);
    }
    for handle in running {
        let _ = handle.join();
    }
    println!("round {round}: done");
    Ok(0)
}

/// True if `bytes` is a whole PNG file: its signature and, at its end, the chunk `IEND`.
/// A dropped call of `incus exec` can cut the output short, and the API of the model
/// refuses a cut image.
pub fn complete_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.ends_with(b"IEND\xaeB`\x82")
}

/// The screen of a Linux VM through `incus exec`: the input of `input` in the X11 session,
/// then a PNG of the screen when it stays the same ([`input::session_script`]).
fn linux_capture(incus: &Incus, vm: &str, input: &str, settle_ms: u64) -> Result<Vec<u8>> {
    let user = User {
        name: "ubuntu".into(),
        id: 1000,
    };
    let script = input::session_script(input, settle_ms);
    let mut last = String::new();
    // The Incus API can drop a call (docs/platforms/vm-linux.md): two more tries.
    for _ in 0..3 {
        let out = incus
            .bash(vm, Some(&user), &script)
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("incus exec: {e}"))?;
        if out.status.success() && complete_png(&out.stdout) {
            return Ok(out.stdout);
        }
        last = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        std::thread::sleep(Duration::from_secs(2));
    }
    Err(format!("The computer did not answer ({last}). Try `look`."))
}

/// The screen of a Linux seat: `xdotool` in the X11 session of its VM, on the remote of
/// the seat file, else on the remote of the strangers ([`remote_of`]).
struct LinuxScreen;

impl mcp::Screen for LinuxScreen {
    fn act(&mut self, seat: &SeatFile, action: &Action) -> Result<Vec<u8>> {
        let incus = match &seat.remote {
            Some(remote) => Incus::named(remote),
            None => strangers_incus()?,
        };
        linux_capture(&incus, &seat.vm, &input::script(action), action.settle_ms())
    }
}

/// The arguments of the Windows driver for one action of a Windows seat: the words of
/// `ryn-win-session do` ([`input::windows_words`]) in the VM of the seat, then a screenshot
/// to the file `png` of this machine (docs/platforms/vm-linux.md, "A Windows seat").
pub fn windows_act_args(vm: &str, png: &Path, words: &[String]) -> Vec<String> {
    let mut args = vec![
        "strangers".to_owned(),
        "act".to_owned(),
        vm.to_owned(),
        png.display().to_string(),
    ];
    args.extend(words.iter().cloned());
    args
}

/// The screen of a Windows seat: each action is `tools/readwyn-windows strangers act`, which
/// runs `ryn-win-session do` in the desktop session of the VM under the lease of the
/// checkout and brings the screenshot back. Only the first try sends the input: an action
/// whose answer was lost may have run, so the next tries (at most 2) only look. The output of
/// the driver goes to the log of this server, never to the stranger: it names the app. Each
/// action gets `READWYN_INCUS_REMOTE` and `READWYN_WIN_VM` of the seat file, and runs the
/// program of the last build (`windows_driver`). If `dc-lease` is on the PATH, each action
/// runs under the lease of the checkout of the pool `readwyn-windows` and renews it. That
/// lease keeps the VM only until 10 minutes after the last command: start the stranger at
/// once after the seat. If another holder took the VM, each action fails, and the stranger
/// sees "The computer did not answer".
struct WindowsScreen {
    repo: PathBuf,
}

impl mcp::Screen for WindowsScreen {
    fn act(&mut self, seat: &SeatFile, action: &Action) -> Result<Vec<u8>> {
        let words = input::windows_words(action)?;
        let Some(remote) = seat.remote.as_deref() else {
            eprintln!("the Windows seat of {} names no remote", seat.vm);
            return Err("The computer did not answer. Try `look`.".into());
        };
        let png = std::env::temp_dir().join(format!("ryn-stranger-{}.png", std::process::id()));
        for attempt in 0..3 {
            let words = if attempt == 0 {
                words.clone()
            } else {
                Vec::new()
            };
            let _ = std::fs::remove_file(&png);
            let out = Command::new(windows_driver(&self.repo))
                .args(windows_act_args(&seat.vm, &png, &words))
                .env("READWYN_INCUS_REMOTE", remote)
                .env("READWYN_WIN_VM", &seat.vm)
                .stdin(Stdio::null())
                .output();
            match out {
                Ok(out) => {
                    if out.status.success()
                        && let Ok(bytes) = std::fs::read(&png)
                        && complete_png(&bytes)
                    {
                        return Ok(bytes);
                    }
                    eprintln!(
                        "{WINDOWS_DRIVER} strangers act {}: {}\n{}",
                        seat.vm,
                        out.status,
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Err(e) => eprintln!("{WINDOWS_DRIVER}: {e}"),
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        Err("The computer did not answer. Try `look`.".into())
    }
}

/// The MCP server on the standard input and output. Each answer is one line.
fn serve(repo: &Path) -> Result<()> {
    let seats = folder(repo).join("seats");
    let screen = mcp::ByKind {
        linux: LinuxScreen,
        windows: WindowsScreen {
            repo: repo.to_owned(),
        },
    };
    let mut server = mcp::Server::new(screen, seats, LIMIT);
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("the input: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(answer) = server.handle(&line) {
            writeln!(stdout, "{answer}").map_err(|e| format!("the output: {e}"))?;
            stdout.flush().map_err(|e| format!("the output: {e}"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "strangers_tests.rs"]
mod tests;
