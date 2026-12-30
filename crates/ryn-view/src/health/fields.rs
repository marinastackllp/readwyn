use ryn_api::health::DetailField;
use ryn_api::{ApiResult, Connection};

use super::toggle_field;
use crate::open_stores::{OpenStore, OpenStores, Touched};
use crate::reader::place::setting_not_saved;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveFieldsRequest {
    pub fields: Vec<DetailField>,
    server: Connection,
    pub(super) store: OpenStore<ApiResult<()>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct FieldsSave {
    server: Connection,
    next: Option<SaveFieldsRequest>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldsSaved {
    Save(SaveFieldsRequest),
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
        health.fields = toggle_field(&health.fields, field);
        let fields = health.fields.clone();
        let request = self.save_fields_request(stores, fields);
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
        if let Some(next) = ended.and_then(|save| save.next) {
            if shows_server {
                return FieldsSaved::Save(self.begin_save_fields(next));
            }
            next.store.drop_if_not_begun();
        }
        if let Err(error) = reply {
            self.notices
                .failure(error, crate::reader::place::setting_not_saved_text);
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
            server,
            store,
        }
    }
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
