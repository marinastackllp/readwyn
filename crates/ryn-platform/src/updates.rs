use std::fs;
use std::path::PathBuf;

use parking_lot::Mutex;
use ryn_api::update::is_newer;
use ryn_api::{ApiResult, Timestamp, UpdateKind, UpdateNotice};
use ryn_http::{HttpClient, Request};
use serde::{Deserialize, Serialize};

use ryn_host::Host;
use ryn_host::config::{Paths, Settings, write_cache_if_changed};

pub const LATEST_URL: &str = "https://readwyn.com/linux/latest.json";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Two processes of one binary give the same build. The app starts a background server of another
/// build again.
pub fn build() -> &'static str {
    static BUILD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BUILD.get_or_init(|| match binary_identity() {
        Some(identity) => format!("{VERSION}+{identity}"),
        None => VERSION.to_owned(),
    })
}

fn binary_identity() -> Option<String> {
    if let Some(uuid) = crate::crash::main_image().and_then(|image| image.uuid) {
        return Some(uuid.iter().map(|b| format!("{b:02x}")).collect());
    }
    // `/proc/self/exe` names the file that the process runs, also after a new package replaced the
    // file at its path.
    #[cfg(target_os = "linux")]
    let exe = std::path::PathBuf::from("/proc/self/exe");
    #[cfg(not(target_os = "linux"))]
    let exe = std::env::current_exe().ok()?;
    let metadata = fs::metadata(exe).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::MetadataExt;
        format!("{:x}.{:x}", metadata.dev(), metadata.ino())
    };
    #[cfg(not(unix))]
    let file = String::new();
    Some(format!("{file}.{:x}.{modified:x}", metadata.len()))
}

pub(crate) const CHECK_EVERY: i64 = 24 * 60 * 60 * 1000;
pub(crate) const RETRY_AFTER: i64 = 60 * 60 * 1000;
const CHECK_FILE: &str = "update-check.json";
pub(crate) const DOCUMENT_BYTES: u64 = 64 * 1024;

static CHECKING: Mutex<()> = Mutex::new(());

/// In memory, not in the file: the next start of the app tries again at once.
static RETRY: Mutex<std::collections::BTreeMap<std::path::PathBuf, Timestamp>> =
    Mutex::new(std::collections::BTreeMap::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Platform {
    MacOs,
    Linux,
    Windows,
}

impl Platform {
    pub fn current() -> Platform {
        if cfg!(target_os = "linux") {
            Platform::Linux
        } else if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::MacOs
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Latest {
    #[serde(default)]
    pub app: Option<Release>,
    #[serde(default)]
    pub server: Option<Release>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Release {
    pub version: String,
    pub download: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerVersion {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub headless: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct CheckFile {
    #[serde(default)]
    next: Option<Timestamp>,
    #[serde(default)]
    latest: Option<Latest>,
}

pub(crate) struct Check<'a> {
    pub http: &'a dyn HttpClient,
    pub paths: &'a Paths,
    pub now: Timestamp,
    pub platform: Platform,
    pub url: String,
    pub current: String,
}

impl Check<'_> {
    fn file(&self) -> PathBuf {
        self.paths.cache_root.join(CHECK_FILE)
    }

    pub fn notices(&self, server: Option<&ServerVersion>) -> Vec<UpdateNotice> {
        if self.platform != Platform::Linux {
            return Vec::new();
        }
        let Some(latest) = self.latest() else {
            return Vec::new();
        };
        let later = Settings::load(self.paths).update_later;
        let hidden = |kind: UpdateKind, version: &str| {
            later.get(&kind).is_some_and(|hid| !is_newer(version, hid))
        };
        let any_host = self.url != LATEST_URL;
        let mut notices = Vec::new();
        if let Some(app) = latest.app.as_ref().filter(|r| usable(r, any_host))
            && is_newer(&app.version, &self.current)
            && !hidden(UpdateKind::App, &app.version)
        {
            notices.push(UpdateNotice {
                kind: UpdateKind::App,
                version: plain_version(&app.version),
                current: self.current.clone(),
                download: app.download.clone(),
                server_name: None,
            });
        }
        if let Some(server) = server.filter(|s| s.headless && s.platform == "linux")
            && let Some(release) = latest.server.as_ref().filter(|r| usable(r, any_host))
            && is_newer(&release.version, &server.version)
            && !hidden(UpdateKind::Server, &release.version)
        {
            notices.push(UpdateNotice {
                kind: UpdateKind::Server,
                version: plain_version(&release.version),
                current: server.version.clone(),
                download: release.download.clone(),
                server_name: Some(server.name.clone()),
            });
        }
        notices
    }

    fn latest(&self) -> Option<Latest> {
        let _one = CHECKING.lock();
        let file = self.file();
        let mut state: CheckFile = fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        // A next check further away than a day: the clock went back.
        let waiting = RETRY.lock().get(&file).is_some_and(|at| self.now < *at);
        let due = !waiting
            && state
                .next
                .is_none_or(|next| self.now >= next || next.0 - self.now.0 > CHECK_EVERY);
        if due {
            let request = Request::get(&self.url)
                .limit(DOCUMENT_BYTES)
                .header("User-Agent", &format!("Readwyn/{}", self.current))
                // Not UI text: a header of HTTP.
                .header("Accept", "application/json");
            match self.http.send(&request) {
                // The web page of a portal is a fault of the network.
                Ok(response) if !response.is_web_page() => {
                    RETRY.lock().remove(&file);
                    if response.is_success()
                        && let Some(latest) = latest_of(&response.body)
                    {
                        state.latest = Some(latest);
                    }
                    state.next = Some(Timestamp(self.now.0 + CHECK_EVERY));
                    if let Ok(json) = serde_json::to_vec_pretty(&state) {
                        let _ = write_cache_if_changed(&file, &json);
                    }
                }
                _ => {
                    RETRY
                        .lock()
                        .insert(file.clone(), Timestamp(self.now.0 + RETRY_AFTER));
                }
            }
        }
        state.latest
    }
}

/// A changed document must not send the user to another site. A place that reads the address as
/// markup would run a quote or a `<`.
fn usable(release: &Release, any_host: bool) -> bool {
    ryn_api::update::Version::parse(&release.version).is_some()
        && release.download.bytes().all(is_url_byte)
        && release
            .download
            .strip_prefix("https://")
            .is_some_and(|rest| any_host || on_readwyn_com(rest))
}

fn is_url_byte(byte: u8) -> bool {
    byte.is_ascii_graphic() && !b"\"'<>\\`{}|^".contains(&byte)
}

fn plain_version(version: &str) -> String {
    ryn_api::update::Version::parse(version)
        .map(|v| format!("{}.{}.{}", v.0, v.1, v.2))
        .unwrap_or_default()
}

/// serde takes a struct from an array by the order of its fields, so the shape is checked first.
fn latest_of(body: &[u8]) -> Option<Latest> {
    if body.len() as u64 > DOCUMENT_BYTES {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let object = value.as_object()?;
    let part_ok = |name: &str| {
        object
            .get(name)
            .is_none_or(|part| part.is_object() || part.is_null())
    };
    if !part_ok("app") || !part_ok("server") {
        return None;
    }
    serde_json::from_value(value).ok()
}

fn on_readwyn_com(rest: &str) -> bool {
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let labels_ok = host
        .split('.')
        .all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    // Not UI text: the host of the download pages.
    labels_ok && (host == "readwyn.com" || host.ends_with(".readwyn.com"))
}

pub fn dismiss(paths: &Paths, kind: UpdateKind, version: &str) -> ApiResult<()> {
    Settings::update(paths, |settings| {
        settings.update_later.insert(kind, version.to_owned());
        Ok(())
    })
}

pub(crate) fn url() -> String {
    ryn_knobs::UPDATE_URL
        .var()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| LATEST_URL.to_owned())
}

pub fn notices_with(
    host: &dyn Host,
    now: Timestamp,
    server: Option<&ServerVersion>,
) -> Vec<UpdateNotice> {
    let url = url();
    // The client of the app sends https only. The test copy of a VM check
    // ([`ryn_knobs::UPDATE_URL`]) is on plain http.
    let app_http = host.http();
    let plain;
    let http: &dyn HttpClient = if url.to_ascii_lowercase().starts_with("http://") {
        plain = ryn_http::UreqClient::allowing_plain_http();
        &plain
    } else {
        app_http.as_ref()
    };
    Check {
        http,
        paths: host.paths(),
        now,
        platform: Platform::current(),
        url,
        current: VERSION.to_owned(),
    }
    .notices(server)
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "updates_hostile_document_tests.rs"]
mod hostile_document_tests;
