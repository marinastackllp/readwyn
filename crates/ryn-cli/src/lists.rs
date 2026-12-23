//! The options of the commands that print a list: `--fields` keeps some keys of each item,
//! and `--jsonl` prints each item on its own line. Every command that prints a list takes
//! both.
//!
//! - `--fields id,title,status` keeps only these keys in each item of the list. The other
//!   keys of the answer stay, for example `total` of `books` ([`narrow`]).
//! - `--jsonl` prints each item of the list on its own line, compact, and nothing else. An
//!   empty list prints nothing.
//! - A command names the lists of its answer by JSON pointers (`Output::List`). An answer
//!   with two lists prints the items of the first, then of the second. The run of each
//!   command gives its pointers.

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

/// Applies `--fields` and `--jsonl` of `call` to `output`.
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

/// The error that [`shape`] gives for `--fields` of `call` and the answer `value`. A command that
/// changes a library calls it before the change.
pub(crate) fn check(value: &Value, pointers: &[&str], call: &Call) -> CliResult<()> {
    fields(call)?.map_or(Ok(()), |fields| known(value, pointers, &fields))
}

/// The keys of `--fields` of `call`, if it is given.
fn fields(call: &Call) -> CliResult<Option<Vec<String>>> {
    call.values
        .iter()
        .rev()
        .find(|(name, _)| *name == FIELDS.name)
        .map(|(_, text)| keys(text))
        .transpose()
}

/// The keys of `--fields KEYS`: separated by commas, without spaces around them.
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

/// A key of `fields` that no item of the lists of `value` has is a usage error that names the
/// keys of the items. An empty list takes any key.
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

/// Keeps only `fields` in each item of the lists of `value`, if the items have them
/// ([`known`]).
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
