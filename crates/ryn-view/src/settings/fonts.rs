//! The list of the fonts that the reader added (`docs/reading/reader.md`, "Added fonts"), as the
//! Font menus offer them. The front end keeps the faces of each font for its text system;
//! this list holds only the id, the family, and whether the font shows.

use ryn_api::ReaderFont;

/// One font that the reader added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedEntry {
    pub id: u64,
    /// The family name. It lives as long as the process, as a family of the app does.
    pub family: &'static str,
    /// False after the reader removed the font: a text system cannot unload a font, so a
    /// removed font only stops showing.
    pub shown: bool,
}

/// The fonts that the reader added, in the order of the Font menus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddedFonts {
    fonts: Vec<AddedEntry>,
}

impl AddedFonts {
    pub const fn new() -> AddedFonts {
        AddedFonts { fonts: Vec::new() }
    }

    pub fn entries(&self) -> &[AddedEntry] {
        &self.fonts
    }

    /// Shows the font `id` again. A font that the list does not have joins it, with the
    /// family that `family` gives. Call [`AddedFonts::sort`] after the last font.
    pub fn show(&mut self, id: u64, family: impl FnOnce() -> &'static str) {
        match self.fonts.iter_mut().find(|f| f.id == id) {
            Some(font) => font.shown = true,
            None => self.fonts.push(AddedEntry {
                id,
                family: family(),
                shown: true,
            }),
        }
    }

    /// Puts the fonts in the order of their family, without regard to case.
    pub fn sort(&mut self) {
        self.fonts.sort_by_key(|f| f.family.to_lowercase());
    }

    pub fn hide(&mut self, id: u64) {
        if let Some(font) = self.fonts.iter_mut().find(|f| f.id == id) {
            font.shown = false;
        }
    }

    pub fn shown(&self) -> Vec<ReaderFont> {
        self.fonts
            .iter()
            .filter(|f| f.shown)
            .map(|f| ReaderFont::Added(f.id))
            .collect()
    }

    /// The choices of a Font menu: the fonts of the app, then the added fonts that show.
    pub fn choices(&self) -> Vec<ReaderFont> {
        ReaderFont::ALL.into_iter().chain(self.shown()).collect()
    }

    /// The family of the page in `font`. An added font that is gone gives the default
    /// family.
    pub fn family_of(&self, font: ReaderFont) -> &'static str {
        if let ReaderFont::Added(id) = font
            && let Some(added) = self.fonts.iter().find(|f| f.id == id && f.shown)
        {
            return added.family;
        }
        font.family()
    }

    /// The name of `font` in a Font menu. An added font has the name of its family.
    pub fn label_of(&self, font: ReaderFont) -> &'static str {
        match font {
            ReaderFont::Added(_) => self.family_of(font),
            other => other.label(),
        }
    }
}

/// True if the computer has `font`: an added font always, and a font of the app if
/// `families` (the families that the text system knows, with the fonts of the app) names
/// its family, without regard to case. The tile of a font that the computer lacks says
/// "Not on this computer" (`docs/reading/reader.md`, "Fonts").
pub fn on_this_computer(font: ReaderFont, families: &[String]) -> bool {
    match font {
        ReaderFont::Added(_) => true,
        other => families
            .iter()
            .any(|family| family.eq_ignore_ascii_case(other.family())),
    }
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
