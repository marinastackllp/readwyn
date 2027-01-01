//! A list in a JSON file of the app folder.

use std::path::PathBuf;

use ryn_api::fault::io_error;
use ryn_api::{ApiError, ApiResult, Timestamp};
use ryn_core::config::{set_aside, write_if_changed};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) struct ListFile(pub(crate) PathBuf);

impl ListFile {
    fn bytes(&self) -> ApiResult<Option<Vec<u8>>> {
        match std::fs::read(&self.0) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io_error(&self.0, &error)),
        }
    }

    pub(crate) fn read<T: DeserializeOwned>(&self) -> ApiResult<Vec<T>> {
        let Some(bytes) = self.bytes()? else {
            return Ok(Vec::new());
        };
        serde_json::from_slice(&bytes).map_err(|error| ApiError::other(error.to_string()))
    }

    pub(crate) fn update<T: Serialize + DeserializeOwned>(
        &self,
        change: impl FnOnce(&mut Vec<T>),
    ) -> ApiResult<()> {
        // Another copy of the app can write the file too.
        let _lock = ryn_api::fs_temp::hold_lock(&self.0.with_extension("lock"));
        let mut list = match self.bytes()? {
            None => Vec::new(),
            Some(bytes) => match serde_json::from_slice(&bytes) {
                Ok(list) => list,
                Err(_) => {
                    set_aside(&self.0, &bytes, "damaged", Timestamp::now())?;
                    Vec::new()
                }
            },
        };
        let had_entries = !list.is_empty();
        change(&mut list);
        if list.is_empty() {
            if !had_entries {
                return Ok(());
            }
            // Not an empty list: a full disk refuses a new file, but it can remove this one.
            return ryn_api::fs_retry::remove_file(&self.0)
                .map_err(|error| io_error(&self.0, &error));
        }
        let json = serde_json::to_vec(&list).map_err(|error| ApiError::other(error.to_string()))?;
        write_if_changed(&self.0, &json).map(|_| ())
    }
}
