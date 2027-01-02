use ryn_api::health::DetailField;
use ryn_api::{ApiResult, Connection};

use super::toggle_field;
use crate::failure::{Place, Try, not_done};
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::reader::place::setting_not_saved;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveFieldsRequest {
    pub fields: Vec<DetailField>,
    /// What the store holds if the library refuses this request.
    before: Vec<DetailField>,
    server: Connection,
    pub store: OpenStore<ApiResult<()>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct FieldsSave {
    server: Connection,
    next: Option<SaveFieldsRequest>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldsSaved {
    Save(Box<SaveFieldsRequest>),
    LoadHealth,
    Stale,
}

impl ViewState {
    pub fn toggle_health_field(
        &mut self,
        stores: &OpenStores,
        field: DetailField,
    ) -> Option<SaveFieldsRequest> {
        let health = self.health.health.as_mut()?;
        let fields = toggle_field(&health.fields, field);
        let before = std::mem::replace(&mut health.fields, fields.clone());
        let request = self.save_fields_request(stores, before, fields);
        if self.saves_health_fields()
            && let Some(save) = &mut self.health.fields_save
        {
            if let Some(older) = save.next.replace(request) {
                older.store.drop_if_not_begun();
            }
            return None;
        }
        Some(self.begin_save_fields(request))
    }

    pub fn apply_health_fields_saved(
        &mut self,
        asked: &SaveFieldsRequest,
        reply: ApiResult<()>,
    ) -> FieldsSaved {
        let of_asked = |save: &mut FieldsSave| !save.server.is_other_server_than(&asked.server);
        let ended = self.health.fields_save.take_if(of_asked);
        let shows_server = !self.server.connection.is_other_server_than(&asked.server);
        let tried = asked.tried();
        if reply.is_ok() {
            self.notices.saved(&tried);
        }
        if let Some(mut next) = ended.and_then(|save| save.next) {
            if shows_server {
                let held = if reply.is_ok() {
                    &asked.fields
                } else {
                    &asked.before
                };
                next.before = held.clone();
                return FieldsSaved::Save(Box::new(self.begin_save_fields(next)));
            }
            next.store.drop_if_not_begun();
        }
        if let Err(error) = reply {
            let error = not_done(crate::reader::place::setting_not_saved_text)(error);
            self.notices.refused(&tried, &error.message);
        }
        if shows_server {
            FieldsSaved::LoadHealth
        } else {
            FieldsSaved::Stale
        }
    }

    pub(super) fn saves_health_fields(&self) -> bool {
        self.health
            .fields_save
            .as_ref()
            .is_some_and(|save| !self.server.connection.is_other_server_than(&save.server))
    }

    fn begin_save_fields(&mut self, request: SaveFieldsRequest) -> SaveFieldsRequest {
        self.health.fields_save = Some(FieldsSave {
            server: request.server.clone(),
            next: None,
        });
        request
    }

    fn save_fields_request(
        &self,
        stores: &OpenStores,
        before: Vec<DetailField>,
        fields: Vec<DetailField>,
    ) -> SaveFieldsRequest {
        let server = self.server.connection.clone();
        let (of, chosen) = (server.clone(), fields.clone());
        let store = stores.begin_change(Touched::health_fields(), move |backend| {
            // The user can switch to another computer before the store runs.
            if backend.connection()?.is_other_server_than(&of) {
                return Ok(());
            }
            backend
                .set_health_fields(&chosen)
                .map_err(setting_not_saved)
        });
        SaveFieldsRequest {
            fields,
            before,
            server,
            store,
        }
    }
}

impl SaveFieldsRequest {
    fn tried(&self) -> Try {
        let values = |fields: &[DetailField]| {
            let value = |field| (format!(".{field:?}"), fields.contains(&field).to_string());
            DetailField::ALL.into_iter().map(value).collect()
        };
        let place = Place::computer(&self.server);
        let (before, now) = (values(&self.before), values(&self.fields));
        Try::of_fields("health-fields", place, &before, now)
    }
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
