//! The icons of the UI: 16 px line icons, 1.5 px stroke, round ends, and the Readwyn
//! mark. GPUI draws an SVG asset as a mask in the text colour, so one file serves every
//! theme.

use std::borrow::Cow;

use gpui::{AssetSource, Hsla, Result, SharedString, Styled, Svg, px, svg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Library,
    Accessibility,
    StatusReading,
    StatusRead,
    StatusNext,
    StatusToRead,
    StatusStopped,
    Error,
    Notebook,
    Sync,
    Device,
    Settings,
    Search,
    Plus,
    Filter,
    More,
    Back,
    Copy,
    Caret,
    Check,
    Trash,
    Edit,
    Smart,
    Download,
    Lines,
    Image,
    Paste,
    File,
    Person,
    Close,
    Book,
    Tray,
    Blocked,
    /// A speech bubble with two lines: the note mark of a highlight with a note. It is
    /// drawn at 13 px, so its stroke is 1.6 units.
    Note,
    /// The Readwyn mark, on a square 64-unit grid (`tools/make-brand`).
    Mark,
    Bookmark,
    BookmarkFilled,
    /// The bookmark of the reader (`ReaderBookmarks`): the button of a page without one.
    PageMark,
    PageMarkFilled,
    PageMarkRow,
    /// The ribbon of a marked page, 20 x 46 px (`.ribbon`).
    Ribbon,
    Speak,
    SpeakOn,
    CaretUp,
    Highlight,
    Mac,
    EyeOff,
    /// The eye that is struck out of "Ignore for this book" (`HealthChecks.dc.html`).
    Ignore,
    /// A star of a rating (`.star`): the same width on every system, where the glyph ★
    /// comes from a fallback font.
    Star,
    Alert,
    Key,
    Unreachable,
    UpDown,
    Play,
    Display,
    Fetch,
    Send,
    /// An arrow out of a device: the copy of a book leaves the device (`BookMenu.dc.html`).
    DeviceOut,
    Folder,
    OpenExternal,
    Info,
    Import,
    Grid,
    List,
    Laptop,
    Upload,
    ChevronRight,
    /// The mirror of `ChevronUp` (`.chev` of the boards: "Move down", "Show").
    ChevronDown,
    ChevronUp,
    /// The open twisty of a row that opens (`.tw`, `ReaderContents.dc.html`,
    /// `NotebookWords.dc.html`): `ChevronRight` turned down, 10 units wide.
    TwistyOpen,
    /// The small carets of a row that opens (`.toc .dis`, `EpubSplit.dc.html`): 6 px
    /// wide in a box of 14 px, a stroke of 1.5 px.
    DisclosureOpen,
    DisclosureClosed,
    Appearance,
    /// The tab Language of Settings (`SettingsLanguage.dc.html`).
    Language,
    Reading,
    Ereader,
    Contents,
    CaretDown,
    Return,
    MacMini,
    Spacing,
    Margins,
    PageWide,
    PageNarrow,
    Eject,
    /// A long arrow, 28 x 12: the direction of a sync.
    FlowArrow,
    Grip,
    Enter,
    Hall,
    Help,
    ArrowLeft,
    /// A picture broken in two: a page of a comic that can't be shown. It is drawn on a
    /// 32-unit grid.
    BrokenImage,
    Stats,
    Gift,
    ChevronLeft,
    WindowMinimize,
    WindowMaximize,
    WindowClose,
    /// The caption buttons of Windows 11: thin glyphs on a 10-unit grid.
    CaptionMinimize,
    CaptionMaximize,
    CaptionRestore,
    CaptionClose,
    Merge,
    Split,
    Health,
    Headphones,
    Pause,
    Previous,
    Next,
    /// "Show sidebar" of the rail (`LibraryLarger175.dc.html`).
    Sidebar,
    Sound,
    SoundOff,
    FullScreen,
    FullScreenExit,
    /// `PageMark` and `Folder` with a line of 1.2 units: the boards draw them at 22 px and
    /// 24 px (`ReaderBookmarksEmpty.dc.html`, `ImportSandbox.dc.html`).
    PageMarkThin,
    FolderThin,
    /// The dashed outline of "No device", 22 x 30 (`SyncNoDevice.dc.html`).
    NoDevice,
    /// "Your rating" of the menu of a book (`BookMenu.dc.html`).
    StarOutline,
    /// "Set progress…" of the menu of a book: a pie (`BookMenu.dc.html`).
    Progress,
    /// The arrow of an item that opens a submenu (`.mi .k`, `BookMenu.dc.html`): smaller
    /// than `ChevronRight`.
    Submenu,
}

macro_rules! icons {
    ($($variant:ident => $name:literal),* $(,)?) => {
        impl Icon {
            pub const ALL: &[Icon] = &[$(Icon::$variant),*];

            pub fn path(self) -> &'static str {
                match self {
                    $(Icon::$variant => concat!("icons/", $name, ".svg")),*
                }
            }

            fn bytes(path: &str) -> Option<&'static [u8]> {
                match path {
                    $(concat!("icons/", $name, ".svg") => {
                        Some(include_bytes!(concat!("../assets/icons/", $name, ".svg")))
                    })*
                    _ => None,
                }
            }
        }
    };
}

icons!(
    Library => "library",
    Accessibility => "accessibility",
    StatusReading => "status-reading",
    StatusRead => "status-read",
    StatusNext => "status-next",
    StatusToRead => "status-to-read",
    StatusStopped => "status-stopped",
    Error => "error",
    Notebook => "notebook",
    Sync => "sync",
    Device => "device",
    Settings => "settings",
    Search => "search",
    Plus => "plus",
    Filter => "filter",
    More => "more",
    Back => "back",
    Copy => "copy",
    Caret => "caret",
    Check => "check",
    Trash => "trash",
    Edit => "edit",
    Smart => "smart",
    Download => "download",
    Lines => "lines",
    Image => "image",
    Paste => "paste",
    File => "file",
    Person => "person",
    Close => "close",
    Book => "book",
    Tray => "tray",
    Blocked => "blocked",
    Note => "note",
    Mark => "mark",
    Bookmark => "bookmark",
    BookmarkFilled => "bookmark-filled",
    PageMark => "page-mark",
    PageMarkFilled => "page-mark-filled",
    PageMarkRow => "page-mark-row",
    Ribbon => "ribbon",
    Speak => "speak",
    SpeakOn => "speak-on",
    CaretUp => "caret-up",
    Highlight => "highlight",
    Mac => "mac",
    EyeOff => "eye-off",
    Ignore => "ignore",
    Star => "star",
    Alert => "alert",
    Key => "key",
    Unreachable => "unreachable",
    UpDown => "updown",
    Play => "play",
    Display => "display",
    Fetch => "fetch",
    Send => "send",
    DeviceOut => "device-out",
    Folder => "folder",
    OpenExternal => "open-external",
    Info => "info",
    Import => "import",
    Grid => "grid",
    List => "list",
    Laptop => "laptop",
    Upload => "upload",
    ChevronRight => "chevron-right",
    ChevronDown => "chevron-down",
    ChevronUp => "chevron-up",
    TwistyOpen => "twisty-open",
    DisclosureOpen => "disclosure-open",
    DisclosureClosed => "disclosure-closed",
    Appearance => "appearance",
    Language => "language",
    Reading => "reading",
    Ereader => "ereader",
    Contents => "contents",
    CaretDown => "caret-down",
    Return => "return",
    MacMini => "mac-mini",
    Spacing => "spacing",
    Margins => "margins",
    PageWide => "page-wide",
    PageNarrow => "page-narrow",
    Eject => "eject",
    FlowArrow => "flow-arrow",
    Grip => "grip",
    Enter => "enter",
    Hall => "hall",
    Help => "help",
    ArrowLeft => "arrow-left",
    BrokenImage => "broken-image",
    Stats => "stats",
    Gift => "gift",
    ChevronLeft => "chevron-left",
    WindowMinimize => "window-minimize",
    WindowMaximize => "window-maximize",
    WindowClose => "window-close",
    CaptionMinimize => "caption-minimize",
    CaptionMaximize => "caption-maximize",
    CaptionRestore => "caption-restore",
    CaptionClose => "caption-close",
    Merge => "merge",
    Split => "split",
    Health => "health",
    Headphones => "headphones",
    Pause => "pause",
    Previous => "previous",
    Next => "next",
    Sidebar => "sidebar",
    Sound => "sound",
    SoundOff => "sound-off",
    FullScreen => "full-screen",
    FullScreenExit => "full-screen-exit",
    PageMarkThin => "page-mark-thin",
    FolderThin => "folder-thin",
    NoDevice => "no-device",
    StarOutline => "star-outline",
    Progress => "progress",
    Submenu => "submenu",
);

/// An icon `size` pixels square in `color`. GPUI's SVG element takes its own text
/// colour, not its parent's.
pub fn icon(icon: Icon, size: f32, color: impl Into<Hsla>) -> Svg {
    svg()
        .path(icon.path())
        .size(px(size))
        .flex_none()
        .text_color(color)
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .map(|i| i.path())
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
