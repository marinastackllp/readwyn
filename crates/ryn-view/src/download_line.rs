#[derive(Debug, Clone, PartialEq)]
pub enum DownloadLine {
    Plain(String),
    /// The share is from 0 to 1.
    Progress(f32, String),
    Error(String),
}

impl DownloadLine {
    pub fn text(&self) -> &str {
        match self {
            DownloadLine::Plain(text)
            | DownloadLine::Progress(_, text)
            | DownloadLine::Error(text) => text,
        }
    }

    pub fn is_progress(&self) -> bool {
        matches!(self, DownloadLine::Progress(..))
    }
}
