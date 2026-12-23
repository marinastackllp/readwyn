//! The commands of the smart shelves: their rules as JSON, a preview of the books that rules
//! match, and the save and the deletion.
//!
//! - The rules of a smart shelf are the JSON of `SmartRules`:
//!   `{"matching":"all","rules":[{"field":"status","condition":"is","value":"read"}]}`.
//!   `matching` is `all` or `any`. Each rule has a `field`, a `condition`, and a `value`
//!   as text, as `ryn_api::smart` defines them.
//! - `--rules FILE` takes the rules, or the whole output of `smart-shelf show`. `-` reads
//!   them from the standard input. So an agent reads the rules with `smart-shelf show`,
//!   changes them, and gives them back to `smart-shelf save`.
//! - The program checks each rule before a call ([`check`]). A rule with an unknown field,
//!   a condition of another field, or a value that does not fit is a usage error. The
//!   error names the rule by its number and gives the fields or the conditions that fit.
//! - A smart shelf is found by its ID, else by its name without regard to case
//!   (`ryn_api::smart::name_key`).

use ryn_api::smart::name_key;
use ryn_api::{LibraryId, RuleState, SmartField, SmartMatch, SmartRules, SmartShelf};
use serde_json::{Value, json};

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, json};

/// The smart shelf named `wanted`: its ID, else its name without regard to case.
pub(crate) fn find(ctx: &Ctx<'_>, library: &LibraryId, wanted: &str) -> CliResult<SmartShelf> {
    let shelves = ctx.api()?.facets(library)?.smart_shelves;
    find_in(&shelves, wanted).cloned().ok_or_else(|| {
        let names: Vec<&str> = shelves.iter().map(|s| s.name.as_str()).collect();
        CliError::not_found(if names.is_empty() {
            format!("no smart shelf {wanted}: the library has no smart shelf")
        } else {
            format!(
                "no smart shelf {wanted}. The smart shelves: {}",
                names.join(", ")
            )
        })
    })
}

fn find_in<'a>(shelves: &'a [SmartShelf], wanted: &str) -> Option<&'a SmartShelf> {
    shelves.iter().find(|s| s.id == wanted).or_else(|| {
        shelves
            .iter()
            .find(|s| name_key(&s.name) == name_key(wanted))
    })
}

/// The JSON of a smart shelf: its ID, name, number of books, and rules.
fn shelf(shelf: &SmartShelf) -> Value {
    json!({
        "id": shelf.id,
        "name": shelf.name,
        "books": shelf.count,
        "rules": json::value(&shelf.rules),
    })
}

/// The rules of `--rules FILE`: the rules of `smart-shelf show`, or its whole output.
fn rules_of(ctx: &Ctx<'_>) -> CliResult<Option<SmartRules>> {
    let Some(file) = ctx.value("--rules") else {
        return Ok(None);
    };
    let text = ctx.file_or_input(file)?;
    let mut value: Value = serde_json::from_str(&text)
        .map_err(|e| CliError::usage(format!("the rules are no JSON: {e}")))?;
    // The output of `smart-shelf show` holds the rules in "rules".
    if let Some(inner) = value.get("rules").filter(|r| r.is_object()) {
        value = inner.clone();
    }
    let rules: SmartRules = serde_json::from_value(value)
        .map_err(|e| CliError::usage(format!("the rules are not rules of a smart shelf: {e}")))?;
    Ok(Some(rules))
}

/// A usage error for an unknown `matching`, or for the first rule that does not say what it
/// matches.
fn check(rules: &SmartRules) -> CliResult<()> {
    if let SmartMatch::Other(matching) = &rules.matching {
        return Err(CliError::usage(format!(
            "no matching {matching:?}. The values: {}, {}",
            SmartMatch::All.as_str(),
            SmartMatch::Any.as_str()
        )));
    }
    if rules.rules.is_empty() {
        return Err(CliError::usage(
            "the rules have no rule: give {\"matching\":\"all\",\"rules\":[{\"field\":...,\"condition\":...,\"value\":...}]}",
        ));
    }
    for (index, rule) in rules.rules.iter().enumerate() {
        let number = index + 1;
        match rule.state() {
            RuleState::Complete => {}
            RuleState::Unknown if !SmartField::ALL.contains(&rule.field) => {
                let fields: Vec<String> = SmartField::ALL
                    .iter()
                    .map(|f| json::value(f).as_str().unwrap_or_default().to_owned())
                    .collect();
                return Err(CliError::usage(format!(
                    "rule {number}: no field {}. The fields: {}",
                    json::value(&rule.field),
                    fields.join(", ")
                )));
            }
            RuleState::Unknown if rule.value_kind().is_none() => {
                let conditions: Vec<String> = rule
                    .field
                    .conditions()
                    .iter()
                    .map(|c| json::value(c).as_str().unwrap_or_default().to_owned())
                    .collect();
                return Err(CliError::usage(format!(
                    "rule {number}: the field {} takes the conditions {}",
                    json::value(&rule.field),
                    conditions.join(", ")
                )));
            }
            _ => {
                return Err(CliError::usage(format!(
                    "rule {number}: the value {:?} does not fit the field {} and the condition {}",
                    rule.value,
                    json::value(&rule.field),
                    json::value(&rule.condition)
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn show(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let found = find(ctx, &library.id, ctx.arg(0))?;
    Ok(Output::Json(shelf(&found)))
}

pub(crate) fn preview(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let rules =
        rules_of(ctx)?.ok_or_else(|| CliError::usage("give the rules with --rules FILE"))?;
    check(&rules)?;
    let preview = ctx.api()?.preview_smart_shelf(&library.id, &rules)?;
    Ok(Output::List(
        json!({
            "books_matched": preview.count,
            "books": preview.books.iter().map(json::row).collect::<Vec<_>>(),
        }),
        &["/books"],
    ))
}

/// `smart-shelf save`. A name or an ID of a smart shelf that exists changes that shelf.
/// Another name makes a new shelf. Without `--rules`, the shelf that exists keeps its rules
/// only if `--name` is given. Else the command is a usage error.
pub(crate) fn save(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
    let shelves = api.facets(&library.id)?.smart_shelves;
    let existing = find_in(&shelves, ctx.arg(0));
    let rules = match (rules_of(ctx)?, existing) {
        (Some(rules), _) => rules,
        (None, Some(existing)) if ctx.has("--name") => existing.rules.clone(),
        (None, _) => return Err(CliError::usage("give the rules with --rules FILE")),
    };
    check(&rules)?;
    let name = match (ctx.value("--name"), existing) {
        (Some(name), _) => name,
        (None, Some(existing)) => existing.name.as_str(),
        (None, None) => ctx.arg(0),
    };
    let saved = api.save_smart_shelf(&library.id, existing.map(|s| s.id.as_str()), name, &rules)?;
    // The answer of the save has no count: the facets count the books of the shelf.
    let saved = find(ctx, &library.id, &saved.id).unwrap_or(saved);
    let mut answer = shelf(&saved);
    answer["created"] = json!(existing.is_none());
    Ok(Output::Json(answer))
}

pub(crate) fn delete(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let found = find(ctx, &library.id, ctx.arg(0))?;
    ctx.require_yes("deletion")?;
    ctx.api()?.remove_smart_shelf(&library.id, &found.id)?;
    Ok(Output::Json(
        json!({ "deleted": { "id": found.id, "name": found.name } }),
    ))
}
