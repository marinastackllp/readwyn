//! The 3D library: the genres of its sections, the section of a book, and the data of
//! each book that the scene draws (`docs/library/3d.md`).
//!
//! `ryn-library3d` holds the rules that choose the primary genre of a book. This module
//! holds only the types that the backend and the UI share.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{ApiError, BookId, ReadingStatus, SeriesRef};

/// A genre family: a group of genres. The families stand in this order in the 3D
/// library. Other comes after the five families.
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

    /// The genres of the family, in shelf order.
    pub fn genres(self) -> impl Iterator<Item = Genre> {
        Genre::ALL.into_iter().filter(move |g| g.family() == self)
    }
}

impl fmt::Display for Family {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// A genre of the 3D library. Each book stands in the section of one genre, its
/// primary genre. [`Genre::ALL`] gives the shelf order.
///
/// The ID of a genre ([`Genre::id`]) is stored in the log (`section_chosen`). Never change
/// the ID of a genre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Genre {
    LiteraryFiction,
    HistoricalFiction,
    MysteryThriller,
    Romance,
    /// Retellings of myths and legends, fiction and nonfiction. Example: the books of
    /// Stephen Fry and Madeline Miller.
    MythLegend,
    ScienceFiction,
    Fantasy,
    Horror,
    YoungAdult,
    Childrens,
    Poetry,
    Drama,
    /// All comics and graphic novels that are not [`Genre::Manga`].
    Comics,
    /// Japanese manga, Korean manhwa, and Chinese manhua.
    Manga,
    /// Also letters and diaries.
    BiographyMemoir,
    History,
    ScienceTechnology,
    /// Psychology, self-help, and health.
    MindHealth,
    PhilosophyReligion,
    /// Also economics and true crime.
    SocietyPolitics,
    BusinessMoney,
    /// Also music, film, and essays.
    ArtsCulture,
    TravelPlaces,
    HomeFoodHobbies,
    ReferenceLearning,
    /// A book whose genres and tags map to no genre of the list.
    Other,
}

impl Genre {
    /// Every genre in shelf order: the families in order, and inside each family its
    /// genres in order. Other comes last.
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

    /// The stored form of the genre, for example `science-fiction`.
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

    /// The family and the genre, as the Details tab shows them: "Speculative › Science
    /// fiction". Other has no family of its own: "Other".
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

/// The section of a book in the 3D library: the genre that the rules give, and the
/// genre that the owner chose in Edit details ("Section in the 3D library").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSection {
    /// The genre of the rules of `docs/library/3d.md`, "Genres", without the owner's
    /// choice.
    pub automatic: Genre,
    /// The genre that the owner chose. `None` means automatic.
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
    /// The primary genre: the chosen one, else the automatic one.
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
    /// The colour as one number: `0xRRGGBB`.
    pub fn to_u32(self) -> u32 {
        (u32::from(self.0) << 16) | (u32::from(self.1) << 8) | u32::from(self.2)
    }

    /// The colour of a number `0xRRGGBB`. The bits above 24 are ignored.
    pub fn from_u32(value: u32) -> Rgb {
        Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
    }
}

/// One book as the 3D library draws it. [`crate::calls::Library3dCalls::library_3d_books`]
/// gives every book of a library in one call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library3dBook {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The surname of the first author: the order of the books and the spine use it.
    /// Empty if the book has no author. The library stores a book without an author with the
    /// author "Unknown" (`ryn_store::is_unknown_author`), and a first author "Unknown" is no
    /// author: the book stands after the authors of its genre, by title
    /// (`ryn_library3d::order::shelf_order`).
    pub surname: String,
    pub series: Option<SeriesRef>,
    /// The year of the publication date, if the book has one.
    pub year: Option<i32>,
    /// The stored page count, else the estimate from the word count, else `None`.
    pub pages: Option<u32>,
    /// The primary genre: the owner's choice, else the genre of the rules.
    pub genre: Genre,
    #[serde(default)]
    pub genre_chosen: bool,
    pub has_cover: bool,
    /// The spine colour, sampled from the cover. `None` for a book without a cover, or
    /// with a cover that does not decode: the scene then picks a colour from the palette
    /// of the genre.
    pub cover_color: Option<Rgb>,
    /// The book has an EPUB that the reader opens ("Read"); else the book screen offers
    /// "Open".
    #[serde(default)]
    pub readable: bool,
    /// The reading status. `None` for a book without a status, for every book at the
    /// Guest level, and for a status of a newer server (`crate::newer`).
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub status: Option<ReadingStatus>,
    /// The reading progress, 0 to 100. `None` at the Guest level.
    pub percent_read: Option<f32>,
    /// The first language of the book as stored (an ISO 639-2 code such as `eng`, or
    /// another code that the book file gave). The spine title takes its direction from
    /// it (`docs/library/3d.md`, "Real covers and spines").
    #[serde(default)]
    pub language: Option<String>,
    /// The width divided by the height of the printed spine image of the book (a spine
    /// that the user chose, else the spine of the book file). `None` if the book has no
    /// printed spine image. The layout makes the thickness of such a book from it.
    #[serde(default)]
    pub spine_ratio: Option<f32>,
}

impl Library3dBook {
    /// The book without its reading values, as a Guest Mac gets it.
    pub fn without_reading(mut self) -> Library3dBook {
        self.status = None;
        self.percent_read = None;
        self
    }
}

/// The width of a spine image of [`crate::calls::Library3dCalls::library_3d_spines`], in pixels.
pub const SPINE_IMAGE_WIDTH: u32 = 64;
/// The height of a spine image of [`crate::calls::Library3dCalls::library_3d_spines`], in
/// pixels. Row 0 is the head of the spine.
pub const SPINE_IMAGE_HEIGHT: u32 = 512;

/// The kind of a spine image (`docs/library/3d.md`, "Real covers and spines").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineKind {
    /// A picture of a real spine, with its own title and author: a spine that the user
    /// chose, or the spine image of the book file. The image is the whole look of the
    /// spine; the renderer draws no title, no bands, and no print over it.
    Printed,
    /// The ground of the spine, made from the cover, without text. The renderer draws the
    /// typeset title over it in [`Library3dSpine::ink`].
    Ground,
}

/// The spine image of one book for the 3D library
/// ([`crate::calls::Library3dCalls::library_3d_spines`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library3dSpine {
    pub kind: SpineKind,
    /// The colour of the title over a ground. A printed image has none.
    pub ink: Option<Rgb>,
    /// The colour of the panel behind the title over a busy ground, as many printed spines
    /// have. `None`: no panel.
    pub panel: Option<Rgb>,
    /// The encoded image, [`SPINE_IMAGE_WIDTH`] × [`SPINE_IMAGE_HEIGHT`] pixels, the head
    /// at the top: a PNG for a ground, a JPEG for a printed image.
    pub image: Vec<u8>,
}

/// Where the spine image of a book comes from. The record `spine_set` keeps it
/// (`docs/storage.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineOrigin {
    /// The user chose the image: an image file or a pasted image.
    Chosen,
    BookFile,
}

/// Where a new spine image comes from (Edit details, "Change spine").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpineSource {
    File(std::path::PathBuf),
    Pasted(Vec<u8>),
    BookFile,
}

/// A spine image for the preview of Edit details ([`crate::calls::DetailCalls::spine_image`]). It
/// stores nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpinePreview {
    /// The bytes of a JPEG or PNG file.
    pub bytes: Vec<u8>,
    /// `jpg` or `png`.
    pub extension: String,
    pub width: u32,
    pub height: u32,
    pub origin: SpineOrigin,
}

/// The current spine image of a book, for Edit details ([`crate::BookDetail::spine`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpineInfo {
    /// The file of the image to show in the preview.
    pub thumb_path: std::path::PathBuf,
    pub origin: SpineOrigin,
    pub width: u32,
    pub height: u32,
}

/// The default of Settings › 3D library › "Look speed": the turn of the view for one point
/// of mouse movement, in radians.
pub const DEFAULT_LOOK_SPEED: f64 = 0.0022;

/// The settings and the state of the 3D library on this Mac (`settings.json`,
/// `library_3d`). They belong to this Mac, also for the libraries of another Mac, not to
/// the library. The place of the user in the 3D library is not stored: it lasts for the
/// session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library3dSettings {
    /// "Look speed": the turn of the view for one point of mouse movement, in radians.
    pub look_speed: f64,
    /// True after the user closed the card of the controls with "Got it". The card then
    /// shows only after "?".
    pub controls_shown: bool,
    /// The state of each library, by library ID.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub libraries: std::collections::BTreeMap<String, Library3dState>,
    /// True after the user said yes to the download of the materials (`docs/library/3d.md`,
    /// "Assets"): a library that needs more files then downloads them without a question.
    /// "Remove…" sets it back to false.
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
    /// The state of `library`, or the state of a library that the user never entered.
    pub fn library(&self, library: &crate::LibraryId) -> Library3dState {
        self.libraries.get(&library.0).cloned().unwrap_or_default()
    }

    pub fn set_library(&mut self, library: &crate::LibraryId, state: Library3dState) {
        self.libraries.insert(library.0.clone(), state);
    }
}

/// The state of the 3D library of one library. The tiers are stored by their ID
/// (`ryn_library3d::Tier::id`: `nook`, `home`, `gallery`, `hall`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Library3dState {
    /// The tier that the user chose in Settings › Libraries. `None`: Automatic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
    /// The automatic tier at the last visit. The move down to a smaller tier needs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic: Option<String>,
    /// The tier that the 3D library showed at the last visit. The card of a change of tier
    /// needs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
}

/// The materials of the 3D library on this computer (`docs/library/3d.md`, "Assets"): the
/// textures and the models that the scenes use, downloaded for the tiers of the libraries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Library3dMaterials {
    /// The folder of the downloaded files: the root of the assets of the scene.
    pub folder: String,
    /// The bytes of the files of the asked tier that this computer does not have yet. 0: the
    /// scene of the tier has every file.
    pub missing: u64,
    /// The bytes of the downloaded files on this computer.
    pub kept: u64,
    /// The download: `NotDownloaded` while none goes on, else its progress or its failure.
    pub download: crate::DictionaryState,
    /// [`Library3dSettings::materials`].
    pub accepted: bool,
}

impl Default for Library3dMaterials {
    fn default() -> Self {
        Library3dMaterials {
            folder: String::new(),
            missing: 0,
            kept: 0,
            download: crate::DictionaryState::NotDownloaded,
            accepted: false,
        }
    }
}

#[cfg(test)]
#[path = "library3d_tests.rs"]
mod tests;
