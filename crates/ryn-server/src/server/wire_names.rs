//! The names of the files of this computer on the wire to a paired Mac (`docs/security.md`,
//! "Paths on the wire"). A reply to a paired Mac holds no absolute path of this computer: it
//! names a file by its wire name, the name of a root and the path of the file under the
//! root. A call of the Mac names a file by its wire name too, and the server resolves the
//! name under its root. A name that leaves its root, an absolute path, or a name of no
//! root resolves to no file, and the checks of the call refuse it.

use super::*;
use std::path::Component;

/// The wire name of the upload folder of the Mac. A call resolves a name under it.
const UPLOADS: &str = "uploads";

/// The roots of the files of this computer, with their names on the wire to one paired Mac.
pub(super) struct WireNames {
    /// Each text form of each root, with the wire name of the root: the longest form
    /// first, so that a file gets the name of the nearest root.
    forms: Vec<Form>,
    /// The roots that a wire name of a call resolves under, by their wire names.
    resolved: Vec<(PathBuf, PathBuf)>,
}

/// One text form of a root: the path as it is or as the system resolves it.
struct Form {
    /// The form in text, as an error message holds it.
    text: String,
    /// The form in a JSON string, as a reply holds it.
    json: String,
    /// The wire name of the root.
    name: String,
}

impl Server {
    /// The wire names for paired Mac `mac`, with the roots of `libraries`.
    pub(super) fn wire_names(&self, mac: &str, libraries: &[ryn_api::LibraryInfo]) -> WireNames {
        let paths = self.core.paths();
        // Not UI text: the wire names are names of the protocol.
        let mut roots = vec![(self.uploads_of(mac), UPLOADS.to_owned(), true)];
        for library in libraries {
            let id = &library.id.0;
            if !library.data_folder.as_os_str().is_empty() {
                roots.push((library.data_folder.clone(), format!("library/{id}"), true));
            }
            roots.push((paths.cache_root.join(id), format!("cache/{id}"), true));
        }
        // The other roots of this computer: a reply names no file under them that a Mac
        // gets, but an error can name one.
        roots.extend([
            (self.uploads.clone(), "server-uploads".to_owned(), false),
            (paths.cache_root.clone(), "cache".to_owned(), false),
            (paths.libraries_root.clone(), "libraries".to_owned(), false),
            (paths.app_support.clone(), "app".to_owned(), false),
            (paths.home.clone(), "home".to_owned(), false),
            (std::env::temp_dir(), "temp".to_owned(), false),
        ]);
        roots.extend(
            paths
                .mount_roots
                .iter()
                .map(|root| (root.clone(), "devices".to_owned(), false)),
        );
        WireNames::new(roots)
    }
}

impl WireNames {
    /// The wire names of `roots`: each root, its wire name, and true if a call resolves a
    /// name under it.
    fn new(roots: Vec<(PathBuf, String, bool)>) -> WireNames {
        let mut forms = Vec::new();
        let mut resolved = Vec::new();
        for (root, name, resolves) in roots {
            let root: PathBuf = root.components().collect();
            // A root of the file system would name every file: no wire name covers it.
            if root.parent().is_none() {
                continue;
            }
            let mut texts = vec![root.to_string_lossy().into_owned()];
            if let Ok(real) = fs::canonicalize(&root) {
                texts.push(real.to_string_lossy().into_owned());
            }
            texts.dedup();
            for text in texts {
                let json = serde_json::to_string(&text).unwrap_or_default();
                let json = json
                    .strip_prefix('"')
                    .and_then(|json| json.strip_suffix('"'))
                    .unwrap_or_default()
                    .to_owned();
                forms.push(Form {
                    text,
                    json,
                    name: name.clone(),
                });
            }
            if resolves {
                resolved.push((PathBuf::from(&name), root));
            }
        }
        forms.sort_by_key(|form| std::cmp::Reverse(form.text.len()));
        WireNames { forms, resolved }
    }

    /// The path of this computer that the wire name `wire` names. A call resolves a wire
    /// name only under the upload folder of the Mac (`uploads/<path>`), the data folder of a
    /// library (`library/<library ID>/<path>`), and the cache folder of a library
    /// (`cache/<library ID>/<path>`). The rest of the name must be plain names: no `..`, no
    /// root, no drive. A name that is not under such a root, that leaves its root, or that
    /// is absolute is the empty path: no file, and each check of a call refuses it
    /// (`server-only-files-it-sends`, or `server-not-a-file-of-libraries` for `GetFile`).
    /// The wire name `uploads/<path>` of one Mac names a file in its own upload folder only:
    /// another Mac that sends the same name names a file in its own folder.
    pub(super) fn resolve(&self, wire: &Path) -> PathBuf {
        for (name, root) in &self.resolved {
            if let Ok(rest) = wire.strip_prefix(name)
                && rest
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                return root.join(rest);
            }
        }
        PathBuf::new()
    }

    /// `call` with each file that it names resolved from its wire name.
    pub(super) fn call_from_wire(&self, mut call: Call) -> Call {
        let resolve = |path: &mut PathBuf| *path = self.resolve(path);
        match &mut call {
            Call::GetFile { path } => resolve(path),
            Call::ImportCalibre { source }
            | Call::ScanCalibre { source }
            | Call::StartImport { source, .. } => source.iter_mut().for_each(resolve),
            Call::AddBooks { files, .. } => files.iter_mut().for_each(resolve),
            Call::AddReviewed { choices, .. } => {
                choices
                    .iter_mut()
                    .for_each(|choice| resolve(&mut choice.path));
            }
            Call::CoverImage {
                source: CoverSource::File(path),
                ..
            }
            | Call::SpineImage {
                source: SpineSource::File(path),
                ..
            } => resolve(path),
            Call::EditDetails { edit, .. } => {
                if let Some(Some(SpineSource::File(path))) = &mut edit.spine {
                    resolve(path);
                }
            }
            Call::SendToDevice { device, .. }
            | Call::PreviewDeviceSync { device, .. }
            | Call::DeviceBooks { device, .. }
            | Call::SyncCounts { device, .. }
            | Call::RemoveFromDevice { device, .. }
            | Call::DeviceChanges { device } => resolve(device),
            _ => {}
        }
        call
    }

    /// The JSON value of a reply with each path of this computer in it as its wire name.
    pub(super) fn value_to_wire(
        &self,
        value: Box<serde_json::value::RawValue>,
    ) -> Box<serde_json::value::RawValue> {
        match self.replaced(value.get(), |form| &form.json) {
            Some(text) => serde_json::value::RawValue::from_string(text).unwrap_or(value),
            None => value,
        }
    }

    /// `error` with each path of this computer in its message as its wire name.
    pub(super) fn error_to_wire(&self, mut error: ApiError) -> ApiError {
        if let Some(message) = self.replaced(&error.message, |form| &form.text) {
            error.message = message;
        }
        error
    }

    /// `text` with each form of each root as its wire name, or None if `text` holds no
    /// root.
    fn replaced(&self, text: &str, form_of: impl Fn(&Form) -> &str) -> Option<String> {
        let mut changed: Option<String> = None;
        for form in &self.forms {
            let root = form_of(form);
            let current = changed.as_deref().unwrap_or(text);
            if root.is_empty() || !current.contains(root) {
                continue;
            }
            if let Some(new) = replace_whole(current, root, &form.name) {
                changed = Some(new);
            }
        }
        changed
    }
}

/// `text` with each whole path `root` in it as `name`, or None if `text` holds none. A
/// match counts only as a whole path: not after a letter or a digit, and not before a
/// letter, a digit, `_`, or `-` (`/home/a` is not a root of `/home/ab`).
fn replace_whole(text: &str, root: &str, name: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (at, _) in text.match_indices(root) {
        let end = at + root.len();
        let before = text[..at].chars().next_back();
        let after = text[end..].chars().next();
        if before.is_some_and(char::is_alphanumeric)
            || after.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            continue;
        }
        out.push_str(&text[last..at]);
        out.push_str(name);
        last = end;
    }
    if last == 0 {
        return None;
    }
    out.push_str(&text[last..]);
    Some(out)
}

#[cfg(test)]
#[path = "wire_names_tests.rs"]
mod tests;
