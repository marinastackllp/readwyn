use std::collections::BTreeSet;

use ryn_api::{ApiResult, Backend, BookId, ReadingStatus};

use super::SelectionTarget;
use super::actions::{begin_selection_shelf, begin_selection_status};
use crate::book::BookField;
use crate::failure::{Place, Step};
use crate::open_stores::{OpenStore, OpenStores, StoreAtEnd};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionChange {
    target: SelectionTarget,
    place: Place,
    field: BookField,
    store: OpenStore<ApiResult<()>>,
}

impl SelectionChange {
    pub fn store_at_end(&self) -> StoreAtEnd {
        self.store.without_reply()
    }

    pub fn count(&self) -> usize {
        self.target.books.len()
    }

    pub fn send(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.store.store(backend)
    }

    /// The order of the books follows the list: the user can sort it between two tries.
    fn changes(&self) -> (&BookField, &Place, BTreeSet<BookId>) {
        (&self.field, &self.place, self.target.sorted_books())
    }

    fn replaces(&self, older: &SelectionChange) -> bool {
        self.changes() == older.changes()
    }
}

pub fn send_selection_changes(
    backend: &dyn Backend,
    changes: Vec<SelectionChange>,
) -> Vec<(SelectionChange, ApiResult<()>)> {
    let send = |change: SelectionChange| {
        let result = change.send(backend);
        (change, result)
    };
    changes.into_iter().map(send).collect()
}

impl ViewState {
    pub fn change_selection_status(
        &mut self,
        stores: &OpenStores,
        status: Option<ReadingStatus>,
    ) -> Option<SelectionChange> {
        let target = self.selection_target()?;
        let store = begin_selection_status(stores, target.clone(), status);
        Some(self.keep_selection_change(target, BookField::Status, store))
    }

    pub fn change_selection_shelf(
        &mut self,
        stores: &OpenStores,
        shelf: String,
        on: bool,
    ) -> Option<SelectionChange> {
        let target = self.selection_target()?;
        let field = BookField::Shelf(shelf.clone());
        let store = begin_selection_shelf(stores, target.clone(), shelf, on);
        Some(self.keep_selection_change(target, field, store))
    }

    fn keep_selection_change(
        &mut self,
        target: SelectionTarget,
        field: BookField,
        store: OpenStore<ApiResult<()>>,
    ) -> SelectionChange {
        let change = SelectionChange {
            place: self.place_of(&target.library),
            target,
            field,
            store,
        };
        self.selection_changes.push(change.clone());
        change
    }

    /// In the order of the user.
    pub fn open_selection_changes(&self) -> Vec<SelectionChange> {
        self.selection_changes.clone()
    }

    /// True if the library refused the change, and no newer change replaces it.
    pub fn end_selection_change(
        &mut self,
        ended: &SelectionChange,
        result: &ApiResult<()>,
    ) -> bool {
        let open = &mut self.selection_changes;
        let Some(at) = open.iter().position(|one| one.store == ended.store) else {
            return false;
        };
        let newer = open.split_off(at + 1);
        open.pop();
        // The reply of an older change can come after the reply of the change that replaces it.
        open.retain(|older| !ended.replaces(older));
        let is_replaced = newer.iter().any(|newer| newer.replaces(ended));
        open.extend(newer);
        let (field, place, books) = ended.changes();
        let tried = Step::quiet("books-field", place.clone(), (field, books)).into();
        let Err(error) = result else {
            self.notices.saved(&tried);
            return false;
        };
        if !is_replaced {
            self.notices.refused(&tried, &error.message);
        }
        !is_replaced
    }
}

#[cfg(test)]
#[path = "open_changes_tests.rs"]
mod tests;
