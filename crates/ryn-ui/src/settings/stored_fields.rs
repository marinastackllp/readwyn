use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// The values of settings that are stored together, each by the path of its field. A field that the
/// store leaves out is not in the map.
pub(super) fn stored_fields(settings: &impl Serialize) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    if let Ok(settings) = serde_json::to_value(settings) {
        add(&mut fields, String::new(), &settings);
    }
    fields
}

fn add(fields: &mut BTreeMap<String, String>, path: String, value: &Value) {
    let Value::Object(parts) = value else {
        fields.insert(path, value.to_string());
        return;
    };
    for (name, part) in parts {
        add(fields, format!("{path}.{name}"), part);
    }
}

#[cfg(test)]
#[path = "stored_fields_tests.rs"]
mod tests;
