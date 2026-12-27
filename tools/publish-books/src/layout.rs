use std::path::{Path, PathBuf};

use ryn_api::{FileHash, SourceFile};
use ryn_book_sources::sources::{self, Source};
use url::Url;

const SOURCE: &str = "readwyn-classics";

/// The keys of the objects in the bucket, which are also the paths in OUT. They come from the
/// addresses that the app asks for.
pub struct Layout {
    source: Source,
}

impl Layout {
    pub fn of_the_app() -> Result<Layout, String> {
        let knob = ryn_knobs::BOOK_LIST;
        if knob.var().is_some() {
            return Err(format!(
                "unset {}: it gives another server than that of the app",
                knob.name()
            ));
        }
        let source = sources::find(SOURCE).map_err(|e| e.to_string())?;
        Ok(Layout { source })
    }

    pub fn list_url(&self) -> &str {
        self.source.list_url()
    }

    pub fn file_url(&self, file: &FileHash) -> String {
        self.source.file_url(file)
    }

    pub fn list_key(&self) -> String {
        key_of(self.list_url())
    }

    pub fn file_key(&self, file: &FileHash) -> String {
        key_of(&self.file_url(file))
    }

    /// With its `/` at the end.
    pub fn files_prefix(&self) -> String {
        let file = source_file(&[]).sha256;
        let key = self.file_key(&file);
        key.strip_suffix(file.as_str()).unwrap_or(&key).to_owned()
    }

    pub fn files_folder(&self, out: &Path) -> PathBuf {
        out.join(self.files_prefix())
    }

    pub fn list_path(&self, out: &Path) -> PathBuf {
        out.join(self.list_key())
    }

    pub fn file_path(&self, out: &Path, file: &FileHash) -> PathBuf {
        out.join(self.file_key(file))
    }
}

fn key_of(url: &str) -> String {
    let url = Url::parse(url).expect("the table of the sources makes each address from a `Url`");
    url.path().trim_start_matches('/').to_owned()
}

pub fn source_file(bytes: &[u8]) -> SourceFile {
    SourceFile {
        sha256: FileHash::new(&ryn_hash::sha256_hex(bytes))
            .expect("`sha256_hex` gives 64 lowercase hexadecimal digits"),
        size: bytes.len() as u64,
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
