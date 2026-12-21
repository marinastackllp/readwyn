//! The scroll of the form to a part of its tab (`ui::Drawn`).

use super::*;

impl SettingsWindow {
    /// Scrolls the form by the least amount that shows the dictionaries of Look up and the
    /// padding of their row, for the screen captures of their states (`SettingsWordNet`
    /// and the others). A tab in a translation can be taller than in English: the tabs
    /// take two rows and the preview more lines. If the dictionaries already show, the form
    /// stays as it is. Returns true if the form scrolled.
    pub fn reveal_dictionaries(&self) -> bool {
        self.dictionaries_drawn.reveal_in(&self.scroll, 16.)
    }
}
