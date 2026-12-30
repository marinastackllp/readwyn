use std::path::PathBuf;

use ryn_api::{ApiError, CommandLine, CommandLineState};

use super::*;

fn program(state: CommandLineState, can_install: bool) -> CommandLine {
    CommandLine {
        program: PathBuf::from("/Applications/Readwyn.app/Contents/Helpers/readwyn-cli"),
        link: PathBuf::from(ryn_api::command_line::LINK),
        state,
        can_install,
    }
}

fn group(state: CommandLineState, can_install: bool) -> CommandLineGroup {
    let mut group = CommandLineGroup::default();
    group.apply(Some(program(state, can_install)));
    group
}

#[test]
fn the_link_decides_what_the_group_offers() {
    assert_eq!(CommandLineGroup::default().shown(), None, "no program");

    for (state, action, note) in [
        (
            CommandLineState::Missing,
            Some(GroupAction::Install),
            "Install puts readwyn-cli in /usr/local/bin, so Terminal finds it by its name. \
             macOS asks for your password.",
        ),
        (
            CommandLineState::Other,
            Some(GroupAction::Install),
            "/usr/local/bin/readwyn-cli is another program. Install replaces it.",
        ),
        (
            CommandLineState::Installed,
            None,
            "Installed. Type readwyn-cli help in Terminal to see the commands.",
        ),
    ] {
        let shown = group(state, true).shown().unwrap();
        assert_eq!(shown.action, action, "{state:?}");
        assert_eq!(shown.command, None, "{state:?}");
        assert_eq!(shown.note, note, "{state:?}");
    }
}

#[test]
fn in_the_sandbox_the_group_offers_the_command_to_copy() {
    let mut group = group(CommandLineState::Missing, false);
    let shown = group.shown().unwrap();
    assert_eq!(shown.action, Some(GroupAction::Copy));
    let command = shown.command.unwrap();
    assert!(
        command.starts_with("sudo mkdir -p /usr/local/bin && sudo ln -sf "),
        "{command}"
    );
    assert_eq!(group.copy(), Some(command));
    assert!(group.shown().unwrap().copied);
    group.apply(Some(program(CommandLineState::Missing, false)));
    assert!(!group.shown().unwrap().copied);
}

#[test]
fn an_install_runs_once_and_its_reply_gives_the_new_state() {
    let mut group = group(CommandLineState::Missing, true);
    assert!(group.begin_install());
    assert!(group.shown().unwrap().installing);
    assert!(
        !group.begin_install(),
        "a second click while the dialog is open"
    );
    let message = group.apply_install(Ok(program(CommandLineState::Installed, true)));
    assert_eq!(message, None);
    let shown = group.shown().unwrap();
    assert!(!shown.installing);
    assert_eq!(shown.action, None);
}

#[test]
fn a_failed_install_gives_its_message_and_keeps_the_state() {
    let mut group = group(CommandLineState::Missing, true);
    assert!(group.begin_install());
    let message = group.apply_install(Err(ApiError::invalid("no")));
    assert_eq!(message.as_deref(), Some("no"));
    let shown = group.shown().unwrap();
    assert!(!shown.installing);
    assert_eq!(shown.action, Some(GroupAction::Install));
}

#[test]
fn the_sandbox_and_an_installed_link_never_start_an_install() {
    assert!(!group(CommandLineState::Missing, false).begin_install());
    assert!(!group(CommandLineState::Installed, true).begin_install());
    assert!(!CommandLineGroup::default().begin_install());
}

#[test]
fn in_the_sandbox_the_folders_of_the_program_show_by_name_and_path() {
    let mut group = group(CommandLineState::Installed, false);
    group.apply_folders(Some(Vec::new()));
    let none = group.shown_folders().expect("the note and the button stay");
    assert!(none.rows.is_empty());
    assert!(none.intro.contains("Add a folder"), "{}", none.intro);

    group.apply_folders(Some(vec![
        PathBuf::from("/Users/sid/Books"),
        PathBuf::from("/Volumes/Shelf/Calibre exports"),
    ]));
    let folders = group.shown_folders().unwrap();
    assert!(folders.intro.contains("Downloads"), "{}", folders.intro);
    let rows: Vec<(&str, &str)> = folders
        .rows
        .iter()
        .map(|r| (r.name.as_str(), r.path.as_str()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("Books", "/Users/sid/Books"),
            ("Calibre exports", "/Volumes/Shelf/Calibre exports")
        ]
    );
}

#[test]
fn outside_the_sandbox_no_folders_show() {
    let mut group = group(CommandLineState::Installed, true);
    group.apply_folders(None);
    assert_eq!(group.shown_folders(), None);
    let mut none = CommandLineGroup::default();
    none.apply_folders(Some(Vec::new()));
    assert_eq!(none.shown_folders(), None, "no program, no group");
}

#[test]
fn an_add_or_a_remove_gives_the_new_list_or_its_message() {
    let mut group = group(CommandLineState::Installed, false);
    group.apply_folders(Some(Vec::new()));
    let books = PathBuf::from("/Users/sid/Books");
    assert_eq!(group.apply_folders_reply(Ok(vec![books.clone()])), None);
    assert_eq!(
        group.shown_folders().unwrap().rows[0].path,
        "/Users/sid/Books"
    );
    let message = group.apply_folders_reply(Err(ApiError::invalid("no")));
    assert_eq!(message.as_deref(), Some("The setting was not saved. no"));
    assert_eq!(
        group.shown_folders().unwrap().rows.len(),
        1,
        "the list stays"
    );
}

fn damaged_file() -> ApiError {
    ApiError::new(ryn_api::ErrorKind::Io, "Readwyn can’t read /x/access.json.")
        .marked(ryn_api::ErrorMark::FileDoesNotParse)
}

#[test]
fn a_damaged_access_file_shows_its_message_and_the_reset_in_place_of_the_list() {
    let mut group = group(CommandLineState::Installed, false);
    group.apply_folders_load(Some(Err(damaged_file())));
    let folders = group.shown_folders().unwrap();
    assert_eq!(
        folders.damaged.as_deref(),
        Some("Readwyn can’t read /x/access.json.")
    );
    assert!(folders.rows.is_empty());

    group.apply_folders_load(Some(Err(ApiError::invalid("no"))));
    let folders = group.shown_folders().unwrap();
    assert_eq!(folders.damaged, None);
    assert!(folders.rows.is_empty());

    let books = PathBuf::from("/Users/sid/Books");
    group.apply_folders_load(Some(Ok(vec![books.clone()])));
    let folders = group.shown_folders().unwrap();
    assert_eq!(folders.damaged, None);
    assert_eq!(folders.rows[0].folder, books);
}

#[test]
fn an_add_that_finds_a_damaged_file_shows_the_reset() {
    let mut group = group(CommandLineState::Installed, false);
    group.apply_folders(Some(Vec::new()));
    assert_eq!(group.apply_folders_reply(Err(damaged_file())), None);
    assert!(group.shown_folders().unwrap().damaged.is_some());

    let books = PathBuf::from("/Users/sid/Books");
    assert_eq!(group.apply_folders_reply(Ok(vec![books.clone()])), None);
    let folders = group.shown_folders().unwrap();
    assert_eq!(folders.damaged, None, "the file reads again");
    assert_eq!(folders.rows[0].folder, books);
}
