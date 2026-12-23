use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use ryn_api::child::{ChildError, run};
use ryn_incus::{Drive, Incus};

use super::{Image, Section, image};
use crate::journey::Result;

pub const STAGE_LIMIT: Duration = Duration::from_secs(600);

pub const LINUX_DEVICE: &str = "ereader";

pub const MAC_IMAGES: &str = "journeys-images";

pub fn stage(system: &str, vm: &str, section: &Section, limit: Duration) -> Result<()> {
    let image = image(&section.image)?;
    match system {
        "linux" => with_deadline(&format!("the stage of {} in {vm}", image.name), limit, {
            let vm = vm.to_owned();
            move || stage_linux(&vm, &image)
        }),
        "macos" => stage_mac(vm, &image, limit),
        other => Err(format!("no e-reader on {other:?}")),
    }
}

pub fn unstage(system: &str, vm: &str, limit: Duration) -> Result<()> {
    match system {
        "linux" => with_deadline(&format!("the removal of the e-reader of {vm}"), limit, {
            let vm = vm.to_owned();
            move || {
                let incus = Incus::new()?;
                // The drive of any image names the same disk and clone.
                linux_drive(&incus, &vm, &super::IMAGES[0]).remove()
            }
        }),
        "macos" => mac_call(
            vm,
            "the removal of the e-reader",
            &mac_unstage_script(),
            limit,
        ),
        other => Err(format!("no e-reader on {other:?}")),
    }
}

pub fn linux_drive<'a>(incus: &'a Incus, vm: &str, image: &Image) -> Drive<'a> {
    Drive {
        incus,
        vm: vm.to_owned(),
        device: LINUX_DEVICE.to_owned(),
        volume: image.volume.to_owned(),
        clone: format!("{vm}-{LINUX_DEVICE}"),
    }
}

fn stage_linux(vm: &str, image: &Image) -> Result<()> {
    let incus = Incus::new()?;
    stage_drive(&linux_drive(&incus, vm, image), image)
}

trait Plug {
    fn has_volume(&self) -> bool;
    fn remove(&self) -> Result<()>;
    fn insert(&self) -> Result<()>;
}

impl Plug for Drive<'_> {
    fn has_volume(&self) -> bool {
        Drive::has_volume(self)
    }

    fn remove(&self) -> Result<()> {
        Drive::remove(self)
    }

    fn insert(&self) -> Result<()> {
        Drive::insert(self)
    }
}

fn stage_drive(drive: &impl Plug, image: &Image) -> Result<()> {
    if !drive.has_volume() {
        return Err(format!(
            "the build server has no volume {}: `IMAGES` in tools/journeys/src/device/mod.rs",
            image.volume
        ));
    }
    drive.remove()?;
    drive.insert()
}

static RUNNING: Mutex<Option<mpsc::Receiver<()>>> = Mutex::new(None);

/// The calls of `ryn_incus` have no deadline, so after the limit the thread can still run. The next
/// call waits for its end: else it can remove or insert the disk during the next stage.
fn with_deadline(
    what: &str,
    limit: Duration,
    work: impl FnOnce() -> Result<()> + Send + 'static,
) -> Result<()> {
    let start = Instant::now();
    let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(before) = running.take()
        && let Err(RecvTimeoutError::Timeout) = before.recv_timeout(limit)
    {
        *running = Some(before);
        return Err(format!(
            "{what}: the call before still runs after {} s",
            limit.as_secs()
        ));
    }
    let (done, wait) = mpsc::channel();
    let (ended, end) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(work());
        let _ = ended.send(());
    });
    match wait.recv_timeout(limit.saturating_sub(start.elapsed())) {
        Ok(result) => result,
        Err(_) => {
            *running = Some(end);
            Err(format!("{what}: no end in {} s", limit.as_secs()))
        }
    }
}

pub fn mac_script(image: &Image) -> String {
    let name = image.name;
    format!(
        r#"set -e
master="$HOME/{MAC_IMAGES}/{name}.img"
work="$HOME/{MAC_IMAGES}/run/{name}.img"
if [ ! -f "$master" ]; then
    echo "the macOS VM has no image $master: \`IMAGES\` in tools/journeys/src/device/mod.rs" >&2
    exit 3
fi
{clear}cp -c "$master" "$work"
"#,
        clear = mac_unstage_script()
    )
}

pub fn mac_unstage_script() -> String {
    format!(
        r#"set -e
mkdir -p "$HOME/{MAC_IMAGES}/run"
# `orchard ssh` runs the script in the login shell of the VM, zsh, where a glob without a
# match is an error: `find` lists the copies in each shell.
find "$HOME/{MAC_IMAGES}/run" -type f -name '*.img' | while IFS= read -r image; do
    hdiutil info | awk -v image="$image" '/^image-path/ {{ sub(/^image-path *: /, ""); path = $0 }} /^\/dev\/disk[0-9]+[ \t]/ && path == image {{ print $1 }}' | while IFS= read -r disk; do
        hdiutil detach -force "$disk" >/dev/null
    done
    rm -f "$image"
done
"#
    )
}

fn stage_mac(vm: &str, image: &Image, limit: Duration) -> Result<()> {
    mac_call(
        vm,
        &format!("the stage of {}", image.name),
        &mac_script(image),
        limit,
    )
}

fn mac_call(vm: &str, what: &str, script: &str, limit: Duration) -> Result<()> {
    let mut command = Command::new("orchard");
    command.args(["ssh", "vm", vm, script]);
    match run(&mut command, None, limit) {
        Ok(done) if done.status.success() => Ok(()),
        Ok(done) => Err(format!(
            "{what} in {vm}: {}: {}",
            done.status,
            one_line(&String::from_utf8_lossy(&done.stderr))
        )),
        Err(ChildError::TimedOut(_)) => {
            Err(format!("{what} in {vm}: no end in {} s", limit.as_secs()))
        }
        Err(e) => Err(format!("orchard: {e}")),
    }
}

/// The runner prints only the last line of a reason.
pub fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
