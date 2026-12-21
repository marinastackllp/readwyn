//! The notice of a new version on Linux (`docs/platforms/linux.md`, "Updates"): the card in the
//! sidebar that says that a new package of the app or of a Linux server is out.

use serde::{Deserialize, Serialize};

/// A version `MAJOR.MINOR.PATCH`, for example `0.2.0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// The version of `text`: three numbers with a dot between them. Any other text, for
    /// example `0.2`, `0.2.0-beta`, or `v0.2.0`, is not a version.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().split('.');
        let mut number = || -> Option<u32> {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            part.parse().ok()
        };
        let version = Version(number()?, number()?, number()?);
        parts.next().is_none().then_some(version)
    }
}

/// True if `latest` is a later version than `current`. If either is not a version, it
/// is false: the app says nothing.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (Version::parse(latest), Version::parse(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateKind {
    /// The app of this computer.
    App,
    /// The headless server of the Linux machine that the app is connected to.
    Server,
}

impl UpdateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            UpdateKind::App => "app",
            UpdateKind::Server => "server",
        }
    }
}

/// A new version is out (`LinuxLibrary.dc.html`, the card above the device card).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNotice {
    pub kind: UpdateKind,
    /// The new version, for example `0.2.0`.
    pub version: String,
    /// The version that is installed now: of this app, or of the server.
    pub current: String,
    /// The download page that "Download" opens in the browser.
    pub download: String,
    /// The name of the server, for [`UpdateKind::Server`].
    #[serde(default)]
    pub server_name: Option<String>,
}

impl UpdateNotice {
    /// "Readwyn 0.2.0 is out", "Readwyn server 0.2.0 is out".
    pub fn title(&self) -> String {
        match self.kind {
            UpdateKind::App => ryn_text::text!("update-app-title", version = self.version.as_str()),
            UpdateKind::Server => {
                ryn_text::text!("update-server-title", version = self.version.as_str())
            }
        }
    }

    /// "You have 0.1.0. Your libraries and settings stay.", "Sid’s NAS has 0.1.0. Install
    /// the new package there; its libraries stay."
    pub fn line(&self) -> String {
        match self.kind {
            UpdateKind::App => ryn_text::text!("update-app-line", current = self.current.as_str()),
            UpdateKind::Server => match self.server_name.as_deref() {
                Some(name) => ryn_text::text!(
                    "update-server-line",
                    name = name,
                    current = self.current.as_str()
                ),
                None => ryn_text::text!(
                    "update-server-line-unnamed",
                    current = self.current.as_str()
                ),
            },
        }
    }
}

#[cfg(test)]
#[path = "update_tests.rs"]
mod tests;
