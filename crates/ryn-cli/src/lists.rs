use std::collections::BTreeSet;

use serde_json::Value;

use crate::args::Call;
use crate::commands::Opt;
use crate::{CliError, CliResult, Output};

pub(crate) const FIELDS: Opt = Opt::value(
    "--fields",
    "KEYS",
    "Keeps only these keys in each item of the list, for example id,title,status.",
);
pub(crate) const JSONL: Opt = Opt::flag(
    "--jsonl",
    "Prints each item of the list on its own line, and nothing else.",
);

pub(crate) fn shape(output: Output, call: &Call) -> CliResult<Output> {
    let Output::List(mut value, pointers) = output else {
        return Ok(output);
    };
    if let Some(fields) = fields(call)? {
        narrow(&mut value, pointers, &fields)?;
    }
    if !call.flags.contains(&JSONL.name) {
        return Ok(Output::List(value, pointers));
    }
    let mut text = String::new();
    for pointer in pointers {
        for item in value
            .pointer(pointer)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            text.push_str(&serde_json::to_string(item).unwrap_or_default());
            text.push('\n');
        }
    }
    Ok(Output::Text(text))
}

pub(crate) fn check(value: &Value, pointers: &[&str], call: &Call) -> CliResult<()> {
    fields(call)?.map_or(Ok(()), |fields| known(value, pointers, &fields))
}

fn fields(call: &Call) -> CliResult<Option<Vec<String>>> {
    call.values
        .iter()
        .rev()
        .find(|(name, _)| *name == FIELDS.name)
        .map(|(_, text)| keys(text))
        .transpose()
}

fn keys(text: &str) -> CliResult<Vec<String>> {
    let keys: Vec<String> = text
        .split(',')
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(str::to_owned)
        .collect();
    if keys.is_empty() {
        return Err(CliError::usage(
            "--fields needs one key or more, for example id,title",
        ));
    }
    Ok(keys)
}

fn known(value: &Value, pointers: &[&str], fields: &[String]) -> CliResult<()> {
    let mut known = BTreeSet::new();
    for pointer in pointers {
        for item in value
            .pointer(pointer)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Value::Object(map) = item {
                known.extend(map.keys().cloned());
            }
        }
    }
    if !known.is_empty()
        && let Some(unknown) = fields.iter().find(|field| !known.contains(*field))
    {
        let names: Vec<&str> = known.iter().map(String::as_str).collect();
        return Err(CliError::usage(format!(
            "no key {unknown} in the items of this list. The keys: {}",
            names.join(", ")
        )));
    }
    Ok(())
}

fn narrow(value: &mut Value, pointers: &[&str], fields: &[String]) -> CliResult<()> {
    known(value, pointers, fields)?;
    for pointer in pointers {
        let Some(Value::Array(items)) = value.pointer_mut(pointer) else {
            continue;
        };
        for item in items {
            if let Value::Object(map) = item {
                map.retain(|key, _| fields.contains(key));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "lists_tests.rs"]
mod tests;
