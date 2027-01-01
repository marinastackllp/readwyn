//! The changes of the open sheet on the disk of this computer. The system can end the app without
//! an answer to "Discard changes?", and the next start then shows the changes in the sheet again.

use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    Backend, NamesChange, SheetOf, TypedChanges, TypedDetails, TypedOfMany, TypedOfOne, TypedSpine,
};

use super::{EditForm, Field, NewSpine, Values, fields_of};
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

#[derive(Debug, Clone)]
struct Waiting {
    typed: TypedDetails,
    is_tried: bool,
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
            is_tried: false,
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
    pub fn open_writes(&self) -> Option<TypedWrites> {
        let has_writes = !self.writes.open.lock().is_empty();
        has_writes.then(|| self.writes.clone())
    }

    /// The sheet closes without an act of the user, for example because its library is away.
    pub fn sheet_went(&mut self) {
        let is_tried = false;
        let typed = self.kept.take();
        self.waiting
            .extend(typed.map(|typed| Waiting { typed, is_tried }));
    }

    /// The newest changes that wait for their sheet.
    pub fn next(&self) -> Option<&TypedDetails> {
        let mut waiting = self.waiting.iter().rev();
        waiting.find(|one| !one.is_tried).map(|one| &one.typed)
    }

    /// The changes stay on the disk, and the sheet still gets them if the user opens it.
    pub fn set_tried(&mut self, sheet: &SheetOf, is_tried: bool) {
        let of_sheet = |one: &&mut Waiting| one.typed.sheet.has_same_books(sheet);
        for one in self.waiting.iter_mut().filter(of_sheet) {
            one.is_tried = is_tried;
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

    /// The form is then as if the sheet stayed open since the changes: a save keeps what another
    /// computer stored meanwhile. A field whose change the library has by now is no change.
    fn show_typed(&mut self, typed: TypedOfOne) {
        for field in fields_of(&typed.stored, &typed.values) {
            // A save writes a series and its number as one value.
            let pair = match field {
                Field::Series => [Field::Series, Field::Number],
                Field::Number => continue,
                other => [other.clone(), other],
            };
            let is_changed = |from: &Values| pair.iter().any(|f| typed.values.differs(from, f));
            if !is_changed(&typed.stored) || !is_changed(&self.stored) {
                continue;
            }
            for field in &pair {
                self.stored.take_field(&typed.stored, field);
                self.values.take_field(&typed.values, field);
            }
        }
        if let Some(cover) = typed.cover {
            self.set_cover(cover, typed.cover_from);
        }
        if let Some(spine) = typed.spine {
            self.set_spine(
                spine.map(|TypedSpine { source, preview }| NewSpine { source, preview }),
            );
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
