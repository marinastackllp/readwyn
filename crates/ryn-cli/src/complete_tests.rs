use super::*;

fn words(line: &str) -> Vec<String> {
    let mut words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    if line.is_empty() {
        words = vec![String::new()];
    }
    words
}

fn values(line: &str) -> Vec<String> {
    candidates(&words(line), None, None)
        .into_iter()
        .map(|c| c.value)
        .collect()
}

#[test]
fn the_first_word_completes_to_the_commands_and_help() {
    let all = values("");
    for word in ["book", "books", "smart-shelf", "completions", "help"] {
        assert!(all.contains(&word.to_owned()), "{word}: {all:?}");
    }
    assert!(!all.contains(&COMPLETE.to_owned()));
    assert_eq!(values("smart"), ["smart-shelf"]);
}

#[test]
fn the_second_word_of_a_group_completes_with_its_summary() {
    assert_eq!(values("book sh"), ["show"]);
    let found = candidates(&words("smart-shelf s"), None, None);
    let names: Vec<&str> = found.iter().map(|c| c.value.as_str()).collect();
    assert_eq!(names, ["show", "save"]);
    assert!(found[0].description.is_some());
}

#[test]
fn an_option_completes_to_the_options_of_the_command_and_of_every_command() {
    assert_eq!(values("books --st"), ["--status"]);
    assert!(values("books --").contains(&"--library".to_owned()));
    assert!(values("book show 3 --").contains(&"--pretty".to_owned()));
}

#[test]
fn the_value_of_an_option_or_an_argument_completes_from_its_kind() {
    assert!(values("books --status ").contains(&"currently-reading".to_owned()));
    assert_eq!(values("books --status n"), ["next-up", "none"]);
    assert_eq!(values("book status 3 4 did"), ["did-not-finish"]);
    assert!(values("facets ").contains(&"genres".to_owned()));
    assert_eq!(values("completions p"), ["powershell"]);
    assert_eq!(values("health findings series-g"), ["series-gap"]);
    assert_eq!(values("books --sort=ti --kind "), ["ebook", "comic"]);
    assert_eq!(values("book show "), Vec::<String>::new());
}

#[test]
fn each_shell_has_a_script_that_runs_the_hidden_command() {
    for shell in SHELLS {
        let text = script(shell).unwrap();
        assert!(text.contains(&format!("{PROGRAM} {COMPLETE}")), "{shell}");
    }
    assert_eq!(script("tcsh"), None);
}

#[test]
fn the_script_of_zsh_loads_the_completion_system_before_it_uses_it() {
    let text = script("zsh").unwrap();
    let load = text.find("compinit").expect("the script loads compinit");
    assert!(load < text.find("\ncompdef ").unwrap(), "{text}");
}

#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "a macOS test group: only macOS always has zsh"
)]
fn the_script_of_zsh_registers_the_completion_in_a_shell_without_a_configuration() {
    let home = tempfile::tempdir().unwrap();
    let output = std::process::Command::new("/bin/zsh")
        .args(["-f", "-c", r#"eval "$1"; print -r -- $_comps[$2]"#, "zsh"])
        .args([script("zsh").unwrap().as_str(), PROGRAM])
        .env("HOME", home.path())
        .env("ZDOTDIR", home.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "_readwyn_cli"
    );
}

/// The bash of macOS is 3.2: its `source` reads nothing from a pipe. The function `source`
/// of the test does the same in a newer bash.
#[test]
#[cfg(unix)]
fn the_line_for_bash_completes_each_word_also_in_bash_3_2() {
    let help = crate::commands::command_help(find(&["completions"]).unwrap());
    let script = script("bash").unwrap();
    let header = script.lines().next().unwrap();
    let lines = [
        header.split_once("for bash: ").unwrap().1,
        help.split('`').nth(1).unwrap(),
    ];
    for line in lines {
        let setup = r#"source() { [[ -p $1 ]] || builtin source "$@"; }
            readwyn-cli() {
                if [[ $1 == completions ]]; then printf '%s\n' "$SCRIPT"; return; fi
                shift; printf '_%s_\n' "$@"
            }"#;
        let tab = r#"COMP_WORDS=(readwyn-cli shelf remove "") COMP_CWORD=3
            _readwyn_cli; printf '%s\n' "${COMPREPLY[@]}""#;
        let output = std::process::Command::new("/bin/bash")
            .args(["--norc", "-c"])
            .arg(format!("{setup}\n{line}\ncomplete -p {PROGRAM}\n{tab}"))
            .env("SCRIPT", &script)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            format!("complete -o default -F _readwyn_cli {PROGRAM}\n_shelf_\n_remove_\n__"),
            "{line}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
#[cfg(unix)]
fn a_name_with_characters_of_the_shell_is_one_word_in_bash() {
    let names = [
        "Classics",
        "Summer reading",
        "x$(echo no)`echo no`",
        "Reader's \"best\" books",
        r"a\b & c; {d,e} [f]* ~#?|<>",
        "Kids'",
        "Size 5\"",
        "Wow!",
        "~home",
        "Café: 1=2",
    ];
    let test = r#"
        readwyn-cli() { printf '%s\n' "$NAMES"; }
        eval "$SCRIPT"
        for open in '' '"' "'"; do
            COMP_WORDS=(readwyn-cli books --shelf "$open") COMP_CWORD=3
            _readwyn_cli readwyn-cli '' --shelf
            for reply in "${COMPREPLY[@]}"; do
                line=$open$reply
                # As readline does: it closes the quote unless the word ends with it.
                [[ $line == *"$open" ]] || line+=$open
                eval "set -- $line"
                printf '%s:%s\n' $# "$1"
            done
        done"#;
    let output = std::process::Command::new("/bin/bash")
        .args(["--norc", "-c", test])
        .env("SCRIPT", script("bash").unwrap())
        .env("NAMES", names.join("\n"))
        .output()
        .unwrap();
    let words = String::from_utf8_lossy(&output.stdout);
    let expected: Vec<String> = [names; 3]
        .iter()
        .flatten()
        .map(|name| format!("1:{name}"))
        .collect();
    assert_eq!(
        words.lines().collect::<Vec<_>>(),
        expected,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[cfg(windows)]
fn a_name_with_characters_of_the_shell_is_one_word_in_powershell() {
    let names = [
        "Classics",
        "Summer reading",
        "x$(echo no)`a",
        "Reader's; club",
        "Reader\u{2019}s; club",
    ];
    let test = r#"
        function readwyn-cli { $env:NAMES -split "`n" }
        Invoke-Expression $env:SCRIPT
        foreach ($line in 'readwyn-cli books --shelf ', 'readwyn-cli books --shelf "Sum') {
            $found = TabExpansion2 $line $line.Length
            foreach ($match in $found.CompletionMatches) {
                $words = @(Invoke-Expression "Write-Output $($match.CompletionText)")
                $same = $words[0] -ceq ($env:NAMES -split "`n")[$found.CompletionMatches.IndexOf($match)]
                "$($words.Count):$same"
            }
        }"#;
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", test])
        .env("SCRIPT", script("powershell").unwrap())
        .env("NAMES", names.join("\n"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .collect::<Vec<_>>(),
        ["1:True"; 10],
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn two_quotes_of_powershell_are_an_empty_word() {
    assert_eq!(values("books --status \"\""), values("books --status "));
    assert_eq!(values("book \"\""), values("book "));
    assert_eq!(values("\"\""), values(""));
}

#[test]
fn a_line_of_the_answer_holds_the_value_and_its_description() {
    assert_eq!(
        Candidate::described("12", "Moby-Dick;\nor, The Whale").line(),
        "12\tMoby-Dick; or, The Whale"
    );
    assert_eq!(Candidate::plain("read").line(), "read");
}
