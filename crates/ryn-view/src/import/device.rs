use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::PathBuf;

use ryn_api::fault::Fault;
use ryn_api::{
    ApiResult, CannotImport, DeviceImportBook, DeviceImportBooks, DeviceImportLook,
    DeviceImportReport, LibraryId,
};
use ryn_text::text;

use crate::library::{IMPORT_DONE_WARNINGS, ImportDone, ImportFollowUp};
use crate::state::{Screen, ViewState};

/// Few, because each look reads a file of the e-reader: the covers then show one after the other.
const LOOKS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSource {
    pub mount: PathBuf,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceListRequest {
    pub library: LibraryId,
    pub mount: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceImportRequest {
    pub library: LibraryId,
    pub source: ImportSource,
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceImportForm {
    pub source: ImportSource,
    pub library: LibraryId,
    pub library_name: String,
    list: Option<DeviceImportBooks>,
    pub error: Option<String>,
    /// The count at the opening of the list. A book that a look rules out later stays in its place,
    /// so that no row moves under the pointer.
    offered: usize,
    cleared: HashSet<String>,
    /// `None` while the e-reader is asked.
    looks: HashMap<String, Option<DeviceImportLook>>,
    cursor: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeviceImportItem {
    Book(DeviceImportRow),
    Cannot(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceImportRow {
    pub key: String,
    pub title: String,
    pub author: Option<String>,
    pub facts: String,
    pub spoken: String,
    pub cover: Option<PathBuf>,
    pub ticked: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllTicked {
    All,
    Some,
    None,
}

impl DeviceImportForm {
    pub fn new(source: ImportSource, library: LibraryId, library_name: String) -> Self {
        DeviceImportForm {
            source,
            library,
            library_name,
            list: None,
            error: None,
            offered: 0,
            cleared: HashSet::new(),
            looks: HashMap::new(),
            cursor: 0,
        }
    }

    pub fn title(&self) -> String {
        text!("import-device-title", device = self.source.name.as_str())
    }

    pub fn request(&self) -> DeviceListRequest {
        DeviceListRequest {
            library: self.library.clone(),
            mount: self.source.mount.clone(),
        }
    }

    pub fn reading(&self) -> bool {
        self.list.is_none() && self.error.is_none()
    }

    pub fn apply_list(&mut self, reply: ApiResult<DeviceImportBooks>) {
        match reply {
            Ok(list) => {
                self.offered = list.books.iter().filter(|b| b.cannot.is_none()).count();
                self.list = Some(list);
            }
            Err(error) => self.error = Some(error.message),
        }
    }

    fn books(&self) -> &[DeviceImportBook] {
        self.list.as_ref().map_or(&[], |l| l.books.as_slice())
    }

    pub fn lists_books(&self) -> bool {
        !self.books().is_empty()
    }

    pub fn nothing_text(&self) -> Option<String> {
        let list = self.list.as_ref().filter(|l| l.books.is_empty())?;
        let device = self.source.name.as_str();
        Some(if list.in_library == 0 {
            text!("import-device-no-books", device = device)
        } else {
            text!(
                "import-device-none",
                device = device,
                library = self.library_name.as_str()
            )
        })
    }

    pub fn count_line(&self) -> String {
        let new = text!(
            "import-device-new",
            count = self.books().len(),
            library = self.library_name.as_str()
        );
        match self.list.as_ref().map_or(0, |l| l.in_library) {
            0 => new,
            have => {
                let have = text!("import-device-have", count = have);
                ryn_text::join_sentences([new.as_str(), have.as_str()])
            }
        }
    }

    fn cannot<'a>(&'a self, book: &'a DeviceImportBook) -> Option<&'a CannotImport> {
        book.cannot.as_ref().or_else(|| {
            let look = self.looks.get(&book.key)?.as_ref()?;
            look.cannot.as_ref()
        })
    }

    fn can_come(&self) -> impl Iterator<Item = &DeviceImportBook> {
        self.books().iter().filter(|b| self.cannot(b).is_none())
    }

    fn ticked(&self) -> impl Iterator<Item = &DeviceImportBook> {
        self.can_come().filter(|b| !self.cleared.contains(&b.key))
    }

    pub fn chosen(&self) -> (usize, usize) {
        (self.ticked().count(), self.can_come().count())
    }

    pub fn all_ticked(&self) -> AllTicked {
        match self.chosen() {
            (0, _) => AllTicked::None,
            (chosen, total) if chosen == total => AllTicked::All,
            _ => AllTicked::Some,
        }
    }

    pub fn chosen_line(&self) -> String {
        let (chosen, total) = self.chosen();
        text!("import-device-chosen", chosen = chosen, total = total)
    }

    pub fn toggle_all(&mut self) {
        if self.all_ticked() == AllTicked::All {
            self.cleared = self.books().iter().map(|b| b.key.clone()).collect();
        } else {
            self.cleared.clear();
        }
    }

    pub fn item_count(&self) -> usize {
        let books = self.books().len();
        books + usize::from(books > self.offered)
    }

    fn book_at(&self, index: usize) -> Option<usize> {
        use std::cmp::Ordering;
        match index.cmp(&self.offered) {
            Ordering::Less => Some(index),
            Ordering::Equal => None,
            Ordering::Greater => Some(index - 1),
        }
        .filter(|at| *at < self.books().len())
    }

    pub fn items(&self, range: Range<usize>) -> Vec<DeviceImportItem> {
        let end = range.end.min(self.item_count());
        (range.start.min(end)..end)
            .map(|index| match self.book_at(index) {
                Some(at) => DeviceImportItem::Book(self.row(&self.books()[at])),
                None => DeviceImportItem::Cannot(self.books().len() - self.offered),
            })
            .collect()
    }

    fn row(&self, book: &DeviceImportBook) -> DeviceImportRow {
        let cannot = self.cannot(book);
        let facts = match cannot {
            Some(cannot) => vec![cannot_text(cannot)],
            None => facts_of(book),
        };
        let spoken = ryn_text::join_list(facts.clone());
        let look = self.looks.get(&book.key).and_then(Option::as_ref);
        DeviceImportRow {
            key: book.key.clone(),
            title: book.title.clone(),
            author: book.author.clone(),
            facts: facts.join(" · "),
            spoken: match &book.author {
                Some(author) => text!(
                    "import-device-row-spoken",
                    author = author.as_str(),
                    facts = spoken
                ),
                None => spoken,
            },
            cover: look.and_then(|l| l.cover.clone()),
            ticked: cannot.is_none().then(|| !self.cleared.contains(&book.key)),
        }
    }

    pub fn cursor(&self) -> usize {
        let at = self.cursor.min(self.item_count().saturating_sub(1));
        at + usize::from(self.lists_books() && self.book_at(at).is_none())
    }

    pub fn cursor_key(&mut self, key: &str, page: usize) -> bool {
        let last = self.item_count().saturating_sub(1);
        let at = self.cursor();
        let (to, down) = match key {
            "up" => (at.saturating_sub(1), false),
            "down" => ((at + 1).min(last), true),
            "pageup" => (at.saturating_sub(page), false),
            "pagedown" => ((at + page).min(last), true),
            "home" => (0, true),
            "end" => (last, false),
            _ => return false,
        };
        self.cursor = if self.book_at(to).is_some() {
            to
        } else if down || to == 0 {
            to + 1
        } else {
            to - 1
        };
        true
    }

    pub fn press(&mut self, index: usize) {
        let Some(at) = self.book_at(index) else {
            return;
        };
        self.cursor = index;
        let book = &self.books()[at];
        if self.cannot(book).is_some() {
            return;
        }
        let key = book.key.clone();
        if !self.cleared.remove(&key) {
            self.cleared.insert(key);
        }
    }

    pub fn looks_request(&mut self, shown: Range<usize>) -> Vec<String> {
        if self.looks.values().any(Option::is_none) {
            return Vec::new();
        }
        let keys: Vec<String> = shown
            .filter_map(|index| self.book_at(index))
            .map(|at| &self.books()[at])
            .filter(|b| matches!(b.cannot, None | Some(CannotImport::Protected)))
            .filter(|b| !self.looks.contains_key(&b.key))
            .take(LOOKS)
            .map(|b| b.key.clone())
            .collect();
        for key in &keys {
            self.looks.insert(key.clone(), None);
        }
        keys
    }

    /// After an error, the books stay without a look: the import checks them, and says a fault of
    /// the e-reader.
    pub fn apply_looks(&mut self, keys: &[String], reply: ApiResult<Vec<DeviceImportLook>>) {
        let looks = reply.unwrap_or_default();
        let mut looks = looks.into_iter();
        for key in keys {
            let look = looks.next().unwrap_or_default();
            self.looks.insert(key.clone(), Some(look));
        }
    }

    pub fn start_label(&self) -> String {
        match self.chosen().0 {
            0 => text!("library-import").to_owned(),
            books => text!(
                "library-import-books",
                books = crate::format::books_text(books as u64)
            ),
        }
    }

    pub fn start_request(&self) -> Option<DeviceImportRequest> {
        let keys: Vec<String> = self.ticked().map(|b| b.key.clone()).collect();
        (!keys.is_empty()).then(|| DeviceImportRequest {
            library: self.library.clone(),
            source: self.source.clone(),
            keys,
        })
    }
}

fn facts_of(book: &DeviceImportBook) -> Vec<String> {
    let mut facts = Vec::new();
    if let Some(size) = book.size {
        facts.push(ryn_api::server::size_label(size));
    }
    facts.push(match book.percent_read.map(f32::round) {
        Some(read) if read >= 100. => text!("import-device-finished").to_owned(),
        Some(read) if read > 0. => text!(
            "import-device-read",
            percent = crate::format::percent(Some(read))
        ),
        _ => text!("import-device-not-opened").to_owned(),
    });
    facts
}

fn cannot_text(cannot: &CannotImport) -> String {
    match cannot {
        CannotImport::Protected => text!("import-device-protected").to_owned(),
        CannotImport::NeedsPassword => text!("import-device-needs-password").to_owned(),
        CannotImport::Cloud => text!("import-device-cloud").to_owned(),
        CannotImport::Gone => text!("import-device-gone").to_owned(),
        CannotImport::Format(format) if !format.is_empty() => {
            text!("import-device-format", format = format.as_str())
        }
        CannotImport::Format(_) | CannotImport::Damaged => {
            text!("import-device-damaged").to_owned()
        }
    }
}

fn why_line(title: &str, cannot: &CannotImport) -> String {
    match cannot {
        CannotImport::Protected => text!("import-device-why-protected", title = title),
        CannotImport::NeedsPassword => text!("import-device-why-needs-password", title = title),
        CannotImport::Cloud => text!("import-device-why-cloud", title = title),
        CannotImport::Gone => text!("import-device-why-gone", title = title),
        CannotImport::Format(format) if !format.is_empty() => text!(
            "import-device-why-format",
            title = title,
            format = format.as_str()
        ),
        CannotImport::Format(_) | CannotImport::Damaged => {
            text!("import-device-why-damaged", title = title)
        }
    }
}

fn done_notice(
    report: &DeviceImportReport,
    asked: &DeviceImportRequest,
    library: &str,
) -> ImportDone {
    let books = |n: usize| crate::format::books_text(n as u64);
    let device = asked.source.name.as_str();
    let total = books(report.total as usize);
    let done = crate::format::grouped(report.in_library() as u64);
    let unplugged = report.fault.as_deref() == Some(Fault::DeviceGone.message().as_str());
    let mut lines = Vec::new();
    let headline = match &report.fault {
        Some(_) if unplugged => {
            lines.push(text!(
                "import-device-connect-again",
                done = done,
                books = total,
                library = library
            ));
            text!("import-device-unplugged").to_owned()
        }
        Some(fault) => {
            lines.push(text!(
                "import-device-again",
                done = done,
                books = total,
                library = library
            ));
            let stopped = text!("import-device-stopped");
            ryn_text::join_sentences([stopped, fault.as_str()])
        }
        None if report.stopped => text!(
            "library-import-stopped",
            done = done,
            books = total,
            library = library
        ),
        None if report.report.added.is_empty() => {
            text!("import-device-imported-none", device = device)
        }
        None => text!(
            "import-device-imported",
            books = books(report.report.added.len()),
            device = device,
            library = library
        ),
    };
    let had = report.report.duplicates.len();
    if had > 0 && report.fault.is_none() && !report.stopped {
        lines.push(text!("import-already", count = had));
    }
    let out = report.not_imported.len();
    if out > 0 {
        lines.push(text!("import-device-left-out", count = out));
    }
    let hidden = out.saturating_sub(IMPORT_DONE_WARNINGS);
    ImportDone {
        headline,
        problems: (!lines.is_empty())
            .then(|| ryn_text::join_sentences(lines.iter().map(String::as_str))),
        warnings: report
            .not_imported
            .iter()
            .take(IMPORT_DONE_WARNINGS)
            .map(|(title, cannot)| why_line(title, cannot))
            .collect(),
        more: (hidden > 0).then(|| text!("import-device-more", count = hidden)),
        follow_up: Some(ImportFollowUp {
            warn: report.fault.is_some(),
            books: report.report.added.clone(),
            sync: (report.in_library() > 0).then(|| asked.source.mount.clone()),
        }),
    }
}

impl ViewState {
    pub fn import_sources(&self) -> Vec<ImportSource> {
        if !self.is_admin() {
            return Vec::new();
        }
        let sync = &self.sync;
        sync.devices
            .iter()
            .enumerate()
            .filter(|(_, device)| device.readable())
            .map(|(index, device)| ImportSource {
                mount: device.mount_point.clone(),
                // The library has the record of the first e-reader alone.
                name: crate::sync::device_name(
                    device,
                    sync.registered().filter(|_| index == 0),
                    sync.known_of(device),
                ),
            })
            .collect()
    }

    pub fn device_import_form(&self, mount: Option<&std::path::Path>) -> Option<DeviceImportForm> {
        let library = self.library.current_library()?;
        let source = self
            .import_sources()
            .into_iter()
            .find(|s| mount.is_none_or(|m| m == s.mount))?;
        Some(DeviceImportForm::new(
            source,
            library.id.clone(),
            library.name.clone(),
        ))
    }

    pub fn begin_device_import(&mut self, library: &LibraryId) {
        self.library.extras.imports_done.remove(library);
        self.go(Screen::Library);
    }

    pub fn apply_device_import(
        &mut self,
        asked: &DeviceImportRequest,
        report: &DeviceImportReport,
    ) {
        let name = self
            .name_of_library(&asked.library)
            .unwrap_or_else(|| text!("import-the-library").to_owned());
        let mut done = done_notice(report, asked, &name);
        if self.library.current.as_ref() == Some(&asked.library) {
            self.health
                .open_add_review(&report.report, asked.library.clone(), false);
        } else if let Some(sentence) = super::not_reviewed_sentence(&report.report) {
            done.problems = Some(ryn_text::join_sentences(
                done.problems.into_iter().chain([sentence]),
            ));
        }
        let imports_done = &mut self.library.extras.imports_done;
        imports_done.insert(asked.library.clone(), done);
    }

    pub fn show_imported(&mut self) {
        let Some(done) = self.close_import_done() else {
            return;
        };
        if let Some(follow_up) = done.follow_up
            && !follow_up.books.is_empty()
        {
            self.library.extras.search_open = false;
            self.show_added(follow_up.books, done.headline);
        }
    }

    pub fn import_sync_offer(&self) -> Option<PathBuf> {
        let mount = self.import_done()?.follow_up.as_ref()?.sync.as_ref()?;
        self.sync
            .devices
            .iter()
            .any(|d| d.readable() && &d.mount_point == mount)
            .then(|| mount.clone())
    }
}

#[cfg(test)]
#[path = "device_tests.rs"]
mod tests;
