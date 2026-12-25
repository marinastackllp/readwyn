use ryn_api::FacetValue;

use super::{AUTHOR_CHOICES, AuthorChoice, EditForm, Field};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorPicked {
    Nothing,
    Save,
    Added,
}

pub trait AuthorField {
    fn author_choices(&self, library: &[FacetValue], typed: &str) -> Vec<AuthorChoice>;

    fn add_author(&mut self, name: &str);

    fn author_choice(&self) -> usize;

    fn set_author_choice(&mut self, choice: usize);

    fn author_hovered(&self, count: usize) -> usize {
        self.author_choice().min(count.saturating_sub(1))
    }

    fn reset_author_choice(&mut self) {
        self.set_author_choice(0);
    }

    fn move_author_choice(&mut self, step: isize, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        let next = self.author_choice() as isize + step;
        self.set_author_choice(next.rem_euclid(count as isize) as usize);
        true
    }

    fn pick_author(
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
        let index = index.unwrap_or(self.author_choice()).min(last);
        self.add_author(choices[index].name());
        self.reset_author_choice();
        AuthorPicked::Added
    }
}

impl AuthorField for EditForm {
    fn author_choices(&self, library: &[FacetValue], typed: &str) -> Vec<AuthorChoice> {
        ryn_api::edit_form::author_choices(library, &self.values.authors, typed, AUTHOR_CHOICES)
    }

    fn add_author(&mut self, name: &str) {
        self.add_name(&Field::Authors, name);
    }

    fn author_choice(&self) -> usize {
        self.author_choice
    }

    fn set_author_choice(&mut self, choice: usize) {
        self.author_choice = choice;
    }
}

#[cfg(test)]
#[path = "authors_tests.rs"]
mod tests;
