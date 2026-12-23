use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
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

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (Version::parse(latest), Version::parse(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateKind {
    App,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNotice {
    pub kind: UpdateKind,
    pub version: String,
    pub current: String,
    pub download: String,
    #[serde(default)]
    pub server_name: Option<String>,
}

impl UpdateNotice {
    pub fn title(&self) -> String {
        match self.kind {
            UpdateKind::App => ryn_text::text!("update-app-title", version = self.version.as_str()),
            UpdateKind::Server => {
                ryn_text::text!("update-server-title", version = self.version.as_str())
            }
        }
    }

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
