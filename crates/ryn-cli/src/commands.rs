//! The commands of `readwyn-cli`: their words, arguments, options, and help, and the context
//! that a command runs in. The help and the manual page name each command
//! (`tests/program.rs`).

use std::io::Write;
use std::str::FromStr;
use std::time::{Duration, Instant};

use ryn_api::calls::Backend;
use ryn_api::{BookId, Job, JobId, JobState, LibraryInfo};

use crate::args::{Call, GLOBAL};
use crate::{
    CliError, CliResult, Env, Output, PROGRAM, books, comics, complete, details, devices, extras,
    health, other, reading, remote, smart,
};

/// A command: its words (`book edit`), its arguments, its options, and its run.
pub struct Command {
    pub path: &'static [&'static str],
    /// The arguments in the usage: `ID` one, `[ID]` optional, `ID...` one or more.
    pub args: &'static str,
    pub summary: &'static str,
    pub options: &'static [Opt],
    pub(crate) run: fn(&mut Ctx<'_>) -> CliResult<Output>,
}

impl Command {
    /// The words of the command, for example `book edit`.
    pub fn name(&self) -> String {
        self.path.join(" ")
    }
}

/// An option of a command.
pub struct Opt {
    pub name: &'static str,
    /// The name of its value in the help; `None` for a flag.
    pub value: Option<&'static str>,
    /// True if the option can be given more than once.
    pub repeat: bool,
    pub help: &'static str,
}

impl Opt {
    pub const fn flag(name: &'static str, help: &'static str) -> Opt {
        Opt {
            name,
            value: None,
            repeat: false,
            help,
        }
    }

    pub const fn value(name: &'static str, value: &'static str, help: &'static str) -> Opt {
        Opt {
            name,
            value: Some(value),
            repeat: false,
            help,
        }
    }

    pub const fn many(name: &'static str, value: &'static str, help: &'static str) -> Opt {
        Opt {
            name,
            value: Some(value),
            repeat: true,
            help,
        }
    }
}

/// What a command runs with.
pub(crate) struct Ctx<'a> {
    pub backend: Option<&'a dyn Backend>,
    pub env: &'a Env,
    pub call: &'a Call,
    /// The library of `--library` or of `READWYN_LIBRARY`.
    pub library: Option<String>,
}

impl<'a> Ctx<'a> {
    pub fn api(&self) -> CliResult<&'a dyn Backend> {
        self.backend
            .ok_or_else(|| CliError::usage("this command needs the libraries"))
    }

    /// Argument `index`. The parser checked the count of the required arguments.
    pub fn arg(&self, index: usize) -> &str {
        self.call
            .positional
            .get(index)
            .map(String::as_str)
            .unwrap_or_default()
    }

    pub fn opt_arg(&self, index: usize) -> Option<&str> {
        self.call.positional.get(index).map(String::as_str)
    }

    pub fn args_from(&self, index: usize) -> &[String] {
        self.call.positional.get(index..).unwrap_or_default()
    }

    pub fn value(&self, name: &str) -> Option<&str> {
        self.call
            .values
            .iter()
            .rev()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn values(&self, name: &str) -> Vec<&str> {
        self.call
            .values
            .iter()
            .filter(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
            .collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.call.values.iter().any(|(n, _)| *n == name)
    }

    pub fn flag(&self, name: &str) -> bool {
        self.call.flags.contains(&name)
    }

    /// The value of option `name` as a number, if it is given.
    pub fn number<T: FromStr>(&self, name: &str) -> CliResult<Option<T>> {
        self.value(name)
            .map(|text| {
                text.parse()
                    .map_err(|_| CliError::usage(format!("{name} {text} is not a number")))
            })
            .transpose()
    }

    /// The library of the command: `--library`, else `READWYN_LIBRARY`, else the first
    /// library.
    pub fn library(&self) -> CliResult<LibraryInfo> {
        let libraries = self.api()?.libraries()?;
        match &self.library {
            Some(wanted) => books::find_library(&libraries, wanted),
            None => libraries
                .into_iter()
                .next()
                .ok_or_else(|| CliError::not_found("there is no library")),
        }
    }

    /// The book of argument `index`.
    pub fn book(&self, index: usize) -> CliResult<BookId> {
        book_id(self.arg(index))
    }

    /// The books of the arguments from `index` on. `-` reads the IDs from the standard
    /// input ([`read_ids`]).
    pub fn books_from(&self, index: usize) -> CliResult<Vec<BookId>> {
        self.books_in(self.args_from(index))
    }

    /// The books of `args`: book IDs, or `-` for the IDs of the standard input. A book that
    /// repeats counts once.
    pub fn books_in(&self, args: &[String]) -> CliResult<Vec<BookId>> {
        let mut books = Vec::new();
        for arg in args {
            let more = if arg == "-" {
                read_ids(&self.input()?)?
            } else {
                vec![book_id(arg)?]
            };
            for book in more {
                if !books.contains(&book) {
                    books.push(book);
                }
            }
        }
        if books.is_empty() {
            return Err(CliError::usage(
                "no book ID: give one or more, or - with IDs on the standard input",
            ));
        }
        Ok(books)
    }

    /// The standard input as text: `Env::input` of a test, else the input of the process.
    pub fn input(&self) -> CliResult<String> {
        if let Some(text) = &self.env.input {
            return Ok(text.clone());
        }
        let mut text = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
            .map_err(|e| CliError::usage(format!("cannot read the standard input: {e}")))?;
        Ok(text)
    }

    /// The text of `file`, or of the standard input if `file` is `-`.
    pub fn file_or_input(&self, file: &str) -> CliResult<String> {
        if file == "-" {
            return self.input();
        }
        let path = std::path::Path::new(file);
        crate::user_files::open(path);
        std::fs::read_to_string(path).map_err(|e| {
            let other = CliError::not_found(format!("cannot read {file}: {e}"));
            crate::user_files::error(path, &e, other)
        })
    }

    /// The book of option `name`, if it is given.
    pub fn book_option(&self, name: &str) -> CliResult<Option<BookId>> {
        self.value(name).map(book_id).transpose()
    }

    /// The limit of `--timeout SECONDS`, if it is given.
    pub fn timeout(&self) -> CliResult<Option<Duration>> {
        let Some(seconds) = self.number::<f64>("--timeout")? else {
            return Ok(None);
        };
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(CliError::usage(
                "--timeout takes a number of seconds, 0 or more",
            ));
        }
        Ok(Some(Duration::from_secs_f64(seconds)))
    }

    /// Waits until `step` gives [`Waited::Done`], and runs `step` every 500 ms. With
    /// `--timeout`, the wait fails with the kind `timeout` and the message `again` at the
    /// limit; the work goes on. If the standard error is a terminal, the line of
    /// [`Waited::Running`] shows there.
    pub fn wait_for<T>(
        &self,
        again: &str,
        mut step: impl FnMut() -> CliResult<Waited<T>>,
    ) -> CliResult<T> {
        let deadline = self.timeout()?.map(|limit| Instant::now() + limit);
        let mut shown = false;
        loop {
            let line = match step() {
                Ok(Waited::Running(line)) => line,
                done => {
                    if shown {
                        eprintln!();
                    }
                    return done.and_then(|waited| match waited {
                        Waited::Done(value) => Ok(value),
                        Waited::Running(line) => Err(CliError::timeout(line)),
                    });
                }
            };
            if self.env.progress {
                let mut err = std::io::stderr().lock();
                let _ = write!(err, "\r{line}  ");
                let _ = err.flush();
                shown = true;
            }
            let now = Instant::now();
            if let Some(deadline) = deadline
                && now >= deadline
            {
                if shown {
                    eprintln!();
                }
                return Err(CliError::timeout(again));
            }
            let step = Duration::from_millis(500);
            let step = deadline.map_or(step, |d| step.min(d.saturating_duration_since(now)));
            std::thread::sleep(step);
        }
    }

    /// Waits until job `id` ends, and returns it ([`Ctx::wait_for`]).
    ///
    /// `job wait` and each command that waits for its job take `--timeout SECONDS`. At the
    /// limit, the command fails with the kind `timeout` (exit status 6). The job goes on,
    /// and the message names `job wait JOB`. If the standard error is a terminal, the wait
    /// writes the progress of the job there on one line: the kind, the percent, and the
    /// count.
    pub fn wait_job(&self, id: JobId) -> CliResult<Job> {
        let api = self.api()?;
        let again = format!(
            "job {} still runs at the limit of --timeout; it goes on. `{PROGRAM} job wait {}` waits again.",
            id.0, id.0
        );
        self.wait_for(&again, || {
            let job = api
                .jobs()?
                .into_iter()
                .find(|j| j.id == id)
                .ok_or_else(|| CliError::not_found(format!("no job {}", id.0)))?;
            if job.state != JobState::Running {
                return Ok(Waited::Done(job));
            }
            let kind = crate::json::value(&job.kind);
            let kind = kind.as_str().unwrap_or("job");
            Ok(Waited::Running(format!(
                "{kind} {}: {}% ({} of {})",
                id.0, job.percent, job.done, job.total
            )))
        })
    }

    /// The job that a command started: at once with `--no-wait`, else at its end
    /// ([`Ctx::wait_job`]). A command that starts a job (`import calibre`) prints it so. The
    /// job goes on after the command ends.
    pub fn job_result(&self, job: Job) -> CliResult<Output> {
        let job = if self.flag("--no-wait") {
            job
        } else {
            self.wait_job(job.id)?
        };
        Ok(Output::Json(crate::json::value(&job)))
    }

    /// A command that removes or deletes (`library delete`, `book remove`, `shelf delete`,
    /// and others) runs only with `--yes`. Without it, the command is a usage error and
    /// changes nothing: each command calls this before its change.
    pub fn require_yes(&self, what: &str) -> CliResult<()> {
        if self.flag("--yes") {
            Ok(())
        } else {
            Err(CliError::usage(format!(
                "this {what} cannot be undone: add --yes to do it"
            )))
        }
    }
}

/// A step of [`Ctx::wait_for`]: the result, or the line of the progress.
pub(crate) enum Waited<T> {
    Done(T),
    Running(String),
}

/// The book IDs of `text`: one ID on each line, a JSON array of IDs or of objects with
/// `id`, or JSON objects with `id`, one on each line (the output of `--jsonl`). So the
/// output of `--jsonl` goes into a command that takes `-` in place of the IDs:
/// `readwyn-cli books --status none --jsonl | readwyn-cli book status - to-read`. An input
/// without an ID is a usage error.
pub(crate) fn read_ids(text: &str) -> CliResult<Vec<BookId>> {
    let from_json = |value: &serde_json::Value| -> CliResult<BookId> {
        let id = match value {
            serde_json::Value::Object(map) => map.get("id"),
            other => Some(other),
        };
        id.and_then(serde_json::Value::as_u64)
            .map(BookId)
            .ok_or_else(|| CliError::usage(format!("no book ID in {value} of the standard input")))
    };
    let trimmed = text.trim();
    if trimmed.starts_with('[') {
        let list: Vec<serde_json::Value> = serde_json::from_str(trimmed).map_err(|e| {
            CliError::usage(format!("the standard input is no JSON array of IDs: {e}"))
        })?;
        return list.iter().map(from_json).collect();
    }
    trimmed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            if line.starts_with('{') {
                let value: serde_json::Value = serde_json::from_str(line).map_err(|e| {
                    CliError::usage(format!(
                        "the standard input has a line that is no JSON: {e}"
                    ))
                })?;
                from_json(&value)
            } else {
                book_id(line)
            }
        })
        .collect()
}

/// The value of `all` whose serde name is `text`. Another name is a usage error that names
/// the values.
pub(crate) fn choice<T: serde::Serialize + Clone>(
    text: &str,
    all: &[T],
    what: &str,
) -> CliResult<T> {
    let name = |value: &T| {
        crate::json::value(value)
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    all.iter()
        .find(|v| name(v) == text)
        .cloned()
        .ok_or_else(|| {
            let names: Vec<String> = all.iter().map(name).collect();
            CliError::usage(format!("no {what} {text}: {}", names.join(", ")))
        })
}

/// A book ID: a number. A name that is not a number is a usage error that names
/// `books --search TEXT`.
pub(crate) fn book_id(text: &str) -> CliResult<BookId> {
    text.parse().map(BookId).map_err(|_| {
        CliError::usage(format!(
            "{text} is not a book ID. Find the ID with `{PROGRAM} books --search TEXT`."
        ))
    })
}

const IF_MATCHED: Opt = Opt::value(
    "--if-matched",
    "ACTION",
    "What to do with a file that looks like a book of the library: add-to (another format of that book), new, or skip. add-to skips a file if the book has its format already. A skipped file stays in `review`. Without this option, each such file waits in `review`.",
);

pub(crate) const YES: Opt = Opt::flag("--yes", "Does it: the change cannot be undone.");
const JSON: Opt = Opt::flag("--json", "Prints JSON instead of the text.");
pub(crate) const WAIT: Opt = Opt::flag(
    "--no-wait",
    "Returns at once with the job. Without it, the command waits for the end of the job. The job goes on after the command ends.",
);
pub(crate) const TIMEOUT: Opt = Opt::value(
    "--timeout",
    "SECONDS",
    "Waits at most SECONDS. At the limit, the command fails with the kind timeout, and the job goes on.",
);
pub(crate) use crate::lists::{FIELDS, JSONL};
const RULES: Opt = Opt::value(
    "--rules",
    "FILE",
    "The rules as JSON, as `smart-shelf show` prints them. - reads them from the standard input.",
);
const WAIT_WORK: Opt = Opt::flag(
    "--no-wait",
    "Returns at once. Without it, the command waits until the work ends. The work goes on after the command ends.",
);
const TIMEOUT_WORK: Opt = Opt::value(
    "--timeout",
    "SECONDS",
    "Waits at most SECONDS. At the limit, the command fails with the kind timeout, and the work goes on.",
);
const KNOWN_DEVICE: Opt = Opt::value(
    "--device",
    "DEVICE",
    "The e-reader: its key, its name, or the folder where it is mounted. By default, the first e-reader that is connected.",
);
const APPLY: Opt = Opt::flag(
    "--apply",
    "Makes the changes. Without it, the command only shows them.",
);
const FILE_OF: Opt = Opt::many(
    "--file",
    "FORMAT=ID",
    "For a format that more than one book has: the book whose file the kept book keeps, for example epub=42.",
);
const DEVICE: Opt = Opt::value(
    "--device",
    "FOLDER",
    "The e-reader, by the folder where it is mounted. By default, the first e-reader.",
);

/// Every command, in the order of the help.
pub static COMMANDS: &[Command] = &[
    Command {
        path: &["status"],
        args: "",
        summary: "The state: the version, the process that holds the libraries, the connection, and the libraries.",
        options: &[],
        run: other::status,
    },
    Command {
        path: &["host", "stop"],
        args: "",
        summary: "Stops the command host at once, if it holds the libraries. It starts none.",
        options: &[],
        run: other::host_stop,
    },
    Command {
        path: &["completions"],
        args: "SHELL",
        summary: "Prints the completion script of a shell: bash, zsh, fish, or powershell. Add `source <(readwyn-cli completions bash)` to ~/.bashrc, for example.",
        options: &[],
        run: complete::completions,
    },
    Command {
        path: &["version"],
        args: "",
        summary: "The version of Readwyn.",
        options: &[],
        run: other::version,
    },
    // The libraries.
    Command {
        path: &["libraries"],
        args: "",
        summary: "The libraries, with the number of books of each.",
        options: &[FIELDS, JSONL],
        run: books::libraries,
    },
    Command {
        path: &["library", "create"],
        args: "NAME",
        summary: "Makes a library.",
        options: &[],
        run: books::library_create,
    },
    Command {
        path: &["library", "rename"],
        args: "LIBRARY NAME",
        summary: "Gives a library a new name.",
        options: &[],
        run: books::library_rename,
    },
    Command {
        path: &["library", "delete"],
        args: "LIBRARY",
        summary: "Deletes a library with its books and their reading data.",
        options: &[YES],
        run: books::library_delete,
    },
    Command {
        path: &["library", "order"],
        args: "LIBRARY...",
        summary: "Sets the order of the libraries: these first, in this order.",
        options: &[],
        run: health::library_order,
    },
    Command {
        path: &["library", "check"],
        args: "",
        summary: "Reads the book files that Library health did not check yet, for the checks of the files.",
        options: &[],
        run: health::library_check,
    },
    Command {
        path: &["library", "compact"],
        args: "",
        summary: "Compacts the storage of the library, as a job.",
        options: &[WAIT, TIMEOUT],
        run: health::library_compact,
    },
    Command {
        path: &["library", "convert"],
        args: "",
        summary: "Converts each book of the library in an older format (MOBI, AZW3, PDF, OEB, EPUB 2) to EPUB 3.",
        options: &[],
        run: extras::library_convert,
    },
    // The books.
    Command {
        path: &["books"],
        args: "",
        summary: "The books of the library. The filters narrow the list.",
        options: &[
            Opt::value(
                "--search",
                "TEXT",
                "A part of the title, an author, or the series.",
            ),
            Opt::value(
                "--status",
                "STATUS",
                "to-read, next-up, currently-reading, read, did-not-finish, or none.",
            ),
            Opt::many(
                "--shelf",
                "SHELF",
                "A shelf. A book on any of the shelves matches.",
            ),
            Opt::many(
                "--author",
                "NAME",
                "An author. A book of any of the authors matches.",
            ),
            Opt::many(
                "--smart-shelf",
                "NAME",
                "A smart shelf, by its name or ID. A book on any of the smart shelves matches.",
            ),
            Opt::value("--series", "NAME", "A series."),
            Opt::many(
                "--tag",
                "TAG",
                "A tag. A book with any of the tags matches.",
            ),
            Opt::value("--language", "CODE", "A language, for example eng."),
            Opt::value(
                "--genre",
                "GENRE",
                "A genre ID, as `facets genres` gives it.",
            ),
            Opt::value("--kind", "KIND", "ebook or comic."),
            Opt::flag(
                "--highlighted",
                "Only the books with a highlight or a note.",
            ),
            Opt::value(
                "--sort",
                "KEY",
                "added (the default), title, author, rating, last-read, or progress.",
            ),
            Opt::flag("--asc", "Sorts A to Z, oldest, or lowest first."),
            Opt::flag("--desc", "Sorts Z to A, newest, or highest first."),
            Opt::value("--limit", "N", "At most N books."),
            Opt::value("--offset", "N", "Leaves out the first N books."),
            FIELDS,
            JSONL,
        ],
        run: books::books,
    },
    Command {
        path: &["book", "show"],
        args: "ID",
        summary: "The details of a book: its files, reading data, review, and counts.",
        options: &[],
        run: books::show,
    },
    Command {
        path: &["book", "add"],
        args: "FILE...",
        summary: "Adds book files (EPUB, MOBI, AZW3, PDF, CBZ, and more) to the library.",
        options: &[IF_MATCHED],
        run: books::add,
    },
    Command {
        path: &["book", "remove"],
        args: "ID...",
        summary: "Removes books from the library.",
        options: &[YES],
        run: books::remove,
    },
    Command {
        path: &["book", "edit"],
        args: "ID...",
        summary: "Changes the details of a book, or of many books in one write. --title, --description, --identifier, and --pages change one book only.",
        options: &[
            Opt::value("--title", "TEXT", "The title."),
            Opt::many(
                "--author",
                "NAME",
                "An author. The authors replace all authors, in order.",
            ),
            Opt::value("--series", "NAME", "The series."),
            Opt::value(
                "--series-index",
                "NUMBER",
                "The number in the series, for example 2 or 2.5. With many books, the number of the first book: each next book gets the next number.",
            ),
            Opt::flag("--no-series", "Takes the book out of its series."),
            Opt::value(
                "--publisher",
                "NAME",
                "The publisher. Empty text removes it.",
            ),
            Opt::value(
                "--published",
                "DATE",
                "The date of publication: 1851, 1851-10, or 1851-10-18. Empty text removes it.",
            ),
            Opt::value(
                "--language",
                "CODE",
                "The language as an ISO 639-2 code, for example eng.",
            ),
            Opt::value("--pages", "N", "The number of pages. 0 removes it."),
            Opt::many(
                "--genre",
                "GENRE",
                "A genre. The genres replace all genres.",
            ),
            Opt::many("--tag", "TAG", "A tag. The tags replace all tags."),
            Opt::many("--add-tag", "TAG", "Adds a tag to each book."),
            Opt::many("--remove-tag", "TAG", "Removes a tag from each book."),
            Opt::many("--add-author", "NAME", "Adds an author to each book."),
            Opt::many(
                "--remove-author",
                "NAME",
                "Removes an author from each book.",
            ),
            Opt::many("--add-genre", "GENRE", "Adds a genre to each book."),
            Opt::many("--remove-genre", "GENRE", "Removes a genre from each book."),
            Opt::flag("--no-tags", "Removes every tag."),
            Opt::value(
                "--description",
                "TEXT",
                "The description, as plain text. Empty text removes it.",
            ),
            Opt::many(
                "--identifier",
                "SCHEME=VALUE",
                "An identifier, for example isbn=9780142437247. An empty value removes it.",
            ),
        ],
        run: books::edit,
    },
    Command {
        path: &["book", "status"],
        args: "ID... [STATUS]",
        summary: "The reading status of books. With STATUS, sets it in one write: to-read, next-up, currently-reading, read, did-not-finish, or none. - reads the IDs from the standard input.",
        options: &[],
        run: books::status,
    },
    Command {
        path: &["book", "rate"],
        args: "ID... STARS",
        summary: "Rates books from 0.25 to 5 stars in quarter stars. none removes the rating.",
        options: &[],
        run: books::rate,
    },
    Command {
        path: &["book", "review"],
        args: "ID [TEXT]",
        summary: "Sets the review of a book. TEXT - reads the review from the standard input.",
        options: &[
            Opt::flag("--clear", "Removes the review."),
            Opt::flag("--spoilers", "Marks the review: it tells the story."),
            Opt::flag("--no-spoilers", "Removes the mark of --spoilers."),
        ],
        run: books::review,
    },
    Command {
        path: &["book", "progress"],
        args: "ID... [PERCENT]",
        summary: "Records how far books are read, from 0 to 100. --chapter puts the reading position at the start of a chapter instead.",
        options: &[Opt::value(
            "--chapter",
            "N",
            "The chapter N, as `book toc` numbers it: the reader opens the book there.",
        )],
        run: books::progress,
    },
    Command {
        path: &["book", "file"],
        args: "ID",
        summary: "The path of the book file that the reader opens.",
        options: &[],
        run: books::file,
    },
    Command {
        path: &["book", "cover"],
        args: "ID",
        summary: "The path of the cover image of a book. --taller replaces it with a taller cover of the sources.",
        options: &[Opt::flag(
            "--taller",
            "Asks the sources for a taller cover, and uses it if one is taller. A cover that you chose stays.",
        )],
        run: books::cover,
    },
    Command {
        path: &["book", "merge"],
        args: "KEEP ID...",
        summary: "Merges books into the book KEEP: it gets their files, shelves, reads, and highlights, and they are removed. Shows the merge without --apply.",
        options: &[APPLY, FILE_OF],
        run: health::book_merge,
    },
    Command {
        path: &["book", "lookup"],
        args: "ID",
        summary: "Asks the metadata sources about a book and prints what they have, without a change.",
        options: &[
            Opt::value("--title", "TEXT", "Asks with this title instead."),
            Opt::many("--author", "NAME", "Asks with this author instead."),
            Opt::value(
                "--cover-out",
                "FILE",
                "Writes the found cover image to FILE.",
            ),
        ],
        run: details::lookup,
    },
    Command {
        path: &["book", "split"],
        args: "ID",
        summary: "The entries where a split can start new books. With --part, shows the new books; --apply makes them.",
        options: &[
            Opt::many(
                "--part",
                "ENTRY[=TITLE]",
                "A new book that starts at ENTRY of the outline, with TITLE (by default, the label of the entry).",
            ),
            APPLY,
            Opt::flag(
                "--remove-book",
                "Removes the book after the split, with its highlights, progress, and reads. With --apply, it needs --yes.",
            ),
            YES,
        ],
        run: extras::book_split,
    },
    Command {
        path: &["comic", "pages"],
        args: "ID",
        summary: "The pages of a comic in reading order, each with its size and whether it is a spread.",
        options: &[FIELDS, JSONL],
        run: comics::pages,
    },
    Command {
        path: &["comic", "page"],
        args: "ID N",
        summary: "Writes the image of page N (from 0) of a comic to a file, and prints its path, format, and size.",
        options: &[Opt::value(
            "--out",
            "FILE",
            "The file of the image. - writes the bytes of the image to the standard output.",
        )],
        run: comics::page,
    },
    Command {
        path: &["audiobook"],
        args: "ID",
        summary: "The audiobook of a book on this computer: none, in progress with its percent, or ready.",
        options: &[],
        run: extras::audiobook,
    },
    Command {
        path: &["audiobook", "create"],
        args: "ID",
        summary: "Creates the audiobook of a book with the voice of the book, and waits until it is ready.",
        options: &[WAIT_WORK, TIMEOUT_WORK],
        run: extras::audiobook_create,
    },
    Command {
        path: &["audiobook", "stop"],
        args: "ID",
        summary: "Stops the creation of an audiobook. The audio so far stays: a new creation goes on from it.",
        options: &[],
        run: extras::audiobook_stop,
    },
    Command {
        path: &["audiobook", "remove"],
        args: "ID",
        summary: "Removes the audiobook of a book from this computer.",
        options: &[YES],
        run: extras::audiobook_remove,
    },
    Command {
        path: &["book", "toc"],
        args: "ID",
        summary: "The chapters of a book with their lengths, and its table of contents.",
        options: &[],
        run: reading::toc,
    },
    Command {
        path: &["book", "text"],
        args: "ID",
        summary: "Prints the text of a book as Markdown. It records no reading time and no position.",
        options: &[
            Opt::many(
                "--chapter",
                "N",
                "The chapter N, as `book toc` numbers it. It can repeat.",
            ),
            Opt::flag("--all", "Every chapter."),
            Opt::value("--format", "FORMAT", "markdown (the default) or plain."),
            JSON,
        ],
        run: reading::text,
    },
    Command {
        path: &["book", "search"],
        args: "ID QUERY",
        summary: "Finds text in a book, without regard to case: each match with its chapter and the text around it.",
        options: &[Opt::value(
            "--limit",
            "N",
            "At most N matches (the default is 50). `total` counts all.",
        )],
        run: reading::search,
    },
    Command {
        path: &["book", "open"],
        args: "ID",
        summary: "Opens the book in the reader of the app. The app starts if it does not run.",
        options: &[],
        run: other::open,
    },
    Command {
        path: &["book", "fetch-details"],
        args: "ID",
        summary: "Fetches the missing details and the cover of a book from the metadata sources.",
        options: &[],
        run: books::fetch_details,
    },
    Command {
        path: &["book", "count-words"],
        args: "ID",
        summary: "Counts the words of a book and estimates its pages.",
        options: &[],
        run: books::count_words,
    },
    // The shelves and the facets.
    Command {
        path: &["shelves"],
        args: "",
        summary: "The shelves with the number of books on each, and the smart shelves.",
        options: &[FIELDS, JSONL],
        run: books::shelves,
    },
    Command {
        path: &["shelf", "add"],
        args: "SHELF ID...",
        summary: "Puts books on a shelf. A new name makes the shelf.",
        options: &[],
        run: books::shelf_add,
    },
    Command {
        path: &["shelf", "remove"],
        args: "SHELF ID...",
        summary: "Takes books off a shelf.",
        options: &[],
        run: books::shelf_remove,
    },
    Command {
        path: &["shelf", "rename"],
        args: "SHELF NAME",
        summary: "Gives a shelf a new name.",
        options: &[],
        run: books::shelf_rename,
    },
    Command {
        path: &["shelf", "delete"],
        args: "SHELF",
        summary: "Deletes a shelf. Its books stay in the library.",
        options: &[YES],
        run: books::shelf_delete,
    },
    Command {
        path: &["smart-shelf", "show"],
        args: "NAME",
        summary: "A smart shelf with its rules as JSON. `smart-shelf save` takes the rules back.",
        options: &[],
        run: smart::show,
    },
    Command {
        path: &["smart-shelf", "preview"],
        args: "",
        summary: "The number of books that rules match, and the first of them, without a save.",
        options: &[RULES, FIELDS, JSONL],
        run: smart::preview,
    },
    Command {
        path: &["smart-shelf", "save"],
        args: "NAME",
        summary: "Makes a smart shelf, or changes the smart shelf of that name or ID.",
        options: &[
            RULES,
            Opt::value("--name", "NAME", "A new name for the smart shelf."),
        ],
        run: smart::save,
    },
    Command {
        path: &["smart-shelf", "delete"],
        args: "NAME",
        summary: "Deletes a smart shelf. Its books stay in the library.",
        options: &[YES],
        run: smart::delete,
    },
    Command {
        path: &["facets"],
        args: "[KIND]",
        summary: "The values of the library with their number of books: statuses, shelves, authors, series, languages, kinds, genres, and tags. KIND gives one of them.",
        options: &[],
        run: books::facets,
    },
    Command {
        path: &["series"],
        args: "NAME",
        summary: "A series: its books in order, how many are read, and the next book.",
        options: &[FIELDS, JSONL],
        run: books::series,
    },
    // The highlights, the bookmarks, and My Words.
    Command {
        path: &["highlights"],
        args: "",
        summary: "The highlights and notes, by book.",
        options: &[
            Opt::value("--book", "ID", "Only the highlights of this book."),
            Opt::value(
                "--search",
                "TEXT",
                "Only the highlights whose text or note has TEXT.",
            ),
            FIELDS,
            JSONL,
        ],
        run: reading::highlights,
    },
    Command {
        path: &["highlights", "export"],
        args: "ID",
        summary: "Prints the highlights and notes of a book as Markdown or plain text.",
        options: &[
            Opt::value("--format", "FORMAT", "markdown (the default) or plain."),
            JSON,
        ],
        run: reading::export,
    },
    Command {
        path: &["highlight", "add"],
        args: "ID",
        summary: "Highlights text of a book: the first match of --text in reading order, or the match of --occurrence.",
        options: &[
            Opt::value(
                "--text",
                "TEXT",
                "The text to highlight, as the book has it, without regard to case.",
            ),
            Opt::value(
                "--occurrence",
                "N",
                "The Nth match of the text (the default is 1).",
            ),
            Opt::value(
                "--color",
                "COLOR",
                "yellow (the default), pink, blue, or green.",
            ),
            Opt::value("--note", "TEXT", "A note on the highlight."),
        ],
        run: reading::highlight_add,
    },
    Command {
        path: &["highlight", "edit"],
        args: "ID HIGHLIGHT",
        summary: "Changes the color or the note of a highlight.",
        options: &[
            Opt::value("--color", "COLOR", "yellow, pink, blue, or green."),
            Opt::value("--note", "TEXT", "The new note."),
            Opt::flag("--no-note", "Removes the note."),
        ],
        run: reading::highlight_edit,
    },
    Command {
        path: &["highlight", "delete"],
        args: "ID HIGHLIGHT",
        summary: "Deletes a highlight, and prints it in full: `highlight restore` takes that output back.",
        options: &[],
        run: reading::highlight_delete,
    },
    Command {
        path: &["highlight", "restore"],
        args: "ID FILE",
        summary: "Restores a deleted highlight from the output of `highlight delete`. FILE - reads it from the standard input.",
        options: &[],
        run: reading::highlight_restore,
    },
    Command {
        path: &["bookmarks"],
        args: "ID",
        summary: "The bookmarks of a book.",
        options: &[FIELDS, JSONL],
        run: reading::bookmarks,
    },
    Command {
        path: &["bookmark", "add"],
        args: "ID",
        summary: "Adds a bookmark at the first match of --text in reading order, or at the match of --occurrence.",
        options: &[
            Opt::value("--text", "TEXT", "The text where the bookmark goes."),
            Opt::value(
                "--occurrence",
                "N",
                "The Nth match of the text (the default is 1).",
            ),
        ],
        run: reading::bookmark_add,
    },
    Command {
        path: &["bookmark", "remove"],
        args: "ID BOOKMARK",
        summary: "Removes a bookmark.",
        options: &[],
        run: reading::bookmark_remove,
    },
    Command {
        path: &["words"],
        args: "",
        summary: "My Words: the saved words, the newest first.",
        options: &[
            Opt::value("--search", "TEXT", "Only the words that have TEXT."),
            Opt::value("--book", "ID", "Only the words saved from this book."),
            FIELDS,
            JSONL,
        ],
        run: reading::words,
    },
    Command {
        path: &["word", "save"],
        args: "TERM",
        summary: "Saves a word to My Words, with the book where it was found.",
        options: &[Opt::value(
            "--book",
            "ID",
            "The book of the word. It is needed.",
        )],
        run: reading::word_save,
    },
    Command {
        path: &["word", "remove"],
        args: "TERM...",
        summary: "Removes words from My Words.",
        options: &[],
        run: reading::word_remove,
    },
    Command {
        path: &["define"],
        args: "WORD",
        summary: "Looks a word up in the dictionaries that are downloaded.",
        options: &[Opt::value(
            "--context",
            "TEXT",
            "The sentence of the word: the dictionary takes the word in it, as the reader does.",
        )],
        run: reading::define,
    },
    Command {
        path: &["dictionaries"],
        args: "",
        summary: "The dictionaries in the order of the lookup, each with its state and the progress of a download.",
        options: &[FIELDS, JSONL],
        run: extras::dictionaries,
    },
    Command {
        path: &["dictionary", "download"],
        args: "NAME",
        summary: "Downloads a dictionary, and waits until the lookup can use it.",
        options: &[WAIT_WORK, TIMEOUT_WORK],
        run: extras::dictionary_download,
    },
    Command {
        path: &["dictionary", "stop"],
        args: "NAME",
        summary: "Stops the download of a dictionary. A new download goes on from what it kept.",
        options: &[],
        run: extras::dictionary_stop,
    },
    Command {
        path: &["dictionary", "remove"],
        args: "NAME",
        summary: "Removes the data of a downloaded dictionary.",
        options: &[YES],
        run: extras::dictionary_remove,
    },
    Command {
        path: &["dictionary", "order"],
        args: "NAME...",
        summary: "Sets the order of the lookup: these dictionaries first, in this order.",
        options: &[],
        run: extras::dictionary_order,
    },
    // The stats.
    Command {
        path: &["stats"],
        args: "",
        summary: "The reading stats: time read, books finished, pages, words, and streaks.",
        options: &[
            Opt::value(
                "--range",
                "RANGE",
                "week, month (the default), year, or all.",
            ),
            Opt::flag("--all-libraries", "Counts every library, not one."),
        ],
        run: other::stats,
    },
    Command {
        path: &["year-review"],
        args: "[YEAR]",
        summary: "Year in review: the summary of a year of reading. By default, this year.",
        options: &[Opt::flag(
            "--all-libraries",
            "Counts every library, not one.",
        )],
        run: other::year_review,
    },
    // The jobs and the import.
    Command {
        path: &["jobs"],
        args: "",
        summary: "The jobs: imports, compactions, and fetches, with their progress.",
        options: &[FIELDS, JSONL],
        run: other::jobs,
    },
    Command {
        path: &["job", "wait"],
        args: "JOB",
        summary: "Waits for the end of a job and prints it.",
        options: &[TIMEOUT],
        run: other::job_wait,
    },
    Command {
        path: &["job", "stop"],
        args: "JOB",
        summary: "Stops a job.",
        options: &[],
        run: other::job_stop,
    },
    Command {
        path: &["calibre", "scan"],
        args: "[FOLDER]",
        summary: "The books of a calibre library, and for each whether the library has it already. By default, the calibre library of this computer.",
        options: &[FIELDS, JSONL],
        run: other::calibre_scan,
    },
    Command {
        path: &["import", "calibre"],
        args: "[FOLDER]",
        summary: "Imports a calibre library into a new library, or into an empty library.",
        options: &[
            Opt::value(
                "--new-library",
                "NAME",
                "The name of the new library. By default, the name of the calibre folder.",
            ),
            Opt::value(
                "--into",
                "LIBRARY",
                "An existing library that has never had a book.",
            ),
            WAIT,
            TIMEOUT,
        ],
        run: other::import_calibre,
    },
    // The e-readers.
    Command {
        path: &["devices"],
        args: "",
        summary: "The e-readers that are connected now, and the e-readers that Readwyn knows.",
        options: &[FIELDS, JSONL],
        run: other::devices,
    },
    Command {
        path: &["device", "books"],
        args: "",
        summary: "The books of the library that are on the e-reader.",
        options: &[DEVICE, FIELDS, JSONL],
        run: other::device_books,
    },
    Command {
        path: &["device", "send"],
        args: "ID...",
        summary: "Copies books to the e-reader.",
        options: &[DEVICE],
        run: other::device_send,
    },
    Command {
        path: &["device", "import"],
        args: "[KEY...]",
        summary: "Copies books of the e-reader that the library does not have into the library. Without a KEY and without --all, lists these books, each with its KEY.",
        options: &[
            DEVICE,
            Opt::flag("--all", "Copies every book that can come in."),
            IF_MATCHED,
            FIELDS,
            JSONL,
        ],
        run: devices::import,
    },
    Command {
        path: &["device", "sync"],
        args: "",
        summary: "Experimental. Syncs the reading data with the e-reader: shows the changes, each with its row ID, and applies them with --apply.",
        options: &[
            DEVICE,
            Opt::value(
                "--direction",
                "DIRECTION",
                "from-device (the default) or to-device.",
            ),
            Opt::flag("--apply", "Applies the changes of the preview."),
            Opt::many(
                "--only",
                "ROW",
                "Applies only these rows of the preview. ROW is the ID of a row, or a list: ID,ID.",
            ),
            Opt::many(
                "--skip",
                "ROW",
                "Applies every row of the preview but these. ROW is the ID of a row, or a list: ID,ID.",
            ),
            Opt::flag(
                "--no-merge",
                "Does not merge the highlights, the notes, and the words.",
            ),
        ],
        run: devices::sync,
    },
    Command {
        path: &["device", "remove"],
        args: "ID...",
        summary: "Deletes the files of books from the e-reader. The books stay in the library. A book that cannot be removed is in `failed`, with the reason, and the other books still go.",
        options: &[DEVICE, YES],
        run: devices::remove,
    },
    Command {
        path: &["device", "rename"],
        args: "[NAME]",
        summary: "Gives an e-reader a name in every library. --clear returns to the name of its model.",
        options: &[KNOWN_DEVICE, Opt::flag("--clear", "Removes the name.")],
        run: devices::rename,
    },
    Command {
        path: &["device", "forget"],
        args: "",
        summary: "Forgets an e-reader that is not connected: its record, its book paths, and its syncs. Its books and reading data stay.",
        options: &[KNOWN_DEVICE, YES],
        run: devices::forget,
    },
    Command {
        path: &["device", "options"],
        args: "",
        summary: "The options of an e-reader. With an option, changes it.",
        options: &[
            KNOWN_DEVICE,
            Opt::value(
                "--skip-finished",
                "on|off",
                "Keeps no reading data from the e-reader for a book that the library has as 100 % read.",
            ),
            Opt::value(
                "--kepub",
                "on|off",
                "Converts an EPUB to KEPUB when it goes to a Kobo.",
            ),
            Opt::value(
                "--merge",
                "on|off",
                "The default of \"Merge highlights, notes and words\" in a sync.",
            ),
        ],
        run: devices::options,
    },
    Command {
        path: &["device", "backups"],
        args: "",
        summary: "The backups of the e-readers on this computer, the newest first. Each write to an e-reader backs up the files that it replaces.",
        options: &[FIELDS, JSONL],
        run: devices::backups,
    },
    Command {
        path: &["device", "restore"],
        args: "BACKUP",
        summary: "Puts the files of a backup (its name from device backups) back on the e-reader. The files that the restore replaces go to a new backup, so a restore of that backup undoes the restore.",
        options: &[DEVICE, YES],
        run: devices::restore,
    },
    Command {
        path: &["device", "eject"],
        args: "",
        summary: "Ejects the e-reader.",
        options: &[DEVICE],
        run: other::device_eject,
    },
    // The reading services.
    Command {
        path: &["services"],
        args: "",
        summary: "The reading services, for example Goodreads, and whether each is connected.",
        options: &[FIELDS, JSONL],
        run: other::services,
    },
    Command {
        path: &["service", "sync"],
        args: "SERVICE",
        summary: "Syncs the library with a connected reading service: shows the changes, and applies them with --apply.",
        options: &[Opt::flag("--apply", "Applies every change of the preview.")],
        run: other::service_sync,
    },
    Command {
        path: &["service", "connect"],
        args: "SERVICE",
        summary: "Connects the account of a reading service: prints the address of the sign-in and waits for it.",
        options: &[
            Opt::flag(
                "--no-wait",
                "Prints the address and returns. `service connect SERVICE --finish` ends the connection after the sign-in.",
            ),
            Opt::flag("--finish", "Ends a connection whose sign-in is done."),
            Opt::value(
                "--timeout",
                "SECONDS",
                "Waits at most SECONDS for the sign-in (the default is 300).",
            ),
        ],
        run: devices::connect,
    },
    Command {
        path: &["service", "key"],
        args: "SERVICE",
        summary: "Saves the developer key of a reading service. The key and the secret come from the standard input: two lines, or {\"key\":...,\"secret\":...}.",
        options: &[Opt::flag("--remove", "Removes the saved key.")],
        run: devices::key,
    },
    Command {
        path: &["service", "disconnect"],
        args: "SERVICE",
        summary: "Disconnects the account of a reading service.",
        options: &[],
        run: devices::disconnect,
    },
    Command {
        path: &["service", "history"],
        args: "SERVICE",
        summary: "The recent syncs of the library with a reading service, the newest first.",
        options: &[
            Opt::value("--limit", "N", "At most N syncs (the default is 20)."),
            FIELDS,
            JSONL,
        ],
        run: devices::history,
    },
    // The library health and the server.
    Command {
        path: &["health"],
        args: "",
        summary: "Library health: the count of each check with its fix, and the groups of duplicates.",
        options: &[FIELDS, JSONL],
        run: health::health,
    },
    Command {
        path: &["health", "findings"],
        args: "CHECK",
        summary: "The findings of one check, each with its ID CHECK:BOOK, and the ignored findings.",
        options: &[FIELDS, JSONL],
        run: health::findings,
    },
    Command {
        path: &["health", "fix"],
        args: "FINDING...",
        summary: "Shows the changes of the fix of findings: CHECK:BOOK, or CHECK for each finding of the check. --apply makes them.",
        options: &[
            APPLY,
            Opt::value(
                "--keep",
                "NAME",
                "The name that a fix of author-spellings gives. By default, the spelling of the most books.",
            ),
            FIELDS,
            JSONL,
        ],
        run: health::fix,
    },
    Command {
        path: &["health", "ignore"],
        args: "FINDING...",
        summary: "Ignores findings for their book: they do not come back.",
        options: &[Opt::flag("--undo", "Shows the findings again.")],
        run: health::ignore,
    },
    Command {
        path: &["duplicates"],
        args: "",
        summary: "The groups of books that look like duplicates, at most 200, and count, the number of all groups. The ID of a group is the ID of its first book.",
        options: &[FIELDS, JSONL],
        run: health::duplicates,
    },
    Command {
        path: &["duplicates", "merge"],
        args: "GROUP",
        summary: "Merges a group of duplicates into its first book, as the window does. GROUP is the ID of a book of this group alone: a book of two groups is refused. Shows the merge without --apply.",
        options: &[
            APPLY,
            Opt::value("--keep", "ID", "Keeps this book of the group instead."),
            FILE_OF,
        ],
        run: health::duplicates_merge,
    },
    Command {
        path: &["duplicates", "ignore"],
        args: "ID...",
        summary: "Marks books as no duplicates of each other: they never match again.",
        options: &[],
        run: health::duplicates_ignore,
    },
    Command {
        path: &["duplicates", "unignore"],
        args: "ID...",
        summary: "Undoes `duplicates ignore`.",
        options: &[],
        run: health::duplicates_unignore,
    },
    Command {
        path: &["details", "fetch"],
        args: "ID...",
        summary: "Asks the metadata sources for the missing details of books, as a job. Stores nothing: `details apply` does.",
        options: &[WAIT, TIMEOUT],
        run: details::fetch,
    },
    Command {
        path: &["details", "found"],
        args: "JOB",
        summary: "The values that a job of `details fetch` found for the missing details, and the books that it kept.",
        options: &[FIELDS, JSONL],
        run: details::found,
    },
    Command {
        path: &["details", "apply"],
        args: "JOB",
        summary: "Stores the values that a job of `details fetch` found.",
        options: &[
            Opt::many(
                "--field",
                "FIELD",
                "Only this field: cover, description, isbn, publisher, published, language, genre, or pages.",
            ),
            Opt::many("--book", "ID", "Only this book."),
        ],
        run: details::apply,
    },
    Command {
        path: &["covers", "find"],
        args: "ID...",
        summary: "Asks the metadata sources for taller covers of books, as a job. Stores nothing: `covers apply` does.",
        options: &[WAIT, TIMEOUT],
        run: details::covers_find,
    },
    Command {
        path: &["covers", "found"],
        args: "JOB",
        summary: "The covers that a job of `covers find` found, each with its image file and its size.",
        options: &[FIELDS, JSONL],
        run: details::covers_found,
    },
    Command {
        path: &["covers", "apply"],
        args: "JOB [ID...]",
        summary: "Uses the covers that a job of `covers find` found: for these books, or for every book.",
        options: &[],
        run: details::covers_apply,
    },
    Command {
        path: &["server", "status"],
        args: "",
        summary: "The state of Readwyn server: on or off, its addresses, and its devices.",
        options: &[],
        run: other::server_status,
    },
    Command {
        path: &["server", "code"],
        args: "[LEVEL]",
        summary: "A pairing code for another device: guest, reading (the default), or admin. Readwyn server must be on.",
        options: &[],
        run: other::server_code,
    },
    Command {
        path: &["server", "forget"],
        args: "SERVER",
        summary: "Forgets a server whose key changed, by its ID: the next connection pairs again and keeps its new key.",
        options: &[YES],
        run: remote::server_forget,
    },
    Command {
        path: &["connect"],
        args: "[ADDRESS]",
        summary: "Shows the libraries of the server of another computer at ADDRESS (host:port), in the commands and in the app. --this-computer shows the libraries of this computer again.",
        options: &[
            Opt::flag(
                "--this-computer",
                "Shows the libraries of this computer again.",
            ),
            YES,
        ],
        run: remote::connect,
    },
    Command {
        path: &["pair"],
        args: "CODE",
        summary: "Pairs with the server of the connection with the code that it shows. `pair ask` asks the server to allow this computer instead.",
        options: &[],
        run: remote::pair,
    },
    Command {
        path: &["computers"],
        args: "",
        summary: "The computers that are paired with the server of this computer, and their requests to pair or for another level.",
        options: &[FIELDS, JSONL],
        run: remote::computers,
    },
    Command {
        path: &["computer", "allow"],
        args: "REQUEST",
        summary: "Allows a request of `computers`: a computer that asks to pair, or a paired computer that asks for another level.",
        options: &[Opt::value(
            "--level",
            "LEVEL",
            "guest, reading, or admin. By default, reading for a new computer and the asked level for a paired one.",
        )],
        run: remote::computer_allow,
    },
    Command {
        path: &["computer", "deny"],
        args: "REQUEST",
        summary: "Denies a request of `computers`.",
        options: &[],
        run: remote::computer_deny,
    },
    Command {
        path: &["computer", "level"],
        args: "COMPUTER LEVEL",
        summary: "Changes the level of a paired computer: guest, reading, or admin.",
        options: &[],
        run: remote::computer_level,
    },
    Command {
        path: &["computer", "remove"],
        args: "COMPUTER",
        summary: "Removes a paired computer. It cannot connect until it pairs again.",
        options: &[YES],
        run: remote::computer_remove,
    },
    Command {
        path: &["offline"],
        args: "",
        summary: "The books that this computer keeps for reading while the server of another computer cannot be reached, and the space that they take.",
        options: &[FIELDS, JSONL],
        run: remote::offline,
    },
    Command {
        path: &["offline", "add"],
        args: "ID...",
        summary: "Keeps a copy of books on this computer.",
        options: &[],
        run: remote::offline_add,
    },
    Command {
        path: &["offline", "remove"],
        args: "ID...",
        summary: "Removes the copies of books from this computer.",
        options: &[],
        run: remote::offline_remove,
    },
    Command {
        path: &["offline", "clear"],
        args: "",
        summary: "Removes every copy that this computer keeps.",
        options: &[YES],
        run: remote::offline_clear,
    },
];

/// The groups of commands: the first word of two-word commands.
pub(crate) fn is_group(word: &str) -> bool {
    COMMANDS
        .iter()
        .any(|c| c.path.len() == 2 && c.path[0] == word)
}

/// True if the command line needs no library: the help and the version.
pub(crate) fn needs_no_library(args: &[String]) -> bool {
    let first = args.iter().find(|a| !a.starts_with('-'));
    match first.map(String::as_str) {
        None | Some("help" | "version" | "completions") => true,
        Some(_) => args.iter().any(|a| a == "--help" || a == "-h"),
    }
}

/// True if the command line is `host stop`: it starts no command host to stop it.
pub(crate) fn stops_the_host(args: &[String]) -> bool {
    let words: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .take(2)
        .map(String::as_str)
        .collect();
    words == ["host", "stop"]
}

/// The help of the program: what it does, the commands, and the options of every command.
pub(crate) fn overview() -> String {
    let mut text = format!(
        "{PROGRAM}: use Readwyn from the command line.\n\n\
         usage: {PROGRAM} COMMAND [ARGUMENTS] [OPTIONS]\n\
         \x20      {PROGRAM} help COMMAND\n\n\
         Each command prints JSON, except `book text` and `highlights export`, which print text.\n\
         A book is named by its ID: `books --search TEXT` finds it. The commands work on the\n\
         first library unless --library names another. If the app runs, the commands go through\n\
         it, and the window shows each change. Else the first command starts the command host,\n\
         which holds the libraries for the commands and stops after 2 minutes without a command.\n\n\
         Commands:\n"
    );
    let width = COMMANDS
        .iter()
        .map(|c| c.name().len() + 1 + c.args.len())
        .max()
        .unwrap_or(0);
    for command in COMMANDS {
        let head = format!("{} {}", command.name(), command.args);
        text.push_str(&format!("  {head:<width$}  {}\n", command.summary));
    }
    text.push_str("\nOptions of every command:\n");
    push_options(&mut text, GLOBAL);
    text.push_str(
        "\nExit status: 0 on success, 2 for a wrong command line, 3 if a thing is not found, 4 for\n\
         a problem of the network or the connection, 5 if the access is not allowed, 6 if a wait\n\
         reached its --timeout, and 1 for any other error.\n\
         An error prints {\"error\":{\"kind\":KIND,\"message\":TEXT}} on the standard error.\n",
    );
    text
}

/// The help of one command.
pub(crate) fn command_help(command: &Command) -> String {
    let mut text = format!(
        "usage: {PROGRAM} {} {}\n\n{}\n",
        command.name(),
        command.args,
        command.summary
    );
    if !command.options.is_empty() {
        text.push_str("\nOptions:\n");
        push_options(&mut text, command.options);
    }
    text.push_str("\nOptions of every command:\n");
    push_options(&mut text, GLOBAL);
    text
}

/// The commands of a group, for `readwyn-cli book`.
pub(crate) fn group_help(group: &str) -> String {
    let mut text = String::new();
    for command in COMMANDS.iter().filter(|c| c.path[0] == group) {
        text.push_str(&format!(
            "  {PROGRAM} {} {}  {}\n",
            command.name(),
            command.args,
            command.summary
        ));
    }
    text
}

fn push_options(text: &mut String, options: &[Opt]) {
    let head = |o: &Opt| match o.value {
        Some(value) => format!("{} {value}", o.name),
        None => o.name.to_owned(),
    };
    let width = options.iter().map(|o| head(o).len()).max().unwrap_or(0);
    for option in options {
        let repeat = if option.repeat { " It can repeat." } else { "" };
        text.push_str(&format!(
            "  {:<width$}  {}{repeat}\n",
            head(option),
            option.help
        ));
    }
}
