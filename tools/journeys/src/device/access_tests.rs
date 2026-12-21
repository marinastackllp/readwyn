use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_ax_probe::Node;

use super::{Card, allow_in, card_in, give, place_in};
use crate::desktop::{CliAnswer, Desktop, Folders};
use crate::journey;

fn node(id: usize, role: &str, name: &str, children: Vec<Node>) -> Node {
    Node {
        id,
        role: role.to_owned(),
        native_role: role.to_owned(),
        name: name.to_owned(),
        value: String::new(),
        description: String::new(),
        focused: false,
        enabled: true,
        active: false,
        bounds: None,
        children,
    }
}

fn window(buttons: &[(usize, &str)]) -> Node {
    let children = buttons
        .iter()
        .map(|(id, name)| node(*id, "button", name, Vec::new()))
        .collect();
    node(0, "window", "Readwyn", vec![node(1, "group", "", children)])
}

#[test]
fn the_card_asks_for_access_in_each_language_and_reads_after_it() {
    assert_eq!(
        card_in(&window(&[(7, "Library"), (9, "Give access…")])),
        Some(Card::Asks(9))
    );
    let german = ryn_text::texts_of("de").message("window-device-access");
    assert_eq!(card_in(&window(&[(4, german)])), Some(Card::Asks(4)));
    assert_eq!(card_in(&window(&[(3, "Open Sync")])), Some(Card::Reads));
    assert_eq!(
        card_in(&window(&[(3, "Review changes")])),
        Some(Card::Reads)
    );
    assert_eq!(card_in(&window(&[(3, "Library")])), None);
    // Text of the same name is no button.
    assert_eq!(
        card_in(&node(
            0,
            "window",
            "",
            vec![node(2, "text", "Give access…", Vec::new())]
        )),
        None
    );
}

#[test]
fn allow_is_the_button_of_the_open_panel_not_of_the_main_window() {
    let main = node(
        0,
        "window",
        "Readwyn",
        vec![
            node(1, "button", "Give access…", Vec::new()),
            node(2, "button", "Allow", Vec::new()),
        ],
    );
    let panel = node(
        10,
        "window",
        "Open",
        vec![
            node(11, "button", "Cancel", Vec::new()),
            node(12, "button", "Allow", Vec::new()),
        ],
    );
    let app = node(100, "application", "Readwyn", vec![panel, main.clone()]);
    assert_eq!(allow_in(&app), Some(12));
    assert_eq!(
        allow_in(&node(100, "application", "Readwyn", vec![main])),
        None
    );
    let german = ryn_text::texts_of("de").message("sync-screen-allow");
    let panel = node(
        10,
        "window",
        "Öffnen",
        vec![node(13, "button", german, Vec::new())],
    );
    assert_eq!(
        allow_in(&node(100, "application", "", vec![panel])),
        Some(13)
    );
}

/// The open panel at `place`, with the buttons of the panel, as the AX API of macOS gives it.
fn panel_at(place: &str) -> Node {
    let mut where_button = node(11, "button", "Where:", Vec::new());
    where_button.native_role = "AXPopUpButton".to_owned();
    where_button.value = place.to_owned();
    node(
        10,
        "window",
        "Open",
        vec![
            where_button,
            node(12, "button", "Cancel", Vec::new()),
            node(13, "button", "Allow", Vec::new()),
        ],
    )
}

#[test]
fn the_place_of_the_panel_is_its_pop_up_button_in_each_language() {
    let app = |windows| node(100, "application", "Readwyn", windows);
    assert_eq!(
        place_in(&app(vec![
            panel_at("KOBOeReader"),
            window(&[(9, "Give access…")])
        ])),
        Some("KOBOeReader".to_owned())
    );
    let mut german = panel_at("Dokumente");
    german.children[0].name = "Ort:".to_owned();
    assert_eq!(place_in(&app(vec![german])), Some("Dokumente".to_owned()));
    // The main window has no place.
    assert_eq!(place_in(&app(vec![window(&[(9, "Give access…")])])), None);
}

/// A desktop whose open panel shows Documents for `documents` reads of the tree, then the
/// volume. It keeps the place of the panel at the press of "Allow".
struct Panel {
    folders: Folders,
    documents: usize,
    open: bool,
    given: bool,
    place: String,
    pressed_at: Option<String>,
}

impl Panel {
    fn new(documents: usize) -> Panel {
        Panel {
            folders: Folders {
                app: PathBuf::new(),
                cache: PathBuf::new(),
                downloads: PathBuf::new(),
            },
            documents,
            open: false,
            given: false,
            place: String::new(),
            pressed_at: None,
        }
    }
}

impl Desktop for Panel {
    fn folders(&self) -> &Folders {
        &self.folders
    }

    fn primary(&self) -> &'static str {
        "cmd"
    }

    fn clear(&mut self) -> journey::Result<()> {
        Ok(())
    }

    fn start(&mut self, _log: &Path) -> journey::Result<()> {
        Ok(())
    }

    fn running(&mut self) -> bool {
        true
    }

    fn pid(&self) -> Option<u32> {
        None
    }

    fn kill(&mut self) -> journey::Result<()> {
        Ok(())
    }

    fn snapshot(&mut self) -> journey::Result<Node> {
        let card = if self.given {
            window(&[(3, "Review changes")])
        } else {
            window(&[(9, "Give access…")])
        };
        let mut windows = vec![card];
        if self.open {
            self.place = if self.documents > 0 {
                self.documents -= 1;
                "Documents".to_owned()
            } else {
                "KOBOeReader".to_owned()
            };
            windows.insert(0, panel_at(&self.place));
        }
        Ok(node(100, "application", "Readwyn", windows))
    }

    fn press(&mut self, id: usize) -> journey::Result<()> {
        match id {
            9 => self.open = true,
            13 => {
                self.pressed_at = Some(self.place.clone());
                self.open = false;
                self.given = true;
            }
            _ => return Err(format!("no button {id}")),
        }
        Ok(())
    }

    fn click(&mut self, id: usize) -> journey::Result<()> {
        self.press(id)
    }

    fn focus(&mut self, _id: usize) -> journey::Result<()> {
        Ok(())
    }

    fn selected_text(&mut self, _id: usize) -> journey::Result<String> {
        Ok(String::new())
    }

    fn key(&mut self, _spec: &str) -> journey::Result<()> {
        Ok(())
    }

    fn type_text(&mut self, _text: &str) -> journey::Result<()> {
        Ok(())
    }

    fn open_file(&mut self, _path: &Path, _limit: Duration) -> journey::Result<()> {
        Ok(())
    }

    fn screenshot(&mut self, _path: &Path) -> journey::Result<()> {
        Ok(())
    }

    fn cli(&mut self, _args: &[String], _limit: Duration) -> journey::Result<CliAnswer> {
        Ok(CliAnswer::default())
    }
}

/// On 2026-12-21 the macOS journey `device-smoke` pressed "Allow" while the open panel still
/// showed Documents, and the app said "Select KOBOeReader itself.".
#[test]
fn allow_waits_until_the_panel_shows_the_volume() {
    let mut desktop = Panel::new(2);
    let said = give(&mut desktop, Path::new("/Volumes/KOBOeReader")).unwrap();
    assert_eq!(desktop.pressed_at.as_deref(), Some("KOBOeReader"));
    assert_eq!(said, "; gave the app access to /Volumes/KOBOeReader");
}
