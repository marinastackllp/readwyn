//! The e-reader in the macOS VM: the copy of the image that the host made
//! (`~/journeys-images/run/<image>.img`, [`super::stage`]). A disk of `tart run --disk`
//! needs a new start of the VM, so the guest attaches the copy as a disk image instead.
//!
//! - A plug is `hdiutil attach -imagekey diskimage-class=CRawDiskImage`: Disk Arbitration
//!   mounts the volume at `/Volumes/<label>`, as it mounts a USB drive.
//! - An eject is `diskutil eject` of the disk, as Finder ejects a disk image: the unmount,
//!   then the detach.
//! - A pull is `diskutil unmount force`, then `hdiutil detach -force`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::host::MAC_IMAGES;
use super::{Image, Wrong};
use crate::desktop::{CliAnswer, Desktop, run_cli};
use crate::journey::Result;
use crate::wait::{POLL, START_LIMIT, STEP_LIMIT, until};

/// The deadline of a call of `hdiutil` or `diskutil`: an unmount first writes the
/// buffered data (`docs/devices/kobo.md`, "Writes in progress and eject").
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The pause before the user ejects again a volume that the app holds busy.
const EJECT_AGAIN: Duration = Duration::from_millis(500);

/// The folder of the read of a check, outside `/Volumes`.
const READ_FOLDER: &str = "ryn-journeys-device";

/// An attached copy of the image: its whole disk and the mounts of its volumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attached {
    pub disk: String,
    pub mounts: Vec<(String, PathBuf)>,
}

pub struct Ereader {
    /// The copy of the image of this run.
    copy: PathBuf,
}

impl Ereader {
    /// The copy of the run, not attached.
    pub fn prepare(image: &Image) -> Result<Ereader> {
        let copy = run_folder()?.join(format!("{}.img", image.name));
        if !copy.is_file() {
            return Err(format!(
                "no copy {}: the host staged no e-reader",
                copy.display()
            ));
        }
        if let Some(attached) = attached(&copy)? {
            detach(&attached.disk, true)?;
        }
        Ok(Ereader { copy })
    }

    /// The verb `connect`: attaches the copy, waits for the mount of Disk Arbitration, and
    /// gives the app access to the volume if the app asks for it ([`super::access`]).
    pub fn connect(&mut self, desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        if let Some(attached) = attached(&self.copy).map_err(Wrong::Machine)? {
            // A copy that is still attached: the cable goes out and in again, as on Linux.
            detach(&attached.disk, false).map_err(Wrong::Machine)?;
        }
        let (said, mount) = plug(&self.copy).map_err(Wrong::Machine)?;
        let access = super::access::give(desktop, &mount)?;
        Ok(format!("{said}{access}"))
    }

    /// The verb `eject`: `diskutil eject` of the disk, as Finder does. While the app holds
    /// the volume busy, the user ejects again ([`super::eject_again`]).
    pub fn eject(&mut self) -> std::result::Result<String, Wrong> {
        let plugged = attached(&self.copy)
            .map_err(Wrong::Machine)?
            .ok_or_else(|| Wrong::App("the e-reader is not connected".to_owned()))?;
        let busy = super::eject_again(STEP_LIMIT, EJECT_AGAIN, || {
            let mut command = Command::new("diskutil");
            command.args(["eject", &plugged.disk]);
            let answer = run_cli(command, CALL_LIMIT).map_err(Wrong::Machine)?;
            if answer.status == 0 {
                return Ok(());
            }
            let error = failure("diskutil eject", &answer);
            let busy = ["busy", "in use", "dissent"]
                .iter()
                .any(|w| error.to_ascii_lowercase().contains(w));
            Err(if busy {
                Wrong::App(error)
            } else {
                Wrong::Machine(error)
            })
        })?;
        until(STEP_LIMIT, POLL, || match attached(&self.copy)? {
            Some(_) => Err(format!("{} is still attached", plugged.disk)),
            None => Ok(()),
        })
        .map_err(Wrong::Machine)?;
        let targets: Vec<String> = plugged
            .mounts
            .iter()
            .map(|(_, m)| m.display().to_string())
            .collect();
        Ok(super::held_again(
            format!("ejected {}", targets.join(", ")),
            busy,
        ))
    }

    /// The folder in `/Volumes` where Disk Arbitration mounted the copy, if it is attached.
    pub fn mount(&self) -> Result<Option<PathBuf>> {
        Ok(attached(&self.copy)?.and_then(|a| {
            a.mounts
                .into_iter()
                .map(|(_, m)| m)
                .find(|m| m.starts_with("/Volumes"))
        }))
    }

    /// Gives `read` the root of the volume, read-only: through its mount if it is attached,
    /// else through an attach of its own, read-only, outside `/Volumes`.
    pub fn read(
        &mut self,
        read: &mut dyn FnMut(&Path) -> std::result::Result<String, Wrong>,
    ) -> std::result::Result<String, Wrong> {
        if let Some(attached) = attached(&self.copy).map_err(Wrong::Machine)?
            && let Some((_, mount)) = attached.mounts.first()
        {
            return read(mount);
        }
        let folder = std::env::temp_dir().join(READ_FOLDER);
        std::fs::create_dir_all(&folder)
            .map_err(|e| Wrong::Machine(format!("{}: {e}", folder.display())))?;
        let folder_text = folder.display().to_string();
        let copy_text = self.copy.display().to_string();
        hdiutil(&[
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
            &folder_text,
            "-imagekey",
            "diskimage-class=CRawDiskImage",
            &copy_text,
        ])
        .map_err(Wrong::Machine)?;
        let result = read(&folder);
        let detached = match attached(&self.copy) {
            Ok(Some(attached)) => detach(&attached.disk, false),
            Ok(None) => Ok(()),
            Err(e) => Err(e),
        }
        .map_err(Wrong::Machine);
        result.and_then(|seen| detached.map(|()| seen))
    }
}

/// The folder of the copies of the runs.
fn run_folder() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("no HOME")?;
    Ok(PathBuf::from(home).join(MAC_IMAGES).join("run"))
}

/// Attaches `copy` and waits for the mount of its volume in `/Volumes`. A volume that
/// macOS mounted read-only after the check at the attach is mounted again (`tools/readwyn-vm
/// kobo` does the same).
fn plug(copy: &Path) -> Result<(String, PathBuf)> {
    let copy_text = copy.display().to_string();
    hdiutil(&[
        "attach",
        "-noautoopen",
        "-imagekey",
        "diskimage-class=CRawDiskImage",
        &copy_text,
    ])?;
    let (device, mount) = until(START_LIMIT, POLL, || {
        attached(copy)?
            .and_then(|a| {
                a.mounts
                    .into_iter()
                    .find(|(_, m)| m.starts_with("/Volumes"))
            })
            .ok_or_else(|| "Disk Arbitration did not mount the e-reader".to_owned())
    })?;
    if read_only(&mount)? {
        let mount_text = mount.display().to_string();
        diskutil(&["unmount", &mount_text])?;
        diskutil(&["mount", &device])?;
    }
    Ok((format!("connected {device} at {}", mount.display()), mount))
}

/// True if the mount at `mount` is read-only.
fn read_only(mount: &Path) -> Result<bool> {
    let answer = run_cli(Command::new("mount"), CALL_LIMIT)?;
    if answer.status != 0 {
        return Err(failure("mount", &answer));
    }
    let needle = format!(" on {} (", mount.display());
    Ok(answer
        .stdout
        .lines()
        .any(|l| l.contains(&needle) && l.contains("read-only")))
}

/// The attached copy `copy`, from `hdiutil info`.
fn attached(copy: &Path) -> Result<Option<Attached>> {
    let mut command = Command::new("hdiutil");
    command.arg("info");
    let answer = run_cli(command, CALL_LIMIT)?;
    if answer.status != 0 {
        return Err(failure("hdiutil info", &answer));
    }
    Ok(attached_in(&answer.stdout, copy))
}

/// The attached copy `copy` in the text of `hdiutil info`.
pub fn attached_in(info: &str, copy: &Path) -> Option<Attached> {
    let wanted = copy.display().to_string();
    let mut found: Option<Attached> = None;
    let mut ours = false;
    for line in info.lines() {
        if line.starts_with("=====") {
            if found.is_some() {
                break;
            }
            ours = false;
        } else if let Some(path) = line.strip_prefix("image-path") {
            ours = path.trim_start().trim_start_matches(':').trim() == wanted;
        } else if ours && line.starts_with("/dev/disk") {
            let fields: Vec<&str> = line.split('\t').collect();
            let device = fields[0].trim().to_owned();
            let attached = found.get_or_insert_with(|| Attached {
                disk: device.clone(),
                mounts: Vec::new(),
            });
            if let Some(mount) = fields.get(2).map(|m| m.trim()).filter(|m| !m.is_empty()) {
                attached.mounts.push((device, PathBuf::from(mount)));
            }
        }
    }
    found
}

/// `hdiutil detach` of a disk, with `-force` for a pull.
fn detach(disk: &str, force: bool) -> Result<()> {
    if force {
        hdiutil(&["detach", "-force", disk])
    } else {
        hdiutil(&["detach", disk])
    }
}

fn hdiutil(args: &[&str]) -> Result<()> {
    tool("hdiutil", args)
}

fn diskutil(args: &[&str]) -> Result<()> {
    tool("diskutil", args)
}

fn tool(program: &str, args: &[&str]) -> Result<()> {
    let mut command = Command::new(program);
    command.args(args);
    let answer = run_cli(command, CALL_LIMIT)?;
    if answer.status == 0 {
        Ok(())
    } else {
        Err(failure(&format!("{program} {}", args.join(" ")), &answer))
    }
}

fn failure(what: &str, answer: &CliAnswer) -> String {
    if answer.timed_out {
        return format!("{what}: no end in {} s", CALL_LIMIT.as_secs());
    }
    format!("{what}: status {}: {}", answer.status, answer.stderr.trim())
}

/// The copy of the run: the one image file in the folder of the runs.
fn run_copy() -> Result<PathBuf> {
    let folder = run_folder()?;
    let copies: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "img"))
        .collect();
    match copies.as_slice() {
        [copy] => Ok(copy.clone()),
        other => Err(format!(
            "{} copies of an image in {}: the host stages one",
            other.len(),
            folder.display()
        )),
    }
}

/// The device side of the fault E ([`super::pull_out`]).
pub fn pull_out() -> Result<String> {
    let copy = run_copy()?;
    let plugged = attached(&copy)?
        .ok_or_else(|| "no e-reader is connected: the copy is not attached".to_owned())?;
    for (device, _) in &plugged.mounts {
        diskutil(&["unmount", "force", device])?;
    }
    detach(&plugged.disk, true)?;
    until(STEP_LIMIT, POLL, || match attached(&copy)? {
        Some(_) => Err(format!("{} is still attached", plugged.disk)),
        None => Ok(()),
    })?;
    let targets: Vec<String> = plugged
        .mounts
        .iter()
        .map(|(_, m)| m.display().to_string())
        .collect();
    Ok(format!(
        "pulled out {} (at {})",
        plugged.disk,
        targets.join(", ")
    ))
}

/// [`super::plug_back_script`]: the attach of the copy of the run, as [`plug`] attaches it.
pub fn plug_back_script() -> Result<String> {
    Ok(attach_script(&run_copy()?))
}

/// The script that attaches `copy` as a USB drive: Disk Arbitration mounts its volume.
pub fn attach_script(copy: &Path) -> String {
    format!(
        "hdiutil attach -noautoopen -imagekey diskimage-class=CRawDiskImage {} >/dev/null\n",
        ryn_api::command_line::shell_word(&copy.display().to_string())
    )
}

/// [`super::plug_back`]: attaches the copy of the run again.
pub fn plug_back() -> Result<String> {
    plug(&run_copy()?).map(|(said, _)| said)
}

#[cfg(test)]
#[path = "mac_tests.rs"]
mod tests;
