//! The check for a new version on Linux (`docs/platforms/linux.md`, "Updates"). Readwyn hosts no
//! apt or dnf repository: the app reads a small JSON document from readwyn.com and says
//! when a new package of the app, or of the Linux server that it is connected to, is out.
//!
//! The check is a plain GET with the app version in the User-Agent. It sends no library
//! data and no identifier. It runs at most once a day. On macOS and on Windows it makes no
//! request.

use std::fs;
use std::path::PathBuf;

use parking_lot::Mutex;
use ryn_api::update::is_newer;
use ryn_api::{ApiResult, Timestamp, UpdateKind, UpdateNotice};
use ryn_http::{HttpClient, Request};
use serde::{Deserialize, Serialize};

use ryn_host::Host;
use ryn_host::config::{Paths, Settings, write_cache_if_changed};

/// The update document of the Linux app. Only the Linux app checks: the macOS app and the
/// Windows app make no check and show no notice ([`Check::notices`]).
pub const LATEST_URL: &str = "https://readwyn.com/linux/latest.json";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The build of this process: [`VERSION`], then the identity of the binary that runs. The
/// identity is the `LC_UUID` of the binary on macOS and the GUID of its PDB on Windows
/// (`crate::crash::main_image`). On Linux, and if the binary has no such ID, it is the
/// device, the inode, the size, and the modification time of the executable that the
/// process runs: a new package replaces the file, so the identity changes. Two processes
/// of one binary give the same build. The app of this Mac starts a background server of
/// another build again (`docs/engine/server.md`, "Versions").
pub fn build() -> &'static str {
    static BUILD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BUILD.get_or_init(|| match binary_identity() {
        Some(identity) => format!("{VERSION}+{identity}"),
        None => VERSION.to_owned(),
    })
}

/// The identity of the binary of this process, for [`build`].
fn binary_identity() -> Option<String> {
    if let Some(uuid) = crate::crash::main_image().and_then(|image| image.uuid) {
        return Some(uuid.iter().map(|b| format!("{b:02x}")).collect());
    }
    // `/proc/self/exe` names the file that the process runs, also after a new package
    // replaced the file at its path.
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

/// The time between two checks: the app checks at most once a day (`Check::latest`).
pub(crate) const CHECK_EVERY: i64 = 24 * 60 * 60 * 1000;
/// The time to the next try after a check that did not reach readwyn.com.
pub(crate) const RETRY_AFTER: i64 = 60 * 60 * 1000;
/// The file of the last check, in the cache folder.
const CHECK_FILE: &str = "update-check.json";
/// The longest update document that the check reads (`docs/security.md`). The real document
/// has a few hundred bytes. A longer document gives no notice, and no part of it goes into
/// the check file.
pub(crate) const DOCUMENT_BYTES: u64 = 64 * 1024;

/// One check at a time: two windows that ask at once make one request.
static CHECKING: Mutex<()> = Mutex::new(());

/// The time of the next try after a check that did not reach readwyn.com, for each check
/// file. It stays in memory, not in the file: the next start of the app tries again at once,
/// and a process tries at most once an hour.
static RETRY: Mutex<std::collections::BTreeMap<std::path::PathBuf, Timestamp>> =
    Mutex::new(std::collections::BTreeMap::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Platform {
    MacOs,
    Linux,
    /// No check: the Microsoft Store updates the app.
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

/// The document of [`LATEST_URL`]. A part that is missing has no notice.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Latest {
    /// The desktop app.
    #[serde(default)]
    pub app: Option<Release>,
    /// The headless server (`ryn-server`, crate `crates/ryn-headless`).
    #[serde(default)]
    pub server: Option<Release>,
}

/// The latest version of a package and its download page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Release {
    pub version: String,
    /// The web page that "Download" opens in the browser. If it does not start with
    /// `https://`, the part has no notice (`usable`).
    pub download: String,
}

/// The server that the app is connected to, as its handshake said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerVersion {
    pub name: String,
    pub version: String,
    /// The system of the server: `linux`, `macos`.
    pub platform: String,
}

/// `update-check.json`: the time of the next check and the last document.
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

    /// The notices: the app first, then the server. On macOS and Windows: none, and no
    /// request (their stores update the app).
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
        // The document of the override (a check) can name any https download page.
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
        if let Some(server) = server.filter(|s| s.platform == "linux")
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

    /// The last document, fetched again if its day is over. Within the day ([`CHECK_EVERY`]),
    /// the check answers from the last document. If readwyn.com cannot be reached, the next
    /// try is in an hour ([`RETRY_AFTER`]). If readwyn.com answers with an error or with a
    /// document that does not read, the last document stays for a day. If the next check is
    /// further away than a day, the clock went back, and the check runs at once.
    ///
    /// The request is a plain GET with the headers `User-Agent: Readwyn/<version of the app>`
    /// and `Accept: application/json`. The HTTP client adds `Host` and `Accept-Encoding: gzip`.
    /// The request has no query, no body, and no cookie. It sends no library data and no
    /// identifier of the computer or of the user.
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
                // The web page of a portal is a fault of the network: the file stays as it was.
                Ok(response) if !response.is_web_page() => {
                    RETRY.lock().remove(&file);
                    if response.is_success()
                        && let Some(latest) = latest_of(&response.body)
                    {
                        state.latest = Some(latest);
                    }
                    state.next = Some(Timestamp(self.now.0 + CHECK_EVERY));
                    if let Ok(json) = serde_json::to_vec_pretty(&state) {
                        // The cache root is a cache: the check makes it if it is missing.
                        let _ = write_cache_if_changed(&file, &json);
                    }
                }
                // No network or a portal: the file stays as it was, and this process tries
                // again in an hour.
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

/// A release with a version and a web page to download it from. The page is on readwyn.com
/// (`readwyn.com` or a host that ends with `.readwyn.com`, over https, with no user and no
/// port), so a changed document cannot send the user to another site (`docs/security.md`).
/// With `any_host` (the document of the knob [`ryn_knobs::UPDATE_URL`]), any https page serves.
/// The page is a URL in its plain form: a quote, `<`, `>`, a space, or a control character
/// is no character of a URL, and a place that reads the address as markup would run it.
fn usable(release: &Release, any_host: bool) -> bool {
    ryn_api::update::Version::parse(&release.version).is_some()
        && release.download.bytes().all(is_url_byte)
        && release
            .download
            .strip_prefix("https://")
            .is_some_and(|rest| any_host || on_readwyn_com(rest))
}

/// Whether `byte` can stand in a URL in its plain form: a visible ASCII character other
/// than a quote, `<`, `>`, a backslash, a backquote, `{`, `}`, `|`, and `^`.
fn is_url_byte(byte: u8) -> bool {
    byte.is_ascii_graphic() && !b"\"'<>\\`{}|^".contains(&byte)
}

/// The version of a notice as the app reads it ([`ryn_api::update::Version::parse`]): three
/// numbers without leading zeros, so no control character, white space, or padding of the
/// document shows. [`usable`] took the release, so the version reads.
fn plain_version(version: &str) -> String {
    ryn_api::update::Version::parse(version)
        .map(|v| format!("{}.{}.{}", v.0, v.1, v.2))
        .unwrap_or_default()
}

/// The update document of `body`, only within [`DOCUMENT_BYTES`] and only in its form: an
/// object whose parts `app` and `server` are objects or missing. A reader of serde takes a
/// struct from an array by the order of its fields, so a document of another shape would
/// give a release of no part.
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

/// True if the address after `https://` names the host `readwyn.com` or a host under it. The
/// host has only letters, digits, `-`, and `.`, so no user part, port, or escape can follow.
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

/// "Later": hides the notice of `kind` until a version after `version` is out. It keeps the
/// hidden version of each kind in `settings.json` (`update_later`).
pub fn dismiss(paths: &Paths, kind: UpdateKind, version: &str) -> ApiResult<()> {
    Settings::update(paths, |settings| {
        settings.update_later.insert(kind, version.to_owned());
        Ok(())
    })
}

/// The address of the document: [`LATEST_URL`], or the value of the knob
/// [`ryn_knobs::UPDATE_URL`] (`READWYN_UPDATE_URL`) in a build that reads the knobs. Only the
/// checks use the knob, for example a VM check that serves a test copy of the document. A
/// package reads it only if `PACKAGE_KNOBS=1 tools/make-linux-packages` built it
/// (`docs/build-and-test.md`, "The developer knobs"); a published package ignores it. Only
/// this address can be plain `http` ([`notices_with`]), and only its document can name a
/// download page on another host than `readwyn.com` (`usable`; `docs/security.md`,
/// "Outbound connections").
pub(crate) fn url() -> String {
    ryn_knobs::UPDATE_URL
        .var()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| LATEST_URL.to_owned())
}

/// The notices of a new version, with the server that the app is connected to
/// (`docs/platforms/linux.md`, "Updates"). `now` is the time of the clock of the app. A fault
/// of the network or of the disk gives no notice and no message: the user learns nothing of
/// it.
pub fn notices_with(
    host: &dyn Host,
    now: Timestamp,
    server: Option<&ServerVersion>,
) -> Vec<UpdateNotice> {
    let url = url();
    // The client of the app sends https only (`docs/security.md`). The test copy of the
    // document that a VM check serves from the host ([`ryn_knobs::UPDATE_URL`]) is on plain http.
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
