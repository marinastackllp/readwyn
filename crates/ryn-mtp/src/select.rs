//! Which files of a device the mirror holds, and how much of each: the files that the sync
//! reads, as the copy of a device for the server of another computer selects them
//! (`ryn-client`, `DeviceCopy`; `docs/devices/kindle.md`, "A Kindle on a Mac that is connected
//! to another server").

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ryn_device::identity::ID_FOLDER;

use crate::responder::{Entry, Responder};
use crate::{Maker, MtpError};

/// How much of a file of the device the mirror holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    /// The whole file.
    Full,
    /// The Palm header and record 0 of a MOBI book (`ryn_formats::palm::record_0_end`): its
    /// title and its text length. The package head of an EPUB book
    /// (`ryn_formats::epub_package_head`): its title, its authors, and its identifiers. An
    /// empty file for a file that is neither.
    Head,
    /// The parts of a MOBI book with highlights that its text needs
    /// (`ryn_kindle::capture::text_part`): the sync reads the text of such a book only. The
    /// head of a book whose text part does not read, or is larger than
    /// `ryn_kindle::capture::MAX_TEXT_PART`.
    Text,
    /// An empty file of the same name: the sync sees the book, and reads nothing of it.
    StandIn,
}

/// The files of the device that the mirror holds, with their entries, and the folders.
#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub files: BTreeMap<String, (Entry, Kind)>,
    pub folders: BTreeSet<String>,
    /// True if the root of the device shows `system/`.
    pub system_shown: bool,
    /// The paths that the mirror leaves out: a name that this computer cannot hold, or a
    /// second name of a folder that differs only in letter case.
    pub left_out: Vec<String>,
}

/// The largest file that the mirror holds whole. A `vocab.db` of years of reading has a few
/// MiB. A book with highlights is never whole: the mirror holds its text ([`Kind::Text`]).
pub(crate) const MAX_FULL_FILE: u64 = 256 << 20;

/// The MOBI books, whose head holds the title and the text length.
const PALM_EXTENSIONS: [&str; 4] = ["mobi", "azw", "azw3", "prc"];

/// The lowercase extension of `name`.
pub(crate) fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// True if the mirror is on Windows. A test sets it on its own thread
/// (`names_of_windows`).
fn on_windows() -> bool {
    #[cfg(test)]
    if names_of_windows::set() {
        return true;
    }
    cfg!(windows)
}

/// True if `name`, one name of the device, can be a name of a file of the mirror: no
/// separator, no `.` or `..`, no NUL, no colon or backslash, and not longer than a name of a
/// file system holds (`ryn_device::files::MAX_NAME_BYTES`).
///
/// On Windows the name must also be one that Windows holds as it is
/// (`ryn_device::files::windows_holds`). The storage of the device is ext4, so a Mac or a
/// Linux computer can put a folder `King Jr.` there. Windows makes it as `King Jr`, and the
/// write-back would take each file of `King Jr.` as a file that the sync deleted. A book
/// `What If?.mobi` would stop each refresh. macOS and Linux hold such a name, so its book
/// stays in the sync there.
fn holdable(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':', '\0'])
        && name.len() <= ryn_device::files::MAX_NAME_BYTES
        && (!on_windows() || ryn_device::files::windows_holds(name))
}

/// The entries of `folder` that the mirror can hold. Of two names that differ only in
/// letter case (`ryn_device::files::fat_form`), the first in byte order stays: a Kindle and
/// a Tolino over USB mass storage find a name in any letter case, and the sync keeps that
/// rule; the folder of the mirror on macOS and Windows keeps one of them only. The other
/// goes to `left_out`.
///
/// The list of the responder ends each write that stopped in the folder, and leaves out
/// the files of such a write (`crate::replace::recover`).
fn entries(
    responder: &mut dyn Responder,
    folder: &str,
    left_out: &mut Vec<String>,
) -> Result<Vec<Entry>, MtpError> {
    let mut found = match responder.list(folder) {
        Ok(found) => found,
        Err(MtpError::NotFound(_)) => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    found.sort_by(|a, b| a.name.cmp(&b.name));
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for entry in found {
        if !holdable(&entry.name) || !seen.insert(ryn_device::files::fat_form(&entry.name)) {
            left_out.push(join(folder, &entry.name));
            continue;
        }
        kept.push(entry);
    }
    Ok(kept)
}

/// The plan of the mirror of a device of `maker`.
pub(crate) fn plan(maker: Maker, responder: &mut dyn Responder) -> Result<Plan, MtpError> {
    match maker {
        Maker::Kindle => kindle(responder),
        Maker::Tolino => tolino(responder),
    }
}

/// Adds the whole files of `folder` and of its folders, at most `depth` folders deep.
fn whole_tree(
    responder: &mut dyn Responder,
    folder: &str,
    depth: usize,
    plan: &mut Plan,
    kind: Kind,
) -> Result<(), MtpError> {
    plan.folders.insert(folder.to_owned());
    for entry in entries(responder, folder, &mut plan.left_out)? {
        let path = join(folder, &entry.name);
        if entry.folder {
            if depth > 0 {
                whole_tree(responder, &path, depth - 1, plan, kind)?;
            }
        } else if kind != Kind::Full || entry.size <= MAX_FULL_FILE {
            plan.files.insert(path, (entry, kind));
        }
    }
    Ok(())
}

/// A Kindle: `.readwyn/`, calibre's files, the files of `system/` that the sync reads if
/// the device shows `system/`, and in `documents/`: each `.sdr` folder of a book with its
/// files, each file beside a book, `My Clippings.txt`, the head of each MOBI book, and an
/// empty stand-in for each other book file. The books with highlights get their text after
/// the first pass (`crate::mirror::Mirror::refresh`).
fn kindle(responder: &mut dyn Responder) -> Result<Plan, MtpError> {
    let mut plan = Plan::default();
    let root = entries(responder, "", &mut plan.left_out)?;
    let has_folder = |name: &str| root.iter().any(|e| e.folder && e.name == name);
    for entry in &root {
        if !entry.folder
            && ryn_device::calibre::FILES.contains(&entry.name.as_str())
            && entry.size <= MAX_FULL_FILE
        {
            plan.files
                .insert(entry.name.clone(), (entry.clone(), Kind::Full));
        }
    }
    if has_folder(ID_FOLDER) {
        whole_tree(responder, ID_FOLDER, 0, &mut plan, Kind::Full)?;
    }
    if has_folder(ryn_kindle::ACTIVE_CONTENT) {
        plan.folders.insert(ryn_kindle::ACTIVE_CONTENT.to_owned());
    }
    plan.system_shown = has_folder("system");
    if plan.system_shown {
        plan.folders.insert("system".to_owned());
        let system = entries(responder, "system", &mut plan.left_out)?;
        for entry in &system {
            let path = join("system", &entry.name);
            if entry.folder
                && [ryn_kindle::BOOKLET_READER, ryn_kindle::THUMBNAILS].contains(&path.as_str())
            {
                plan.folders.insert(path.clone());
            }
            if entry.folder && entry.name == "vocabulary" {
                plan.folders.insert(path.clone());
                for word_file in entries(responder, &path, &mut plan.left_out)? {
                    let file = join(&path, &word_file.name);
                    if !word_file.folder
                        && ryn_kindle::SYNC_SYSTEM_FILES.contains(&file.as_str())
                        && word_file.size <= MAX_FULL_FILE
                    {
                        plan.files.insert(file, (word_file, Kind::Full));
                    }
                }
            }
            if !entry.folder
                && ryn_kindle::SYNC_SYSTEM_FILES.contains(&path.as_str())
                && entry.size <= MAX_FULL_FILE
            {
                plan.files.insert(path, (entry.clone(), Kind::Full));
            }
        }
    }
    if has_folder(ryn_kindle::DOCUMENTS) {
        documents(responder, &mut plan)?;
    }
    Ok(plan)
}

/// The walk of `documents/` of a Kindle, with the limits of the walk of the sync
/// (`ryn_kindle::walk`): it skips the names that start with a dot, goes at most
/// `MAX_WALK_DEPTH` folders deep, and visits at most `MAX_WALK_FOLDERS` folders.
fn documents(responder: &mut dyn Responder, plan: &mut Plan) -> Result<(), MtpError> {
    let mut stack = vec![(ryn_kindle::DOCUMENTS.to_owned(), 0usize)];
    let mut visited = 0usize;
    while let Some((folder, depth)) = stack.pop() {
        visited += 1;
        plan.folders.insert(folder.clone());
        let found = entries(responder, &folder, &mut plan.left_out)?;
        // The base names of the books of the folder, for their `.sdr` folders.
        let stems: HashSet<String> = found
            .iter()
            .filter(|e| {
                !e.folder && ryn_kindle::BOOK_EXTENSIONS.contains(&extension(&e.name).as_str())
            })
            .filter_map(|e| e.name.rsplit_once('.').map(|(stem, _)| stem.to_lowercase()))
            .collect();
        for entry in found {
            if entry.name.starts_with('.') {
                continue;
            }
            let path = join(&folder, &entry.name);
            if entry.folder {
                if ryn_kindle::is_sdr(&entry.name) {
                    let stem = entry.name[..entry.name.len() - 4].to_lowercase();
                    // The sync reads the `.sdr` folder of a book only: a Kindle of many
                    // empty `.sdr` folders took seconds to copy (`docs/security.md`).
                    if stems.contains(&stem) {
                        whole_tree(responder, &path, 0, plan, Kind::Full)?;
                    }
                } else if depth < ryn_kindle::MAX_WALK_DEPTH
                    && visited + stack.len() < ryn_kindle::MAX_WALK_FOLDERS
                {
                    stack.push((path, depth + 1));
                }
                continue;
            }
            let ext = extension(&entry.name);
            let kind = if path.eq_ignore_ascii_case(ryn_kindle::clippings::CLIPPINGS)
                || ryn_kindle::SIDECAR_EXTENSIONS.contains(&ext.as_str())
            {
                Kind::Full
            } else if PALM_EXTENSIONS.contains(&ext.as_str()) {
                Kind::Head
            } else if ryn_kindle::BOOK_EXTENSIONS.contains(&ext.as_str()) {
                Kind::StandIn
            } else {
                continue;
            };
            if kind != Kind::Full || entry.size <= MAX_FULL_FILE {
                plan.files.insert(path, (entry, kind));
            }
        }
    }
    Ok(())
}

/// An Android Tolino: `.readwyn/`, `.tolino/`, `.adobe-digital-editions/device.xml`, and
/// `notes.txt` whole, the package head of each EPUB under `Books/`, and an empty stand-in
/// for each other file there. The head is a small EPUB with only `mimetype`,
/// `META-INF/container.xml`, and the package file, read from the device in ranges. The sync
/// finds the book of an entry of `notes.txt` by the title of the package (`ryn_core`,
/// `tolino::read_state`), as over USB mass storage.
fn tolino(responder: &mut dyn Responder) -> Result<Plan, MtpError> {
    let mut plan = Plan::default();
    let root = entries(responder, "", &mut plan.left_out)?;
    for entry in &root {
        match (entry.folder, entry.name.as_str()) {
            (true, ID_FOLDER) => whole_tree(responder, ID_FOLDER, 0, &mut plan, Kind::Full)?,
            (true, ".tolino") => whole_tree(responder, ".tolino", 4, &mut plan, Kind::Full)?,
            (true, ".adobe-digital-editions") => {
                plan.folders.insert(entry.name.clone());
                for file in entries(responder, &entry.name, &mut plan.left_out)? {
                    if !file.folder && file.name == "device.xml" && file.size <= MAX_FULL_FILE {
                        plan.files
                            .insert(join(&entry.name, &file.name), (file, Kind::Full));
                    }
                }
            }
            // Not UI text: the name of a folder of the device.
            (true, "Books") => {
                // Not UI text: the name of a folder of the device.
                whole_tree(
                    responder,
                    "Books",
                    ryn_kindle::MAX_WALK_DEPTH,
                    &mut plan,
                    Kind::StandIn,
                )?;
                for (path, (_, kind)) in plan.files.iter_mut() {
                    if path.starts_with("Books/") && extension(path) == "epub" {
                        *kind = Kind::Head;
                    }
                }
            }
            (false, "notes.txt") if entry.size <= MAX_FULL_FILE => {
                plan.files
                    .insert(entry.name.clone(), (entry.clone(), Kind::Full));
            }
            _ => {}
        }
    }
    Ok(plan)
}

/// The books of the Kindle mirror at `volume` with highlights or notes that have byte
/// offsets, by their paths in NFC: the sync reads their text, so the mirror holds the parts
/// of each that its text needs ([`Kind::Text`]). A highlight from `My Clippings.txt` needs only that file. The mirror holds only
/// the head of a book here, so the books come from the files beside them alone
/// (`ryn_kindle::KindleDevice::books_with_offset_annotations`).
pub(crate) fn annotated_books(volume: &std::path::Path) -> HashSet<String> {
    let Some(device) = ryn_kindle::KindleDevice::at(volume) else {
        return HashSet::new();
    };
    let (folders, files) = ryn_kindle::walk(&volume.join(ryn_kindle::DOCUMENTS));
    device
        .books_with_offset_annotations(&folders, &files)
        .into_iter()
        .map(|path| ryn_device::nfc(&path))
        .collect()
}

#[cfg(test)]
#[path = "select_names_of_windows_tests.rs"]
pub(crate) mod names_of_windows;
