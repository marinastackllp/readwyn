//! The command line: the command, its arguments, its options, and the options of every
//! command (`--library`, `--pretty`, `--help`).
//!
//! - An option takes its value as the next argument or after `=`: `--search moby` or
//!   `--search=moby`. An option can repeat only where the help says so (`--author`,
//!   `--tag`, `--shelf`, `--chapter`, `--identifier`). `--` ends the options.
//! - Every command takes `--library LIBRARY` (also `-l`), `--pretty`, and `--help` (also
//!   `-h`). The variable `READWYN_LIBRARY` gives the library if `--library` does not.
//!   Without both, a command works on the first library of the list.

use crate::commands::{self, COMMANDS, Command, Opt};
use crate::{CliError, CliResult, PROGRAM};

/// A parsed command line.
pub(crate) struct Parsed {
    pub action: Action,
    /// `--library NAME` or `-l NAME`.
    pub library: Option<String>,
    pub pretty: bool,
}

pub(crate) enum Action {
    /// Print this help text.
    Help(String),
    Run(Call),
}

/// A command with its arguments and its options.
pub(crate) struct Call {
    pub command: &'static Command,
    pub positional: Vec<String>,
    /// Each option with a value, in the order of the command line.
    pub values: Vec<(&'static str, String)>,
    pub flags: Vec<&'static str>,
}

/// The options of every command.
pub(crate) const GLOBAL: &[Opt] = &[
    Opt::value(
        "--library",
        "LIBRARY",
        "The library, by its name or its ID (also -l, or the variable READWYN_LIBRARY). By default, the first library.",
    ),
    Opt::flag("--pretty", "Indents the JSON."),
    Opt::flag("--help", "Prints the help of the command (also -h)."),
];

pub(crate) fn parse(args: &[String]) -> CliResult<Parsed> {
    let (words, rest) = split_words(args);
    let mut parsed = Parsed {
        action: Action::Help(commands::overview()),
        library: None,
        pretty: false,
    };
    let help_word = words.first().is_some_and(|w| w == "help");
    let words = if help_word { &words[1..] } else { &words[..] };
    let found = find(words);
    let command = match (found, words.first()) {
        (Some(command), _) => Some(command),
        (None, None) => None,
        (None, Some(word)) => {
            if commands::is_group(word) {
                if help_word || wants_help(&rest) {
                    parsed.action = Action::Help(commands::group_help(word));
                    return Ok(parsed);
                }
                return Err(CliError::usage(format!(
                    "`{word}` needs a command:\n{}",
                    commands::group_help(word)
                )));
            }
            return Err(CliError::usage(format!(
                "no command `{}`. Run `{PROGRAM} help` for the commands.",
                words.join(" ")
            )));
        }
    };
    let Some(command) = command else {
        // No command: the overview, also for `--help` alone.
        options(&rest, &[], &mut parsed)?;
        return Ok(parsed);
    };
    let used = command.path.len();
    let mut tokens: Vec<String> = words[used..].to_vec();
    tokens.extend(rest);
    if help_word || wants_help(&tokens) {
        parsed.action = Action::Help(commands::command_help(command));
        return Ok(parsed);
    }
    let call = options(&tokens, command.options, &mut parsed)?;
    let mut call = call;
    call.command = command;
    check_count(command, call.positional.len())?;
    parsed.action = Action::Run(call);
    Ok(parsed)
}

/// The words of the command: the leading arguments that are no options, after the options of
/// every command. The rest follows them.
fn split_words(args: &[String]) -> (Vec<String>, Vec<String>) {
    let mut words = Vec::new();
    let mut rest = Vec::new();
    let mut iter = args.iter();
    let mut in_words = true;
    // `help` comes before the words of a command.
    let most = if args.first().is_some_and(|a| a == "help") {
        3
    } else {
        2
    };
    while let Some(arg) = iter.next() {
        if in_words && !arg.starts_with('-') && words.len() < most {
            words.push(arg.clone());
            continue;
        }
        // An option of every command before the words keeps the words going.
        if in_words && (arg == "--library" || arg == "-l") {
            rest.push(arg.clone());
            if let Some(value) = iter.next() {
                rest.push(value.clone());
            }
            continue;
        }
        if in_words && (arg == "--pretty" || arg.starts_with("--library=")) {
            rest.push(arg.clone());
            continue;
        }
        in_words = false;
        rest.push(arg.clone());
    }
    (words, rest)
}

/// The command whose words begin `words`: the longest match.
fn find(words: &[String]) -> Option<&'static Command> {
    let matches = |command: &&Command| {
        command.path.len() <= words.len() && command.path.iter().zip(words).all(|(p, w)| p == w)
    };
    COMMANDS.iter().filter(matches).max_by_key(|c| c.path.len())
}

fn wants_help(tokens: &[String]) -> bool {
    tokens
        .iter()
        .take_while(|t| *t != "--")
        .any(|t| t == "--help" || t == "-h")
}

/// Reads the options of `spec` and of every command from `tokens`; the other tokens are the
/// arguments.
fn options(tokens: &[String], spec: &'static [Opt], parsed: &mut Parsed) -> CliResult<Call> {
    let mut call = Call {
        command: &COMMANDS[0],
        positional: Vec::new(),
        values: Vec::new(),
        flags: Vec::new(),
    };
    let mut iter = tokens.iter();
    let mut only_arguments = false;
    while let Some(token) = iter.next() {
        if only_arguments || !token.starts_with('-') || token == "-" {
            call.positional.push(token.clone());
            continue;
        }
        if token == "--" {
            only_arguments = true;
            continue;
        }
        let (name, inline) = match token.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_owned())),
            _ => (token.as_str(), None),
        };
        let name = match name {
            "-l" => "--library",
            "-h" => "--help",
            other => other,
        };
        let Some(opt) = spec.iter().chain(GLOBAL).find(|o| o.name == name) else {
            return Err(CliError::usage(format!(
                "no option {name} for this command. Run `{PROGRAM} help` with the command for its options."
            )));
        };
        match opt.value {
            None => {
                if inline.is_some() {
                    return Err(CliError::usage(format!("{name} takes no value")));
                }
                match name {
                    "--pretty" => parsed.pretty = true,
                    _ => call.flags.push(opt.name),
                }
            }
            Some(value_name) => {
                let value = match inline {
                    Some(value) => value,
                    None => iter
                        .next()
                        .cloned()
                        .ok_or_else(|| CliError::usage(format!("{name} needs a {value_name}")))?,
                };
                if name == "--library" {
                    parsed.library = Some(value);
                    continue;
                }
                if !opt.repeat && call.values.iter().any(|(n, _)| *n == opt.name) {
                    return Err(CliError::usage(format!("{name} is given twice")));
                }
                call.values.push((opt.name, value));
            }
        }
    }
    Ok(call)
}

/// Checks the number of arguments against the usage of the command: `ID` is one argument,
/// `[ID]` an optional one, and `ID...` one or more.
fn check_count(command: &Command, count: usize) -> CliResult<()> {
    let parts: Vec<&str> = command.args.split_whitespace().collect();
    let required = parts.iter().filter(|p| !p.starts_with('[')).count();
    let many = parts
        .iter()
        .any(|p| p.ends_with("...") || p.ends_with("...]"));
    let fits = count >= required && (many || count <= parts.len());
    if fits {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "usage: {PROGRAM} {} {}",
            command.name(),
            command.args
        )))
    }
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
