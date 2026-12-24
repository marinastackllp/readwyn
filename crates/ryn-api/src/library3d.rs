use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{ApiError, BookId, ReadingStatus, SeriesRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Family {
    Fiction,
    Speculative,
    YoungReaders,
    PoetryDramaComics,
    Nonfiction,
    Other,
}

impl Family {
    pub const ALL: [Family; 6] = [
        Family::Fiction,
        Family::Speculative,
        Family::YoungReaders,
        Family::PoetryDramaComics,
        Family::Nonfiction,
        Family::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Family::Fiction => ryn_text::text!("library3d-family-fiction"),
            Family::Speculative => ryn_text::text!("library3d-family-speculative"),
            Family::YoungReaders => ryn_text::text!("library3d-family-young-readers"),
            Family::PoetryDramaComics => ryn_text::text!("library3d-family-poetry-drama-comics"),
            Family::Nonfiction => ryn_text::text!("library3d-family-nonfiction"),
            Family::Other => ryn_text::text!("library3d-family-other"),
        }
    }

    pub fn genres(self) -> impl Iterator<Item = Genre> {
        Genre::ALL.into_iter().filter(move |g| g.family() == self)
    }
}

impl fmt::Display for Family {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// The log stores [`Genre::id`] (`section_chosen`): never change the ID of a genre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Genre {
    LiteraryFiction,
    HistoricalFiction,
    MysteryThriller,
    Romance,
    MythLegend,
    ScienceFiction,
    Fantasy,
    Horror,
    YoungAdult,
    Childrens,
    Poetry,
    Drama,
    Comics,
    Manga,
    BiographyMemoir,
    History,
    ScienceTechnology,
    MindHealth,
    PhilosophyReligion,
    SocietyPolitics,
    BusinessMoney,
    ArtsCulture,
    TravelPlaces,
    HomeFoodHobbies,
    ReferenceLearning,
    Other,
}

impl Genre {
    pub const ALL: [Genre; 26] = [
        Genre::LiteraryFiction,
        Genre::HistoricalFiction,
        Genre::MysteryThriller,
        Genre::Romance,
        Genre::MythLegend,
        Genre::ScienceFiction,
        Genre::Fantasy,
        Genre::Horror,
        Genre::YoungAdult,
        Genre::Childrens,
        Genre::Poetry,
        Genre::Drama,
        Genre::Comics,
        Genre::Manga,
        Genre::BiographyMemoir,
        Genre::History,
        Genre::ScienceTechnology,
        Genre::MindHealth,
        Genre::PhilosophyReligion,
        Genre::SocietyPolitics,
        Genre::BusinessMoney,
        Genre::ArtsCulture,
        Genre::TravelPlaces,
        Genre::HomeFoodHobbies,
        Genre::ReferenceLearning,
        Genre::Other,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Genre::LiteraryFiction => "literary-fiction",
            Genre::HistoricalFiction => "historical-fiction",
            Genre::MysteryThriller => "mystery-thriller",
            Genre::Romance => "romance",
            Genre::MythLegend => "myth-legend",
            Genre::ScienceFiction => "science-fiction",
            Genre::Fantasy => "fantasy",
            Genre::Horror => "horror",
            Genre::YoungAdult => "young-adult",
            Genre::Childrens => "childrens",
            Genre::Poetry => "poetry",
            Genre::Drama => "drama",
            Genre::Comics => "comics",
            Genre::Manga => "manga",
            Genre::BiographyMemoir => "biography-memoir",
            Genre::History => "history",
            Genre::ScienceTechnology => "science-technology",
            Genre::MindHealth => "mind-health",
            Genre::PhilosophyReligion => "philosophy-religion",
            Genre::SocietyPolitics => "society-politics",
            Genre::BusinessMoney => "business-money",
            Genre::ArtsCulture => "arts-culture",
            Genre::TravelPlaces => "travel-places",
            Genre::HomeFoodHobbies => "home-food-hobbies",
            Genre::ReferenceLearning => "reference-learning",
            Genre::Other => "other",
        }
    }

    pub fn from_id(id: &str) -> Option<Genre> {
        Genre::ALL.into_iter().find(|g| g.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Genre::LiteraryFiction => ryn_text::text!("library3d-genre-literary-fiction"),
            Genre::HistoricalFiction => ryn_text::text!("library3d-genre-historical-fiction"),
            Genre::MysteryThriller => ryn_text::text!("library3d-genre-mystery-thriller"),
            Genre::Romance => ryn_text::text!("library3d-genre-romance"),
            Genre::MythLegend => ryn_text::text!("library3d-genre-myth-legend"),
            Genre::ScienceFiction => ryn_text::text!("library3d-genre-science-fiction"),
            Genre::Fantasy => ryn_text::text!("library3d-genre-fantasy"),
            Genre::Horror => ryn_text::text!("library3d-genre-horror"),
            Genre::YoungAdult => ryn_text::text!("library3d-genre-young-adult"),
            Genre::Childrens => ryn_text::text!("library3d-genre-childrens"),
            Genre::Poetry => ryn_text::text!("library3d-genre-poetry"),
            Genre::Drama => ryn_text::text!("library3d-genre-drama"),
            Genre::Comics => ryn_text::text!("library3d-genre-comics"),
            Genre::Manga => ryn_text::text!("library3d-genre-manga"),
            Genre::BiographyMemoir => ryn_text::text!("library3d-genre-biography-memoir"),
            Genre::History => ryn_text::text!("library3d-genre-history"),
            Genre::ScienceTechnology => ryn_text::text!("library3d-genre-science-technology"),
            Genre::MindHealth => ryn_text::text!("library3d-genre-mind-health"),
            Genre::PhilosophyReligion => ryn_text::text!("library3d-genre-philosophy-religion"),
            Genre::SocietyPolitics => ryn_text::text!("library3d-genre-society-politics"),
            Genre::BusinessMoney => ryn_text::text!("library3d-genre-business-money"),
            Genre::ArtsCulture => ryn_text::text!("library3d-genre-arts-culture"),
            Genre::TravelPlaces => ryn_text::text!("library3d-genre-travel-places"),
            Genre::HomeFoodHobbies => ryn_text::text!("library3d-genre-home-food-hobbies"),
            Genre::ReferenceLearning => ryn_text::text!("library3d-genre-reference-learning"),
            Genre::Other => ryn_text::text!("library3d-genre-other"),
        }
    }

    pub fn family(self) -> Family {
        use Genre::*;
        match self {
            LiteraryFiction | HistoricalFiction | MysteryThriller | Romance | MythLegend => {
                Family::Fiction
            }
            ScienceFiction | Fantasy | Horror => Family::Speculative,
            YoungAdult | Childrens => Family::YoungReaders,
            Poetry | Drama | Comics | Manga => Family::PoetryDramaComics,
            BiographyMemoir | History | ScienceTechnology | MindHealth | PhilosophyReligion
            | SocietyPolitics | BusinessMoney | ArtsCulture | TravelPlaces | HomeFoodHobbies
            | ReferenceLearning => Family::Nonfiction,
            Other => Family::Other,
        }
    }

    pub fn path(self) -> String {
        match self.family() {
            Family::Other => self.label().to_owned(),
            family => ryn_text::text!(
                "library3d-genre-path",
                family = family.label(),
                genre = self.label()
            ),
        }
    }
}

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for Genre {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Not UI text: an error for developers.
        Genre::from_id(s).ok_or_else(|| ApiError::invalid(format!("unknown genre `{s}`")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSection {
    pub automatic: Genre,
    pub chosen: Option<Genre>,
}

impl Default for BookSection {
    fn default() -> Self {
        BookSection {
            automatic: Genre::Other,
            chosen: None,
        }
    }
}

impl BookSection {
    pub fn genre(&self) -> Genre {
        self.chosen.unwrap_or(self.automatic)
    }

    pub fn family(&self) -> Family {
        self.genre().family()
    }

    pub fn is_chosen(&self) -> bool {
        self.chosen.is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn to_u32(self) -> u32 {
        (u32::from(self.0) << 16) | (u32::from(self.1) << 8) | u32::from(self.2)
    }

    pub fn from_u32(value: u32) -> Rgb {
        Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library3dBook {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub surname: String,
    pub series: Option<SeriesRef>,
    pub year: Option<i32>,
    pub pages: Option<u32>,
    pub genre: Genre,
    #[serde(default)]
    pub genre_chosen: bool,
    pub has_cover: bool,
    pub cover_color: Option<Rgb>,
    #[serde(default)]
    pub readable: bool,
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub status: Option<ReadingStatus>,
    pub percent_read: Option<f32>,
    /// An ISO 639-2 code such as `eng`, or another code that the book file gave.
    #[serde(default)]
    pub language: Option<String>,
    /// The width divided by the height of the printed spine image.
    #[serde(default)]
    pub spine_ratio: Option<f32>,
}

impl Library3dBook {
    pub fn without_reading(mut self) -> Library3dBook {
        self.status = None;
        self.percent_read = None;
        self
    }
}

pub const SPINE_IMAGE_WIDTH: u32 = 64;
pub const SPINE_IMAGE_HEIGHT: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineKind {
    Printed,
    Ground,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library3dSpine {
    pub kind: SpineKind,
    pub ink: Option<Rgb>,
    pub panel: Option<Rgb>,
    pub image: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineOrigin {
    Chosen,
    BookFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineSource {
    File(std::path::PathBuf),
    Pasted(Vec<u8>),
    BookFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpinePreview {
    pub bytes: Vec<u8>,
    pub extension: String,
    pub width: u32,
    pub height: u32,
    pub origin: SpineOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpineInfo {
    pub thumb_path: std::path::PathBuf,
    pub origin: SpineOrigin,
    pub width: u32,
    pub height: u32,
}

/// In radians for one point of mouse movement.
pub const DEFAULT_LOOK_SPEED: f64 = 0.0022;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library3dSettings {
    pub look_speed: f64,
    pub controls_shown: bool,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub libraries: std::collections::BTreeMap<String, Library3dState>,
    /// True after the user agreed to the download.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub materials: bool,
}

impl Default for Library3dSettings {
    fn default() -> Self {
        Library3dSettings {
            look_speed: DEFAULT_LOOK_SPEED,
            controls_shown: false,
            libraries: Default::default(),
            materials: false,
        }
    }
}

impl Library3dSettings {
    pub fn library(&self, library: &crate::LibraryId) -> Library3dState {
        self.libraries.get(&library.0).cloned().unwrap_or_default()
    }

    pub fn set_library(&mut self, library: &crate::LibraryId, state: Library3dState) {
        self.libraries.insert(library.0.clone(), state);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library3dState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Library3dMaterials {
    pub folder: String,
    pub missing: u64,
    pub kept: u64,
    pub download: crate::DictionaryState,
    pub accepted: bool,
    #[serde(default)]
    pub stopped: bool,
}

impl Default for Library3dMaterials {
    fn default() -> Self {
        Library3dMaterials {
            folder: String::new(),
            missing: 0,
            kept: 0,
            download: crate::DictionaryState::NotDownloaded,
            accepted: false,
            stopped: false,
        }
    }
}

#[cfg(test)]
#[path = "library3d_tests.rs"]
mod tests;
