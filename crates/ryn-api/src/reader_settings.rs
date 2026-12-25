use serde::{Deserialize, Serialize};

use crate::ApiError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReaderFont {
    #[default]
    Literata,
    Georgia,
    Palatino,
    Charter,
    Avenir,
    Helvetica,
    Atkinson,
    Lexend,
    Added(u64),
}

impl ReaderFont {
    pub const ALL: [ReaderFont; 8] = [
        ReaderFont::Literata,
        ReaderFont::Georgia,
        ReaderFont::Palatino,
        ReaderFont::Charter,
        ReaderFont::Avenir,
        ReaderFont::Helvetica,
        ReaderFont::Atkinson,
        ReaderFont::Lexend,
    ];

    pub fn family(self) -> &'static str {
        match self {
            ReaderFont::Literata | ReaderFont::Added(_) => "Literata", // Not UI text: a font name.
            ReaderFont::Georgia => "Georgia",                          // Not UI text: a font name.
            ReaderFont::Palatino => "Palatino",                        // Not UI text: a font name.
            ReaderFont::Charter => "Charter",                          // Not UI text: a font name.
            ReaderFont::Avenir => "Avenir Next",                       // Not UI text: a font name.
            ReaderFont::Helvetica => "Helvetica Neue",                 // Not UI text: a font name.
            ReaderFont::Atkinson => "Atkinson Hyperlegible",           // Not UI text: a font name.
            ReaderFont::Lexend => "Lexend",                            // Not UI text: a font name.
        }
    }

    pub fn of_the_system(self) -> bool {
        SYSTEM_FONT_FAMILIES.contains(&self.family())
    }

    pub fn label(self) -> &'static str {
        match self {
            ReaderFont::Literata | ReaderFont::Added(_) => "Literata", // Not UI text: a font name.
            ReaderFont::Georgia => "Georgia",                          // Not UI text: a font name.
            ReaderFont::Palatino => "Palatino",                        // Not UI text: a font name.
            ReaderFont::Charter => "Charter",                          // Not UI text: a font name.
            ReaderFont::Avenir => "Avenir",                            // Not UI text: a font name.
            ReaderFont::Helvetica => "Helvetica",                      // Not UI text: a font name.
            ReaderFont::Atkinson => "Atkinson",                        // Not UI text: a font name.
            ReaderFont::Lexend => "Lexend",                            // Not UI text: a font name.
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddedFont {
    pub id: u64,
    pub family: String,
    pub faces: Vec<Vec<u8>>,
}

/// `font` has only the faces of the added file, `other_faces` the stored faces of its family, and
/// `new_files` the face files that the app folder did not have before the add. `system_family` is
/// the entry of `SYSTEM_FONT_FAMILIES` whose name the file has or imitates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontAdd {
    pub font: AddedFont,
    pub other_faces: Vec<Vec<u8>>,
    pub new_files: Vec<std::path::PathBuf>,
    pub system_family: Option<&'static str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoredFonts {
    pub fonts: Vec<AddedFont>,
    pub fault: Option<ApiError>,
}

/// An added font with one of these names would replace a face of the app. The case of the name does
/// not matter.
pub const RESERVED_FONT_FAMILIES: [&str; 11] = [
    "Geist",                 // Not UI text: a font name.
    "Geist Oblique",         // Not UI text: a font name.
    "Geist Display",         // Not UI text: a font name.
    "Geist Title",           // Not UI text: a font name.
    "Geist Sentence",        // Not UI text: a font name.
    "Literata",              // Not UI text: a font name.
    "Literata 14",           // Not UI text: a font name.
    "Literata Display",      // Not UI text: a font name.
    "Manrope",               // Not UI text: a font name.
    "Atkinson Hyperlegible", // Not UI text: a font name.
    "Lexend",                // Not UI text: a font name.
];

/// An added font can have one of these names only if the computer lacks that family.
pub const SYSTEM_FONT_FAMILIES: [&str; 6] = [
    "Georgia",        // Not UI text: a font name.
    "Palatino",       // Not UI text: a font name.
    "Charter",        // Not UI text: a font name.
    "Avenir",         // Not UI text: a font name.
    "Avenir Next",    // Not UI text: a font name.
    "Helvetica Neue", // Not UI text: a font name.
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageTurn {
    Slide,
    Cover,
    Fade,
    #[default]
    Curl,
    Flip,
    None,
}

impl PageTurn {
    pub const ALL: [PageTurn; 6] = [
        PageTurn::Slide,
        PageTurn::Cover,
        PageTurn::Fade,
        PageTurn::Curl,
        PageTurn::Flip,
        PageTurn::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PageTurn::Slide => ryn_text::text!("reader-settings-turn-slide"),
            PageTurn::Cover => ryn_text::text!("reader-settings-turn-cover"),
            PageTurn::Fade => ryn_text::text!("reader-settings-turn-fade"),
            PageTurn::Curl => ryn_text::text!("reader-settings-turn-curl"),
            PageTurn::Flip => ryn_text::text!("reader-settings-turn-flip"),
            PageTurn::None => ryn_text::text!("reader-settings-turn-none"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReaderMargins {
    Narrow,
    #[default]
    Medium,
    Wide,
}

impl ReaderMargins {
    pub const ALL: [ReaderMargins; 3] = [
        ReaderMargins::Narrow,
        ReaderMargins::Medium,
        ReaderMargins::Wide,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ReaderMargins::Narrow => ryn_text::text!("reader-settings-margins-narrow"),
            ReaderMargins::Medium => ryn_text::text!("reader-settings-margins-normal"),
            ReaderMargins::Wide => ryn_text::text!("reader-settings-margins-wide"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineSpacing {
    Tight,
    #[default]
    Normal,
    Loose,
}

impl LineSpacing {
    pub const ALL: [LineSpacing; 3] = [LineSpacing::Tight, LineSpacing::Normal, LineSpacing::Loose];

    pub fn factor(self) -> f32 {
        match self {
            LineSpacing::Tight => 1.4,
            LineSpacing::Normal => 31.0 / 19.0,
            LineSpacing::Loose => 1.9,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LineSpacing::Tight => ryn_text::text!("reader-settings-lines-tight"),
            LineSpacing::Normal => ryn_text::text!("reader-settings-lines-normal"),
            LineSpacing::Loose => ryn_text::text!("reader-settings-lines-loose"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextSpacing {
    #[default]
    Normal,
    Wide,
    Wider,
}

impl TextSpacing {
    pub const ALL: [TextSpacing; 3] = [TextSpacing::Normal, TextSpacing::Wide, TextSpacing::Wider];

    pub fn letter_em(self) -> f32 {
        match self {
            TextSpacing::Normal => 0.0,
            TextSpacing::Wide => 0.03,
            TextSpacing::Wider => 0.06,
        }
    }

    pub fn word_em(self) -> f32 {
        match self {
            TextSpacing::Normal => 0.0,
            TextSpacing::Wide => 0.16,
            TextSpacing::Wider => 0.32,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TextSpacing::Normal => ryn_text::text!("reader-settings-spacing-normal"),
            TextSpacing::Wide => ryn_text::text!("reader-settings-spacing-wide"),
            TextSpacing::Wider => ryn_text::text!("reader-settings-spacing-wider"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextLook {
    pub font: ReaderFont,
    pub line_spacing: LineSpacing,
    pub letter_spacing: TextSpacing,
    pub word_spacing: TextSpacing,
    pub margins: ReaderMargins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReaderStyle {
    #[default]
    Classic,
    Modern,
    Easy,
    Compact,
}

impl ReaderStyle {
    pub const ALL: [ReaderStyle; 4] = [
        ReaderStyle::Classic,
        ReaderStyle::Modern,
        ReaderStyle::Easy,
        ReaderStyle::Compact,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ReaderStyle::Classic => ryn_text::text!("reader-settings-style-classic"),
            ReaderStyle::Modern => ryn_text::text!("reader-settings-style-modern"),
            ReaderStyle::Easy => ryn_text::text!("reader-settings-style-easy"),
            ReaderStyle::Compact => ryn_text::text!("reader-settings-style-compact"),
        }
    }

    pub fn look(self) -> TextLook {
        match self {
            ReaderStyle::Classic => TextLook {
                font: ReaderFont::Literata,
                line_spacing: LineSpacing::Normal,
                letter_spacing: TextSpacing::Normal,
                word_spacing: TextSpacing::Normal,
                margins: ReaderMargins::Medium,
            },
            ReaderStyle::Modern => TextLook {
                font: ReaderFont::Avenir,
                line_spacing: LineSpacing::Normal,
                letter_spacing: TextSpacing::Normal,
                word_spacing: TextSpacing::Normal,
                margins: ReaderMargins::Wide,
            },
            ReaderStyle::Easy => TextLook {
                font: ReaderFont::Atkinson,
                line_spacing: LineSpacing::Loose,
                letter_spacing: TextSpacing::Wide,
                word_spacing: TextSpacing::Wide,
                margins: ReaderMargins::Wide,
            },
            ReaderStyle::Compact => TextLook {
                font: ReaderFont::Charter,
                line_spacing: LineSpacing::Tight,
                letter_spacing: TextSpacing::Normal,
                word_spacing: TextSpacing::Normal,
                margins: ReaderMargins::Narrow,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageTheme {
    #[default]
    App,
    Light,
    Sepia,
    Dark,
    HighContrast,
}

impl PageTheme {
    pub const ALL: [PageTheme; 5] = [
        PageTheme::App,
        PageTheme::Light,
        PageTheme::Sepia,
        PageTheme::Dark,
        PageTheme::HighContrast,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PageTheme::App => ryn_text::text!("reader-settings-theme-app"),
            PageTheme::Light => ryn_text::text!("reader-settings-theme-light"),
            PageTheme::Sepia => ryn_text::text!("reader-settings-theme-sepia"),
            PageTheme::Dark => ryn_text::text!("reader-settings-theme-dark"),
            PageTheme::HighContrast => ryn_text::text!("reader-settings-theme-high-contrast"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingView {
    #[default]
    Pages,
    Scroll,
}

impl ReadingView {
    pub const ALL: [ReadingView; 2] = [ReadingView::Pages, ReadingView::Scroll];

    pub fn label(self) -> &'static str {
        match self {
            ReadingView::Pages => ryn_text::text!("reader-settings-view-pages"),
            ReadingView::Scroll => ryn_text::text!("reader-settings-view-scroll"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderSettings {
    pub font: ReaderFont,
    pub font_size: Option<f32>,
    pub margins: ReaderMargins,
    pub line_spacing: LineSpacing,
    pub letter_spacing: TextSpacing,
    pub word_spacing: TextSpacing,
    pub style: ReaderStyle,
    pub view: ReadingView,
    pub page_turn: PageTurn,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_theme: Option<PageTheme>,
    pub always_one_page: bool,
    pub turn_on_side_click: bool,
}

impl Default for ReaderSettings {
    fn default() -> ReaderSettings {
        ReaderSettings {
            font: ReaderFont::default(),
            font_size: None,
            margins: ReaderMargins::default(),
            line_spacing: LineSpacing::default(),
            letter_spacing: TextSpacing::default(),
            word_spacing: TextSpacing::default(),
            style: ReaderStyle::default(),
            view: ReadingView::default(),
            page_turn: PageTurn::default(),
            page_theme: None,
            always_one_page: false,
            turn_on_side_click: true,
        }
    }
}

impl ReaderSettings {
    pub const MIN_FONT_SIZE: f32 = 12.0;
    /// The size stepper, ⌘+, and the zoom of "Larger text" stop at this size, in points.
    pub const MAX_FONT_SIZE: f32 = 36.0;
    /// `.prose` of `quire.css`, `prose` of `tokens.json`, and `ty::PROSE` have the same size.
    pub const DEFAULT_FONT_SIZE: f32 = 19.0;

    pub fn page_colour(&self, stronger_contrast: bool) -> PageTheme {
        self.page_theme.unwrap_or(if stronger_contrast {
            PageTheme::HighContrast
        } else {
            PageTheme::App
        })
    }

    pub fn size(&self) -> f32 {
        self.font_size.unwrap_or(Self::DEFAULT_FONT_SIZE)
    }

    pub fn page_size(&self, zoom: f32) -> f32 {
        self.screen_size(zoom) / zoom.max(0.5)
    }

    pub fn for_page(&self, zoom: f32) -> ReaderSettings {
        let mut page = *self;
        let size = self.page_size(zoom);
        if page.font_size.is_some() || (size - Self::DEFAULT_FONT_SIZE).abs() > 0.01 {
            page.font_size = Some(size);
        }
        page
    }

    pub fn default_screen_size(zoom: f32) -> f32 {
        (Self::DEFAULT_FONT_SIZE * zoom.max(0.5)).min(Self::MAX_FONT_SIZE)
    }

    pub fn screen_size(&self, zoom: f32) -> f32 {
        self.font_size
            .unwrap_or_else(|| Self::default_screen_size(zoom))
    }

    pub fn chosen_size_at(size: f32, zoom: f32) -> Option<f32> {
        let size = size.clamp(Self::MIN_FONT_SIZE, Self::MAX_FONT_SIZE);
        let default = Self::default_screen_size(zoom);
        ((size - default).abs() > 0.01).then_some(size)
    }

    pub fn look(&self) -> TextLook {
        TextLook {
            font: self.font,
            line_spacing: self.line_spacing,
            letter_spacing: self.letter_spacing,
            word_spacing: self.word_spacing,
            margins: self.margins,
        }
    }

    fn set_look(&mut self, look: TextLook) {
        self.font = look.font;
        self.line_spacing = look.line_spacing;
        self.letter_spacing = look.letter_spacing;
        self.word_spacing = look.word_spacing;
        self.margins = look.margins;
    }

    pub fn choose_style(&mut self, style: ReaderStyle) {
        self.style = style;
        self.set_look(style.look());
    }

    pub fn reset_to_style(&mut self) {
        self.set_look(self.style.look());
    }

    pub fn selected_style(&self) -> Option<ReaderStyle> {
        (self.look() == self.style.look()).then_some(self.style)
    }

    pub fn easy_to_read(&self) -> bool {
        self.selected_style() == Some(ReaderStyle::Easy)
    }

    pub fn toggle_easy_to_read(&mut self) {
        let style = if self.easy_to_read() {
            ReaderStyle::default()
        } else {
            ReaderStyle::Easy
        };
        self.choose_style(style);
    }

    pub fn normal_spacing(&self) -> bool {
        self.line_spacing == LineSpacing::Normal
            && self.letter_spacing == TextSpacing::Normal
            && self.word_spacing == TextSpacing::Normal
    }
}
