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
    Note,
    Mark,
    Bookmark,
    BookmarkFilled,
    PageMark,
    PageMarkFilled,
    PageMarkRow,
    Ribbon,
    Speak,
    SpeakOn,
    CaretUp,
    Highlight,
    Mac,
    EyeOff,
    Ignore,
    Star,
    Alert,
    Key,
    Unreachable,
    UpDown,
    Play,
    Display,
    Fetch,
    Send,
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
    ChevronDown,
    ChevronUp,
    TwistyOpen,
    DisclosureOpen,
    DisclosureClosed,
    Appearance,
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
    FlowArrow,
    Grip,
    Enter,
    Hall,
    Help,
    ArrowLeft,
    BrokenImage,
    Stats,
    Gift,
    ChevronLeft,
    WindowMinimize,
    WindowMaximize,
    WindowClose,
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
    Sidebar,
    Sound,
    SoundOff,
    FullScreen,
    FullScreenExit,
    PageMarkThin,
    FolderThin,
    NoDevice,
    StarOutline,
    Progress,
    Submenu,
    Stop,
    Select,
    Deselect,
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
    Stop => "stop",
    Select => "select",
    Deselect => "deselect",
);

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
