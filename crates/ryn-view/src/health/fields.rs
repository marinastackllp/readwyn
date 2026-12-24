use ryn_api::health::DetailField;
use ryn_api::{ApiResult, Connection};

use super::toggle_field;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq)]
pub struct SaveFieldsRequest {
    pub fields: Vec<DetailField>,
    server: Connection,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct FieldsSave {
    server: Connection,
    next: Option<Vec<DetailField>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldsSaved {
    Save(SaveFieldsRequest),
    LoadHealth,
    Stale,
}

impl ViewState {
    pub fn toggle_health_field(&mut self, field: DetailField) -> Option<SaveFieldsRequest> {
        let health = self.health.health.as_mut()?;
        health.fields = toggle_field(&health.fields, field);
        let fields = health.fields.clone();
        if self.saves_health_fields()
            && let Some(save) = &mut self.health.fields_save
        {
            save.next = Some(fields);
            return None;
        }
        Some(self.begin_save_fields(fields))
    }

    pub fn apply_health_fields_saved(
        &mut self,
        asked: &SaveFieldsRequest,
        reply: ApiResult<()>,
    ) -> FieldsSaved {
        let of_asked = |save: &mut FieldsSave| !save.server.is_other_server_than(&asked.server);
        let ended = self.health.fields_save.take_if(of_asked);
        let shows_server = !self.server.connection.is_other_server_than(&asked.server);
        if shows_server && let Some(fields) = ended.and_then(|save| save.next) {
            return FieldsSaved::Save(self.begin_save_fields(fields));
        }
        if let Err(error) = reply {
            self.notices.error(error.message);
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

    fn begin_save_fields(&mut self, fields: Vec<DetailField>) -> SaveFieldsRequest {
        let server = self.server.connection.clone();
        self.health.fields_save = Some(FieldsSave {
            server: server.clone(),
            next: None,
        });
        SaveFieldsRequest { fields, server }
    }
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
