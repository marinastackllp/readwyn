//! The upgrade of `settings.json` of an early test build (before 2026-12-18) to the names of
//! today (`ryn_store::upgrade` upgrades the libraries). An early value does not read today, so
//! without the upgrade the reader has its default font, spacing, and view.

use std::fs;

use ryn_api::{ApiError, ApiResult};
use serde_json::{Value, json};

use crate::config::{Paths, SettingsLock, io_error, replace_file};

/// Writes the early values of `settings.json` with the names of today. The file as it was goes
/// to the folder of the upgrade backups first. A file without an early value does not change.
/// The start calls it before the reader reads its settings. After an error, the file keeps the
/// early values, and the next start tries again.
pub fn upgrade_settings(paths: &Paths) {
    if let Err(error) = upgrade(paths) {
        log::warn!("the settings of an early build stay as they are: {error}");
    }
}

fn upgrade(paths: &Paths) -> ApiResult<()> {
    let file = paths.settings_file();
    let Ok(bytes) = fs::read(&file) else {
        return Ok(());
    };
    if converted(&bytes).is_none() {
        return Ok(());
    }
    // The other processes change the file only under the lock: the file is read again.
    let _held = SettingsLock::take(paths);
    let bytes = fs::read(&file).map_err(|e| io_error(&file, e))?;
    let Some(settings) = converted(&bytes) else {
        return Ok(());
    };
    let json = serde_json::to_vec_pretty(&settings).map_err(|e| ApiError::other(e.to_string()))?;
    let backups = paths.upgrade_backups_folder();
    fs::create_dir_all(&backups).map_err(|e| io_error(&backups, e))?;
    let copy = backups.join("settings.json");
    if !copy.exists() {
        replace_file(&copy, &bytes)?;
    }
    replace_file(&file, &json)
}

/// The settings of `bytes` with the names of today. `None` if no value is early, or if the
/// file does not parse.
fn converted(bytes: &[u8]) -> Option<Value> {
    let held: Value = serde_json::from_slice(ryn_parse::bytes::without_utf8_bom(bytes)).ok()?;
    let mut settings = held.clone();
    if let Some(reader) = settings.get_mut("reader").and_then(Value::as_object_mut) {
        for value in reader.values_mut() {
            if let Some(name) = value.as_str() {
                *value = json!(kebab_case(name));
            // Not UI text: a key of the early settings file.
            } else if let Some(number) = value.get("Added") {
                *value = json!({ "added": number });
            }
        }
    }
    if let Some(options) = settings.get_mut("device") {
        convert_device(options);
    }
    if let Some(devices) = settings.get_mut("devices").and_then(Value::as_object_mut) {
        devices.values_mut().for_each(convert_device);
    }
    // The first builds had one size of Larger text, 125 %, and only its switch.
    if let Some(accessibility) = settings
        .pointer_mut("/appearance/accessibility")
        .and_then(Value::as_object_mut)
        && accessibility.get("larger_text") == Some(&json!(true))
    {
        accessibility
            .entry("larger_text_size")
            .or_insert(json!(125));
    }
    (settings != held).then_some(settings)
}

/// `EBOK` and `PDOC` of the options of an e-reader.
fn convert_device(options: &mut Value) {
    if let Some(value) = options.get_mut("kindle_content_type")
        && let Some(name) = value.as_str()
    {
        *value = json!(name.to_lowercase());
    }
}

/// `HighContrast` gives `high-contrast`. A name of today stays.
fn kebab_case(name: &str) -> String {
    let mut out = String::new();
    for (i, letter) in name.char_indices() {
        if letter.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(letter.to_lowercase());
    }
    out
}

#[cfg(test)]
#[path = "settings_upgrade_tests.rs"]
mod tests;
