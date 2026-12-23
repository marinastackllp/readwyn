//! The completion of the shell: `completions SHELL` prints a short script, and the script
//! runs the hidden command `__complete WORDS` on each Tab. The program answers from
//! [`COMMANDS`], so the completion always matches the version of the program.
//!
//! - `completions bash|zsh|fish|powershell` prints a short script. The user adds one line
//!   to the configuration of the shell, and no package installs a file:
//!   - bash: `source <(readwyn-cli completions bash)`
//!   - zsh: `eval "$(readwyn-cli completions zsh)"`
//!   - fish: `readwyn-cli completions fish | source`
//!   - PowerShell: `readwyn-cli completions powershell | Out-String | Invoke-Expression`
//! - On each Tab, the script runs `readwyn-cli __complete WORDS`: the words after the
//!   program, the last one the word under the cursor (empty after a space). `__complete`
//!   is in no help and in no table: it is no command of [`COMMANDS`].
//! - The answer has one candidate on each line: the value, a tab, and a description, if
//!   any ([`Candidate`]).
//! - The program completes the first word, the second word of a group, the options of the
//!   command and of every command, and these values: the library names, the shelves, the
//!   smart shelves, the statuses, the kinds of `facets`, the device folders and the known
//!   e-readers, the services, the job IDs, the checks of Library health, the levels, the
//!   dictionaries, the fixed values of the options (`--sort`, `--kind`, `--format`, and
//!   others), and the book IDs with their titles. A book matches by the start of its ID or
//!   by a part of its title: `book show moby<Tab>` gives `1234`, a tab, and `Moby-Dick`.
//!   At most [`MAX_BOOKS`] books come.
//! - The books, the shelves, and the smart shelves come from the library that the command
//!   works on ([`Wanted`]): each library has its own book IDs, so an ID of another library
//!   names another book.
//! - A completion of a command, an option, or a fixed value opens no library. A
//!   completion that needs the libraries ([`needs_libraries`]) connects in a thread and
//!   waits at most 1 s (`COMPLETE_WAIT` of the crate root). After 1 s, it gives no values
//!   of the libraries. The connection can start the command host, as any command does, so
//!   the next Tab gets the values.
//! - bash shows the values only; zsh and PowerShell show each value with its description;
//!   fish shows the descriptions, and filters the values by the start of the word.

use std::collections::BTreeSet;

use ryn_api::calls::Backend;
use ryn_api::health::Check;
use ryn_api::{BookQuery, LibraryId, LibraryInfo, ReadingStatus};

use crate::args::GLOBAL;
use crate::books::find_library;
use crate::commands::{COMMANDS, Command, Ctx, Opt};
use crate::{CliError, CliResult, Output, PROGRAM};

/// The hidden command of the scripts.
pub const COMPLETE: &str = "__complete";

/// The most book IDs that a completion gives.
const MAX_BOOKS: usize = 50;

/// True if the command line is `__complete WORDS`.
pub fn wanted(args: &[String]) -> bool {
    args.first().is_some_and(|a| a == COMPLETE)
}

/// One answer of a completion: the value, and a description that a shell can show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub value: String,
    pub description: Option<String>,
}

impl Candidate {
    fn plain(value: impl Into<String>) -> Candidate {
        Candidate {
            value: value.into(),
            description: None,
        }
    }

    fn described(value: impl Into<String>, description: impl Into<String>) -> Candidate {
        Candidate {
            value: value.into(),
            description: Some(description.into()),
        }
    }

    /// The line of the answer: the value, a tab, and the description.
    pub fn line(&self) -> String {
        match &self.description {
            Some(description) => format!("{}\t{}", self.value, one_line(description)),
            None => self.value.clone(),
        }
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a word of the command line is: the values that complete it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Book,
    Library,
    Shelf,
    SmartShelf,
    Status,
    Facet,
    DeviceFolder,
    Device,
    Service,
    Job,
    Check,
    Level,
    Dictionary,
    Static(&'static [&'static str]),
    Nothing,
}

impl Kind {
    /// True if the values come from the libraries.
    fn needs_libraries(self) -> bool {
        !matches!(
            self,
            Kind::Status
                | Kind::Facet
                | Kind::Check
                | Kind::Level
                | Kind::Static(_)
                | Kind::Nothing
        )
    }
}

/// The kind of the value of option `option` of `command`.
fn option_kind(command: Option<&Command>, option: &Opt) -> Kind {
    let group = command.map_or("", |c| c.path[0]);
    match (option.name, option.value.unwrap_or_default()) {
        (_, "ID" | "KEEP") => Kind::Book,
        ("--library" | "--into", _) => Kind::Library,
        ("--shelf", _) => Kind::Shelf,
        ("--smart-shelf", _) => Kind::SmartShelf,
        ("--status", _) => Kind::Status,
        ("--device", "FOLDER") => Kind::DeviceFolder,
        ("--device", _) => Kind::Device,
        ("--level", _) => Kind::Level,
        ("--sort", _) => Kind::Static(&[
            "added",
            "title",
            "author",
            "rating",
            "last-read",
            "progress",
        ]),
        ("--kind", _) => Kind::Static(&["ebook", "comic"]),
        ("--format", _) => Kind::Static(&["markdown", "plain"]),
        ("--color", _) => Kind::Static(&["yellow", "pink", "blue", "green"]),
        ("--direction", _) => Kind::Static(&["from-device", "to-device"]),
        ("--range", _) => Kind::Static(&["week", "month", "year", "all"]),
        ("--if-matched", _) => Kind::Static(&["add-to", "new", "skip"]),
        ("--field", _) if group == "details" => Kind::Static(&[
            "cover",
            "description",
            "isbn",
            "publisher",
            "published",
            "language",
            "genre",
            "pages",
        ]),
        ("--skip-finished" | "--kepub" | "--merge", _) => Kind::Static(&["on", "off"]),
        _ => Kind::Nothing,
    }
}

/// The kind of argument `name` (of the usage, without `[`, `]`, and `...`) of `command`.
fn argument_kind(command: &Command, name: &str) -> Kind {
    match (command.path, name) {
        (_, "ID" | "KEEP" | "GROUP") => Kind::Book,
        (_, "LIBRARY") => Kind::Library,
        (_, "SHELF") => Kind::Shelf,
        (["smart-shelf", ..], "NAME") => Kind::SmartShelf,
        (["dictionary", ..], "NAME") => Kind::Dictionary,
        (_, "STATUS") => Kind::Status,
        (_, "KIND") => Kind::Facet,
        (_, "SERVICE") => Kind::Service,
        (_, "JOB") => Kind::Job,
        (_, "CHECK" | "FINDING") => Kind::Check,
        (_, "LEVEL") => Kind::Level,
        (_, "SHELL") => Kind::Static(SHELLS),
        _ => Kind::Nothing,
    }
}

/// What completes the last word of a command line: the fixed candidates (commands and
/// options), the kind of the values, and the library that the line names.
struct Plan {
    fixed: Vec<Candidate>,
    kinds: Vec<Kind>,
    current: String,
    /// The value of the last `--library` or `-l` before the last word, as the shell gives it.
    library: Option<String>,
}

/// The library of a completion, as `Ctx::library` finds the library of a command:
/// `--library` of the line, else `READWYN_LIBRARY`, else the first library. A name of no
/// library gives no values, never the values of another library.
#[derive(Clone, Copy)]
struct Wanted<'a> {
    line: Option<&'a str>,
    variable: Option<&'a str>,
}

impl Wanted<'_> {
    fn find(self, libraries: &[LibraryInfo]) -> CliResult<LibraryId> {
        let library = match (self.line, self.variable) {
            // fish gives the value of the word, the other shells give the word as typed.
            (Some(word), _) => find_library(libraries, word)
                .or_else(|_| find_library(libraries, &unquoted(word)))?,
            (None, Some(name)) => find_library(libraries, name)?,
            (None, None) => libraries
                .first()
                .cloned()
                .ok_or_else(|| CliError::not_found("there is no library"))?,
        };
        Ok(library.id)
    }
}

/// The value of `word` of a command line: without the quotes and the backslashes of the
/// shell. A variable of the shell stays as it is.
fn unquoted(word: &str) -> String {
    let mut value = String::new();
    let mut quote = None;
    let mut chars = word.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), _) if open == c => quote = None,
            (None, '\\') => value.extend(chars.next()),
            (Some('"'), '\\') => {
                value.push(chars.next_if(|c| "\"\\$`".contains(*c)).unwrap_or(c));
            }
            _ => value.push(c),
        }
    }
    value
}

/// The plan of the last word of `words`: the word that the user completes. The words before
/// it choose the command and the place.
fn plan(words: &[String]) -> Plan {
    let mut plan = Plan {
        fixed: Vec::new(),
        kinds: Vec::new(),
        current: String::new(),
        library: None,
    };
    let Some((current, before)) = words.split_last() else {
        plan.fixed = first_words("");
        return plan;
    };
    plan.current = current.clone();
    // The positional words, and the option whose value the current word is.
    let mut positional: Vec<&str> = Vec::new();
    let mut value_of: Option<&str> = None;
    for word in before {
        let word = match word.as_str() {
            "-l" => "--library",
            other => other,
        };
        if let Some(option) = value_of {
            // bash gives `--library=Work` as three words: `--library`, `=`, and `Work`.
            if word == "=" {
                continue;
            }
            if option == "--library" {
                plan.library = Some(word.to_owned());
            }
            value_of = None;
            continue;
        }
        if word.starts_with('-') {
            if let Some(library) = word.strip_prefix("--library=") {
                plan.library = Some(library.to_owned());
            } else if !word.contains('=') && takes_value(word) {
                value_of = Some(word);
            }
            continue;
        }
        positional.push(word);
    }
    let positional = match positional.first() {
        Some(&"help") => &positional[1..],
        _ => &positional[..],
    };
    let command = find(positional);
    if let Some(option) = value_of {
        let found = command
            .into_iter()
            .flat_map(|c| c.options.iter())
            .chain(GLOBAL.iter())
            .find(|o| o.name == option);
        if let Some(found) = found {
            plan.kinds.push(option_kind(command, found));
        }
        return plan;
    }
    if current.starts_with('-') {
        plan.fixed = options(command, current);
        return plan;
    }
    if positional.is_empty() {
        plan.fixed = first_words(current);
        return plan;
    }
    // The second word of a group: `book sh<Tab>`.
    if positional.len() == 1 {
        plan.fixed.extend(
            COMMANDS
                .iter()
                .filter(|c| c.path.len() == 2 && c.path[0] == positional[0])
                .filter(|c| c.path[1].starts_with(current.as_str()))
                .map(|c| Candidate::described(c.path[1], c.summary)),
        );
    }
    if let Some(command) = command {
        let index = positional.len() - command.path.len();
        plan.kinds = arguments(command, index)
            .into_iter()
            .map(|name| argument_kind(command, name))
            .collect();
    }
    plan
}

/// True if the completion of `words` needs the libraries: a book, a shelf, a library.
pub(crate) fn needs_libraries(words: &[String]) -> bool {
    plan(words).kinds.iter().any(|kind| kind.needs_libraries())
}

/// The candidates of the last word of `words`. `variable` is the library of
/// `READWYN_LIBRARY`. Without `backend`, the values of the libraries are left out.
pub(crate) fn candidates(
    words: &[String],
    variable: Option<&str>,
    backend: Option<&dyn Backend>,
) -> Vec<Candidate> {
    let plan = plan(words);
    let library = Wanted {
        line: plan.library.as_deref(),
        variable,
    };
    let mut found = plan.fixed;
    for kind in plan.kinds {
        found.extend(values(kind, &plan.current, library, backend));
    }
    found
}

/// The command of the longest match of `positional`.
fn find(positional: &[&str]) -> Option<&'static Command> {
    COMMANDS
        .iter()
        .filter(|c| {
            c.path.len() <= positional.len() && c.path.iter().zip(positional).all(|(p, w)| p == w)
        })
        .max_by_key(|c| c.path.len())
}

/// True if option `name` takes a value in some command or in every command.
fn takes_value(name: &str) -> bool {
    COMMANDS
        .iter()
        .flat_map(|c| c.options.iter())
        .chain(GLOBAL.iter())
        .any(|o| o.name == name && o.value.is_some())
}

/// The names that argument `index` of the usage of `command` can have. An argument with
/// `...` repeats, so after it a word is either another one of it or one of the arguments
/// that follow it: in `ID... [STATUS]`, the third word is an ID or the status.
fn arguments(command: &Command, index: usize) -> Vec<&'static str> {
    let parts: Vec<&'static str> = command
        .args
        .split_whitespace()
        .map(|part| {
            part.trim_start_matches('[')
                .trim_end_matches(']')
                .trim_end_matches("...")
        })
        .collect();
    let repeats = command
        .args
        .split_whitespace()
        .position(|part| part.contains("..."));
    match repeats {
        Some(at) if index >= at => {
            let after = (at + 1..=index.min(parts.len().saturating_sub(1)))
                .filter_map(|i| parts.get(i).copied());
            std::iter::once(parts[at]).chain(after).collect()
        }
        _ => parts.get(index).copied().into_iter().collect(),
    }
}

fn first_words(current: &str) -> Vec<Candidate> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for command in COMMANDS {
        let word = command.path[0];
        if word.starts_with(current) && seen.insert(word) {
            let description = if command.path.len() == 1 {
                command.summary
            } else {
                ""
            };
            found.push(if description.is_empty() {
                Candidate::plain(word)
            } else {
                Candidate::described(word, description)
            });
        }
    }
    if "help".starts_with(current) {
        found.push(Candidate::described(
            "help",
            "The help of the program or of a command.",
        ));
    }
    found
}

fn options(command: Option<&Command>, current: &str) -> Vec<Candidate> {
    command
        .into_iter()
        .flat_map(|c| c.options.iter())
        .chain(GLOBAL.iter())
        .filter(|o| o.name.starts_with(current))
        .map(|o| Candidate::described(o.name, o.help))
        .collect()
}

/// The values of `kind` that complete `current`.
fn values(
    kind: Kind,
    current: &str,
    library: Wanted<'_>,
    backend: Option<&dyn Backend>,
) -> Vec<Candidate> {
    let starts = |value: &str| value.to_lowercase().starts_with(&current.to_lowercase());
    let fixed = |list: Vec<String>| -> Vec<Candidate> {
        list.into_iter()
            .filter(|v| starts(v))
            .map(Candidate::plain)
            .collect()
    };
    match kind {
        Kind::Status => {
            let mut all: Vec<String> = ReadingStatus::ALL
                .iter()
                .map(|s| s.as_str().to_owned())
                .collect();
            all.push("none".into());
            return fixed(all);
        }
        Kind::Facet => {
            return fixed(
                [
                    "statuses",
                    "shelves",
                    "authors",
                    "series",
                    "languages",
                    "kinds",
                    "genres",
                    "tags",
                ]
                .map(str::to_owned)
                .to_vec(),
            );
        }
        Kind::Check => {
            return fixed(
                Check::ALL
                    .iter()
                    .map(|c| {
                        crate::json::value(c)
                            .as_str()
                            .unwrap_or_default()
                            .to_owned()
                    })
                    .collect(),
            );
        }
        Kind::Level => return fixed(["guest", "reading", "admin"].map(str::to_owned).to_vec()),
        Kind::Static(list) => return fixed(list.iter().map(|v| (*v).to_owned()).collect()),
        Kind::Nothing => return Vec::new(),
        _ => {}
    }
    let Some(api) = backend.filter(|_| kind.needs_libraries()) else {
        return Vec::new();
    };
    library_values(api, kind, current, library).unwrap_or_default()
}

/// The values of `kind` that come from the libraries.
fn library_values(
    api: &dyn Backend,
    kind: Kind,
    current: &str,
    library: Wanted<'_>,
) -> CliResult<Vec<Candidate>> {
    let lower = current.to_lowercase();
    let starts = |value: &str| value.to_lowercase().starts_with(&lower);
    let library = || library.find(&api.libraries()?);
    Ok(match kind {
        Kind::Book => {
            let rows = api.list_books(&library()?, &BookQuery::default())?;
            rows.iter()
                .filter(|row| {
                    current.is_empty()
                        || row.id.0.to_string().starts_with(current)
                        || row.title.to_lowercase().contains(&lower)
                })
                .take(MAX_BOOKS)
                .map(|row| Candidate::described(row.id.0.to_string(), &row.title))
                .collect()
        }
        Kind::Library => api
            .libraries()?
            .into_iter()
            .filter(|l| starts(&l.name))
            .map(|l| Candidate::plain(l.name))
            .collect(),
        Kind::Shelf => api
            .facets(&library()?)?
            .shelves
            .into_iter()
            .filter(|s| starts(&s.value))
            .map(|s| Candidate::plain(s.value))
            .collect(),
        Kind::SmartShelf => api
            .facets(&library()?)?
            .smart_shelves
            .into_iter()
            .filter(|s| starts(&s.name))
            .map(|s| Candidate::plain(s.name))
            .collect(),
        Kind::DeviceFolder => api
            .detect_devices()?
            .into_iter()
            .map(|d| d.mount_point.to_string_lossy().into_owned())
            .filter(|folder| starts(folder))
            .map(Candidate::plain)
            .collect(),
        Kind::Device => api
            .known_devices()?
            .into_iter()
            .filter(|d| starts(&d.key) || starts(&d.name))
            .map(|d| Candidate::described(d.key, d.name))
            .collect(),
        Kind::Service => api
            .services()?
            .into_iter()
            .filter(|s| starts(&s.id))
            .map(|s| Candidate::described(s.id, s.name))
            .collect(),
        Kind::Job => api
            .jobs()?
            .into_iter()
            .map(|j| {
                let kind = crate::json::value(&j.kind);
                (
                    j.id.0.to_string(),
                    kind.as_str().unwrap_or("job").to_owned(),
                )
            })
            .filter(|(id, _)| starts(id))
            .map(|(id, kind)| Candidate::described(id, kind))
            .collect(),
        Kind::Dictionary => api
            .dictionaries()?
            .into_iter()
            .filter(|d| starts(&d.name))
            .map(|d| Candidate::plain(d.name))
            .collect(),
        _ => Vec::new(),
    })
}

/// The shells of `completions`.
const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];

/// The script of `shell`. Each script runs `readwyn-cli __complete` with the words before
/// the cursor and the word under it, and reads one candidate on each line: the value, a tab,
/// and a description.
fn script(shell: &str) -> Option<String> {
    let text = match shell {
        "bash" => {
            r#"# The completion of readwyn-cli for bash: source <(readwyn-cli completions bash)
_readwyn_cli() {
    local IFS=$'\n'
    local line
    COMPREPLY=()
    while IFS= read -r line; do
        COMPREPLY+=("${line%%$'\t'*}")
    done < <(PROGRAM __complete "${COMP_WORDS[@]:1:COMP_CWORD}" 2>/dev/null)
}
complete -o default -F _readwyn_cli PROGRAM
"#
        }
        "zsh" => {
            r#"# The completion of readwyn-cli for zsh: eval "$(readwyn-cli completions zsh)"
_readwyn_cli() {
    local -a values descriptions
    local line
    for line in "${(@f)$(PROGRAM __complete "${(@)words[2,CURRENT]}" 2>/dev/null)}"; do
        [[ -z $line ]] && continue
        values+=("${line%%$'\t'*}")
        descriptions+=("${line/$'\t'/  }")
    done
    compadd -U -l -d descriptions -a values
}
(( $+functions[compdef] )) || { autoload -Uz compinit && compinit -i; }
compdef _readwyn_cli PROGRAM
"#
        }
        "fish" => {
            r#"# The completion of readwyn-cli for fish: readwyn-cli completions fish | source
complete -c PROGRAM -f -a '(PROGRAM __complete (commandline -opc)[2..-1] (commandline -ct) 2>/dev/null)'
"#
        }
        "powershell" => {
            r#"# The completion of readwyn-cli for PowerShell: readwyn-cli completions powershell | Out-String | Invoke-Expression
Register-ArgumentCompleter -Native -CommandName PROGRAM -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $words = @($commandAst.CommandElements | Select-Object -Skip 1 | ForEach-Object { $_.ToString() })
    if ($wordToComplete -eq '') { $words += '""' }
    & PROGRAM __complete @words 2>$null | ForEach-Object {
        $value, $description = $_ -split "`t", 2
        if (-not $description) { $description = $value }
        [System.Management.Automation.CompletionResult]::new($value, "$value  $description", 'ParameterValue', $description)
    }
}
"#
        }
        _ => return None,
    };
    Some(text.replace("PROGRAM", PROGRAM))
}

/// `completions SHELL` (the module doc). It runs without the libraries.
pub(crate) fn completions(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let shell = ctx.arg(0);
    script(shell)
        .map(Output::Text)
        .ok_or_else(|| CliError::usage(format!("no shell {shell}: {}", SHELLS.join(", "))))
}

#[cfg(test)]
#[path = "complete_tests.rs"]
mod tests;
