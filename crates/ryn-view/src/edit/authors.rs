use ryn_api::FacetValue;

use super::{AUTHOR_CHOICES, AuthorChoice, EditForm, Field};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorPicked {
    Nothing,
    Save,
    Added,
}

impl EditForm {
    pub fn author_choices(&self, library: &[FacetValue], typed: &str) -> Vec<AuthorChoice> {
        ryn_api::edit_form::author_choices(library, &self.values.authors, typed, AUTHOR_CHOICES)
    }

    pub fn author_hovered(&self, count: usize) -> usize {
        self.author_choice.min(count.saturating_sub(1))
    }

    pub fn reset_author_choice(&mut self) {
        self.author_choice = 0;
    }

    pub fn move_author_choice(&mut self, step: isize, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        let next = self.author_choice as isize + step;
        self.author_choice = next.rem_euclid(count as isize) as usize;
        true
    }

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
