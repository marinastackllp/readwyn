//! The reader settings: the fonts, the spacing, the margins, the styles of the Text panel,
//! the page turn, the page theme, and the view.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReaderFont {
    /// The book face of the app.
    #[default]
    Literata,
    Georgia,
    Palatino,
    Charter,
    Avenir,
    Helvetica,
    /// Atkinson Hyperlegible, made for low vision.
    Atkinson,
    /// Lexend, made for easier reading.
    Lexend,
    /// A font that the reader added, by [`AddedFont::id`]. Its family is in [`AddedFont`].
    Added(u64),
}

impl ReaderFont {
    /// The fonts that every reader has.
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

    /// The font family name. An added font has its own name in [`AddedFont::family`]:
    /// here it has the default family, which shows until the font loads.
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

    /// The short name of the font. An added font has its name in [`AddedFont::family`].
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

/// A font that the reader added to the Text panel: all the files of one family.
/// Fonts belong to one Mac, as the reader settings do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddedFont {
    /// The number of the family: [`ReaderFont::Added`] holds it.
    pub id: u64,
    /// The family name in the font file: the text system finds the font by it.
    pub family: String,
    /// The data of each font file of the family.
    pub faces: Vec<Vec<u8>>,
}

/// The families that the app needs for itself. A font that the reader adds cannot take
/// one of these names: it would replace a face of the app. The name of a family has no
/// case here.
pub const RESERVED_FONT_FAMILIES: [&str; 17] = [
    "Geist",                 // Not UI text: a font name.
    "Geist Oblique",         // Not UI text: a font name.
    "Geist Display",         // Not UI text: a font name.
    "Geist Title",           // Not UI text: a font name.
    "Geist Sentence",        // Not UI text: a font name.
    "Literata",              // Not UI text: a font name.
    "Literata 14",           // Not UI text: a font name.
    "Literata Display",      // Not UI text: a font name.
    "Manrope",               // Not UI text: a font name.
    "Georgia",               // Not UI text: a font name.
    "Palatino",              // Not UI text: a font name.
    "Charter",               // Not UI text: a font name.
    "Avenir",                // Not UI text: a font name.
    "Avenir Next",           // Not UI text: a font name.
    "Helvetica Neue",        // Not UI text: a font name.
    "Atkinson Hyperlegible", // Not UI text: a font name.
    "Lexend",                // Not UI text: a font name.
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageTurn {
    Slide,
    Cover,
    Fade,
    /// The sheet rolls over from the right edge. The default.
    #[default]
    Curl,
    /// The sheet turns on the spine as a stiff card, in perspective.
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

    /// The line height as a multiple of the text size.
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

/// The extra space between the letters or between the words of the reader page.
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

    /// The space after each letter, in ems of the text size. Wide is the value of
    /// `ReaderSpacing.dc.html`.
    pub fn letter_em(self) -> f32 {
        match self {
            TextSpacing::Normal => 0.0,
            TextSpacing::Wide => 0.03,
            TextSpacing::Wider => 0.06,
        }
    }

    /// The space added to each space between words, in ems of the text size. Wide is the
    /// value of `ReaderSpacing.dc.html`.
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

/// What a style of the reader sets together. `ReaderStyle::look` gives the values of each
/// style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextLook {
    pub font: ReaderFont,
    pub line_spacing: LineSpacing,
    pub letter_spacing: TextSpacing,
    pub word_spacing: TextSpacing,
    pub margins: ReaderMargins,
}

/// A style of the Text panel: a font, a spacing, and margins that go together. A style
/// sets the font, the line spacing, the letter spacing, the word spacing, and the margins
/// together ([`ReaderStyle::look`]). A style does not set the size or the page colour.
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
    /// The colour scheme of the app (Settings › Appearance).
    #[default]
    App,
    Light,
    /// Warm paper. It colours the whole reader, as Light and Dark do.
    Sepia,
    Dark,
    /// Pure black on pure white, or pure white on pure black, in the scheme of the app.
    /// Stronger contrast shows it while the user chose no page colour.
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

/// How the reader shows a book: pages that turn, or one column that scrolls.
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

/// The reader settings. They apply to every book, and they belong to each Mac:
/// `settings.json` holds them under `reader`. They include the style that the user chose
/// last (`style`), also while the values differ from it, and the view
/// (`view`: `pages` or `scroll`, [`ReadingView`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReaderSettings {
    pub font: ReaderFont,
    /// The body text size in points. `None` is [`ReaderSettings::DEFAULT_FONT_SIZE`].
    pub font_size: Option<f32>,
    pub margins: ReaderMargins,
    pub line_spacing: LineSpacing,
    pub letter_spacing: TextSpacing,
    pub word_spacing: TextSpacing,
    /// The style that the reader chose last. It stays while the reader customizes the
    /// values, also in `settings.json`: "Reset" goes back to it. A style tile shows as
    /// selected only while the five values are the values of the style
    /// ([`ReaderSettings::selected_style`]), so if the user sets a value back, the tile is
    /// selected again.
    pub style: ReaderStyle,
    /// Pages or one scrolling column. It is no part of a style: a style and "Reset to
    /// Classic" leave it.
    pub view: ReadingView,
    pub page_turn: PageTurn,
    /// The page colour that the user chose ([`ReaderSettings::page_colour`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_theme: Option<PageTheme>,
    /// One page also when the window is wide enough for two.
    pub always_one_page: bool,
    /// A click on the left or right side of the page turns the page.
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
    /// The smallest text size of the reader, in points.
    pub const MIN_FONT_SIZE: f32 = 12.0;
    /// The largest text size of the reader, in points. A larger size clamps to it: the
    /// size stepper and ⌘+ stop there, and the default size grows with the zoom of
    /// "Larger text" only up to it ([`ReaderSettings::default_screen_size`]).
    pub const MAX_FONT_SIZE: f32 = 36.0;
    /// The default text size: 19 pt on lines of 31 px (the spacing Normal). `.prose` of
    /// `quire.css`, `prose` of `tokens.json`, and `ty::PROSE` have the same size (a decision
    /// of the owner), so a reader board and a capture of the default page have the same
    /// lines.
    pub const DEFAULT_FONT_SIZE: f32 = 19.0;

    /// The page colour of the reader: the one that the user chose, else High contrast while
    /// Stronger contrast is on, else App.
    pub fn page_colour(&self, stronger_contrast: bool) -> PageTheme {
        self.page_theme.unwrap_or(if stronger_contrast {
            PageTheme::HighContrast
        } else {
            PageTheme::App
        })
    }

    /// The body text size in points.
    pub fn size(&self) -> f32 {
        self.font_size.unwrap_or(Self::DEFAULT_FONT_SIZE)
    }

    /// The text size of a page in the layout of a window with `zoom` (Larger text): the size
    /// on the screen divided by the zoom. The default size grows with the zoom; a size that
    /// the user set keeps its size on the screen.
    pub fn page_size(&self, zoom: f32) -> f32 {
        self.screen_size(zoom) / zoom.max(0.5)
    }

    /// These settings with the text size of [`ReaderSettings::page_size`]. The default
    /// size stays `None` while the zoom draws it at its size on the screen.
    pub fn for_page(&self, zoom: f32) -> ReaderSettings {
        let mut page = *self;
        let size = self.page_size(zoom);
        if page.font_size.is_some() || (size - Self::DEFAULT_FONT_SIZE).abs() > 0.01 {
            page.font_size = Some(size);
        }
        page
    }

    /// The default text size on the screen of a window with `zoom` (the zoom of "Larger
    /// text": 1.25, 1.5, 1.75, or 2, `LargerText::zoom`): the default grows with the zoom,
    /// up to `MAX_FONT_SIZE`.
    pub fn default_screen_size(zoom: f32) -> f32 {
        (Self::DEFAULT_FONT_SIZE * zoom.max(0.5)).min(Self::MAX_FONT_SIZE)
    }

    /// The stored size for a size that the user chose: the default size is no choice, so
    /// the reader follows Larger text again.
    pub fn chosen_size(size: f32) -> Option<f32> {
        Self::chosen_size_at(size, 1.0)
    }

    /// The text size that the screen shows in a window with `zoom`: the size that the user
    /// set, or the default that Larger text makes bigger. The size stepper and ⌘+ step
    /// from it.
    pub fn screen_size(&self, zoom: f32) -> f32 {
        self.font_size
            .unwrap_or_else(|| Self::default_screen_size(zoom))
    }

    /// [`ReaderSettings::chosen_size`] for a size on the screen of a window with `zoom`:
    /// the default as the screen shows it is no choice.
    pub fn chosen_size_at(size: f32, zoom: f32) -> Option<f32> {
        let size = size.clamp(Self::MIN_FONT_SIZE, Self::MAX_FONT_SIZE);
        let default = Self::default_screen_size(zoom);
        ((size - default).abs() > 0.01).then_some(size)
    }

    /// The values that a style sets, as they are now.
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

    /// Chooses `style`: its values replace the current ones.
    pub fn choose_style(&mut self, style: ReaderStyle) {
        self.style = style;
        self.set_look(style.look());
    }

    /// "Reset": the values of the style that the reader chose last.
    pub fn reset_to_style(&mut self) {
        self.set_look(self.style.look());
    }

    /// The style tile that shows as selected: the chosen style, or `None` while a value
    /// differs from it.
    pub fn selected_style(&self) -> Option<ReaderStyle> {
        (self.look() == self.style.look()).then_some(self.style)
    }

    /// The switch "Easy-to-read books": true while the style Easy is the selected style.
    /// A change of one of its values (the font, the spacing, the margins) turns it off.
    pub fn easy_to_read(&self) -> bool {
        self.selected_style() == Some(ReaderStyle::Easy)
    }

    /// A press of the switch "Easy-to-read books": it turns over the state that the
    /// switch shows ([`ReaderSettings::easy_to_read`]). On chooses the style Easy, and
    /// off chooses the default style.
    pub fn toggle_easy_to_read(&mut self) {
        let style = if self.easy_to_read() {
            ReaderStyle::default()
        } else {
            ReaderStyle::Easy
        };
        self.choose_style(style);
    }

    /// True if the page has its normal spacing: the summary of the row Spacing.
    pub fn normal_spacing(&self) -> bool {
        self.line_spacing == LineSpacing::Normal
            && self.letter_spacing == TextSpacing::Normal
            && self.word_spacing == TextSpacing::Normal
    }
}
