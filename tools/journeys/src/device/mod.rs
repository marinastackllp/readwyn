#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "only the sandboxed app of macOS asks for access")
)]
mod access;
mod host;
mod sql;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod system;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[path = "other.rs"]
mod system;

use serde::Deserialize;

use crate::desktop::Desktop;
use crate::journey::Result;

pub use host::{STAGE_LIMIT, stage, unstage};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub image: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Kobo,
    Kindle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image {
    pub name: &'static str,
    pub kind: Kind,
    pub volume: &'static str,
}

/// Copies of real e-readers, not in the repository: a block volume on the build server, and the
/// file `~/journeys-images/<name>.img` in the macOS VM.
///
/// To put an image into a new macOS VM: plug a read-only clone of its volume into the Linux desktop
/// VM, send the disk through `gzip` into `dd conv=sparse` of the file (`orchard ssh`), compare the
/// SHA-256 of the disk and of the file, and remove the clone.
pub const IMAGES: [Image; 2] = [
    Image {
        name: "kobo-libra-colour",
        kind: Kind::Kobo,
        volume: "readwyn-kobo",
    },
    Image {
        name: "kindle-classic",
        kind: Kind::Kindle,
        volume: "readwyn-kindle",
    },
];

pub fn image(name: &str) -> Result<Image> {
    IMAGES
        .iter()
        .find(|i| i.name == name)
        .copied()
        .ok_or_else(|| {
            let names: Vec<&str> = IMAGES.iter().map(|i| i.name).collect();
            format!("no e-reader image {name:?}: {}", names.join(", "))
        })
}

pub fn validate(section: &Section) -> Result<()> {
    image(&section.image).map(|_| ())
}

pub fn sql_check_built() -> Result<()> {
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    App(String),
    Machine(String),
}

pub fn eject_again(
    limit: std::time::Duration,
    pause: std::time::Duration,
    mut eject: impl FnMut() -> std::result::Result<(), Wrong>,
) -> std::result::Result<Option<String>, Wrong> {
    let start = std::time::Instant::now();
    let mut first: Option<String> = None;
    loop {
        match eject() {
            Ok(()) => return Ok(first),
            Err(Wrong::App(busy)) => {
                if start.elapsed() >= limit {
                    return Err(Wrong::App(format!(
                        "the app still holds the volume after {:.1} s: {busy}",
                        start.elapsed().as_secs_f64()
                    )));
                }
                first.get_or_insert(busy);
                std::thread::sleep(pause);
            }
            Err(machine) => return Err(machine),
        }
    }
}

pub fn held_again(done: String, busy: Option<String>) -> String {
    match busy {
        None => done,
        Some(busy) => format!("{done} (ejected again: {busy})"),
    }
}

pub struct Device {
    image: Image,
    system: system::Ereader,
}

impl Device {
    pub fn prepare(section: &Section, _desktop: &mut dyn Desktop) -> Result<Device> {
        let image = image(&section.image)?;
        Ok(Device {
            image,
            system: system::Ereader::prepare(&image)?,
        })
    }

    pub fn connect(&mut self, desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        self.system.connect(desktop)
    }

    pub fn eject(&mut self, _desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        self.system.eject()
    }

    pub fn mount(&self) -> Result<Option<std::path::PathBuf>> {
        self.system.mount()
    }

    pub fn check_sql(
        &mut self,
        sql: &str,
        expect: &serde_json::Value,
    ) -> std::result::Result<String, Wrong> {
        let kind = self.image.kind;
        self.system
            .read(&mut |root| sql::check(root, kind, sql, expect))
    }
}

pub fn pull_out() -> Result<String> {
    system::pull_out()
}

pub fn plug_back() -> Result<String> {
    system::plug_back()
}

pub fn plug_back_script() -> Result<String> {
    system::plug_back_script()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
