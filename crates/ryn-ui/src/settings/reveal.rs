use super::*;

impl SettingsWindow {
    pub fn reveal_dictionaries(&self) -> bool {
        self.dictionaries_drawn.reveal_in(&self.scroll, 16.)
    }
}
