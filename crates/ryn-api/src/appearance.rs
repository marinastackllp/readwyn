//! The appearance of the app: the colour scheme, the accent, and the options of the
//! library.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scheme {
    #[default]
    Light,
    Dark,
    /// Light or dark as the system is, also when the system changes while the app runs.
    System,
}

impl Scheme {
    pub const ALL: [Scheme; 3] = [Scheme::Light, Scheme::Dark, Scheme::System];

    pub fn label(self) -> &'static str {
        match self {
            Scheme::Light => ryn_text::text!("appearance-light"),
            Scheme::Dark => ryn_text::text!("appearance-dark"),
            // Linux: "Match the system" (`docs/platforms/linux.md`, "Words").
            Scheme::System => ryn_text::text!("appearance-system"),
        }
    }
}

/// The accent colour of the app. It colours the primary button, the current place,
/// progress, and the app icon in the Dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Accent {
    #[default]
    Cobalt,
    Mint,
    Ember,
    Lime,
    Magenta,
}

impl Accent {
    pub const ALL: [Accent; 5] = [
        Accent::Cobalt,
        Accent::Mint,
        Accent::Ember,
        Accent::Lime,
        Accent::Magenta,
    ];

    /// The id in the settings file and in the names of the icon files.
    pub fn id(self) -> &'static str {
        match self {
            Accent::Cobalt => "cobalt",
            Accent::Mint => "mint",
            Accent::Ember => "ember",
            Accent::Lime => "lime",
            Accent::Magenta => "magenta",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Accent::Cobalt => ryn_text::text!("appearance-cobalt"),
            Accent::Mint => ryn_text::text!("appearance-mint"),
            Accent::Ember => ryn_text::text!("appearance-ember"),
            Accent::Lime => ryn_text::text!("appearance-lime"),
            Accent::Magenta => ryn_text::text!("appearance-magenta"),
        }
    }
}

/// The appearance of the app on this Mac: the colour scheme, the accent, and the
/// options of the library, for example "Show covers larger" (`larger_covers`) and "Group
/// series" (`group_series`, `docs/library/view.md`, "Group series"). `settings.json` holds
/// them under `appearance`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub scheme: Scheme,
    pub accent: Accent,
    /// A progress bar under the cover of each book in progress: "Show progress under covers"
    /// turns the strip of the grid on and off. The list has no strip.
    pub progress_under_covers: bool,
    /// The number of books and highlights after the places of the sidebar.
    pub counts_in_sidebar: bool,
    /// Fewer books in a row, and larger covers.
    pub larger_covers: bool,
    /// One tile for each series ("Group series" of the Sort menu). It is an option of the
    /// library on this Mac, in `settings.json` beside `larger_covers`, so it survives a
    /// restart. The sort and the grid or list choice do not.
    pub group_series: bool,
    /// The accessibility choices.
    pub accessibility: Accessibility,
    /// The user muted the music of year in review (`docs/reading/stats.md`, "The story
    /// plays").
    pub story_muted: bool,
    /// The last shape of the image of a review: Wide, else Portrait (`docs/features.md`,
    /// "Share a review").
    pub review_image_wide: bool,
}

impl Default for Appearance {
    fn default() -> Appearance {
        Appearance {
            scheme: Scheme::Light,
            accent: Accent::Cobalt,
            progress_under_covers: true,
            counts_in_sidebar: true,
            larger_covers: false,
            group_series: false,
            accessibility: Accessibility::default(),
            story_muted: false,
            review_image_wide: false,
        }
    }
}

impl Appearance {
    /// These values, with each value that differs between `shown` and `chosen` as `chosen`
    /// has it: the change of a user who saw `shown`, over the values that are stored.
    pub fn with_changes(self, shown: Appearance, chosen: Appearance) -> Appearance {
        // Each field is named, so that a new field does not compile without its line.
        Appearance {
            scheme: changed(self.scheme, shown.scheme, chosen.scheme),
            accent: changed(self.accent, shown.accent, chosen.accent),
            progress_under_covers: changed(
                self.progress_under_covers,
                shown.progress_under_covers,
                chosen.progress_under_covers,
            ),
            counts_in_sidebar: changed(
                self.counts_in_sidebar,
                shown.counts_in_sidebar,
                chosen.counts_in_sidebar,
            ),
            larger_covers: changed(
                self.larger_covers,
                shown.larger_covers,
                chosen.larger_covers,
            ),
            group_series: changed(self.group_series, shown.group_series, chosen.group_series),
            accessibility: self
                .accessibility
                .with_changes(shown.accessibility, chosen.accessibility),
            story_muted: changed(self.story_muted, shown.story_muted, chosen.story_muted),
            review_image_wide: changed(
                self.review_image_wide,
                shown.review_image_wide,
                chosen.review_image_wide,
            ),
        }
    }
}

/// `chosen` if the user changed it from `shown`, else `stored`.
fn changed<T: PartialEq>(stored: T, shown: T, chosen: T) -> T {
    if chosen == shown { stored } else { chosen }
}

/// The sizes of Larger text (`docs/ui/accessibility.md`, "Larger text"): the whole UI and
/// the default text size of the reader grow by the zoom of the size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum LargerText {
    #[default]
    Off,
    Percent125,
    Percent150,
    Percent175,
    Percent200,
}

impl LargerText {
    pub const ALL: [LargerText; 5] = [
        LargerText::Off,
        LargerText::Percent125,
        LargerText::Percent150,
        LargerText::Percent175,
        LargerText::Percent200,
    ];

    /// The size in percent: 100 for Off.
    pub fn percent(self) -> u16 {
        match self {
            LargerText::Off => 100,
            LargerText::Percent125 => 125,
            LargerText::Percent150 => 150,
            LargerText::Percent175 => 175,
            LargerText::Percent200 => 200,
        }
    }

    /// The zoom of each window.
    pub fn zoom(self) -> f32 {
        f32::from(self.percent()) / 100.0
    }

    /// The size of `percent`, or the nearest size if no size has that percent.
    pub fn of_percent(percent: u16) -> LargerText {
        Self::ALL
            .into_iter()
            .min_by_key(|s| s.percent().abs_diff(percent))
            .unwrap_or_default()
    }

    pub fn is_on(self) -> bool {
        self != LargerText::Off
    }

    /// One size larger; the largest size stays.
    pub fn larger(self) -> LargerText {
        let at = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(at + 1).min(Self::ALL.len() - 1)]
    }

    /// One size smaller; Off stays.
    pub fn smaller(self) -> LargerText {
        let at = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[at.saturating_sub(1)]
    }
}

/// The accessibility choices of this computer (`docs/ui/accessibility.md`). A choice of
/// `None` follows the matching setting of the system. The settings file holds them in
/// the form of [`StoredAccessibility`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "StoredAccessibility", into = "StoredAccessibility")]
pub struct Accessibility {
    /// Bigger text in the whole app, and a bigger default text size in the reader: `Off` or
    /// a size with its zoom (`LargerText::zoom`). The settings file holds the size in percent
    /// (`StoredAccessibility::larger_text_size`).
    pub larger_text: LargerText,
    /// Stronger edges and lines, and the high-contrast page in the reader.
    pub stronger_contrast: Option<bool>,
    /// No page curl, no slides, and fades in the 3D library.
    pub less_motion: Option<bool>,
    /// The reading status and the errors show a shape or a word, not only a colour.
    pub shapes: Option<bool>,
    /// A sound marks the edge of a shelf, the end of a run, and a door in the 3D library.
    pub sound_cues: bool,
    /// The user went through the first-run sheet and the introduction: true after the first
    /// run ends (the last button, "Skip", or Escape on a slide), so the first run shows once.
    pub introduced: bool,
}

/// [`Accessibility`] as the settings file holds it. `larger_text_size` is the size of
/// Larger text in percent; a file without it has Larger text off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredAccessibility {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub larger_text_size: Option<u16>,
    pub stronger_contrast: Option<bool>,
    pub less_motion: Option<bool>,
    pub shapes: Option<bool>,
    pub sound_cues: bool,
    pub introduced: bool,
}

impl From<StoredAccessibility> for Accessibility {
    fn from(s: StoredAccessibility) -> Accessibility {
        Accessibility {
            larger_text: s
                .larger_text_size
                .map_or(LargerText::Off, LargerText::of_percent),
            stronger_contrast: s.stronger_contrast,
            less_motion: s.less_motion,
            shapes: s.shapes,
            sound_cues: s.sound_cues,
            introduced: s.introduced,
        }
    }
}

impl From<Accessibility> for StoredAccessibility {
    fn from(a: Accessibility) -> StoredAccessibility {
        StoredAccessibility {
            larger_text_size: a.larger_text.is_on().then(|| a.larger_text.percent()),
            stronger_contrast: a.stronger_contrast,
            less_motion: a.less_motion,
            shapes: a.shapes,
            sound_cues: a.sound_cues,
            introduced: a.introduced,
        }
    }
}

/// The settings of the system that the accessibility choices start from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemAccessibility {
    pub increase_contrast: bool,
    pub reduce_motion: bool,
    pub differentiate_without_colour: bool,
}

impl Accessibility {
    /// [`Appearance::with_changes`] for the accessibility choices.
    fn with_changes(self, shown: Accessibility, chosen: Accessibility) -> Accessibility {
        Accessibility {
            larger_text: changed(self.larger_text, shown.larger_text, chosen.larger_text),
            stronger_contrast: changed(
                self.stronger_contrast,
                shown.stronger_contrast,
                chosen.stronger_contrast,
            ),
            less_motion: changed(self.less_motion, shown.less_motion, chosen.less_motion),
            shapes: changed(self.shapes, shown.shapes, chosen.shapes),
            sound_cues: changed(self.sound_cues, shown.sound_cues, chosen.sound_cues),
            introduced: changed(self.introduced, shown.introduced, chosen.introduced),
        }
    }

    pub fn stronger_contrast(&self, system: SystemAccessibility) -> bool {
        self.stronger_contrast.unwrap_or(system.increase_contrast)
    }

    pub fn less_motion(&self, system: SystemAccessibility) -> bool {
        self.less_motion.unwrap_or(system.reduce_motion)
    }

    pub fn shapes(&self, system: SystemAccessibility) -> bool {
        self.shapes.unwrap_or(system.differentiate_without_colour)
    }
}
