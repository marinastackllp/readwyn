use ryn_api::{ApiError, ApiResult, BookSource, FileHash};
use url::Url;

struct Row {
    id: &'static str,
    /// Not UI text: a proper name that no language translates.
    name: &'static str,
    list: &'static str,
    /// On the host of the list.
    files: &'static str,
}

const READWYN_CLASSICS: Row = Row {
    id: "readwyn-classics",
    name: "Readwyn Classics",
    list: "https://downloads.readwyn.com/book-lists/readwyn-classics.json",
    files: "/books/",
};

#[derive(Debug, Clone)]
pub struct Source {
    id: &'static str,
    name: &'static str,
    list: Url,
    files: Url,
}

impl Source {
    fn new(row: &Row, list: &str) -> Option<Source> {
        let list = Url::parse(list).ok()?;
        if !matches!(list.scheme(), "https" | "http") {
            return None;
        }
        Some(Source {
            id: row.id,
            name: row.name,
            files: list.join(row.files).ok()?,
            list,
        })
    }

    pub fn id(&self) -> &'static str {
        self.id
    }

    pub fn host(&self) -> &str {
        self.list.host_str().unwrap_or_default()
    }

    pub fn list_url(&self) -> &str {
        self.list.as_str()
    }

    pub fn file_url(&self, file: &FileHash) -> String {
        format!("{}{}", self.files, file.as_str())
    }

    pub(crate) fn row(&self) -> BookSource {
        BookSource {
            id: self.id.to_owned(),
            name: self.name.to_owned(),
            host: self.host().to_owned(),
        }
    }
}

pub fn all() -> Vec<Source> {
    all_with(ryn_knobs::BOOK_LIST.var().as_deref())
}

pub fn find(id: &str) -> ApiResult<Source> {
    all()
        .into_iter()
        .find(|source| source.id == id)
        // Not UI text: an error for developers: the window has the ID from `book_sources`.
        .ok_or_else(|| ApiError::not_found("no such source of books"))
}

pub(crate) fn all_with(other_list: Option<&str>) -> Vec<Source> {
    let row = &READWYN_CLASSICS;
    let source = Source::new(row, other_list.unwrap_or(row.list));
    if source.is_none() {
        // Without the source, a wrong value of the knob contacts no server at all.
        log::error!("{} is not a web address", ryn_knobs::BOOK_LIST.name());
    }
    source.into_iter().collect()
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
