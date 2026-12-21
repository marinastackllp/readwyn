//! The plug of an e-reader: a clone of an image volume (`readwyn-kobo`, `readwyn-kindle`),
//! connected to a VM as a USB disk. The speech checks (`tools/linux-driver/src/speech.rs`),
//! the strangers (`tools/linux-driver/src/strangers.rs`), and the journeys
//! (`tools/journeys/src/device/`) plug their e-readers with [`Drive`]. A check never
//! writes to the image volume itself: each run gets a new clone.
//!
//! On ZFS a copy of a volume in its own pool is a clone: it takes less than a second and
//! no space until the VM writes to it.

use std::process::{Command, Stdio};
use std::time::Duration;

use crate::{Incus, Result};

/// The storage pool of the image volumes and of their clones.
pub const POOL: &str = "default";

/// A clone of an image volume, and the USB disk of a VM that holds it.
pub struct Drive<'a> {
    pub incus: &'a Incus,
    /// The instance that gets the disk.
    pub vm: String,
    /// The name of the disk in the configuration of the instance. Incus makes the serial
    /// `incus_<device>` of the disk from it, and QEMU refuses a serial of 20 characters or
    /// more: the name has 13 characters at most.
    pub device: String,
    /// The image volume.
    pub volume: String,
    /// The clone of the image volume that the instance gets.
    pub clone: String,
}

/// The longest name of the disk of a [`Drive`] ([`Drive::device`]).
pub const DEVICE_NAME_LIMIT: usize = 13;

impl Drive<'_> {
    /// The words of `incus` that make the clone of the image volume.
    pub fn copy_words(&self) -> Vec<String> {
        let pool = format!("{}:{POOL}", self.incus.remote());
        strings(&[
            "storage",
            "volume",
            "copy",
            &format!("{pool}/{}", self.volume),
            &format!("{pool}/{}", self.clone),
        ])
    }

    /// The words of `incus` that connect the clone to the instance as a USB disk.
    pub fn plug_words(&self) -> Vec<String> {
        strings(&[
            "config",
            "device",
            "add",
            &self.incus.name(&self.vm),
            &self.device,
            "disk",
            &format!("pool={POOL}"),
            &format!("source={}", self.clone),
            "io.bus=usb",
        ])
    }

    /// The words of `incus` that take the USB disk away from the instance.
    pub fn unplug_words(&self) -> Vec<String> {
        strings(&[
            "config",
            "device",
            "remove",
            &self.incus.name(&self.vm),
            &self.device,
        ])
    }

    /// An error if the clone has the name of the image volume: a delete of the clone would
    /// delete the image. [`Drive::remove`] and [`Drive::remove_quietly`] check it first.
    pub fn deletes_no_image(&self) -> Result<()> {
        if self.clone == self.volume {
            Err(format!(
                "the clone of {} has the name of the image volume: no delete",
                self.volume
            ))
        } else {
            Ok(())
        }
    }

    /// The words of `incus` that delete the clone. Never the image volume
    /// ([`Drive::deletes_no_image`]).
    pub fn delete_words(&self) -> Vec<String> {
        strings(&[
            "storage",
            "volume",
            "delete",
            &format!("{}:{POOL}", self.incus.remote()),
            &self.clone,
        ])
    }

    /// Makes the clone of the image volume.
    pub fn copy(&self) -> Result<()> {
        run(self.incus, &self.copy_words())
    }

    /// Connects the clone to the instance as a USB disk.
    pub fn plug(&self) -> Result<()> {
        run(self.incus, &self.plug_words())
    }

    /// True if the image volume exists ([`Incus::volume_exists`]).
    pub fn has_volume(&self) -> bool {
        self.incus.volume_exists(&self.volume)
    }

    /// True if the clone exists ([`Incus::volume_exists`]).
    pub fn cloned(&self) -> bool {
        self.incus.volume_exists(&self.clone)
    }

    /// True if the instance has the USB disk.
    pub fn plugged(&self) -> bool {
        self.incus.has_device(&self.vm, &self.device)
    }

    /// A new clone, connected as a USB disk: each step runs [`again`] after a dropped call.
    /// Call [`Drive::remove`] first: a clone of an earlier run is not new.
    pub fn insert(&self) -> Result<()> {
        again(
            &format!("the clone of {}", self.volume),
            || self.cloned(),
            || self.copy(),
        )?;
        again(
            &format!("the drive {}", self.device),
            || self.plugged(),
            || self.plug(),
        )
    }

    /// Takes the USB disk away from the instance and deletes the clone: each step runs
    /// [`again`] after a dropped call. Nothing happens to a disk or a clone that is not
    /// there.
    pub fn remove(&self) -> Result<()> {
        self.deletes_no_image()?;
        again(
            &format!("the removal of the drive {}", self.device),
            || !self.plugged(),
            || run(self.incus, &self.unplug_words()),
        )?;
        again(
            &format!("the delete of {}", self.clone),
            || !self.cloned(),
            || run(self.incus, &self.delete_words()),
        )
    }

    /// Takes the USB disk away and deletes the clone, once each, with no output: for a
    /// cleanup that does not know whether the disk is there.
    pub fn remove_quietly(&self) {
        if self.deletes_no_image().is_err() {
            return;
        }
        for words in [self.unplug_words(), self.delete_words()] {
            let _ = Command::new("incus")
                .args(&words)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

impl Incus {
    /// True if the volume exists in [`POOL`]. Only an answer "not found" of the server
    /// means that it does not: a dropped call is tried again, and after three dropped calls
    /// the volume counts as existing, so that a cleanup tries its delete and a clone is never
    /// left on the server.
    pub fn volume_exists(&self, volume: &str) -> bool {
        for _ in 0..3 {
            let out = Command::new("incus")
                .args([
                    "storage",
                    "volume",
                    "show",
                    &format!("{}:{POOL}", self.remote()),
                    volume,
                ])
                .stdin(Stdio::null())
                .output();
            match out {
                Ok(o) if o.status.success() => return true,
                Ok(o) if not_found(&String::from_utf8_lossy(&o.stderr)) => return false,
                _ => std::thread::sleep(Duration::from_secs(5)),
            }
        }
        true
    }

    /// True if the configuration of the instance has the device `device`.
    pub fn has_device(&self, instance: &str, device: &str) -> bool {
        Command::new("incus")
            .args(["config", "device", "show", &self.name(instance)])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|o| {
                o.status.success()
                    && String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .any(|l| l == format!("{device}:"))
            })
    }
}

/// True if an error of the `incus` client says that the object does not exist.
pub fn not_found(stderr: &str) -> bool {
    stderr.to_ascii_lowercase().contains("not found")
}

/// Runs a step up to three times: the Incus API can drop a call (`docs/platforms/vm-linux.md`,
/// "The Incus API can drop a call"). `done` says whether the step already happened, so that
/// a call that worked but lost its answer does not run twice.
pub fn again(what: &str, done: impl Fn() -> bool, step: impl Fn() -> Result<()>) -> Result<()> {
    let mut last = String::new();
    for attempt in 0..3 {
        if done() {
            return Ok(());
        }
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(10));
        }
        match step() {
            Ok(()) => return Ok(()),
            Err(e) => last = e,
        }
    }
    if done() {
        Ok(())
    } else {
        Err(format!("{what}: {last}"))
    }
}

fn run(incus: &Incus, words: &[String]) -> Result<()> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    incus.run(&words)
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

#[cfg(test)]
#[path = "drive_tests.rs"]
mod tests;
