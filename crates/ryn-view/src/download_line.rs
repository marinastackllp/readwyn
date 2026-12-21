//! The line under the name of something that the app downloads: a dictionary, a pack of
//! voices. `ryn_ui::job_notice::download_line` draws it.

/// The line of a download, and of what it left on this computer.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadLine {
    Plain(String),
    /// A progress bar at a share (0 to 1), and a muted line after it.
    Progress(f32, String),
    Error(String),
}

impl DownloadLine {
    /// The words of the line, without its bar.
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
