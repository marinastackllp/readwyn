use std::process::{Command, Stdio};
use std::time::Duration;

use crate::{Incus, Result};

pub const POOL: &str = "default";

pub struct Drive<'a> {
    pub incus: &'a Incus,
    pub vm: String,
    /// 13 characters at most: Incus makes the serial `incus_<device>`, and QEMU refuses a serial of
    /// 20 characters or more.
    pub device: String,
    pub volume: String,
    pub clone: String,
}

pub const DEVICE_NAME_LIMIT: usize = 13;

impl Drive<'_> {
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

    pub fn unplug_words(&self) -> Vec<String> {
        strings(&[
            "config",
            "device",
            "remove",
            &self.incus.name(&self.vm),
            &self.device,
        ])
    }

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

    pub fn delete_words(&self) -> Vec<String> {
        strings(&[
            "storage",
            "volume",
            "delete",
            &format!("{}:{POOL}", self.incus.remote()),
            &self.clone,
        ])
    }

    pub fn copy(&self) -> Result<()> {
        run(self.incus, &self.copy_words())
    }

    pub fn plug(&self) -> Result<()> {
        run(self.incus, &self.plug_words())
    }

    pub fn has_volume(&self) -> bool {
        self.incus.volume_exists(&self.volume)
    }

    pub fn cloned(&self) -> bool {
        self.incus.volume_exists(&self.clone)
    }

    pub fn plugged(&self) -> bool {
        self.incus.has_device(&self.vm, &self.device)
    }

    /// Call [`Drive::remove`] first: a clone of an earlier run is kept as it is.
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
    /// After three dropped calls the volume counts as existing, so that a cleanup tries its delete.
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

    /// The users of an image volume ask only for its existence: write the image into another volume,
    /// and give it this name at the end.
    pub fn name_written_volume(&self, written: &str, volume: &str) -> Result<()> {
        let pool = format!("{}:{POOL}", self.remote());
        again(
            &format!("the name of {volume}"),
            || self.volume_exists(volume),
            || self.run(&["storage", "volume", "rename", &pool, written, volume]),
        )
    }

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

pub fn not_found(stderr: &str) -> bool {
    stderr.to_ascii_lowercase().contains("not found")
}

/// The Incus API can drop a call, also after the step happened: `done` prevents a second run.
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
