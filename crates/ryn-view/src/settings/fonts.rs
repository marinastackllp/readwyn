use ryn_api::ReaderFont;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedEntry {
    pub id: u64,
    pub family: &'static str,
    /// A text system cannot unload a font, so a removed font only stops showing.
    pub shown: bool,
    /// The font of the system that the computer lacks and that this font stands for.
    pub fills: Option<ReaderFont>,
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

    pub fn show(
        &mut self,
        id: u64,
        fills: Option<ReaderFont>,
        family: impl FnOnce() -> &'static str,
    ) {
        match self.fonts.iter_mut().find(|f| f.id == id) {
            Some(font) => font.shown = true,
            None => self.fonts.push(AddedEntry {
                id,
                family: family(),
                shown: true,
                fills,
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

    fn filler(&self, font: ReaderFont) -> Option<&AddedEntry> {
        self.fonts
            .iter()
            .filter(|f| f.shown && f.fills == Some(font))
            .max_by_key(|f| f.family.eq_ignore_ascii_case(font.family()))
    }

    pub fn place_of(&self, font: ReaderFont) -> ReaderFont {
        ReaderFont::ALL
            .into_iter()
            .find(|of_system| {
                self.filler(*of_system).map(|f| ReaderFont::Added(f.id)) == Some(font)
            })
            .unwrap_or(font)
    }

    pub fn added_id(&self, font: ReaderFont) -> Option<u64> {
        match font {
            ReaderFont::Added(id) => Some(id),
            other => self.filler(other).map(|f| f.id),
        }
    }

    pub fn shown(&self) -> Vec<ReaderFont> {
        self.fonts
            .iter()
            .filter(|f| f.shown)
            .map(|f| self.place_of(ReaderFont::Added(f.id)))
            .filter(|font| matches!(font, ReaderFont::Added(_)))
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
        self.filler(font).map_or(font.family(), |f| f.family)
    }

    pub fn label_of(&self, font: ReaderFont) -> &'static str {
        match font {
            ReaderFont::Added(_) => self.family_of(font),
            other => other.label(),
        }
    }
}

pub fn has_family(families: &[String], family: &str) -> bool {
    families.iter().any(|f| f.eq_ignore_ascii_case(family))
}

/// `families` are the families of the computer without the added fonts.
pub fn filled_by(family: &str, families: &[String]) -> Option<ReaderFont> {
    ReaderFont::ALL.into_iter().find(|font| {
        font.of_the_system()
            && [font.family(), font.label()]
                .iter()
                .any(|name| name.eq_ignore_ascii_case(family))
            && !has_family(families, font.family())
    })
}

pub fn on_this_computer(font: ReaderFont, families: &[String]) -> bool {
    match font {
        ReaderFont::Added(_) => true,
        other => has_family(families, other.family()),
    }
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
