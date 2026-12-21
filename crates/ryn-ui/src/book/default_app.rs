//! The name of the default app of a book file, for "Open in …" of the "…" menu of the book
//! screen: from Launch Services on macOS, and from the desktop entry of the default app on
//! Linux. Windows names no app.
//!
//! On Linux, the MIME type of the file comes from its extension, as the types of
//! `linux/app/com.readwyn.Readwyn.xml` give it. The `[Default Applications]` group of the
//! `mimeapps.list` files names the desktop entry of the default app, in the order of the
//! XDG MIME Applications specification, and the `Name` of that entry in the language of
//! the system names the app. An added association (`[Added Associations]`) is not a
//! default. Without a default, or without its entry, there is no name: the menu says "Open
//! in the default app".

use std::path::{Path, PathBuf};

/// The places where the system keeps its MIME settings and its desktop entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Dirs {
    /// `XDG_CONFIG_HOME`, then each folder of `XDG_CONFIG_DIRS`.
    pub config: Vec<PathBuf>,
    /// `XDG_DATA_HOME`, then each folder of `XDG_DATA_DIRS`.
    pub data: Vec<PathBuf>,
    /// The names of `XDG_CURRENT_DESKTOP`, in lower case.
    pub desktops: Vec<String>,
    /// The forms of the language of the messages, the most exact first: `de_DE`, `de`.
    pub languages: Vec<String>,
}

impl Dirs {
    /// The places from the variables of the environment that `var` gives, with the
    /// defaults of the XDG Base Directory specification for a variable that is not set or
    /// empty.
    pub(crate) fn from_vars(var: impl Fn(&str) -> Option<String>) -> Dirs {
        let set = |name: &str| var(name).filter(|v| !v.is_empty());
        let home = PathBuf::from(set("HOME").unwrap_or_default());
        let list = |name: &str, default: &str| -> Vec<PathBuf> {
            set(name)
                .unwrap_or_else(|| default.to_owned())
                .split(':')
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
                .collect()
        };
        let mut config = vec![
            set("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config")),
        ];
        config.extend(list("XDG_CONFIG_DIRS", "/etc/xdg"));
        let mut data = vec![
            set("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share")),
        ];
        data.extend(list("XDG_DATA_DIRS", "/usr/local/share:/usr/share"));
        let desktops = set("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .split(':')
            .filter(|d| !d.is_empty())
            .map(str::to_lowercase)
            .collect();
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(set)
            .unwrap_or_default();
        Dirs {
            config,
            data,
            desktops,
            languages: languages(&locale),
        }
    }

    /// The places of this system.
    #[cfg(target_os = "linux")]
    pub(crate) fn from_env() -> Dirs {
        Dirs::from_vars(|name| std::env::var(name).ok())
    }
}

/// The forms of a locale (`lang_COUNTRY.ENCODING@MODIFIER`) that a localized key of a
/// desktop entry can take, the most exact first. `C` and `POSIX` have none.
fn languages(locale: &str) -> Vec<String> {
    let (rest, modifier) = match locale.split_once('@') {
        Some((rest, modifier)) => (rest, Some(modifier)),
        None => (locale, None),
    };
    let rest = rest.split('.').next().unwrap_or_default();
    if rest.is_empty() || rest == "C" || rest == "POSIX" {
        return Vec::new();
    }
    let lang = rest.split('_').next().unwrap_or_default();
    let mut forms = Vec::new();
    let mut push = |form: String| {
        if !forms.contains(&form) {
            forms.push(form);
        }
    };
    if let Some(m) = modifier {
        push(format!("{rest}@{m}"));
    }
    push(rest.to_owned());
    if let Some(m) = modifier {
        push(format!("{lang}@{m}"));
    }
    push(lang.to_owned());
    forms
}

/// The MIME types of a book file by its extension: the type of
/// `linux/app/com.readwyn.Readwyn.xml` first, then its aliases. Empty for another
/// extension.
pub(crate) fn mime_types(extension: &str) -> &'static [&'static str] {
    match extension.to_lowercase().as_str() {
        "epub" => &["application/epub+zip"],
        "pdf" => &["application/pdf"],
        "mobi" | "prc" => &["application/x-mobipocket-ebook"],
        "azw3" => &["application/vnd.amazon.mobi8-ebook"],
        "azw" => &["application/vnd.amazon.ebook"],
        "cbz" => &["application/vnd.comicbook+zip", "application/x-cbz"],
        "cb7" => &["application/x-cb7"],
        "cbt" => &["application/x-cbt"],
        "pdb" => &["application/x-readwyn-palm-book"],
        "oeb" => &["application/x-readwyn-oeb-book"],
        _ => &[],
    }
}

/// The `mimeapps.list` files in the order of the specification: in each place of the
/// configuration, then in `applications/` of each place of the data, the list of each
/// desktop before the common list. The old `defaults.list` of a place of the data comes
/// after its `mimeapps.list`.
fn lists(dirs: &Dirs) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut add = |folder: PathBuf, old: bool| {
        for desktop in &dirs.desktops {
            out.push(folder.join(format!("{desktop}-mimeapps.list")));
        }
        out.push(folder.join("mimeapps.list"));
        if old {
            out.push(folder.join("defaults.list"));
        }
    };
    for folder in &dirs.config {
        add(folder.clone(), false);
    }
    for folder in &dirs.data {
        add(folder.join("applications"), true);
    }
    out
}

/// The values of `key` in the group `group` of a file in the form of a desktop entry
/// (`[group]`, then `key=value` lines), each line once.
fn values(text: &str, group: &str, key: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[') {
            inside = name.strip_suffix(']') == Some(group);
            continue;
        }
        if !inside || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            out.push(v.trim().to_owned());
        }
    }
    out
}

/// The desktop ids of a value of a `mimeapps.list`: the parts between `;`.
fn ids(value: &str) -> impl Iterator<Item = &str> {
    value.split(';').map(str::trim).filter(|id| !id.is_empty())
}

/// The file of the desktop entry `id` in `applications/` of each place of the data. A
/// dash of the id can stand for a subfolder: `kde4-okular.desktop` is also
/// `kde4/okular.desktop`.
fn entry(dirs: &Dirs, id: &str, read: &dyn Fn(&Path) -> Option<String>) -> Option<String> {
    let mut names = vec![id.to_owned()];
    if let Some((folder, rest)) = id.split_once('-') {
        names.push(format!("{folder}/{rest}"));
    }
    dirs.data.iter().find_map(|place| {
        names
            .iter()
            .find_map(|name| read(&place.join("applications").join(name)))
    })
}

/// The name of the app of a desktop entry: `Name` in the most exact language of
/// `languages`, else `Name`. None for an entry that is hidden (`Hidden=true`).
fn entry_name(text: &str, languages: &[String]) -> Option<String> {
    // Not UI text: the group and the keys of a desktop entry.
    let one = |key: &str| values(text, "Desktop Entry", key).into_iter().next();
    // Not UI text: a key of a desktop entry.
    if one("Hidden").as_deref() == Some("true") {
        return None;
    }
    languages
        .iter()
        .find_map(|l| one(&format!("Name[{l}]")))
        // Not UI text: a key of a desktop entry.
        .or_else(|| one("Name"))
        .filter(|name| !name.is_empty())
}

/// The name of the default app of a file with `extension`, from the files that `read`
/// gives. The first list that names, for one of the types of the file, a desktop entry
/// that is installed and not hidden decides.
pub(crate) fn default_app_name(
    dirs: &Dirs,
    extension: &str,
    read: &dyn Fn(&Path) -> Option<String>,
) -> Option<String> {
    let types = mime_types(extension);
    if types.is_empty() {
        return None;
    }
    lists(dirs).iter().find_map(|list| {
        let text = read(list)?;
        types.iter().find_map(|mime| {
            // Not UI text: a group of a `mimeapps.list`.
            values(&text, "Default Applications", mime)
                .iter()
                .flat_map(|value| ids(value))
                .find_map(|id| entry_name(&entry(dirs, id, read)?, &dirs.languages))
        })
    })
}

/// The name of the default app of `path` on this system.
#[cfg(target_os = "linux")]
pub(crate) fn of_file(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_str()?;
    default_app_name(&Dirs::from_env(), extension, &|p| {
        std::fs::read_to_string(p).ok()
    })
}

thread_local! {
    /// The default app of each file extension, asked once.
    static APPS: std::cell::RefCell<std::collections::HashMap<String, Option<String>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The name of the default app of the book file `path`, asked once for each extension.
/// None if the system names no app: the menu then says "Open in the default app".
pub(crate) fn name(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_string_lossy().to_lowercase();
    APPS.with(|apps| {
        apps.borrow_mut()
            .entry(extension)
            .or_insert_with(|| system_default_app(path))
            .clone()
    })
}

/// The name of the default app of `path`: from Launch Services on macOS, from the desktop
/// entry of the default app on Linux ([`of_file`]). Windows names no app: the menu says
/// "Open in the default app".
fn system_default_app(path: &Path) -> Option<String> {
    #[cfg(target_os = "linux")]
    return of_file(path);
    #[cfg(not(target_os = "linux"))]
    mac::default_app(path)
}

#[cfg(not(target_os = "linux"))]
mod mac {
    use std::path::Path;

    #[cfg(target_os = "macos")]
    pub fn default_app(path: &Path) -> Option<String> {
        use std::ffi::{CStr, CString};

        use objc::runtime::Object;
        use objc::{class, msg_send, sel, sel_impl};

        type Id = *mut Object;
        let text = CString::new(path.to_str()?).ok()?;
        unsafe {
            let string: Id = msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()];
            let url: Id = msg_send![class!(NSURL), fileURLWithPath: string];
            let workspace: Id = msg_send![class!(NSWorkspace), sharedWorkspace];
            let app: Id = msg_send![workspace, URLForApplicationToOpenURL: url];
            if app.is_null() {
                return None;
            }
            let app_path: Id = msg_send![app, path];
            let manager: Id = msg_send![class!(NSFileManager), defaultManager];
            let name: Id = msg_send![manager, displayNameAtPath: app_path];
            if name.is_null() {
                return None;
            }
            let utf8: *const std::ffi::c_char = msg_send![name, UTF8String];
            if utf8.is_null() {
                return None;
            }
            let name = CStr::from_ptr(utf8).to_string_lossy().into_owned();
            Some(name.trim_end_matches(".app").to_owned())
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn default_app(_: &Path) -> Option<String> {
        None
    }
}

#[cfg(test)]
#[path = "default_app_tests.rs"]
mod tests;
