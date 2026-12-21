//! The speech checks (`docs/platforms/vm-linux.md`, "The speech checks"; `docs/ui/accessibility.md`):
//! fixed keys in the real app in the VM `readwyn-robots` of the build server, and what Orca
//! must say, must not say, or may say only once after each step. The VM has seats: seat N is
//! the user robotN with its own X server, Orca, and app. A check starts from the start state
//! of a task (a home, a device, a setup, the arguments of the app), sends its steps, and
//! judges the speech of each step. A check uses no AI agent. The checks run only when the
//! owner asks.

mod checks;
mod log;
mod tasks;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

use crate::incus::{Incus, Result};
use crate::{TREE, shell};
use ryn_incus::Drive;
use tasks::Task;

// The instances of the server and the names in the VM keep the names of the robot users,
// for which the VM was made (`docs/ui/accessibility.md`, "The robots"): a new name would need a
// new VM, new volumes, and new seats. They are only here and in the scripts of `guest/`.

/// The VM of the seats, if no lease names one (`READWYN_SPEECH_VM`).
pub const VM: &str = "readwyn-robots";
/// The build container, if no lease names one (`READWYN_SPEECH_BUILD`, `READWYN_LINUX_BUILD`).
const BUILD: &str = "readwyn-robots-build";
/// The volume that holds the binaries and the books of the homes: [`SHARE`] of the VM.
pub const SHARE_VOLUME: &str = "readwyn-robots-share";
/// The folder of [`SHARE_VOLUME`] in the VM.
const SHARE: &str = "/opt/robots";
/// The folder of the seats in the VM: the local binaries, the saved homes, the scripts, and
/// the jobs. The jobs of the build container are there too.
const LOCAL: &str = "/var/lib/robots";

/// The user of seat N: `robotN`.
pub fn seat_user(seat: u32) -> String {
    format!("robot{seat}")
}

/// The pool of `dc-lease` whose one slot is the VM of the seats.
pub const SPEECH_POOL: &str = "readwyn-speech";
/// The number of seats of the VM.
pub const SEATS: u32 = 12;
/// The checks, from the root of the repository.
const CHECKS_FILE: &str = "tools/linux-driver/speech/checks.json";
/// The start states of the checks, from the root of the repository.
const TASKS_FILE: &str = "tools/linux-driver/speech/tasks.json";
/// The record of the runs and the lock of the devices, from the root of the repository.
const STATE_DIR: &str = "target/speech";
/// The build in the build container before its copy into the VM.
const STAGE: &str = "/tmp/speech-share";
const SETUP: &str = include_str!("../guest/speech-setup.sh");
const SEAT: &str = include_str!("../guest/speech-seat.sh");
const HOMES: &str = include_str!("../guest/speech-homes.sh");
/// The seat script in the VM.
const SEAT_SCRIPT: &str = "/var/lib/robots/speech-seat.sh";
/// The script of the homes in the VM.
const HOMES_SCRIPT: &str = "/var/lib/robots/speech-homes.sh";

/// The commands of `tools/readwyn-linux speech`.
const COMMANDS: &[&str] = &[
    "setup", "build", "cargo", "homes", "tasks", "check", "stop", "down",
];

const USAGE: &str = "usage: readwyn-linux speech COMMAND [ARGS]

The speech checks: fixed keys in the app in the VM of the seats, and what Orca must say
after each step (docs/platforms/vm-linux.md, \"The speech checks\"). They run only when the owner asks.

  setup                 make the VM if it is missing, its seats, and the volume of the Kobo
                        image
  build                 sync, build the app and the tools of the checks in a work container,
                        and put them and the books of the homes in the VM
  cargo ARGS...         sync, and run cargo ARGS in the work container apart from the
                        connection; prints its output (the binaries of the seats stay)
  homes [SEAT...] [HOME...]
                        make the saved homes of the seats (default every seat and every home)
  tasks                 list the start states of the checks: ID, area, home
  check [--seats N] [--run RUN] [ID...]
                        run the checks of speech/checks.json (or the IDs) on seats 1 to N
                        (default every seat): the keys of each step, and what Orca must say;
                        prints PASS or FAIL for each, and writes target/speech/runs/RUN/
  stop [SEAT]           stop the app and Orca of a seat, or of every seat
  down                  stop every seat and the VM

  READWYN_SPEECH_VM names another VM, READWYN_SPEECH_BUILD another build container (default
  READWYN_LINUX_BUILD, the slot of the lease of a work container).";

/// The pools whose lease a command needs, in the order of the claims: the work container
/// first, as `tools/readwyn-linux box` does. `tools/readwyn-linux speech` reads them with
/// `ryn-linux-box speech pools COMMAND...`. `build` compiles in a work container and then
/// copies into the VM; `cargo` only compiles; `tasks` reads a file of this checkout.
pub fn pools(args: &[String]) -> &'static [&'static str] {
    const WORK: &[&str] = &[crate::WORK_POOL];
    const VM_ONLY: &[&str] = &[SPEECH_POOL];
    const BOTH: &[&str] = &[crate::WORK_POOL, SPEECH_POOL];
    match args.first().map(String::as_str) {
        Some("cargo") => WORK,
        Some("build") => BOTH,
        Some("setup" | "homes" | "check" | "stop" | "down") => VM_ONLY,
        _ => &[],
    }
}

struct Seats {
    incus: Incus,
    vm: String,
    build: String,
    repo: PathBuf,
}

impl Seats {
    fn state_dir(&self) -> PathBuf {
        self.repo.join(STATE_DIR)
    }

    /// Runs a command of the seat script in the VM and gives its standard output.
    fn seat(&self, seat: u32, words: &[&str]) -> Result<String> {
        let mut args = vec![seat.to_string()];
        args.extend(words.iter().map(|w| (*w).to_owned()));
        let script = format!("bash {SEAT_SCRIPT} {}", shell::join(&args));
        self.incus
            .sh_output_retry(&self.vm, None, &script, repeatable(words))
    }

    /// The JSON line of a `ryn-check` command of the seat that changes nothing (`books`,
    /// `state`). A connection that the server cut can end with status 0 and no output: the
    /// command runs again, up to three times.
    fn check_json(&self, seat: u32, words: &[&str]) -> Result<Value> {
        let mut args = vec!["check"];
        args.extend_from_slice(words);
        let mut last = String::new();
        for _ in 0..3 {
            let out = self.seat(seat, &args)?;
            match serde_json::from_str(out.trim()) {
                Ok(value) => return Ok(value),
                Err(e) => last = format!("ryn-check {}: {e}", words.join(" ")),
            }
        }
        Err(last)
    }

    fn tasks(&self) -> Result<Vec<Task>> {
        let path = self.repo.join(TASKS_FILE);
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        tasks::parse(&json)
    }
}

/// True if a command of the seat script can run twice with the same effect, so that a
/// command that a dropped connection cut can run again. The start of the app and a change of
/// `ryn-check` must not run twice. A key, a text, and a wait carry the token of their step,
/// and the seat sends them once.
pub fn repeatable(words: &[&str]) -> bool {
    match words.first().copied() {
        Some(
            "up" | "reset" | "save" | "speech" | "running" | "stop" | "key" | "type" | "wait"
            | "mount",
        ) => true,
        Some("check") => matches!(words.get(1).copied(), Some("state" | "books")),
        _ => false,
    }
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn append(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(text.as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn seat_number(text: Option<&String>) -> Result<u32> {
    let seat: u32 = text
        .ok_or("no seat")?
        .parse()
        .map_err(|_| "the seat is a number")?;
    if (1..=SEATS).contains(&seat) {
        Ok(seat)
    } else {
        Err(format!("the seats are 1 to {SEATS}"))
    }
}

pub fn run(args: &[String]) -> Result<i32> {
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return Ok(2);
    };
    if command == "pools" {
        println!("{}", pools(rest).join(" "));
        return Ok(0);
    }
    if !COMMANDS.contains(&command.as_str()) {
        eprintln!("{USAGE}");
        return Ok(2);
    }
    let config = crate::config()?;
    let seats = Seats {
        incus: Incus::new()?,
        // The lease of `tools/readwyn-linux speech` sets `READWYN_SPEECH_VM` to its slot.
        vm: std::env::var("READWYN_SPEECH_VM").unwrap_or_else(|_| VM.into()),
        // The build runs in a work container of the pool `readwyn-linux`: the lease of
        // `tools/readwyn-linux speech build` sets `READWYN_LINUX_BUILD` to its slot.
        build: std::env::var("READWYN_SPEECH_BUILD")
            .or_else(|_| std::env::var("READWYN_LINUX_BUILD"))
            .unwrap_or_else(|_| BUILD.into()),
        repo: config.repo.clone(),
    };
    match command.as_str() {
        "setup" => setup(&seats).map(|_| 0),
        "build" => build(&seats, &config),
        "homes" => homes(&seats, rest),
        "cargo" => cargo(&seats, &config, rest),
        "tasks" => {
            for task in seats.tasks()? {
                println!("{}\t{}\t{}", task.id, task.area, task.home);
            }
            Ok(0)
        }
        "check" => run_checks(&seats, rest),
        "stop" => {
            let list: Vec<u32> = match rest.first() {
                Some(_) => vec![seat_number(rest.first())?],
                None => (1..=SEATS).collect(),
            };
            for seat in list {
                seats.seat(seat, &["stop"])?;
                detach_device(&seats, seat);
            }
            Ok(0)
        }
        "down" => {
            // Run it after each run of the checks: the server belongs to no single project.
            for seat in 1..=SEATS {
                let _ = seats.seat(seat, &["stop"]);
                detach_device(&seats, seat);
            }
            if seats.incus.state(&seats.vm).as_deref() == Some("Running") {
                // The desktop of 12 seats takes more than the default 30 s to shut down.
                seats
                    .incus
                    .run(&["stop", &seats.incus.name(&seats.vm), "--timeout", "180"])?;
            }
            Ok(0)
        }
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

/// The image of the VM of the seats: Ubuntu 24.04 LTS with GNOME, as the desktop VM.
const VM_IMAGE: &str = "images:ubuntu/24.04/desktop";

/// The VM (made if it is missing: 20 CPUs and 40 GiB for 12 seats), the seats in it, the
/// seat script, the data of the homes, and the volume of the Kobo image.
fn setup(seats: &Seats) -> Result<()> {
    let vm = &seats.vm;
    if seats.incus.state(vm).is_none() {
        seats.incus.run(&[
            "launch",
            VM_IMAGE,
            &seats.incus.name(vm),
            "--vm",
            "-c",
            "limits.cpu=20",
            "-c",
            "limits.memory=40GiB",
            "-d",
            "root,size=60GiB",
        ])?;
    }
    seats.incus.up(vm, Duration::from_secs(600))?;
    shared_disks(seats)?;
    let script = SETUP.replace("__SEATS__", &SEATS.to_string());
    seats.incus.sh_output_retry(vm, None, &script, true)?;
    push_text(seats, SEAT, SEAT_SCRIPT)?;
    calibre_library(seats)?;
    kindle_books(seats)?;
    kobo_volume(seats)
}

/// The calibre library of the Kobo image (`~/kobo/Calibre Library` of this Mac, or
/// `READWYN_KOBO_DIR`), for the home `kobo`: `SHARE/data/calibre` of the VM.
fn calibre_library(seats: &Seats) -> Result<()> {
    let have = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        &format!("ls {SHARE}/data/calibre 2>/dev/null | head -1"),
        true,
    )?;
    if !have.trim().is_empty() {
        return Ok(());
    }
    let dir = std::env::var("READWYN_KOBO_DIR")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join("kobo")))
        .map_err(|_| "no folder of the Kobo image: set READWYN_KOBO_DIR")?;
    let library = dir.join("Calibre Library");
    if !library.is_dir() {
        return Err(format!("{} is missing", library.display()));
    }
    let tar = Command::new("tar")
        .args(["-cf", "-", "-C"])
        .arg(&library)
        .arg(".")
        .env("COPYFILE_DISABLE", "1")
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| format!("tar: {e}"))?;
    let status = Command::new("incus")
        .args([
            "exec",
            &seats.incus.name(&seats.vm),
            "--",
            "sh",
            "-c",
            &format!("mkdir -p {SHARE}/data/calibre && tar -xf - -C {SHARE}/data/calibre"),
        ])
        .stdin(tar.stdout.ok_or("tar: no output")?)
        .status()
        .map_err(|e| format!("incus: {e}"))?;
    if !status.success() {
        return Err("the copy of the calibre library into the VM failed".into());
    }
    Ok(())
}

/// The MOBI books of the Kindle image, for the home `kindle`: the volume `readwyn-kindle`
/// is a disk of the VM for a moment, read-only, and its books go to `SHARE/data/kindle`.
fn kindle_books(seats: &Seats) -> Result<()> {
    let have = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        &format!("ls {SHARE}/data/kindle/*.mobi 2>/dev/null | head -1"),
        true,
    )?;
    if !have.trim().is_empty() {
        return Ok(());
    }
    let vm = seats.incus.name(&seats.vm);
    let before =
        seats
            .incus
            .sh_output_retry(&seats.vm, None, "lsblk -dnpo NAME | LC_ALL=C sort", true)?;
    seats.incus.run(&[
        "config",
        "device",
        "add",
        &vm,
        "kindle-source",
        "disk",
        "pool=default",
        "source=readwyn-kindle",
        "readonly=true",
    ])?;
    let copy = format!(
        "set -e\nfor _ in $(seq 60); do\n  disk=$(LC_ALL=C comm -13 <(printf '%s\n' {before}) <(lsblk -dnpo NAME | LC_ALL=C sort) | head -1)\n  [ -n \"$disk\" ] && break\n  sleep 1\ndone\n[ -n \"$disk\" ]\npart=$(lsblk -nrpo NAME,TYPE \"$disk\" | awk '$2 == \"part\" {{ print $1; exit }}')\npart=${{part:-$disk}}\nmkdir -p /mnt/speech-kindle {SHARE}/data/kindle\nmount -o ro \"$part\" /mnt/speech-kindle\nfind /mnt/speech-kindle/documents -name '*.mobi' -not -name '._*' -exec cp {{}} {SHARE}/data/kindle/ \\;\numount /mnt/speech-kindle\nls {SHARE}/data/kindle\n",
        before = shell::quote(&before),
    );
    let result = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        &format!("bash -c {}", shell::quote(&copy)),
        true,
    );
    seats
        .incus
        .run(&["config", "device", "remove", &vm, "kindle-source"])?;
    result.map(|_| ())
}

/// The shared volume [`SHARE_VOLUME`] (the binaries and the books of the homes: [`SHARE`]
/// of the VM), made or attached if it is missing. The build container gets no disk of it:
/// the container is a slot of a pool, and the build reaches the VM by a copy (`build`).
fn shared_disks(seats: &Seats) -> Result<()> {
    let pool = format!("{}:default", seats.incus.remote());
    let quiet = |args: &[&str]| {
        Command::new("incus")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    if !(0..3).any(|_| quiet(&["storage", "volume", "show", &pool, SHARE_VOLUME])) {
        seats.incus.run(&[
            "storage",
            "volume",
            "create",
            &pool,
            SHARE_VOLUME,
            "size=20GiB",
        ])?;
    }
    let full = seats.incus.name(&seats.vm);
    // A dropped connection looks like a missing device: ask three times.
    if (0..3).any(|_| quiet(&["config", "device", "get", &full, "share", "source"])) {
        return Ok(());
    }
    seats.incus.run(&[
        "config",
        "device",
        "add",
        &full,
        "share",
        "disk",
        "pool=default",
        &format!("source={SHARE_VOLUME}"),
        &format!("path={SHARE}"),
    ])
}

/// Writes a text to a file of the VM.
fn push_text(seats: &Seats, text: &str, path: &str) -> Result<()> {
    // A new file under another name, then a rename: bash reads a script while it runs it,
    // and a seat can run the old one now.
    let new = format!("{path}.new");
    push_to(seats, &seats.vm, text, &new)?;
    seats
        .incus
        .sh_output_retry(&seats.vm, None, &format!("mv -f {new} {path}"), true)
        .map(|_| ())
}

/// Writes a text to a file of an instance.
fn push_to(seats: &Seats, instance: &str, text: &str, path: &str) -> Result<()> {
    // The loaded server can drop a connection: try three times.
    let mut result = Err(String::new());
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(5));
        }
        result = push_text_once(seats, instance, text, path);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn push_text_once(seats: &Seats, instance: &str, text: &str, path: &str) -> Result<()> {
    let mut child = Command::new("incus")
        .args([
            "file",
            "push",
            "-",
            &format!("{}{path}", seats.incus.name(instance)),
        ])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("incus file push: {e}"))?;
    child
        .stdin
        .take()
        .ok_or("incus file push: no input")?
        .write_all(text.as_bytes())
        .map_err(|e| format!("incus file push: {e}"))?;
    let status = child.wait().map_err(|e| format!("incus file push: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("incus file push of {path} failed"))
    }
}

/// Runs a long script in an instance as the system unit `unit`, apart from the connection
/// of `incus exec`, and waits for its end. The loaded server drops a long `incus exec`; this
/// way only the short checks of the status go through the API, and a dropped check is tried
/// again. If the unit still runs from an earlier call, the call waits for it. The output of
/// the script is in `LOCAL/jobs/UNIT.log` of the instance.
fn detached(seats: &Seats, instance: &str, unit: &str, script: &str) -> Result<()> {
    let jobs = format!("{LOCAL}/jobs");
    let read = |script: &str| seats.incus.sh_output_retry(instance, None, script, true);
    let state = || -> Result<String> {
        read(&format!(
            "if systemctl is-active -q {unit}.service; then echo running; \
             else cat {jobs}/{unit}.status 2>/dev/null || echo none; fi"
        ))
        .map(|s| s.trim().to_owned())
    };
    if state()? != "running" {
        read(&format!("mkdir -p {jobs}"))?;
        push_to(seats, instance, script, &format!("{jobs}/{unit}.sh"))?;
        seats.incus.sh_output_retry(
            instance,
            None,
            &format!(
                ": >{jobs}/{unit}.status; systemctl reset-failed {unit}.service 2>/dev/null; \
                 systemd-run --quiet --unit={unit} --collect /bin/bash -c \
                 'bash {jobs}/{unit}.sh >{jobs}/{unit}.log 2>&1; echo $? >{jobs}/{unit}.status'"
            ),
            false,
        )?;
    }
    // An empty answer is no status: a cut connection can give it, or the unit can be between
    // its end and the write of its status. Six in a row are an error.
    // The job goes on while the network is down: the poll waits up to 30 failed checks in a
    // row (several minutes) before it gives up.
    let mut empty = 0;
    let mut failed = 0;
    loop {
        std::thread::sleep(Duration::from_secs(10));
        let now = match state() {
            Ok(now) => {
                failed = 0;
                now
            }
            Err(e) if failed < 30 => {
                failed += 1;
                eprintln!("the check of {unit} failed ({e}); it tries again");
                continue;
            }
            Err(e) => return Err(e),
        };
        match now.as_str() {
            "running" => empty = 0,
            "" if empty < 5 => empty += 1,
            "0" => return Ok(()),
            other => {
                let log = read(&format!("tail -n 30 {jobs}/{unit}.log")).unwrap_or_default();
                return Err(format!("{unit} in {instance} ended with {other:?}:\n{log}"));
            }
        }
    }
}

/// The block volume `readwyn-kobo` with the Kobo image of the shared folder `/images` of
/// the VM, made once. Each check with the Kobo connects a clone of it.
fn kobo_volume(seats: &Seats) -> Result<()> {
    let pool = format!("{}:default", seats.incus.remote());
    // The volume is complete only after its copy ended: the key `user.readwyn-complete`.
    // A dropped connection looks like a missing mark: ask three times.
    let complete = (0..3).any(|_| {
        Command::new("incus")
            .args([
                "storage",
                "volume",
                "get",
                &pool,
                "readwyn-kobo",
                "user.readwyn-complete",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "true")
            .unwrap_or(false)
    });
    if complete {
        return Ok(());
    }
    // A volume of a copy that did not end is made again.
    let vm = seats.incus.name(&seats.vm);
    for args in [
        vec!["config", "device", "remove", &vm, "kobo-upload"],
        vec!["storage", "volume", "delete", &pool, "readwyn-kobo"],
    ] {
        let _ = Command::new("incus")
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let size = seats
        .incus
        .sh_output_retry(&seats.vm, None, "stat -c %s /images/kobo.img", true)?;
    // Incus can make a block volume a little smaller than its size: 64 MiB more hold the image.
    let mib = size.trim().parse::<u64>().map_err(|_| "the Kobo image")? / (1024 * 1024);
    seats.incus.run(&[
        "storage",
        "volume",
        "create",
        &pool,
        "readwyn-kobo",
        "--type=block",
        &format!("size={}MiB", mib + 64),
    ])?;
    seats.incus.run(&[
        "config",
        "device",
        "add",
        &vm,
        "kobo-upload",
        "disk",
        "pool=default",
        "source=readwyn-kobo",
    ])?;
    let disk = device_disk(seats, "kobo-upload")?;
    detached(
        seats,
        &seats.vm,
        "speech-kobo-copy",
        &format!(
            "set -e\ndd if=/images/kobo.img of={disk} bs=4M conv=sparse,fsync status=none\nsync\n"
        ),
    )?;
    seats
        .incus
        .run(&["config", "device", "remove", &vm, "kobo-upload"])?;
    seats.incus.run(&[
        "storage",
        "volume",
        "set",
        &pool,
        "readwyn-kobo",
        "user.readwyn-complete=true",
    ])
}

/// The script that prints the disk of the Incus device NAME in the VM: the disk whose link
/// in `/dev/disk/by-id` holds the serial `incus_NAME` that Incus gives it. It prints nothing
/// for a disk that holds the root file system or a mounted partition, so that no write can
/// go to a disk of the VM itself.
pub fn disk_script(name: &str) -> String {
    // Incus doubles each hyphen of the device name in the serial: `incus_kobo--upload`.
    let serial = name.replace('-', "--");
    format!(
        r#"set -u
disk=""
for link in /dev/disk/by-id/*incus_{serial}; do
    [[ -e $link ]] || continue
    case "$link" in *-part*) continue ;; esac
    disk=$(readlink -f "$link")
    break
done
[[ -n $disk ]] || exit 0
root=/dev/$(lsblk -no PKNAME "$(findmnt -no SOURCE /)" | head -1)
[[ $disk != "$root" ]] || exit 0
[[ -z $(lsblk -nro MOUNTPOINTS "$disk" | tr -d '[:space:]') ]] || exit 0
echo "$disk"
"#
    )
}

/// The disk of the Incus device `name`, after it shows in the VM (`disk_script`).
fn device_disk(seats: &Seats, name: &str) -> Result<String> {
    for _ in 0..60 {
        let out = seats
            .incus
            .sh_output_retry(&seats.vm, None, &disk_script(name), true)?;
        let disk = out.trim();
        if disk.starts_with("/dev/") {
            // udev makes the partitions after the disk.
            std::thread::sleep(Duration::from_secs(2));
            return Ok(disk.to_owned());
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Err(format!("the disk of {name} did not show in the VM"))
}

/// The script of `build` in the build container: the binaries of the seats and the books of
/// the homes, in [`STAGE`]. The books come from the folder `corpus` of `private`, the folder
/// of the private files in the build container ([`ryn_test_rules::private::work_folder`]). A line of
/// `speech/downloads.txt` names a file of the private files.
fn build_script(private: &str) -> String {
    format!(
        r#"set -euo pipefail
export PATH=/root/.cargo/bin:$PATH
cd {TREE}
cargo build -j 12 --release -p ryn-app --bin readwyn -p ryn-client --bin ryn-check \
    -p ryn-fixtures --bin ryn-make-fixtures -p ryn-make-library --bin ryn-make-library \
    -p ryn-headless --bin ryn-server
mkdir -p {STAGE}/bin {STAGE}/data/library {STAGE}/data/downloads {STAGE}/data/kindle
for b in readwyn ryn-check ryn-make-fixtures ryn-make-library ryn-server; do
    objcopy --strip-debug target/release/$b {STAGE}/bin/$b.new
    mv {STAGE}/bin/$b.new {STAGE}/bin/$b
done
chmod -R a+rX {STAGE}/bin
# The books of the base home and of the downloads (docs/platforms/vm-linux.md, "The speech checks").
corpus={private}/corpus
cp $corpus/epub2.0/pride-and-prejudice-pg1342wb20090324.epub \
   $corpus/epub2.0/great-expectations-pg1400wb20090325.epub \
   $corpus/epub2.0/grimms-fairy-tales-pg2591wb20090324.epub \
   $corpus/epub2.0/walden-pg205wb20090324.epub \
   $corpus/source-epubs/alices-adventures-in-wonderland-rackham-pg28885.epub \
   $corpus/source-epubs/meditations-pg2680.epub \
   $corpus/source-epubs/leaves-of-grass-pg1322.epub \
   $corpus/source-epubs/the-wealth-of-nations-pg3300.epub \
   $corpus/source-epubs/the-book-of-household-management-pg10136.epub \
   $corpus/comics/the-lantern-keeper-1.cbz \
   $corpus/comics/night-train-to-kyoto-1.cb7 \
   {STAGE}/data/library/
target/release/ryn-make-fixtures --structure-book {STAGE}/data/library/structure.epub
target/release/ryn-make-fixtures --narration-book --tone {STAGE}/data/library/narration.epub
target/release/ryn-make-fixtures --claims-books {STAGE}/data/library/
mkdir -p {STAGE}/data/peer
cp $corpus/epub2.0.1/the-iliad-pg6130.epub {STAGE}/data/peer/the-iliad.epub
cp $corpus/epub2.0.1/the-odyssey-pg1727.epub {STAGE}/data/peer/the-odyssey.epub
cp $corpus/epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub \
   {STAGE}/data/downloads/the-adventures-of-tom-sawyer.epub
cp $corpus/comics/harbour-sketches.cbt $corpus/comics/no-pages.cbz {STAGE}/data/downloads/
if [[ -f {TREE}/tools/linux-driver/speech/downloads.txt ]]; then
    while read -r from to; do
        [[ -n $from ]] && cp "{private}/$from" "{STAGE}/data/downloads/$to"
    done <{TREE}/tools/linux-driver/speech/downloads.txt
fi
# A photo of a cover for Edit details: the cover of another book.
command -v unzip >/dev/null || DEBIAN_FRONTEND=noninteractive apt-get install -y -qq unzip >/dev/null
unzip -o -q -p $corpus/source-epubs/alices-adventures-in-wonderland-rackham-pg28885.epub \
    OEBPS/23934376999044308_cover.jpg >{STAGE}/data/downloads/walden-cover.jpg
chmod -R a+rX {STAGE}/bin {STAGE}/data/library {STAGE}/data/downloads {STAGE}/data/peer
echo "build of the speech checks: done"
"#
    )
}

/// Syncs the tree, builds the binaries of the seats in the build container, and copies them
/// and the books of the homes into [`SHARE`] of the VM.
fn build(seats: &Seats, config: &crate::Config) -> Result<i32> {
    let config = crate::Config {
        vm: seats.vm.clone(),
        build: seats.build.clone(),
        user: crate::User {
            name: config.user.name.clone(),
            id: config.user.id,
        },
        repo: config.repo.clone(),
    };
    crate::sync(&seats.incus, &config)?;
    let private = ryn_test_rules::private::work_folder(&config.repo)?;
    detached(seats, &seats.build, "speech-build", &build_script(&private))?;
    copy_build(seats)?;
    onnx_runtime(seats)?;
    local_bins(seats)?;
    println!("build of the speech checks: done");
    Ok(0)
}

/// What the copy of the build carries: the binaries and the books of the build ([`STAGE`]
/// of the build container) into [`SHARE`] of the VM, open to each seat.
fn build_files() -> crate::CopyFiles {
    crate::CopyFiles {
        from: STAGE.to_owned(),
        entries: vec!["bin".to_owned(), "data".to_owned()],
        into: SHARE.to_owned(),
        after: format!("chmod -R a+rX {SHARE}/bin {SHARE}/data\nls {SHARE}/bin"),
    }
}

/// Copies the build into the VM over the network of the server (`crate::copy_into_vm`): the
/// VM takes the stream only if its sum is the sum of the container, and a failed copy runs
/// again. The build container is a slot of a pool: a volume of the VM does not mount in it
/// (the two have other ID maps).
fn copy_build(seats: &Seats) -> Result<()> {
    crate::copy_into_vm(&seats.incus, &seats.build, &seats.vm, None, &build_files())
}

/// ONNX Runtime of listening, where the app looks for it: `../lib/readwyn` from the program
/// (`docs/platforms/linux.md`). It comes from `.tools/linux-sysroot/x86_64/onnxruntime/` of this
/// checkout (`tools/fetch-linux-sysroot`; a worktree links the `.tools/` of the main
/// checkout, `docs/build-and-test.md`).
fn onnx_runtime(seats: &Seats) -> Result<()> {
    let lib = seats
        .repo
        .join(".tools/linux-sysroot/x86_64/onnxruntime/libonnxruntime.so");
    if !lib.is_file() {
        return Err(format!(
            "{} is missing: run tools/fetch-linux-sysroot x86_64",
            lib.display()
        ));
    }
    seats.incus.sh_output_retry(
        &seats.vm,
        None,
        &format!("mkdir -p {SHARE}/lib/readwyn"),
        true,
    )?;
    seats.incus.run(&[
        "file",
        "push",
        &lib.to_string_lossy(),
        &format!(
            "{}{SHARE}/lib/readwyn/libonnxruntime.so",
            seats.incus.name(&seats.vm)
        ),
    ])
}

/// Copies the binaries of the shared volume to `LOCAL/bin` of the VM. A binary on virtiofs
/// can fail to start ("Bad address") after the build replaced it; the seats run the local
/// copy. rsync writes each file under a new name and renames it.
fn local_bins(seats: &Seats) -> Result<()> {
    seats
        .incus
        .sh_output_retry(
            &seats.vm,
            None,
            &format!(
                "mkdir -p {LOCAL}/bin {LOCAL}/lib && rsync -a --checksum {SHARE}/bin/ {LOCAL}/bin/ && rsync -a --checksum {SHARE}/lib/ {LOCAL}/lib/"
            ),
            true,
        )
        .map(|_| ())
}

/// `cargo ARGS...`: syncs the tree to the build container and runs cargo there as a
/// detached job, then prints its output. It changes no binary of the seats.
fn cargo(seats: &Seats, config: &crate::Config, rest: &[String]) -> Result<i32> {
    if rest.is_empty() {
        return Err("usage: readwyn-linux speech cargo ARGS...".into());
    }
    let config = crate::Config {
        vm: seats.vm.clone(),
        build: seats.build.clone(),
        user: crate::User {
            name: config.user.name.clone(),
            id: config.user.id,
        },
        repo: config.repo.clone(),
    };
    crate::sync(&seats.incus, &config)?;
    let mut words = vec!["cargo".to_owned()];
    words.extend(rest.iter().cloned());
    // A run of tests sets RYN_REQUIRE_ALL, as `box cargo` does.
    let words = crate::test_run_words(words);
    let script = format!(
        "export PATH=/root/.cargo/bin:$PATH\nexport CARGO_BUILD_JOBS=12\nulimit -n 65536\ncd {TREE}\n{}\n",
        shell::join(&words)
    );
    let result = detached(seats, &seats.build, "speech-cargo", &script);
    let log = seats
        .incus
        .sh_output_retry(
            &seats.build,
            None,
            &format!("tail -n 200 {LOCAL}/jobs/speech-cargo.log"),
            true,
        )
        .unwrap_or_default();
    print!("{log}");
    Ok(if result.is_ok() { 0 } else { 1 })
}

/// Makes the saved homes of the seats, all seats at the same time.
fn homes(seats: &Seats, rest: &[String]) -> Result<i32> {
    // `homes [SEAT...] [NAME...]`: a number is a seat, a word is a home; none is all.
    let (numbers, words): (Vec<&String>, Vec<&String>) = rest
        .iter()
        .partition(|w| w.chars().all(|c| c.is_ascii_digit()));
    let list: Vec<u32> = if numbers.is_empty() {
        (1..=SEATS).collect()
    } else {
        numbers
            .into_iter()
            .map(|s| seat_number(Some(s)))
            .collect::<Result<_>>()?
    };
    for word in &words {
        if !tasks::HOMES.contains(&word.as_str()) && word.as_str() != "peerhome" {
            return Err(format!("no home {word}"));
        }
    }
    seats.incus.up(&seats.vm, Duration::from_secs(300))?;
    push_text(seats, SEAT, SEAT_SCRIPT)?;
    push_text(
        seats,
        &HOMES.replace("__SEATS__", &SEATS.to_string()),
        HOMES_SCRIPT,
    )?;
    local_bins(seats)?;
    let names = words
        .iter()
        .map(|w| w.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let failed = std::thread::scope(|scope| {
        let handles: Vec<_> = list
            .iter()
            .map(|&seat| {
                let names = &names;
                scope.spawn(move || {
                    // Eight connections at once make the server drop some: one each 3 s.
                    std::thread::sleep(Duration::from_secs(3 * u64::from(seat)));
                    let result = detached(
                        seats,
                        &seats.vm,
                        &format!("speech-homes-{seat}"),
                        &format!("bash {HOMES_SCRIPT} {seat} {names}\n"),
                    );
                    if let Err(e) = &result {
                        eprintln!("the homes of seat {seat} failed: {e}");
                    }
                    result.is_ok()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join())
            .filter(|r| !matches!(r, Ok(true)))
            .count()
    });
    Ok(if failed == 0 { 0 } else { 1 })
}

/// The books of the first library with books, as (title, ID).
fn books(seats: &Seats, seat: u32) -> Result<Vec<(String, i64)>> {
    let line = seats.check_json(seat, &["books"])?;
    Ok(line["ok"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|r| Some((r["title"].as_str()?.to_owned(), r["id"].as_i64()?)))
                .collect()
        })
        .unwrap_or_default())
}

/// Runs `step` up to three times, 10 s apart, until it gives no error.
fn retried<T>(mut step: impl FnMut() -> Result<T>) -> Result<T> {
    let mut last = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(10));
        }
        match step() {
            Ok(value) => return Ok(value),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| "no attempt".into()))
}

/// The name of the volume of the device clone of a seat, and of its device in the VM. The
/// serial that Incus makes of the name of the device must stay under 20 characters for QEMU.
fn device_names(seat: u32) -> (String, String) {
    (
        format!("readwyn-robots-{seat}-device"),
        format!("robot{seat}-usb"),
    )
}

/// The drive of a seat: a clone of the Kobo or the Kindle volume (`readwyn-<device>`),
/// plugged into the VM as a USB disk (`ryn_incus::drive`).
fn drive<'a>(seats: &'a Seats, seat: u32, device: &str) -> Drive<'a> {
    let (clone, name) = device_names(seat);
    Drive {
        incus: &seats.incus,
        vm: seats.vm.clone(),
        device: name,
        volume: format!("readwyn-{device}"),
        clone,
    }
}

/// Connects a clone of the Kobo or the Kindle volume to the VM as a USB disk, and mounts it
/// for the seat user. Returns the mount point.
fn attach_device(seats: &Seats, seat: u32, device: &str) -> Result<String> {
    detach_device(seats, seat);
    let drive = drive(seats, seat, device);
    drive.copy()?;
    let disk = plug_device(seats, &drive)?;
    let mount = seats.seat(seat, &["mount", &disk])?;
    Ok(mount.trim().to_owned())
}

/// A lock on this computer around each change of the devices of the VM: two seats that
/// change the configuration of the VM at the same time make one change fail (seats 10 to 12,
/// 2026-12-01). Held until the result is dropped.
fn devices_lock(seats: &Seats) -> Result<std::fs::File> {
    let dir = seats.state_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join("attach.lock");
    let lock = std::fs::File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    lock.lock()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(lock)
}

/// Connects the clone of the device of a seat to the VM as a USB disk. Returns the disk.
fn plug_device(seats: &Seats, drive: &Drive<'_>) -> Result<String> {
    // A USB disk has the serial of its USB port, not the name of the Incus device: the new
    // disk is the USB disk that was not there before. The lock keeps two seats from
    // attaching at the same time.
    let lock = devices_lock(seats)?;
    let before = usb_disks(seats)?;
    retried(|| drive.plug())?;
    let disk = new_usb_disk(seats, &before)?;
    drop(lock);
    Ok(disk)
}

/// The USB disks of the VM.
fn usb_disks(seats: &Seats) -> Result<Vec<String>> {
    let out = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        "lsblk -dnpo NAME,TRAN | awk '$2 == \"usb\" { print $1 }'",
        true,
    )?;
    Ok(out.lines().map(str::to_owned).collect())
}

/// A shell function call that prints the link `/dev/disk/by-diskseq/N` of the disk that
/// follows it, or nothing if the disk or the link is missing.
const DISKSEQ_LINK: &str = "seqlink() { s=$(cat \"/sys/block/${1##*/}/diskseq\" 2>/dev/null) && [ -e \"/dev/disk/by-diskseq/$s\" ] && echo \"/dev/disk/by-diskseq/$s\"; }; seqlink";

/// The USB disk that is not in `before`, after it shows in the VM. A disk with a mounted
/// partition is refused: no write may go to a disk that something uses.
fn new_usb_disk(seats: &Seats, before: &[String]) -> Result<String> {
    for _ in 0..60 {
        if let Some(disk) = usb_disks(seats)?.into_iter().find(|d| !before.contains(d)) {
            // udev makes the partitions after the disk.
            std::thread::sleep(Duration::from_secs(2));
            let used = seats.incus.sh_output_retry(
                &seats.vm,
                None,
                &format!("lsblk -nro MOUNTPOINTS {disk} | tr -d '[:space:]'"),
                true,
            )?;
            if !used.trim().is_empty() {
                return Err(format!("the new disk {disk} is mounted already"));
            }
            // The name of a disk that the app turned off goes to the next new disk, also of
            // another seat: the seat names its disk by its sequence number, which the
            // kernel never gives again.
            let seq = seats.incus.sh_output_retry(
                &seats.vm,
                None,
                &format!("{{ {DISKSEQ_LINK} {disk}; }} || true"),
                true,
            )?;
            let seq = seq.trim();
            return Ok(if seq.starts_with("/dev/disk/by-diskseq/") {
                seq.to_owned()
            } else {
                disk
            });
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Err("the new USB disk did not show in the VM".into())
}

/// Takes the device clone of a seat away from the VM and deletes the clone. Nothing
/// happens if the seat has none.
fn detach_device(seats: &Seats, seat: u32) {
    let _lock = devices_lock(seats);
    // The volume of the drive does not count for a removal: only the device and the clone.
    drive(seats, seat, "kobo").remove_quietly();
}

fn now() -> String {
    Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

/// The seat of the other computer of a seat: a user with a headless server (`ryn-server`), for
/// the start states with the home `peer`. Seat N+12 is the other computer of seat N.
fn peer_seat(seat: u32) -> u32 {
    seat + SEATS
}

/// The port of the headless server of the other computer of a seat, and the port that the
/// app of the seat listens on in a start state where the other computer asks to pair.
fn peer_ports(seat: u32) -> (u32, u32) {
    (7400 + seat, 7300 + seat)
}

/// Starts the other computer of a seat from its saved home, and gives the values of its
/// placeholders: `address`, `code` (a new pairing code with the level Read), and `port`.
fn start_peer(seats: &Seats, seat: u32) -> Result<Vec<(String, String)>> {
    let other = peer_seat(seat);
    seats.seat(other, &["reset", "peerhome"])?;
    seats.seat(other, &["serve"])?;
    let server = format!("{LOCAL}/bin/ryn-server");
    let out = seats.seat(other, &["as", &server, "code", "reading"])?;
    let code = out
        .lines()
        .next()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .ok_or("the other computer gave no pairing code")?
        .to_owned();
    let (server, app) = peer_ports(seat);
    Ok(vec![
        ("address".into(), format!("127.0.0.1:{server}")),
        ("code".into(), code),
        ("port".into(), app.to_string()),
    ])
}

/// Runs the commands of `after_start` as the other computer, after the app started: the
/// request to pair that it sends. An error if its connection gave no pairing number.
fn peer_after_start(
    seats: &Seats,
    seat: u32,
    task: &Task,
    peer: &[(String, String)],
) -> Result<()> {
    let values = tasks::Values {
        home: "",
        books: &[],
        peer,
        device: None,
    };
    let mut words: Vec<String> = vec!["check".into()];
    for command in &task.after_start {
        for word in command {
            words.push(tasks::fill(word, &values)?);
        }
    }
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    let out = seats.seat(peer_seat(seat), &refs)?;
    let asked = out
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .any(|l| {
            let number = &l["ok"]["pairing_number"];
            number.is_string() || number.is_u64()
        });
    if asked {
        Ok(())
    } else {
        Err(format!("the other computer gave no pairing number: {out}"))
    }
}

/// A check that started on a seat.
struct Started {
    /// The start of the token of each step: the seat sends the keys of a token once, so
    /// that the driver can send a step again after a cut connection.
    token: String,
    /// The steps sent so far.
    steps: u64,
    /// The count of the lines of speech before the next step.
    from: u64,
    /// The transcript of the check: `target/speech/runs/RUN/ID.md`.
    transcript: PathBuf,
}

/// Starts a check on a seat for the run `run`, from the start state of its task: the home,
/// the other computer, the device, the setup, and the app with its arguments. Writes the
/// start of the transcript `RUN/ID.md` with what Orca said.
fn begin(seats: &Seats, seat: u32, check: &checks::Check, run: &str) -> Result<Started> {
    let task = seats
        .tasks()?
        .into_iter()
        .find(|t| t.id == check.task)
        .ok_or_else(|| format!("no task {}", check.task))?;
    seats.incus.up(&seats.vm, Duration::from_secs(300))?;
    detach_device(seats, seat);
    seats.seat(seat, &["reset", &task.home])?;
    let home = format!("/home/{}", seat_user(seat));
    let mut peer: Vec<(String, String)> = Vec::new();
    if task.home == "peer" {
        peer = start_peer(seats, seat)?;
    }
    let titles = books(seats, seat)?;
    // The device connects before the setup, so that a setup command can use it.
    let mount = match task.device() {
        Some(device) => Some(attach_device(seats, seat, device)?),
        None => None,
    };
    let values = tasks::Values {
        home: &home,
        books: &titles,
        peer: &peer,
        device: mount.as_deref(),
    };
    if !task.setup.is_empty() {
        let mut words: Vec<String> = vec!["check".into()];
        for command in &task.setup {
            for word in command {
                words.push(tasks::fill(word, &values)?);
            }
        }
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let out = seats.seat(seat, &refs)?;
        if out.contains("\"error\"") {
            return Err(format!("the setup of {} failed: {out}", task.id));
        }
    }
    // No ryn-check may hold the libraries when the app starts.
    seats.seat(seat, &["as", "pkill", "-x", "ryn-check"]).ok();
    let args: Vec<String> = task
        .args
        .iter()
        .map(|a| tasks::fill(a, &values))
        .collect::<Result<_>>()?;
    let mut words = vec!["start".to_owned()];
    words.extend(args);
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    let out = seats.seat(seat, &refs)?;
    let from: u64 = out
        .lines()
        .last()
        .and_then(|l| l.trim().parse().ok())
        .ok_or("the seat did not start the app")?;
    if !task.after_start.is_empty() {
        peer_after_start(seats, seat, &task, &peer)?;
    }
    let (said, from) = speech_after(seats, seat, from)?;
    let transcript = seats
        .state_dir()
        .join("runs")
        .join(run)
        .join(format!("{}.md", check.id));
    write(
        &transcript,
        &format!(
            "# {}\n\nRun {run}, seat {seat}, started {}, from the start state {}.\n\nWhat it checks: {}\n\n## Start\n\n{}\n",
            check.id,
            now(),
            task.id,
            check.cause,
            quote(&said)
        ),
    )?;
    Ok(Started {
        token: format!("{run}/{}", check.id),
        steps: 0,
        from,
        transcript,
    })
}

/// The texts that Orca said after the first `from` lines, and the new count of lines.
fn speech_after(seats: &Seats, seat: u32, from: u64) -> Result<(Vec<String>, u64)> {
    let out = seats.seat(seat, &["speech", &from.to_string()])?;
    let lines = out.lines().count() as u64;
    Ok((log::texts(&out), from + lines))
}

fn quote(texts: &[String]) -> String {
    if texts.is_empty() {
        "> (nothing)".into()
    } else {
        texts
            .iter()
            .map(|t| format!("> {}", t.replace('\n', " ")))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Sends a step of a check (a key, a text, or a wait) and writes it into the transcript.
/// Gives what Orca said after it.
fn send(
    seats: &Seats,
    seat: u32,
    started: &mut Started,
    action: &checks::Action,
) -> Result<Vec<String>> {
    started.steps += 1;
    let token = format!("{}/{}", started.token, started.steps);
    // The seat prints the speech since the last step: the lines after the first `from`.
    let from = started.from.to_string();
    let (out, done) = match action {
        checks::Action::Key(keys) => {
            let mut args = vec!["key", token.as_str(), from.as_str()];
            args.extend(keys.iter().map(String::as_str));
            (
                seats.seat(seat, &args)?,
                format!("Keys: `{}`", keys.join("` `")),
            )
        }
        checks::Action::Type(text) => (
            seats.seat(seat, &["type", &token, &from, text])?,
            format!("Typed: `{text}`"),
        ),
        checks::Action::Wait(seconds) => (
            seats.seat(seat, &["wait", &token, &from, &seconds.to_string()])?,
            format!("Waited {seconds} s"),
        ),
        checks::Action::Seek { key, to, max } => {
            return seek(seats, seat, started, &token, (key, to, *max));
        }
    };
    let texts = log::texts(&out);
    started.from += out.lines().count() as u64;
    append(
        &started.transcript,
        &format!(
            "\n## Step {}\n\n{done}\n\n{}\n",
            started.steps,
            quote(&texts)
        ),
    )?;
    Ok(texts)
}

/// Sends the key of a seek step, one press at a time, until Orca says its target or the
/// presses reach the most of the step. Writes the presses into the transcript, and gives
/// all that Orca said.
fn seek(
    seats: &Seats,
    seat: u32,
    started: &mut Started,
    token: &str,
    (key, to, max): (&str, &str, u32),
) -> Result<Vec<String>> {
    let mut all = Vec::new();
    let mut presses = 0;
    while presses < max {
        presses += 1;
        // Each press is a call of its own, with a token of its own.
        let press = format!("{token}.{presses}");
        let from = started.from.to_string();
        let out = seats.seat(seat, &["key", &press, &from, key])?;
        started.from += out.lines().count() as u64;
        let texts = log::texts(&out);
        let done = checks::found(to, &texts);
        all.extend(texts);
        if done {
            break;
        }
    }
    append(
        &started.transcript,
        &format!(
            "\n## Step {}\n\nSeek: `{key}` until \"{to}\", {presses} presses\n\n{}\n",
            started.steps,
            quote(&all)
        ),
    )?;
    Ok(all)
}

/// `check [--seats N] [--run RUN] [ID...]`: the checks of `CHECKS_FILE` (or the IDs) on
/// seats 1 to N at the same time, each seat one check after another, each check from the
/// start state of its task in `TASKS_FILE` ([`chosen`]). Exit status 0 only if every check
/// passed. `target/speech/runs/RUN/ID.md` is the transcript of a check, and `ID.orca.txt` the
/// log of Orca.
fn run_checks(seats: &Seats, rest: &[String]) -> Result<i32> {
    let mut count = SEATS;
    let mut run = "checks".to_owned();
    let mut ids: Vec<String> = Vec::new();
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--seats" => {
                count = words
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|n| (1..=SEATS).contains(n))
                    .ok_or(format!("--seats: a number from 1 to {SEATS}"))?;
            }
            "--run" => run = words.next().ok_or("--run: a name")?.clone(),
            _ => ids.push(word.clone()),
        }
    }
    let path = seats.repo.join(CHECKS_FILE);
    let json = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let all = chosen(checks::parse(&json)?, &ids)?;
    seats.incus.up(&seats.vm, Duration::from_secs(300))?;
    // The checks use the seat script of this checkout.
    push_text(seats, SEAT, SEAT_SCRIPT)?;
    let results = seats
        .state_dir()
        .join("runs")
        .join(&run)
        .join("checks.jsonl");
    let queue = std::sync::Mutex::new(std::collections::VecDeque::from(all));
    let failed = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for seat in 1..=count {
            let (queue, failed, run, results) = (&queue, &failed, &run, &results);
            scope.spawn(move || {
                loop {
                    let next = queue.lock().ok().and_then(|mut q| q.pop_front());
                    let Some(check) = next else { break };
                    let faults = run_check(seats, seat, &check, run)
                        .unwrap_or_else(|e| vec![format!("the check did not run: {e}")]);
                    if faults.is_empty() {
                        println!("PASS {}", check.id);
                    } else {
                        failed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        println!("FAIL {}: {}", check.id, faults.join("; "));
                    }
                    let line = json!({
                        "id": check.id,
                        "cause": check.cause,
                        "seat": seat,
                        "passed": faults.is_empty(),
                        "faults": faults,
                        "at": now(),
                    });
                    if let Err(e) = append(results, &format!("{line}\n")) {
                        eprintln!("{e}");
                    }
                }
            });
        }
    });
    let failed = failed.load(std::sync::atomic::Ordering::SeqCst);
    println!("{failed} checks failed; results in {}", results.display());
    Ok(if failed == 0 { 0 } else { 1 })
}

/// The checks of a run: the checks of `ids`, or every check if `ids` is empty. A run that
/// would run no check, or a check that judges nothing (no step names a text of `says`,
/// `not`, or `once`), is an error: it would pass without a check (docs/build-and-test.md,
/// "Checks that ran nothing").
fn chosen(mut all: Vec<checks::Check>, ids: &[String]) -> Result<Vec<checks::Check>> {
    if let Some(missing) = ids.iter().find(|id| !all.iter().any(|c| &c.id == *id)) {
        return Err(format!("no check {missing}"));
    }
    if !ids.is_empty() {
        all.retain(|c| ids.contains(&c.id));
    }
    if all.is_empty() {
        return Err(format!(
            "{CHECKS_FILE} has no check: the run would check nothing"
        ));
    }
    if let Some(empty) = all.iter().find(|c| {
        c.steps
            .iter()
            .all(|s| s.says.is_empty() && s.not.is_empty() && s.once.is_empty())
    }) {
        return Err(format!(
            "check {}: no step names a text of says, not, or once: the check judges nothing",
            empty.id
        ));
    }
    Ok(all)
}

/// Runs one check on a seat: the start from its start state, its steps, and the judgment
/// of the speech of each step. Gives the faults; empty if the check passed.
fn run_check(seats: &Seats, seat: u32, check: &checks::Check, run: &str) -> Result<Vec<String>> {
    // A start that a cut connection broke runs again from the beginning.
    let mut started = begin(seats, seat, check, run);
    for _ in 0..2 {
        if started.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(10));
        started = begin(seats, seat, check, run);
    }
    let mut started = started?;
    let mut faults = Vec::new();
    for (n, step) in check.steps.iter().enumerate() {
        let said = send(seats, seat, &mut started, &step.action)?;
        faults.extend(
            checks::judge(step, &said)
                .into_iter()
                .map(|fault| format!("step {}: {fault}", n + 1)),
        );
    }
    let result = if faults.is_empty() {
        "PASS".to_owned()
    } else {
        format!("FAIL\n\n- {}", faults.join("\n- "))
    };
    append(
        &started.transcript,
        &format!("\n## End\n\nResult: {result}\n"),
    )?;
    close(seats, seat, &started.transcript)?;
    Ok(faults)
}

/// Keeps the log of Orca of the check of a seat beside its transcript, and stops the app,
/// Orca, the other computer, and the device of the seat.
fn close(seats: &Seats, seat: u32, transcript: &Path) -> Result<()> {
    // The log of Orca shows the key grabs and the active window of Orca around a key that
    // reached the app.
    let _ = seats.incus.run(&[
        "file",
        "pull",
        &format!(
            "{}/home/{}/orca-debug.txt",
            seats.incus.name(&seats.vm),
            seat_user(seat)
        ),
        &transcript.with_extension("orca.txt").to_string_lossy(),
    ]);
    seats.seat(seat, &["stop"])?;
    seats.seat(peer_seat(seat), &["stop"]).ok();
    detach_device(seats, seat);
    Ok(())
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "speech_homes_tests.rs"]
mod homes_tests;
