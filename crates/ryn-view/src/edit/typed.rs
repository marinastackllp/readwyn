//! The changes of the open sheet on the disk of this computer. The system can end the app without
//! an answer to "Discard changes?", and the next start then shows the changes in the sheet again.

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    Backend, LibraryId, NamesChange, SheetOf, TypedChanges, TypedDetails, TypedOfMany, TypedOfOne,
    TypedSpine,
};

use super::{EditForm, Field, NewSpine, fields_of};
use crate::many::{ManyField, ManyForm, ManyText, Mode, Names};

type Write = (SheetOf, Option<TypedDetails>);

/// The writes that the disk did not take yet.
#[derive(Debug, Clone, Default)]
pub struct TypedWrites {
    open: Arc<Mutex<Vec<Write>>>,
    /// Held while a store runs: an older write never comes after a newer one.
    turn: Arc<Mutex<()>>,
}

impl TypedWrites {
    fn push(&self, sheet: SheetOf, typed: Option<TypedDetails>) {
        let mut open = self.open.lock();
        open.retain(|(older, _)| !older.has_same_books(&sheet));
        open.push((sheet, typed));
    }

    /// A write that fails stays for the next store.
    pub fn store(&self, backend: &dyn Backend) {
        let _turn = self.turn.lock();
        let writes = self.open.lock().clone();
        for write in writes {
            match backend.keep_typed_details(&write.0, write.1.as_ref()) {
                Ok(()) => self.open.lock().retain(|open| *open != write),
                Err(error) => {
                    log::warn!("the typed details are not on the disk: {}", error.message)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Opens {
    FromAnyLibrary,
    InItsLibrary,
    /// The user can still open the sheet, and it then gets the changes.
    OnlyByHand,
}

#[derive(Debug, Clone)]
struct Waiting {
    typed: TypedDetails,
    opens: Opens,
}

#[derive(Debug, Default)]
pub struct KeptDetails {
    /// The changes of the last run that no sheet has shown yet.
    waiting: Vec<Waiting>,
    /// What the disk has of the open sheet, or gets with the open writes.
    kept: Option<TypedDetails>,
    writes: TypedWrites,
    has_new_writes: bool,
}

impl KeptDetails {
    pub fn came(&mut self, of_last_run: Vec<TypedDetails>) {
        let of_last_run = of_last_run.into_iter().map(|typed| Waiting {
            typed,
            opens: Opens::FromAnyLibrary,
        });
        self.waiting.extend(of_last_run);
    }

    /// The disk has changes of the open sheet, so it must follow each later change.
    pub fn follows(&self) -> bool {
        self.kept.is_some()
    }

    pub fn keep(&mut self, typed: Option<TypedDetails>) {
        if self.kept == typed {
            return;
        }
        if let Some(older) = self.kept.take()
            && typed
                .as_ref()
                .is_none_or(|typed| !typed.sheet.has_same_books(&older.sheet))
        {
            self.writes.push(older.sheet, None);
        }
        if let Some(typed) = &typed {
            self.writes.push(typed.sheet.clone(), Some(typed.clone()));
        }
        self.kept = typed;
        self.has_new_writes = true;
    }

    pub fn take_new_writes(&mut self) -> Option<TypedWrites> {
        std::mem::take(&mut self.has_new_writes).then(|| self.writes.clone())
    }

    /// Also the writes that failed or still run.
    pub fn open_writes(&mut self) -> Option<TypedWrites> {
        self.has_new_writes = false;
        let has_writes = !self.writes.open.lock().is_empty();
        has_writes.then(|| self.writes.clone())
    }

    /// The sheet closes without an act of the user, for example because its library is away.
    pub fn sheet_went(&mut self) {
        let opens = Opens::FromAnyLibrary;
        let typed = self.kept.take();
        self.waiting
            .extend(typed.map(|typed| Waiting { typed, opens }));
    }

    /// The newest changes whose sheet can open while the library `current` shows.
    pub fn next(
        &self,
        current: &LibraryId,
        is_listed: impl Fn(&LibraryId) -> bool,
    ) -> Option<&TypedDetails> {
        let can_open = |one: &&Waiting| match one.opens {
            Opens::FromAnyLibrary => is_listed(&one.typed.sheet.library),
            Opens::InItsLibrary => one.typed.sheet.library == *current,
            Opens::OnlyByHand => false,
        };
        self.waiting
            .iter()
            .rev()
            .find(can_open)
            .map(|one| &one.typed)
    }

    pub fn set_opens(&mut self, sheet: &SheetOf, opens: Opens) {
        let of_sheet = |one: &&mut Waiting| one.typed.sheet.has_same_books(sheet);
        for one in self.waiting.iter_mut().filter(of_sheet) {
            one.opens = opens;
        }
    }

    fn take(&mut self, sheet: &SheetOf) -> Option<TypedDetails> {
        let of_sheet = |one: &Waiting| one.typed.sheet.has_same_books(sheet);
        let typed = self.waiting.iter().position(of_sheet)?;
        let typed = self.waiting.remove(typed).typed;
        self.keep(Some(typed.clone()));
        Some(typed)
    }

    pub fn show_in(&mut self, form: &mut EditForm) {
        if let Some(typed) = self.take(&form.sheet())
            && let TypedChanges::One(typed) = typed.changes
        {
            form.show_typed(*typed);
        }
    }

    /// `sheet` can have more books than the form: a book can be gone by now.
    pub fn show_in_many(&mut self, sheet: &SheetOf, form: &mut ManyForm) {
        if let Some(typed) = self.take(sheet)
            && let TypedChanges::Many(typed) = typed.changes
        {
            form.show_typed(*typed);
        }
    }
}

impl EditForm {
    fn sheet(&self) -> SheetOf {
        SheetOf {
            library: self.library.clone(),
            books: vec![self.book],
        }
    }

    pub fn typed(&self) -> Option<TypedDetails> {
        let spine = |spine: &NewSpine| TypedSpine {
            source: spine.source.clone(),
            preview: spine.preview.clone(),
        };
        (self.changes() > 0).then(|| TypedDetails {
            sheet: self.sheet(),
            changes: TypedChanges::One(Box::new(TypedOfOne {
                stored: self.stored.clone(),
                values: self.values.clone(),
                cover: self.cover.clone(),
                cover_from: self.cover_from.clone(),
                spine: (self.spine.as_ref()).map(|new| new.as_ref().map(spine)),
            })),
        })
    }

    /// Another computer can have stored new values since `typed.stored`. A save merges the names
    /// with them, and it replaces each other changed field: there, "Was" must show the new value.
    fn show_typed(&mut self, typed: TypedOfOne) {
        let is_typed = |field: &Field| typed.values.differs(&typed.stored, field);
        for field in fields_of(&typed.stored, &typed.values) {
            let takes = match field {
                Field::Series | Field::Number => false,
                Field::Authors | Field::Genres | Field::Tags => {
                    let takes = is_typed(&field) && typed.values.differs(&self.stored, &field);
                    if takes {
                        self.stored.take_field(&typed.stored, &field);
                    }
                    takes
                }
                _ => is_typed(&field),
            };
            if takes {
                self.values.take_field(&typed.values, &field);
            }
        }
        self.show_typed_series(&typed);
        if let Some(cover) = typed.cover {
            self.set_cover(cover, typed.cover_from);
        }
        if let Some(spine) = typed.spine {
            self.set_spine(
                spine.map(|TypedSpine { source, preview }| NewSpine { source, preview }),
            );
        }
    }

    /// A number belongs to the name of its series: a typed name of a series never gets the number
    /// that another computer stored for a different series.
    fn show_typed_series(&mut self, typed: &TypedOfOne) {
        let (old, new) = (&typed.stored, &typed.values);
        let has_name = new.differs(old, &Field::Series);
        let has_number = new.differs(old, &Field::Number);
        if !has_name && !has_number {
            return;
        }
        let is_same_series = self.stored.series == old.series || new.series.trim().is_empty();
        if has_number || !is_same_series {
            self.values.take_field(new, &Field::Number);
        }
        if has_name || self.stored.series.is_empty() {
            self.values.take_field(new, &Field::Series);
        }
    }
}

impl ManyForm {
    pub fn sheet(&self) -> SheetOf {
        SheetOf {
            library: self.library.clone(),
            books: self.books.clone(),
        }
    }

    pub fn typed(&self) -> Option<TypedDetails> {
        let text = |text: ManyText| {
            let is_changed = self.changed(text.field());
            is_changed.then(|| self.text(text).to_owned())
        };
        (self.changes() > 0).then(|| TypedDetails {
            sheet: self.sheet(),
            changes: TypedChanges::Many(Box::new(TypedOfMany {
                order: self.order.clone(),
                authors: self.names_change(ManyField::Authors),
                genres: self.names_change(ManyField::Genres),
                tags: self.names_change(ManyField::Tags),
                series: text(ManyText::Series),
                number_from: text(ManyText::From),
                publisher: text(ManyText::Publisher),
                published: text(ManyText::Published),
                language: self.language.clone(),
                section: self.section,
            })),
        })
    }

    fn show_typed(&mut self, typed: TypedOfMany) {
        let names = [
            (ManyField::Authors, typed.authors),
            (ManyField::Genres, typed.genres),
            (ManyField::Tags, typed.tags),
        ];
        for (field, change) in names {
            let (mode, names) = match change {
                Some(NamesChange::Replace(names)) => (Mode::Replace, names),
                Some(NamesChange::Add(names)) => (Mode::Add, names),
                Some(NamesChange::Remove(names)) => (Mode::Remove, names),
                None => continue,
            };
            *self.names_mut(field) = Names { mode, names };
        }
        let texts = [
            (ManyText::Series, typed.series),
            (ManyText::From, typed.number_from),
            (ManyText::Publisher, typed.publisher),
            (ManyText::Published, typed.published),
        ];
        for (text, value) in texts {
            if let Some(value) = value {
                self.set_text(text, value);
            }
        }
        self.language = typed.language;
        self.section = typed.section;
    }
}

#[cfg(test)]
#[path = "typed_tests.rs"]
mod tests;
