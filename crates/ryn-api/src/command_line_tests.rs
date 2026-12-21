use super::*;

fn sample(program: &str) -> CommandLine {
    CommandLine {
        program: PathBuf::from(program),
        link: PathBuf::from(LINK),
        state: CommandLineState::Missing,
        can_install: false,
    }
}

#[test]
fn the_command_makes_the_folder_and_the_link() {
    assert_eq!(
        sample("/Applications/Readwyn.app/Contents/Helpers/readwyn-cli").command(),
        "sudo mkdir -p /usr/local/bin && sudo ln -sf \
         /Applications/Readwyn.app/Contents/Helpers/readwyn-cli /usr/local/bin/readwyn-cli"
    );
}

/// An app in a folder with a space or a quote in its name stays one word of the shell.
#[test]
fn a_path_with_a_space_or_a_quote_is_quoted() {
    let command =
        sample("/Users/a/My Apps/Kid's Readwyn.app/Contents/Helpers/readwyn-cli").command();
    assert!(
        command.contains(r"'/Users/a/My Apps/Kid'\''s Readwyn.app/Contents/Helpers/readwyn-cli'"),
        "{command}"
    );
    assert_eq!(shell_word(""), "''");
    assert_eq!(shell_word("a;b"), "'a;b'");
    assert_eq!(shell_word("$HOME"), "'$HOME'");
}
