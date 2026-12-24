use std::collections::BTreeSet;

use ryn_api::calls::Backend;
use ryn_api::health::Check;
use ryn_api::{BookQuery, LibraryId, LibraryInfo, ReadingStatus};

use crate::args::GLOBAL;
use crate::books::find_library;
use crate::commands::{COMMANDS, Command, Ctx, Opt};
use crate::{CliError, CliResult, Output, PROGRAM};

pub const COMPLETE: &str = "__complete";

/// The most book IDs that a completion gives.
const MAX_BOOKS: usize = 50;

pub fn wanted(args: &[String]) -> bool {
    args.first().is_some_and(|a| a == COMPLETE)
}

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

struct Plan {
    fixed: Vec<Candidate>,
    kinds: Vec<Kind>,
    current: String,
    library: Option<String>,
}

#[derive(Clone, Copy)]
struct Wanted<'a> {
    line: Option<&'a str>,
    variable: Option<&'a str>,
}

impl Wanted<'_> {
    fn find(self, libraries: &[LibraryInfo]) -> CliResult<LibraryId> {
        let library = match (self.line, self.variable) {
            // fish and PowerShell give the value of the word, bash and zsh give the word as typed.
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
    // Before 7.3, PowerShell drops an empty argument, so its script sends two quotes.
    let current = if current == "\"\"" { "" } else { current };
    plan.current = current.to_owned();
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
    if positional.len() == 1 {
        plan.fixed.extend(
            COMMANDS
                .iter()
                .filter(|c| c.path.len() == 2 && c.path[0] == positional[0])
                .filter(|c| c.path[1].starts_with(current))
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

pub(crate) fn needs_libraries(words: &[String]) -> bool {
    plan(words).kinds.iter().any(|kind| kind.needs_libraries())
}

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
        let mut matches = values(kind, &plan.current, library, backend);
        let value = unquoted(&plan.current);
        if matches.is_empty() && value != plan.current {
            matches = values(kind, &value, library, backend);
        }
        found.extend(matches);
    }
    found
}

fn find(positional: &[&str]) -> Option<&'static Command> {
    COMMANDS
        .iter()
        .filter(|c| {
            c.path.len() <= positional.len() && c.path.iter().zip(positional).all(|(p, w)| p == w)
        })
        .max_by_key(|c| c.path.len())
}

pub(crate) fn takes_value(name: &str) -> bool {
    COMMANDS
        .iter()
        .flat_map(|c| c.options.iter())
        .chain(GLOBAL.iter())
        .any(|o| o.name == name && o.value.is_some())
}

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

const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];

fn script(shell: &str) -> Option<String> {
    let text = match shell {
        "bash" => {
            r#"# The completion of readwyn-cli for bash: eval "$(readwyn-cli completions bash)"
_readwyn_cli() {
    local line char word=${COMP_WORDS[COMP_CWORD]}
    local open=${word%"$2"}
    COMPREPLY=()
    # bash replaces only the text after an open quote.
    [[ $open == *[\"\']* && $open != [\"\'] ]] && return
    while IFS= read -r line; do
        line=${line%%$'\t'*}
        case $open in
            \') line=${line//\'/\'\\\'\'} ;;
            \")
                for char in '\' '"' '$' '`'; do line=${line//"$char"/"\\$char"}; done
                line=${line//'!'/'"\!"'} ;;
            *)
                for char in '\' ' ' '"' "'" '$' '`' '&' '|' ';' '(' ')' '<' '>' '*' '?' '[' ']' '{' '}' '!' '#' '~' '^' '=' ':'; do
                    line=${line//"$char"/"\\$char"}
                done ;;
        esac
        # bash adds no closing quote to a word that ends with the quote.
        [[ $open == [\"\'] && $line == *"$open" ]] && line+=$open
        COMPREPLY+=("$line")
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
    $words = @($commandAst.CommandElements | Select-Object -Skip 1 | ForEach-Object {
        if ($_ -is [System.Management.Automation.Language.StringConstantExpressionAst]) { $_.Value } else { $_.ToString() }
    })
    if ($wordToComplete -eq '') { $words += '' }
    $words = @($words -replace '^$', '""')
    & PROGRAM __complete @words 2>$null | ForEach-Object {
        $value, $description = $_ -split "`t", 2
        if (-not $description) { $description = $value }
        # PowerShell takes each of the quotes U+2018 to U+201B as a single quote.
        $text = if ($value -match '^[\w./\\:-]+$') { $value } else { "'" + ($value -replace "['\u2018-\u201b]", '$0$0') + "'" }
        [System.Management.Automation.CompletionResult]::new($text, "$value  $description", 'ParameterValue', $description)
    }
}
"#
        }
        _ => return None,
    };
    Some(text.replace("PROGRAM", PROGRAM))
}

pub(crate) fn completions(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let shell = ctx.arg(0);
    script(shell)
        .map(Output::Text)
        .ok_or_else(|| CliError::usage(format!("no shell {shell}: {}", SHELLS.join(", "))))
}

#[cfg(test)]
#[path = "complete_tests.rs"]
mod tests;
