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

// The VM was made for the robot users and keeps their names: a new name would need a new VM, new
// volumes, and new seats.

pub const VM: &str = "readwyn-robots";
const BUILD: &str = "readwyn-robots-build";
pub const SHARE_VOLUME: &str = "readwyn-robots-share";
const SHARE: &str = "/opt/robots";
const LOCAL: &str = "/var/lib/robots";

pub fn seat_user(seat: u32) -> String {
    format!("robot{seat}")
}

pub const SPEECH_POOL: &str = "readwyn-speech";
pub const SEATS: u32 = 12;
const CHECKS_FILE: &str = "tools/linux-driver/speech/checks.json";
const TASKS_FILE: &str = "tools/linux-driver/speech/tasks.json";
const STATE_DIR: &str = "target/speech";
const STAGE: &str = "/tmp/speech-share";
const SETUP: &str = include_str!("../guest/speech-setup.sh");
const SEAT: &str = include_str!("../guest/speech-seat.sh");
const SPEECH_END: &str = "SEAT: end of the speech\n";
const HOMES: &str = include_str!("../guest/speech-homes.sh");
const SEAT_SCRIPT: &str = "/var/lib/robots/speech-seat.sh";
const HOMES_SCRIPT: &str = "/var/lib/robots/speech-homes.sh";

const COMMANDS: &[&str] = &[
    "setup", "build", "cargo", "homes", "tasks", "check", "stop", "down",
];

const USAGE: &str = "usage: readwyn-linux speech COMMAND [ARGS]

The speech checks: fixed keys in the app in the VM of the seats, and what Orca must say
after each step. They run only when the owner asks.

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

    fn seat(&self, seat: u32, words: &[&str]) -> Result<String> {
        let mut args = vec![seat.to_string()];
        args.extend(words.iter().map(|w| (*w).to_owned()));
        let script = format!("bash {SEAT_SCRIPT} {}", shell::join(&args));
        self.incus
            .sh_output_retry(&self.vm, None, &script, repeatable(words))
    }

    /// A connection that the server cut can end with status 0 and no output, so the command runs
    /// again.
    fn answer<T>(&self, seat: u32, words: &[&str], read: impl Fn(&str) -> Result<T>) -> Result<T> {
        let mut last = String::new();
        for _ in 0..3 {
            match read(&self.seat(seat, words)?) {
                Ok(value) => return Ok(value),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn check_json(&self, seat: u32, words: &[&str]) -> Result<Value> {
        let mut args = vec!["check"];
        args.extend_from_slice(words);
        self.answer(seat, &args, |out| {
            serde_json::from_str(out.trim())
                .map_err(|e| format!("ryn-check {}: {e}", words.join(" ")))
        })
    }

    fn speech(&self, seat: u32, words: &[&str]) -> Result<String> {
        self.answer(seat, words, |out| {
            out.strip_suffix(SPEECH_END)
                .map(str::to_owned)
                .ok_or_else(|| format!("the speech of `{}` has no end", words.join(" ")))
        })
    }

    fn app_runs(&self, seat: u32) -> Result<bool> {
        self.answer(seat, &["running"], |out| match out.trim() {
            "yes" => Ok(true),
            "no" => Ok(false),
            other => Err(format!("the seat does not say if the app runs: {other}")),
        })
    }

    fn tasks(&self) -> Result<Vec<Task>> {
        let path = self.repo.join(TASKS_FILE);
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        tasks::parse(&json)
    }
}

/// True if the command can run twice with the same effect. A key and a text carry the token of
/// their step, and the seat sends them once.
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
    let config = crate::config();
    let seats = Seats {
        incus: Incus::new()?,
        vm: std::env::var("READWYN_SPEECH_VM").unwrap_or_else(|_| VM.into()),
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
            for seat in 1..=SEATS {
                let _ = seats.seat(seat, &["stop"]);
                detach_device(&seats, seat);
            }
            if seats.incus.state(&seats.vm)?.as_deref() == Some("Running") {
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

const VM_IMAGE: &str = "images:ubuntu/24.04/desktop";

fn setup(seats: &Seats) -> Result<()> {
    let vm = &seats.vm;
    if seats.incus.state(vm)?.is_none() {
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

/// Only the rename of a whole copy puts a file in the folder, so one file proves all of them.
fn copied(seats: &Seats, folder: &str) -> Result<bool> {
    let script = format!("ls -A {folder} 2>/dev/null | head -1");
    let have = seats
        .incus
        .sh_output_retry(&seats.vm, None, &script, true)?;
    Ok(!have.trim().is_empty())
}

/// A connection that the server cut can end with status 0, so the status alone proves nothing.
fn copy_came(seats: &Seats, folder: &str) -> Result<()> {
    if copied(seats, folder)? {
        Ok(())
    } else {
        Err(format!("the copy did not make {folder} in {}", seats.vm))
    }
}

fn calibre_library(seats: &Seats) -> Result<()> {
    let folder = format!("{SHARE}/data/calibre");
    if copied(seats, &folder)? {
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
    let mut tar = Command::new("tar")
        .args(["-cf", "-", "-C"])
        .arg(&library)
        .arg(".")
        .env("COPYFILE_DISABLE", "1")
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| format!("tar: {e}"))?;
    let received = Command::new("incus")
        .args([
            "exec",
            &seats.incus.name(&seats.vm),
            "--",
            "sh",
            "-c",
            &format!(
                "rm -rf {folder}.partial && mkdir -p {folder}.partial && \
                 tar -xf - -C {folder}.partial && echo whole"
            ),
        ])
        .stdin(tar.stdout.take().ok_or("tar: no output")?)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("incus: {e}"));
    let sent = tar.wait().map_err(|e| format!("tar: {e}"))?;
    let received = received?;
    if !received.status.success() || received.stdout.trim_ascii() != b"whole" {
        return Err("the copy of the calibre library into the VM failed".into());
    }
    if !sent.success() {
        return Err(format!("tar did not read all of {}", library.display()));
    }
    let finish = format!("[ ! -d {folder}.partial ] || mv -T {folder}.partial {folder}");
    seats
        .incus
        .sh_output_retry(&seats.vm, None, &finish, true)?;
    copy_came(seats, &folder)
}

/// The script runs again after a drop, also if the first run ended or still copies.
fn kindle_copy_script(before: &str, folder: &str) -> String {
    let before = shell::quote(before);
    format!(
        r#"set -e
exec 9>{LOCAL}/kindle.lock
flock 9
[ -z "$(ls -A {folder} 2>/dev/null)" ] || exit 0
for _ in $(seq 60); do
  disk=$(LC_ALL=C comm -13 <(printf '%s\n' {before}) <(lsblk -dnpo NAME | LC_ALL=C sort) | head -1)
  [ -n "$disk" ] && break
  sleep 1
done
[ -n "$disk" ]
part=$(lsblk -nrpo NAME,TYPE "$disk" | awk '$2 == "part" {{ print $1; exit }}')
part=${{part:-$disk}}
umount /mnt/speech-kindle 2>/dev/null || true
rm -rf {folder}.partial
mkdir -p /mnt/speech-kindle {folder}.partial
mount -o ro "$part" /mnt/speech-kindle
(
  set -o pipefail
  find /mnt/speech-kindle/documents -name '*.mobi' -not -name '._*' -print0 |
    xargs -0 -I{{}} cp {{}} {folder}.partial/
)
umount /mnt/speech-kindle
mv -T {folder}.partial {folder}
"#
    )
}

fn kindle_books(seats: &Seats) -> Result<()> {
    let folder = format!("{SHARE}/data/kindle");
    if copied(seats, &folder)? {
        return Ok(());
    }
    let vm = seats.incus.name(&seats.vm);
    seats
        .incus
        .succeeds(&["config", "device", "remove", &vm, "kindle-source"]);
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
    let copy = kindle_copy_script(&before, &folder);
    let result = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        &format!("bash -c {}", shell::quote(&copy)),
        true,
    );
    seats
        .incus
        .run(&["config", "device", "remove", &vm, "kindle-source"])?;
    result?;
    copy_came(seats, &folder)
}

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
    // A dropped connection looks like a missing device.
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

fn push_text(seats: &Seats, text: &str, path: &str) -> Result<()> {
    // A rename, not a write in place: bash reads a script while it runs it, and a seat can run the
    // old one now.
    let new = format!("{path}.new");
    push_to(seats, &seats.vm, text, &new)?;
    seats
        .incus
        .sh_output_retry(&seats.vm, None, &format!("mv -f {new} {path}"), true)
        .map(|_| ())
}

fn push_to(seats: &Seats, instance: &str, text: &str, path: &str) -> Result<()> {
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

fn job_state(seats: &Seats, instance: &str, unit: &str) -> Result<String> {
    let script = format!(
        "case $(systemctl is-active {unit}.service) in \
         active|activating|deactivating) echo running ;; \
         *) cat {LOCAL}/jobs/{unit}.status 2>/dev/null || echo none ;; esac"
    );
    seats
        .incus
        .sh_output_retry(instance, None, &script, true)
        .map(|s| s.trim().to_owned())
}

const JOB_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 10_000 });

fn job_end(seats: &Seats, instance: &str, unit: &str) -> Result<String> {
    // An empty answer is no status: a cut connection can give it, or the unit is between its end
    // and the write of its status.
    // The job goes on while the network is down, so failed checks do not end the wait at once.
    let mut empty = 0;
    let mut failed = 0;
    loop {
        std::thread::sleep(JOB_PAUSE);
        let now = match job_state(seats, instance, unit) {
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
            _ => return Ok(now),
        }
    }
}

fn wait_for_earlier_job(seats: &Seats, instance: &str, unit: &str) -> Result<()> {
    if matches!(job_state(seats, instance, unit)?.as_str(), "running" | "") {
        eprintln!("{unit} of an earlier call can still run in {instance}: this call waits for it");
        job_end(seats, instance, unit)?;
    }
    Ok(())
}

/// The loaded server drops a long `incus exec`, so the script runs as a system unit and only short
/// checks of its status go through the API.
fn detached(seats: &Seats, instance: &str, unit: &str, script: &str) -> Result<()> {
    let jobs = format!("{LOCAL}/jobs");
    let read = |script: &str| seats.incus.sh_output_retry(instance, None, script, true);
    wait_for_earlier_job(seats, instance, unit)?;
    read(&format!("mkdir -p {jobs}"))?;
    push_to(seats, instance, script, &format!("{jobs}/{unit}.sh"))?;
    // Another call can start the unit again before this call sees its end.
    let call = format!("{}-{}", std::process::id(), now());
    seats.incus.sh_output_retry(
        instance,
        None,
        &format!(
            ": >{jobs}/{unit}.status; systemctl reset-failed {unit}.service 2>/dev/null; \
             systemd-run --quiet --unit={unit} --collect /bin/bash -c \
             'bash {jobs}/{unit}.sh >{jobs}/{unit}.log 2>&1; echo {call} $? >{jobs}/{unit}.status'"
        ),
        false,
    )?;
    let end = job_end(seats, instance, unit)?;
    if end == format!("{call} 0") {
        return Ok(());
    }
    let log = read(&format!("tail -n 30 {jobs}/{unit}.log")).unwrap_or_default();
    Err(format!("{unit} in {instance} ended with {end:?}:\n{log}"))
}

const KOBO_UPLOAD: &str = "readwyn-kobo-upload";

fn kobo_volume(seats: &Seats) -> Result<()> {
    if seats.incus.volume_exists("readwyn-kobo") {
        return Ok(());
    }
    let pool = format!("{}:default", seats.incus.remote());
    let vm = seats.incus.name(&seats.vm);
    for args in [
        vec!["config", "device", "remove", &vm, "kobo-upload"],
        vec!["storage", "volume", "delete", &pool, KOBO_UPLOAD],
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
    // Incus can make a block volume a little smaller than its size.
    let mib = size.trim().parse::<u64>().map_err(|_| "the Kobo image")? / (1024 * 1024);
    seats.incus.run(&[
        "storage",
        "volume",
        "create",
        &pool,
        KOBO_UPLOAD,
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
        &format!("source={KOBO_UPLOAD}"),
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
    seats.incus.name_written_volume(KOBO_UPLOAD, "readwyn-kobo")
}

pub fn disk_script(name: &str) -> String {
    // Incus doubles each hyphen of the device name in the serial.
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
# The books of the base home and of the downloads.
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

/// A job compiles the tree that the sync changes.
fn sync_after_job(seats: &Seats, config: &crate::Config, unit: &str) -> Result<()> {
    seats.incus.up(&config.build, Duration::from_secs(300))?;
    wait_for_earlier_job(seats, &config.build, unit)?;
    crate::sync(&seats.incus, config)
}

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
    sync_after_job(seats, &config, "speech-build")?;
    let private = ryn_test_rules::private::work_folder(&config.repo)?;
    detached(seats, &seats.build, "speech-build", &build_script(&private))?;
    copy_build(seats)?;
    onnx_runtime(seats)?;
    local_bins(seats)?;
    println!("build of the speech checks: done");
    Ok(0)
}

fn build_files() -> crate::CopyFiles {
    crate::CopyFiles {
        from: STAGE.to_owned(),
        entries: vec!["bin".to_owned(), "data".to_owned()],
        into: SHARE.to_owned(),
        after: format!("chmod -R a+rX {SHARE}/bin {SHARE}/data\nls {SHARE}/bin"),
    }
}

/// The volume of the VM does not mount in the build container: the two have other ID maps.
fn copy_build(seats: &Seats) -> Result<()> {
    crate::copy_into_vm(&seats.incus, &seats.build, &seats.vm, None, &build_files())
}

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

fn cargo_script(words: &[String], private: &str) -> String {
    format!(
        "export PATH=/root/.cargo/bin:$PATH\nexport CARGO_BUILD_JOBS=12\nexport {}={private}\nulimit -n 65536\ncd {TREE}\n{}\n",
        ryn_test_rules::private::VARIABLE,
        shell::join(words)
    )
}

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
    sync_after_job(seats, &config, "speech-cargo")?;
    let mut words = vec!["cargo".to_owned()];
    words.extend(rest.iter().cloned());
    let words = crate::test_run_words(words);
    let private = ryn_test_rules::private::work_folder(&config.repo)?;
    let script = cargo_script(&words, &private);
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

fn homes_to_make(rest: &[String]) -> Result<(Vec<u32>, String)> {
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
        if !tasks::HOMES.contains(&word.as_str()) {
            return Err(format!("no home {word}"));
        }
    }
    let names: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    Ok((list, names.join(" ")))
}

fn homes(seats: &Seats, rest: &[String]) -> Result<i32> {
    let (list, names) = homes_to_make(rest)?;
    seats.incus.up(&seats.vm, Duration::from_secs(300))?;
    push_text(seats, SEAT, SEAT_SCRIPT)?;
    push_text(
        seats,
        &HOMES.replace("__SEATS__", &SEATS.to_string()),
        HOMES_SCRIPT,
    )?;
    local_bins(seats)?;
    let failed = std::thread::scope(|scope| {
        let handles: Vec<_> = list
            .iter()
            .map(|&seat| {
                let names = &names;
                scope.spawn(move || {
                    // Eight connections at once make the server drop some.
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

/// QEMU refuses a serial of 20 characters, and Incus makes the serial from the name of the device.
fn device_names(seat: u32) -> (String, String) {
    (
        format!("readwyn-robots-{seat}-device"),
        format!("robot{seat}-usb"),
    )
}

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

fn attach_device(seats: &Seats, seat: u32, device: &str) -> Result<String> {
    detach_device(seats, seat);
    let drive = drive(seats, seat, device);
    drive.copy()?;
    let disk = plug_device(seats, &drive)?;
    let mount = seats.seat(seat, &["mount", &disk])?;
    Ok(mount.trim().to_owned())
}

/// Two seats that change the configuration of the VM at the same time make one change fail.
fn devices_lock(seats: &Seats) -> Result<std::fs::File> {
    let dir = seats.state_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join("attach.lock");
    let lock = std::fs::File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    lock.lock()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(lock)
}

fn plug_device(seats: &Seats, drive: &Drive<'_>) -> Result<String> {
    // A USB disk has the serial of its USB port, not the name of the Incus device, so the new disk
    // is the one that was not there before.
    let lock = devices_lock(seats)?;
    let before = usb_disks(seats)?;
    retried(|| drive.plug())?;
    let disk = new_usb_disk(seats, &before)?;
    drop(lock);
    Ok(disk)
}

fn usb_disks(seats: &Seats) -> Result<Vec<String>> {
    let out = seats.incus.sh_output_retry(
        &seats.vm,
        None,
        "lsblk -dnpo NAME,TRAN | awk '$2 == \"usb\" { print $1 }'",
        true,
    )?;
    Ok(out.lines().map(str::to_owned).collect())
}

const DISKSEQ_LINK: &str = "seqlink() { s=$(cat \"/sys/block/${1##*/}/diskseq\" 2>/dev/null) && [ -e \"/dev/disk/by-diskseq/$s\" ] && echo \"/dev/disk/by-diskseq/$s\"; }; seqlink";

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
            // The name of a disk that the app turned off goes to the next new disk, also of another
            // seat. The kernel never gives a sequence number again.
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

fn peer_seat(seat: u32) -> u32 {
    seat + SEATS
}

fn peer_ports(seat: u32) -> (u32, u32) {
    (7400 + seat, 7300 + seat)
}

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

struct Started {
    token: String,
    steps: u64,
    from: u64,
    transcript: PathBuf,
}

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

fn speech_after(seats: &Seats, seat: u32, from: u64) -> Result<(Vec<String>, u64)> {
    let out = seats.speech(seat, &["speech", &from.to_string()])?;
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

fn send(
    seats: &Seats,
    seat: u32,
    started: &mut Started,
    action: &checks::Action,
) -> Result<Vec<String>> {
    started.steps += 1;
    let token = format!("{}/{}", started.token, started.steps);
    let from = started.from.to_string();
    let (out, done) = match action {
        checks::Action::Key(keys) => {
            let mut args = vec!["key", token.as_str(), from.as_str()];
            args.extend(keys.iter().map(String::as_str));
            (
                seats.speech(seat, &args)?,
                format!("Keys: `{}`", keys.join("` `")),
            )
        }
        checks::Action::Type(text) => (
            seats.speech(seat, &["type", &token, &from, text])?,
            format!("Typed: `{text}`"),
        ),
        checks::Action::Wait(seconds) => (
            seats.speech(seat, &["wait", &from, &seconds.to_string()])?,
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
        let press = format!("{token}.{presses}");
        let from = started.from.to_string();
        let out = seats.speech(seat, &["key", &press, &from, key])?;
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

fn run_check(seats: &Seats, seat: u32, check: &checks::Check, run: &str) -> Result<Vec<String>> {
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
    faults.extend(faults_at_the_end(seats, seat, &mut started)?);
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

fn faults_at_the_end(seats: &Seats, seat: u32, started: &mut Started) -> Result<Vec<String>> {
    let mut faults = Vec::new();
    if !seats.app_runs(seat)? {
        faults.push("the app does not run after the last step".to_owned());
    }
    let where_am_i = checks::Action::Seek {
        key: "KP_Enter".to_owned(),
        to: String::new(),
        max: 3,
    };
    if send(seats, seat, started, &where_am_i)?.is_empty() {
        faults.push("Orca does not answer after the last step".to_owned());
    }
    Ok(faults)
}

fn close(seats: &Seats, seat: u32, transcript: &Path) -> Result<()> {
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

#[cfg(all(test, target_os = "linux"))]
#[path = "speech_box_tests.rs"]
mod box_tests;
