use std::path::Path;

use ryn_ax_probe::Node;

use super::Wrong;
use crate::desktop::Desktop;
use crate::wait::{POLL, START_LIMIT, until};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    Asks(usize),
    Reads,
}

fn names(id: &'static str) -> Vec<&'static str> {
    ryn_text::languages()
        .into_iter()
        .map(|language| ryn_text::texts_of(language).message(id))
        .collect()
}

pub fn card_in(tree: &Node) -> Option<Card> {
    let asks = names("window-device-access");
    let reads: Vec<&str> = ["window-device-open-sync", "window-device-review"]
        .into_iter()
        .flat_map(names)
        .collect();
    tree.each()
        .into_iter()
        .filter(|node| node.role == "button")
        .find_map(|node| {
            if asks.contains(&node.name.as_str()) {
                Some(Card::Asks(node.id))
            } else if reads.contains(&node.name.as_str()) {
                Some(Card::Reads)
            } else {
                None
            }
        })
}

pub fn allow_in(tree: &Node) -> Option<usize> {
    let allow = names("sync-screen-allow");
    tree.each()
        .into_iter()
        .filter(|node| node.role == "window" && card_in(node).is_none())
        .flat_map(|window| window.each())
        .find(|node| node.role == "button" && allow.contains(&node.name.as_str()))
        .map(|node| node.id)
}

pub fn place_in(tree: &Node) -> Option<String> {
    tree.each()
        .into_iter()
        .filter(|node| node.role == "window" && card_in(node).is_none())
        .flat_map(|window| window.each())
        .find(|node| node.native_role == "AXPopUpButton")
        .map(|node| node.value.clone())
}

/// The panel can show "Allow" while its place is still another folder (Documents): the app refuses
/// that folder.
/// If the app is closed, or shows no device card, the steps of the journey judge the app.
pub fn give(desktop: &mut dyn Desktop, mount: &Path) -> Result<String, Wrong> {
    if !desktop.running() {
        return Ok(String::new());
    }
    let card = until(START_LIMIT, POLL, || {
        card_in(&desktop.snapshot()?).ok_or_else(|| "no device card".to_owned())
    });
    let Ok(Card::Asks(button)) = card else {
        return Ok(String::new());
    };
    desktop.press(button).map_err(Wrong::Machine)?;
    let volume = mount.file_name().map_or_else(
        || mount.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let allow = until(START_LIMIT, POLL, || {
        let tree = desktop.snapshot()?;
        let allow = allow_in(&tree).ok_or_else(|| "no open panel with \"Allow\"".to_owned())?;
        match place_in(&tree) {
            Some(place) if place == volume => Ok(allow),
            place => Err(format!(
                "the open panel shows {}, not the volume {volume}",
                place.map_or_else(|| "no place".to_owned(), |p| format!("{p:?}"))
            )),
        }
    })
    .map_err(Wrong::App)?;
    desktop.press(allow).map_err(Wrong::Machine)?;
    until(START_LIMIT, POLL, || match card_in(&desktop.snapshot()?) {
        Some(Card::Asks(_)) => Err("the app still asks for access".to_owned()),
        _ => Ok(()),
    })
    .map_err(Wrong::App)?;
    Ok(format!("; gave the app access to {}", mount.display()))
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
