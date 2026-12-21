//! The author menu of the Authors field: its items, the item that Up and Down chose, and
//! what Return or a click on an item does.

use ryn_api::FacetValue;

use super::{AUTHOR_CHOICES, AuthorChoice, EditForm, Field};

/// What the front end does after [`EditForm::pick_author`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorPicked {
    /// Nothing changed.
    Nothing,
    /// The menu has no item and the field is empty: the sheet saves.
    Save,
    /// The form has the name of the item: the field goes empty.
    Added,
}

impl EditForm {
    /// The items of the author menu for `typed`, the text of the field. `library` holds
    /// the authors of the library.
    pub fn author_choices(&self, library: &[FacetValue], typed: &str) -> Vec<AuthorChoice> {
        ryn_api::edit_form::author_choices(library, &self.values.authors, typed, AUTHOR_CHOICES)
    }

    /// The item of a menu of `count` items that shows as chosen.
    pub fn author_hovered(&self, count: usize) -> usize {
        self.author_choice.min(count.saturating_sub(1))
    }

    /// The text of the field changed: the first item is chosen.
    pub fn reset_author_choice(&mut self) {
        self.author_choice = 0;
    }

    /// Moves the chosen item by `step` in a menu of `count` items. The first item follows
    /// the last. Returns false if the menu has no item: nothing changes.
    pub fn move_author_choice(&mut self, step: isize, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        let next = self.author_choice as isize + step;
        self.author_choice = next.rem_euclid(count as isize) as usize;
        true
    }

    /// Adds the author of item `index`, else of the chosen item, of the menu for `typed`.
    /// An index past the last item picks the last item.
    pub fn pick_author(
        &mut self,
        library: &[FacetValue],
        typed: &str,
        index: Option<usize>,
    ) -> AuthorPicked {
        let choices = self.author_choices(library, typed);
        let Some(last) = choices.len().checked_sub(1) else {
            return if typed.trim().is_empty() {
                AuthorPicked::Save
            } else {
                AuthorPicked::Nothing
            };
        };
        let index = index.unwrap_or(self.author_choice).min(last);
        self.add_name(&Field::Authors, choices[index].name());
        self.author_choice = 0;
        AuthorPicked::Added
    }
}

#[cfg(test)]
#[path = "authors_tests.rs"]
mod tests;
