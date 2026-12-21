//! The e-reader in the Linux desktop VM: the USB disk that the host plugged in
//! ([`super::stage`]). The guest runs as the desktop user, with `sudo` for the writes to
//! `/sys`.
//!
//! - A plug is a scan of the SCSI host of the USB disk (`/sys/class/scsi_host/hostN/scan`):
//!   the kernel finds the disk again, and GNOME mounts it at `/media/<user>/<label>`, as it
//!   mounts a USB drive.
//! - A pull is a delete of the SCSI disk (`/sys/block/<disk>/device/delete`): the kernel
//!   drops the disk, and udisks removes its mount.
//! - An eject is the unmount of udisks (`udisksctl unmount`), as the file manager does.
//!   The power-off of udisks needs a process of the active session, and the guest runs
//!   outside it, so the disk stays without a mount: the state after the eject of the app in
//!   this VM (`ryn_device_sync::eject::udisks_eject`).
//!
//! The guest unmounts and deletes disks, so it touches only the disk that the host plugged
//! in: a USB disk with the values of [`staged`], at the address that [`Ereader::prepare`]
//! found. A real e-reader on USB has other values. [`Ereader::prepare`] also refuses a
//! machine that is no VM.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use ryn_api::command_line::shell_word;
use ryn_parse::mountinfo::unescape;

use super::{Image, Wrong};
use crate::desktop::{CliAnswer, Desktop, run_cli};
use crate::journey::Result;
use crate::wait::{POLL, START_LIMIT, STEP_LIMIT, until};

/// The deadline of a call of `udisksctl`, `sudo`, or `mount`.
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The time that GNOME has to mount the disk that the host plugged in, before the guest
/// takes it away.
const STAGED_MOUNT_LIMIT: Duration = Duration::from_secs(10);

/// The pause before the user ejects again a volume that the app holds busy.
const EJECT_AGAIN: Duration = Duration::from_millis(500);

/// The folder of the read of a check.
const READ_FOLDER: &str = "ryn-journeys-device";

/// The values of the USB disk that the host plugs in (`ryn_incus::Drive`, `io.bus=usb`), as
/// the desktop VM showed them on 2026-12-18: `/sys/block/<disk>/device/vendor` and `model`,
/// and the `product` of the USB device above the disk.
const STAGED_VENDOR: &str = "QEMU";
const STAGED_MODEL: &str = "QEMU HARDDISK";
const STAGED_PRODUCT: &str = "QEMU USB HARDDRIVE";

/// The address of the e-reader that [`Ereader::prepare`] found: the fault E pulls out and
/// plugs back only the disk at this address.
static STAGED: Mutex<Option<Address>> = Mutex::new(None);

/// The address of a SCSI disk: host, channel, target, and LUN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address {
    pub host: u32,
    pub channel: u32,
    pub target: u32,
    pub lun: u32,
}

/// A USB disk of the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    /// The name in `/sys/block`, for example `sdb`.
    pub name: String,
    pub address: Address,
}

/// A mount: the device and the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub source: String,
    pub target: PathBuf,
}

pub struct Ereader {
    /// The address of the disk of the e-reader: it stays the same after a pull and a
    /// scan.
    address: Address,
}

impl Ereader {
    /// Waits for the USB disk that the host plugged in and for its mount by the desktop,
    /// then takes the disk away: the e-reader is not connected at the first step. On a
    /// machine that is no VM, it does nothing and gives an error.
    pub fn prepare(_image: &Image) -> Result<Ereader> {
        in_a_vm()?;
        let disk = until(START_LIMIT, POLL, || {
            match staged_disks(Path::new(SYS_BLOCK))?.as_slice() {
                [disk] => Ok(disk.clone()),
                [] => Err("no staged USB disk: the host plugged in no e-reader".to_owned()),
                more => Err(format!(
                    "{} staged USB disks: the e-reader is not alone",
                    more.len()
                )),
            }
        })?;
        *STAGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(disk.address);
        let _ = until(STAGED_MOUNT_LIMIT, POLL, || {
            if mounts_of(&disk.name)?.is_empty() {
                Err("no mount".to_owned())
            } else {
                Ok(())
            }
        });
        let ereader = Ereader {
            address: disk.address,
        };
        ereader.take_away(&disk).map_err(wrong_text)?;
        Ok(ereader)
    }

    /// The verb `connect`: a scan finds the disk, and the desktop mounts it.
    pub fn connect(&mut self, _desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        if let Some(disk) = self.disk().map_err(Wrong::Machine)? {
            // The disk of an eject: the cable goes out and in again.
            self.take_away(&disk)?;
        }
        let disk = self.scan().map_err(Wrong::Machine)?;
        let mount = until(START_LIMIT, POLL, || {
            mounts_of(&disk.name)?
                .into_iter()
                .find(|m| in_mount_roots(&m.target))
                .ok_or_else(|| format!("the desktop did not mount /dev/{}", disk.name))
        })
        .map_err(Wrong::Machine)?;
        Ok(format!(
            "connected {} at {}",
            mount.source,
            mount.target.display()
        ))
    }

    /// The verb `eject`: the unmount of udisks, as the file manager does. While the app
    /// holds the volume busy, the user ejects again ([`super::eject_again`]).
    pub fn eject(&mut self) -> std::result::Result<String, Wrong> {
        let disk = self
            .disk()
            .map_err(Wrong::Machine)?
            .ok_or_else(|| Wrong::App("the e-reader is not connected".to_owned()))?;
        let mounts = mounts_of(&disk.name).map_err(Wrong::Machine)?;
        if mounts.is_empty() {
            return Err(Wrong::App(format!(
                "/dev/{} has no mount to eject",
                disk.name
            )));
        }
        let busy = super::eject_again(STEP_LIMIT, EJECT_AGAIN, || {
            for mount in mounts_of(&disk.name).map_err(Wrong::Machine)? {
                unmount(&mount.source)?;
            }
            Ok(())
        })?;
        until(STEP_LIMIT, POLL, || {
            if mounts_of(&disk.name)?.is_empty() {
                Ok(())
            } else {
                Err(format!("/dev/{} still has a mount", disk.name))
            }
        })
        .map_err(Wrong::Machine)?;
        let targets: Vec<String> = mounts
            .iter()
            .map(|m| m.target.display().to_string())
            .collect();
        Ok(super::held_again(
            format!("ejected {}", targets.join(", ")),
            busy,
        ))
    }

    /// Gives `read` the root of the volume of the e-reader, read-only. A mounted volume is
    /// read through its mount. A disk without a mount gets a mount of its own, read-only,
    /// outside the mount roots, for the read. A pulled disk comes back for the read and
    /// goes away again after it.
    pub fn read(
        &mut self,
        read: &mut dyn FnMut(&Path) -> std::result::Result<String, Wrong>,
    ) -> std::result::Result<String, Wrong> {
        let present = self.disk().map_err(Wrong::Machine)?;
        let pulled = present.is_none();
        let disk = match present {
            Some(disk) => disk,
            None => {
                let disk = self.scan().map_err(Wrong::Machine)?;
                // The desktop mounts the disk that came back: its mount goes first.
                let _ = until(STAGED_MOUNT_LIMIT, POLL, || {
                    if mounts_of(&disk.name)?.is_empty() {
                        Err("no mount".to_owned())
                    } else {
                        Ok(())
                    }
                });
                for mount in mounts_of(&disk.name).map_err(Wrong::Machine)? {
                    unmount(&mount.source)?;
                }
                disk
            }
        };
        let result = read_mounted_or_alone(&disk, read);
        if pulled {
            self.take_away(&disk)?;
        }
        result
    }

    /// The folder where the desktop mounted the e-reader, if it is connected and mounted.
    pub fn mount(&self) -> Result<Option<PathBuf>> {
        let Some(disk) = self.disk()? else {
            return Ok(None);
        };
        Ok(mounts_of(&disk.name)?
            .into_iter()
            .find(|m| in_mount_roots(&m.target))
            .map(|m| m.target))
    }

    /// The disk of the e-reader, if the system has it.
    fn disk(&self) -> Result<Option<Disk>> {
        disk_at(self.address)
    }

    /// Unmounts the disk and deletes it: the cable goes out after an eject. The desktop
    /// reads a volume that it just mounted for a moment (on 2026-12-18 one unmount before
    /// the first step found it busy), so a busy volume is unmounted again, as an eject is.
    fn take_away(&self, disk: &Disk) -> std::result::Result<(), Wrong> {
        super::eject_again(STEP_LIMIT, EJECT_AGAIN, || {
            for mount in mounts_of(&disk.name).map_err(Wrong::Machine)? {
                unmount(&mount.source)?;
            }
            Ok(())
        })?;
        delete(disk).map_err(Wrong::Machine)
    }

    /// The scan of the SCSI host of the e-reader, until the disk shows.
    fn scan(&self) -> Result<Disk> {
        scan(self.address)
    }
}

/// The staged disk at `address`, if the system has it.
fn disk_at(address: Address) -> Result<Option<Disk>> {
    Ok(staged_disks(Path::new(SYS_BLOCK))?
        .into_iter()
        .find(|d| d.address == address))
}

/// The scan of the SCSI address `address` only, until its staged disk shows.
fn scan(address: Address) -> Result<Disk> {
    let Address {
        host,
        channel,
        target,
        lun,
    } = address;
    sudo_write(
        &format!("/sys/class/scsi_host/host{host}/scan"),
        &format!("{channel} {target} {lun}"),
    )?;
    until(STEP_LIMIT, POLL, || {
        disk_at(address)?.ok_or_else(|| format!("no disk at {host}:{channel}:{target}:{lun}"))
    })
}

/// An error unless this machine is a VM (`systemd-detect-virt --vm`). On a real machine a
/// USB disk can be the e-reader of the user.
fn in_a_vm() -> Result<()> {
    let mut command = Command::new("systemd-detect-virt");
    command.arg("--vm");
    let answer = run_cli(command, CALL_LIMIT)?;
    if is_vm(&answer.stdout) {
        Ok(())
    } else {
        Err(format!(
            "systemd-detect-virt --vm gave {:?}: the guest touches the e-reader only in a VM",
            answer.stdout.trim()
        ))
    }
}

/// True if the output of `systemd-detect-virt --vm` names a VM: not `none`, and not empty.
pub fn is_vm(output: &str) -> bool {
    let answer = output.trim();
    !answer.is_empty() && answer != "none"
}

/// True if the values of a USB disk are those of the disk that the host plugs in
/// ([`STAGED_VENDOR`], [`STAGED_MODEL`], [`STAGED_PRODUCT`]). The kernel pads `vendor`
/// and `model` with spaces.
pub fn staged(vendor: &str, model: &str, product: &str) -> bool {
    vendor.trim() == STAGED_VENDOR
        && model.trim() == STAGED_MODEL
        && product.trim() == STAGED_PRODUCT
}

/// The text of an error of the guest for the runner: [`Ereader::prepare`] has only
/// errors of the machine.
fn wrong_text(wrong: Wrong) -> String {
    match wrong {
        Wrong::App(e) | Wrong::Machine(e) => e,
    }
}

/// Reads the volume of `disk` through its mount, or through a mount of its own if it has
/// none. On 2026-12-18 the system mounted the ejected disk again between the look and the
/// mount of the read: the read then goes through that mount.
fn read_mounted_or_alone(
    disk: &Disk,
    read: &mut dyn FnMut(&Path) -> std::result::Result<String, Wrong>,
) -> std::result::Result<String, Wrong> {
    let mut tries = 0;
    loop {
        tries += 1;
        if let Some(mount) = mounts_of(&disk.name).map_err(Wrong::Machine)?.first() {
            return read(&mount.target);
        }
        let result = read_alone(disk, read);
        let mounted_since = matches!(result, Err(Wrong::Machine(_)))
            && tries < 3
            && !mounts_of(&disk.name).map_err(Wrong::Machine)?.is_empty();
        if !mounted_since {
            return result;
        }
    }
}

/// Reads the volume of a disk without a mount through a mount of its own, read-only.
fn read_alone(
    disk: &Disk,
    read: &mut dyn FnMut(&Path) -> std::result::Result<String, Wrong>,
) -> std::result::Result<String, Wrong> {
    let folder = std::env::temp_dir().join(READ_FOLDER);
    std::fs::create_dir_all(&folder)
        .map_err(|e| Wrong::Machine(format!("{}: {e}", folder.display())))?;
    let (uid, gid) = owner().map_err(Wrong::Machine)?;
    let source = format!("/dev/{}", volume_of(&disk.name).map_err(Wrong::Machine)?);
    let options = format!("ro,uid={uid},gid={gid}");
    let folder_text = folder.display().to_string();
    sudo(&["mount", "-o", &options, &source, &folder_text]).map_err(Wrong::Machine)?;
    let result = read(&folder);
    let unmounted = sudo(&["umount", &folder_text]).map_err(Wrong::Machine);
    result.and_then(|seen| unmounted.map(|()| seen))
}

/// The user and the group of this process, for the files of a mount of FAT.
fn owner() -> Result<(u32, u32)> {
    use std::os::unix::fs::MetadataExt;
    let me = std::fs::metadata("/proc/self").map_err(|e| format!("/proc/self: {e}"))?;
    Ok((me.uid(), me.gid()))
}

/// The partition that holds the file system of a disk: its first partition, or the disk
/// itself if it has none (the Kobo image has a file system from sector 0).
fn volume_of(name: &str) -> Result<String> {
    let folder = Path::new(SYS_BLOCK).join(name);
    let mut partitions: Vec<String> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .filter(|e| e.path().join("partition").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    partitions.sort();
    Ok(partitions
        .into_iter()
        .next()
        .unwrap_or_else(|| name.to_owned()))
}

/// The folder of the block devices of the kernel.
const SYS_BLOCK: &str = "/sys/block";

/// The USB disks that the host plugged in ([`staged`]), from the folder `block` of the
/// block devices: [`SYS_BLOCK`] on the guest, a fake tree in a test.
pub fn staged_disks(block: &Path) -> Result<Vec<Disk>> {
    let entries = std::fs::read_dir(block).map_err(|e| format!("{}: {e}", block.display()))?;
    let mut disks: Vec<Disk> = entries
        .flatten()
        .filter_map(|entry| {
            let path = std::fs::canonicalize(entry.path()).ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let disk = usb_disk(&name, &path.to_string_lossy())?;
            let device = entry.path().join("device");
            let read = |file: &str| std::fs::read_to_string(device.join(file)).ok();
            let product = usb_product(&path)?;
            staged(&read("vendor")?, &read("model")?, &product).then_some(disk)
        })
        .collect();
    disks.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(disks)
}

/// The `product` of the USB device above the folder `path` of a disk: the first folder
/// above it with a file `product`.
fn usb_product(path: &Path) -> Option<String> {
    path.ancestors()
        .find_map(|folder| std::fs::read_to_string(folder.join("product")).ok())
}

/// The USB disk `name` with the real path `path` of its folder in `/sys/block`, for
/// example `/sys/devices/pci0000:00/…/usb2/2-4/2-4:1.0/host7/target7:0:0/7:0:0:0/block/sdb`.
/// `None` for a disk that is not on USB.
pub fn usb_disk(name: &str, path: &str) -> Option<Disk> {
    let parts: Vec<&str> = path.split('/').collect();
    if !parts.iter().any(|p| p.starts_with("usb")) {
        return None;
    }
    let block = parts.iter().position(|p| *p == "block")?;
    let address = parts.get(block.checked_sub(1)?)?;
    let numbers: Vec<u32> = address
        .split(':')
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    let [host, channel, target, lun] = numbers.as_slice() else {
        return None;
    };
    Some(Disk {
        name: name.to_owned(),
        address: Address {
            host: *host,
            channel: *channel,
            target: *target,
            lun: *lun,
        },
    })
}

/// The mounts of the disk `name` and of its partitions, from `/proc/self/mountinfo`.
pub fn mounts_of(name: &str) -> Result<Vec<Mount>> {
    let text = std::fs::read_to_string("/proc/self/mountinfo")
        .map_err(|e| format!("/proc/self/mountinfo: {e}"))?;
    Ok(mounts_in(&text, name))
}

/// The mounts of the disk `name` and of its partitions in the text of `mountinfo`.
pub fn mounts_in(mountinfo: &str, name: &str) -> Vec<Mount> {
    let disk = format!("/dev/{name}");
    mountinfo
        .lines()
        .filter_map(|line| {
            let (left, right) = line.split_once(" - ")?;
            let target = left.split(' ').nth(4)?;
            let source = right.split(' ').nth(1)?;
            let ours = source == disk
                || source.strip_prefix(&disk).is_some_and(|rest| {
                    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())
                });
            ours.then(|| Mount {
                source: source.to_owned(),
                target: PathBuf::from(unescape(target)),
            })
        })
        .collect()
}

/// True if the folder is in a mount root of a Linux desktop: `/media/<user>/<name>` or
/// `/run/media/<user>/<name>`, where the app looks for e-readers.
pub fn in_mount_roots(target: &Path) -> bool {
    let parts: Vec<&str> = target
        .to_str()
        .unwrap_or_default()
        .trim_start_matches('/')
        .split('/')
        .collect();
    matches!(parts.as_slice(), ["media", _, _] | ["run", "media", _, _])
}

/// `udisksctl unmount` of a mounted device, as the file manager does. A busy volume is a
/// fault of the app: another program of the user holds a file open, and the guest runs
/// nothing on the e-reader.
fn unmount(source: &str) -> std::result::Result<(), Wrong> {
    let mut command = Command::new("udisksctl");
    command.args(["unmount", "--no-user-interaction", "--block-device", source]);
    let answer = run_cli(command, CALL_LIMIT).map_err(Wrong::Machine)?;
    if answer.status == 0 {
        return Ok(());
    }
    let error = failure("udisksctl unmount", &answer);
    if error.to_ascii_lowercase().contains("busy") {
        Err(Wrong::App(error))
    } else {
        Err(Wrong::Machine(error))
    }
}

/// Deletes the SCSI disk and waits until the system no longer has it.
fn delete(disk: &Disk) -> Result<()> {
    sudo_write(&format!("{SYS_BLOCK}/{}/device/delete", disk.name), "1")?;
    let folder = Path::new(SYS_BLOCK).join(&disk.name);
    until(STEP_LIMIT, POLL, || {
        if folder.exists() {
            Err(format!("/dev/{} is still there", disk.name))
        } else {
            Ok(())
        }
    })
}

/// Writes `text` into the file `path` of `/sys` as root.
fn sudo_write(path: &str, text: &str) -> Result<()> {
    let script = format!("printf '%s\\n' '{text}' > '{path}'");
    sudo(&["sh", "-c", &script])
}

/// Runs a program with `sudo -n` (the desktop user of the VM has `sudo` without a
/// password).
fn sudo(args: &[&str]) -> Result<()> {
    let mut command = Command::new("sudo");
    command.arg("-n").args(args);
    let answer = run_cli(command, CALL_LIMIT)?;
    if answer.status == 0 {
        Ok(())
    } else {
        Err(failure(&format!("sudo {}", args.join(" ")), &answer))
    }
}

fn failure(what: &str, answer: &CliAnswer) -> String {
    if answer.timed_out {
        return format!("{what}: no end in {} s", CALL_LIMIT.as_secs());
    }
    format!("{what}: status {}: {}", answer.status, answer.stderr.trim())
}

/// The address that [`Ereader::prepare`] found, for the fault E.
fn staged_address() -> Result<Address> {
    STAGED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .ok_or_else(|| "no e-reader of a journey: Device::prepare did not run".to_owned())
}

/// The device side of the fault E ([`super::pull_out`]): deletes the staged disk at the
/// address of the e-reader, and no other disk.
pub fn pull_out() -> Result<String> {
    let address = staged_address()?;
    let disk = disk_at(address)?.ok_or_else(|| "no e-reader is connected".to_owned())?;
    let mounts: Vec<String> = mounts_of(&disk.name)?
        .iter()
        .map(|m| m.target.display().to_string())
        .collect();
    delete(&disk)?;
    Ok(if mounts.is_empty() {
        format!("pulled out /dev/{}", disk.name)
    } else {
        format!("pulled out /dev/{} (at {})", disk.name, mounts.join(", "))
    })
}

/// [`super::plug_back_script`]: the scan of the address of the e-reader only, as root.
pub fn plug_back_script() -> Result<String> {
    Ok(scan_script(staged_address()?))
}

/// The script of root that scans the SCSI address `address` only: the kernel finds the
/// disk there again. The script fails unless the address has a disk again within about
/// 10 s: a teardown keeps the state of the fault E then, and the leftovers name it.
pub fn scan_script(address: Address) -> String {
    scan_script_in(Path::new("/sys"), address, SCAN_TRIES)
}

/// The checks of the script of [`scan_script`] for a disk at the address: one each 0.1 s.
const SCAN_TRIES: u32 = 100;

/// [`scan_script`] in the folder `sys` of the kernel (a fake tree in a test), with `tries`
/// checks for the disk.
pub fn scan_script_in(sys: &Path, address: Address, tries: u32) -> String {
    let Address {
        host,
        channel,
        target,
        lun,
    } = address;
    let scan = shell_word(&format!(
        "{}/class/scsi_host/host{host}/scan",
        sys.display()
    ));
    let block = shell_word(&format!(
        "{}/class/scsi_device/{host}:{channel}:{target}:{lun}/device/block",
        sys.display()
    ));
    format!(
        "printf '%s\\n' '{channel} {target} {lun}' > {scan} || exit 1\n\
         n=0; until [ -e {block} ]; do n=$((n+1)); [ \"$n\" -ge {tries} ] && exit 1; sleep 0.1; done\n"
    )
}

/// [`super::plug_back`]: a scan of the address of the e-reader only, until the desktop
/// mounts its disk.
pub fn plug_back() -> Result<String> {
    let disk = scan(staged_address()?)?;
    until(START_LIMIT, POLL, || {
        let mount = mounts_of(&disk.name)?
            .into_iter()
            .find(|m| in_mount_roots(&m.target))
            .ok_or_else(|| format!("the desktop did not mount /dev/{}", disk.name))?;
        Ok(format!(
            "connected {} at {}",
            mount.source,
            mount.target.display()
        ))
    })
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
