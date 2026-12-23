//! A reply to a paired Mac holds no absolute path of this computer: it names a file by the name of
//! a root and the path under it.

use super::*;
use std::path::Component;

const UPLOADS: &str = "uploads";

/// A new field that holds a path must be here. The other fields can hold the text of a book or of
/// its reader, which can name a path too. The empty name is a reply that is only a path.
const PATH_FIELDS: [&str; 17] = [
    "",
    "added_to",
    "backup",
    "connected",
    "cover",
    "cover_path",
    "current",
    "data_folder",
    "duplicates",
    "file",
    "found",
    "mount",
    "mount_point",
    "path",
    "source",
    "thumb",
    "thumb_path",
];
/// Only texts that the app writes: here, a path is replaced anywhere in the text.
const MESSAGE_FIELDS: [&str; 11] = [
    "detail",
    "errors",
    "failed",
    "fault",
    "listen_error",
    "message",
    "notes",
    "notice",
    "reason",
    "skipped",
    "warnings",
];

pub(super) struct WireNames {
    /// The longest form first, so that a file gets the name of the nearest root.
    forms: Vec<Form>,
    resolved: Vec<(PathBuf, PathBuf)>,
}

struct Form {
    text: String,
    json: String,
    name: String,
}

impl Server {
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
        let found_covers = ryn_core::better_covers::found_folder(&paths.cache_root);
        roots.push((found_covers, "found-covers".to_owned(), true));
        // A reply names no file under these roots that a Mac gets, but an error can name one.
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
    fn new(roots: Vec<(PathBuf, String, bool)>) -> WireNames {
        let mut forms = Vec::new();
        let mut resolved = Vec::new();
        for (root, name, resolves) in roots {
            let root: PathBuf = root.components().collect();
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

    /// A name that leaves its root or has no root gives the empty path: each check of a call
    /// refuses it.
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

    pub(super) fn value_to_wire(
        &self,
        value: Box<serde_json::value::RawValue>,
    ) -> Box<serde_json::value::RawValue> {
        let json = value.get();
        if !self.forms.iter().any(|form| json.contains(&form.json)) {
            return value;
        }
        serde_json::value::RawValue::from_string(self.json_to_wire(json)).unwrap_or(value)
    }

    fn json_to_wire(&self, json: &str) -> String {
        let bytes = json.as_bytes();
        let mut out = String::with_capacity(json.len());
        let (mut copied, mut at) = (0, 0);
        let mut field = "";
        let mut outer = Vec::new();
        while at < bytes.len() {
            match bytes[at] {
                b'{' | b'[' => outer.push(field),
                b'}' | b']' => field = outer.pop().unwrap_or_default(),
                b'"' => {
                    let start = at + 1;
                    at = end_of_string(bytes, start);
                    let text = &json[start..at];
                    if bytes.get(at + 1) == Some(&b':') {
                        field = text;
                    } else if let Some(wire) = self.text_to_wire(field, text) {
                        out.push_str(&json[copied..start]);
                        out.push_str(&wire);
                        copied = at;
                    }
                }
                _ => {}
            }
            at += 1;
        }
        out.push_str(&json[copied..]);
        out
    }

    fn text_to_wire(&self, field: &str, text: &str) -> Option<String> {
        if MESSAGE_FIELDS.contains(&field) {
            return self.replaced(text, |form| &form.json);
        }
        if !PATH_FIELDS.contains(&field) {
            return None;
        }
        self.forms.iter().find_map(|form| {
            let rest = text.strip_prefix(form.json.as_str())?;
            (rest.is_empty() || rest.starts_with(std::path::is_separator))
                .then(|| format!("{}{rest}", form.name))
        })
    }

    pub(super) fn error_to_wire(&self, mut error: ApiError) -> ApiError {
        if let Some(message) = self.replaced(&error.message, |form| &form.text) {
            error.message = message;
        }
        error
    }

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

fn end_of_string(json: &[u8], start: usize) -> usize {
    let mut at = start;
    while at < json.len() && json[at] != b'"' {
        at += if json[at] == b'\\' { 2 } else { 1 };
    }
    at.min(json.len())
}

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
