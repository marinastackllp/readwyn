use ryn_api::ReaderFont;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedEntry {
    pub id: u64,
    pub family: &'static str,
    /// A text system cannot unload a font, so a removed font only stops showing.
    pub shown: bool,
}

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

    pub fn choices(&self) -> Vec<ReaderFont> {
        ReaderFont::ALL.into_iter().chain(self.shown()).collect()
    }

    pub fn family_of(&self, font: ReaderFont) -> &'static str {
        if let ReaderFont::Added(id) = font
            && let Some(added) = self.fonts.iter().find(|f| f.id == id && f.shown)
        {
            return added.family;
        }
        font.family()
    }

    pub fn label_of(&self, font: ReaderFont) -> &'static str {
        match font {
            ReaderFont::Added(_) => self.family_of(font),
            other => other.label(),
        }
    }
}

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
