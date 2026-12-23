//! `ryn-check`: a command-line client for the checks of Readwyn server on two tart VMs
//! (`tools/readwyn-vm check`). `docs/engine/server.md`, "Checks on two Macs", gives the two
//! VMs and the pairing of Mac B. The steps of the checks are at the end of this doc.
//!
//! It is the app without the window: it builds the same `Client` as `readwyn`, with the
//! same choice of the process that holds the libraries. If the app or the background
//! server runs, `ryn-check` connects to it through its socket. The socket gives only the
//! libraries of this Mac. The arguments are a list of commands that run in order in one
//! process; each prints one line of JSON.
//!
//! ```text
//! ryn-check connect 192.168.64.5:7313 pair 482913 books
//! ```
//!
//! | Command | Does |
//! |---|---|
//! | `connection` | The connection of the app, with the pairing number of a request that waits. |
//! | `status` | The state of the server of this Mac. |
//! | `code LEVEL` | A new pairing code with the level `guest`, `reading`, or `admin`. |
//! | `connect ADDRESS` | Shows the libraries of the Mac at ADDRESS. |
//! | `pair CODE` | Pairs with the code. |
//! | `ask` | Asks the other Mac to pair. The connection has the pairing number (`pairing_number`). |
//! | `check` | Checks the connection again. |
//! | `this-mac` | Shows the libraries of this Mac again. |
//! | `macs` | The paired Macs and the requests, each request with its pairing number (`number`), and `codes_closed`. |
//! | `answer MAC allow\|deny LEVEL` | Answers the request to pair of MAC that `macs` lists now (its `at`). |
//! | `ask-flood ADDRESS COUNT` | Asks the server at ADDRESS to pair COUNT times, with one Mac ID and one key (each request replaces the one that waits, with a new pairing number); prints the count of each answer. The check of the notifications of the background server on Linux (`docs/platforms/linux.md`). |
//! | `level MAC LEVEL` | Changes the level of a Mac. |
//! | `remove MAC` | Removes a Mac. |
//! | `listen this-mac\|all PORT` | Changes the listening address. |
//! | `menu-bar on\|off` | Shows or hides the menu bar icon. |
//! | `server on\|off` | Turns the setting Readwyn server on or off. On Linux, `on` starts `readwyn --server` of the folder of this program, as the app does. |
//! | `reader-apps` | The OPDS catalogue: the setting, the addresses, and the reader apps. |
//! | `opds on\|off` | Turns "Share with reader apps" on or off. |
//! | `opds-port PORT` | Sets the port of the catalogue. |
//! | `add-reader-app NAME books\|reading` | Adds a reader app, with "Currently reading" for `reading`; prints its user name and password. |
//! | `remove-reader-app ID` | Removes a reader app. |
//! | `shelf ID NAME` | Puts a book of the first library on a shelf. |
//! | `series ID NAME NUMBER` | Puts a book of the first library in a series. |
//! | `libraries` | The libraries. |
//! | `state` | The state that the check of a task reads (`docs/ui/accessibility.md`, "The robots"): each library with its figures, facets, recent syncs, and the details of each book (with its reading position and its audiobook); My Words; the appearance; the reader settings; the known devices; the jobs; the connection; the Macs; the offline books. |
//! | `books` | The books of the first library: ID, title, status, percent. |
//! | `add FILE` | Adds a book to the first library. |
//! | `new-library NAME` | Makes a library. |
//! | `add-to NAME FILE` | Adds a book to the library NAME. |
//! | `read-in NAME ID PERCENT` | Records progress in the library NAME: its last-read time. |
//! | `open-file FILE` | What a double click on FILE opens: the library and the book, or the file outside every library (`docs/reading/reader.md`, "A book file from the desktop"). |
//! | `remove-book ID` | Removes a book. |
//! | `progress ID PERCENT` | Records progress. |
//! | `set-status ID STATUS` | Sets the reading status: `to-read`, `next-up`, `currently-reading`, `read`, `did-not-finish`, or `none`. |
//! | `highlight ID` | Makes a highlight on the first words of the first chapter with text. |
//! | `highlights ID` | The highlights of a book. |
//! | `highlight-text ID TEXT COLOUR NOTE` | Highlights the first match of TEXT in reading order in COLOUR (`yellow`, `pink`, `blue`, `green`), with the note NOTE (`-` for none). |
//! | `bookmark ID TEXT` | Adds a bookmark at the first match of TEXT in reading order. |
//! | `position ID TEXT` | Stores the reading position at the first match of TEXT in reading order. |
//! | `save-word TERM ID` | Saves TERM to My Words, with the book ID. |
//! | `count-words ID` | Counts the words of a book. |
//! | `download-voice PACK` | Downloads the voices PACK (for example `natural`) and waits until they are ready, at most 30 minutes. |
//! | `offline ID on\|off` | Marks a book "Available offline". |
//! | `open ID` | Opens the book in the reader and prints its first chapter's length. |
//! | `appearance` | The appearance of this Mac. |
//! | `introduced` | Marks the first-run sheet and the introduction as seen, as after "Start reading" (a home of the speech checks that is past the first run). |
//! | `set-accent NAME` | Sets the accent of this Mac, for example `ember`. |
//! | `reader-settings` | The reader settings of this Mac. |
//! | `set-text-size SIZE` | Sets the text size of the reader of this Mac. |
//! | `import FOLDER\|default` | Imports a calibre library. |
//! | `import-into NAME FOLDER` | Imports the calibre library FOLDER into the library NAME, which never had a book, and waits for the end of the job. |
//! | `devices` | The connected devices. |
//! | `kobo-sync MOUNT` | Device → Readwyn: previews and applies the sync. |
//! | `stats RANGE` | The reading stats of the first library for `week`, `month`, `year`, or `all`, with the time of the count in milliseconds. |
//! | `wait SECONDS` | Waits. |
//! | `detail ID` | The details of a book: title, authors, series, formats, pages, genres, extra fields, spine. |
//! | `spine ID FILE\|book-file\|none` | Sets the spine image of a book as Edit details does: an image file, the spine of the book file, or no spine. |
//! | `comic ID` | Opens a comic in the page reader and prints its pages, direction, and spreads. If the app has the comic open, its reading session ends. |
//! | `send ID` | Sends a book to the connected device. |
//! | `device-books` | The books of the first library on the connected device. |
//! | `remove-from-device ID MOUNT` | "Remove from device": deletes the file of a book of the first library from the device at MOUNT; prints the files of the book that stay on the device. |
//! | `health` | Library health of the first library: the time in milliseconds of the calls that open the panel (the duplicates and the counts, then the findings of the first check with findings), of the same calls again, and the counts. |
//! | `check-files` | Reads the files of the first library for Library health; prints the number of files and the time in milliseconds. |
//!
//! To serve a test home from Mac A (for example a library of `tools/readwyn-vm
//! 3d-libraries`):
//!
//! 1. Set `"enabled": true`, `"listen": {"kind": "all-networks"}`, and a free port (for
//!    example `"port": 7314`) in `HOME/Library/Application Support/readwyn/server.json`. If
//!    a value has another form, `ServerConfig::load` gives the defaults, without an error.
//! 2. Start the app with `run-app HOME=PATH`. The app then holds the libraries of that home
//!    and listens on that port (`Host::InProcess`).
//! 3. Forward the port with `relay 7314`.
//! 4. `tools/readwyn-vm check` runs with the real home of the guest. For a test home, run
//!    `/tmp/ryn-check` with `env HOME=PATH` as the logged-in user, for example `code guest`,
//!    `level MAC admin`, or `set-status ID next-up`.
//!
//! Protocol version 3 on two Macs: `ask` on Mac B prints the connection with
//! `pairing_number`, and `macs` on Mac A prints each request with `number`. The two must
//! match. To check its traffic, start the relay with `RYN_RELAY_CAPTURE=DIR` and check the
//! capture with `ryn-vm-relay check-tls DIR` (`tools/vm-relay`). `ryn-check` cannot change
//! the switch Readwyn server in the window of a guest, because it has no app bundle to
//! register the agent: click it over VNC (`tools/readwyn-vm do`), then read the result with
//! `status` and `lsof -nP -iTCP:7313 -sTCP:LISTEN` in the guest.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{
    Accent, ApiResult, BookDetail, BookId, BookQuery, ErrorKind, HighlightColor, LibraryId,
    ListenAddress, NewHighlight, SyncDirection, Target,
};
use ryn_client::{Client, Endpoint, Identity, Link, NoAgent};
use ryn_core::{Core, system_secrets};
use serde_json::{Value, json};

fn main() {
    let Some(home) = std::env::home_dir() else {
        eprintln!("ryn-check: no home folder");
        std::process::exit(2);
    };
    let core = Arc::new(Core::production(&home).unwrap_or_else(|e| fail(&e.to_string())));
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let host = ryn_client::host_of_this_mac(&core, &identity, &NoAgent)
        .unwrap_or_else(|e| fail(&e.to_string()));
    let client = Client::new(
        core,
        host,
        identity,
        system_secrets(&ryn_core::config::Paths::for_home(&home)),
        agent(),
    );
    let mut args = std::env::args().skip(1);
    let mut status = 0;
    while let Some(command) = args.next() {
        let mut arg = || {
            args.next()
                .unwrap_or_else(|| fail(&format!("{command}: an argument is missing")))
        };
        let result = run(&client, &command, &mut arg);
        match result {
            Ok(value) => println!("{}", json!({ "command": command, "ok": value })),
            Err(error) => {
                status = 1;
                println!(
                    "{}",
                    json!({ "command": command, "error": format!("{:?}", error.kind), "message": error.message })
                );
            }
        }
    }
    std::process::exit(status);
}

fn fail(message: &str) -> ! {
    eprintln!("ryn-check: {message}");
    std::process::exit(2);
}

fn level(text: &str) -> ryn_api::Level {
    text.parse()
        .unwrap_or_else(|_| fail(&format!("no level {text}")))
}

fn book(text: &str) -> BookId {
    BookId(
        text.parse()
            .unwrap_or_else(|_| fail(&format!("no book ID {text}"))),
    )
}

fn named_library(client: &Client, name: &str) -> ApiResult<LibraryId> {
    client
        .libraries()?
        .into_iter()
        .find(|l| l.name == name)
        .map(|l| l.id)
        .ok_or_else(|| ryn_api::ApiError::not_found(format!("no library {name}")))
}

/// The first library with books, else the first library. A server starts with the empty
/// "My library", so an import comes after it.
fn first_library(client: &Client) -> ApiResult<LibraryId> {
    let libraries = client.libraries()?;
    let with_books = libraries.iter().find(|l| {
        client
            .library_stats(&l.id)
            .is_ok_and(|stats| stats.books > 0)
    });
    with_books
        .or(libraries.first())
        .map(|l| l.id.clone())
        .ok_or_else(|| ryn_api::ApiError::not_found("no library"))
}

fn to_json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// The first match of `text` in the book, in reading order. No call here opens the reader:
/// the app can have the book open, and an open or a close by this program would end the
/// reading session of the app (`docs/reading/time.md`, "Where the time comes from").
fn first_match(
    client: &Client,
    library: &LibraryId,
    id: BookId,
    text: &str,
) -> ApiResult<ryn_api::BookMatch> {
    client
        .search_book(library, id, text)?
        .matches
        .into_iter()
        .next()
        .ok_or_else(|| ryn_api::ApiError::not_found(format!("“{text}” is not in the book")))
}

/// The reading position at the start of a match, without the reader ([`first_match`]).
fn position_of(
    client: &Client,
    library: &LibraryId,
    id: BookId,
    found: &ryn_api::BookMatch,
) -> ApiResult<ryn_api::ReadingPosition> {
    Ok(ryn_api::ReadingPosition {
        chapter: client.reader_chapter(library, id, found.chapter)?.path,
        offset: found.start,
    })
}

/// The place where the reader opens the book of `detail`, with the spine index of its
/// chapter, or null. It opens no reader ([`first_match`]): a command that reads the state
/// changes no reading.
fn stored_position(client: &Client, library: &LibraryId, detail: &BookDetail) -> Value {
    let Ok(Some(position)) = client.open_position(library, detail.row.id) else {
        return Value::Null;
    };
    let index = chapters(client, library, detail)
        .and_then(|chapters| chapters.iter().position(|c| *c == position.chapter));
    json!({
        "chapter": position.chapter,
        "offset": position.offset,
        "chapter_index": index,
    })
}

/// The chapters of the EPUB that the reader opens, in spine order. The path of a file in the
/// details of a book of another Mac is a path there: this Mac reads its copy of the file.
fn chapters(client: &Client, library: &LibraryId, detail: &BookDetail) -> Option<Vec<String>> {
    let file = match client.connection().ok()?.target {
        Target::ThisMac => detail.reading_epub()?.path.clone(),
        Target::AnotherMac { .. } => client.book_file(library, detail.row.id).ok()?,
    };
    Some(ryn_formats::Epub::open(&file).ok()?.spine_documents())
}

/// The state of the app that the check of a task reads (`docs/ui/accessibility.md`, "The
/// tasks"): each library with its figures, its facets, its smart shelves, its recent syncs,
/// and the details of each of its books; My Words; the appearance and the reader settings
/// of this Mac; the known devices; and the jobs.
fn state(client: &Client) -> ApiResult<Value> {
    let mut libraries = Vec::new();
    for library in client.libraries()? {
        let id = library.id.clone();
        let rows = client.list_books(&id, &BookQuery::default())?;
        let mut books = Vec::new();
        for row in &rows {
            let book = client.book(&id, row.id)?;
            let mut detail = to_json(&book);
            detail["position"] = if row.readable && book.comic.is_none() {
                stored_position(client, &id, &book)
            } else {
                Value::Null
            };
            detail["audiobook"] = client
                .audiobook(&id, row.id)
                .map(|a| to_json(&a))
                .unwrap_or(Value::Null);
            books.push(detail);
        }
        let offline: Vec<Value> = client
            .offline_books(&id)
            .unwrap_or_default()
            .into_iter()
            .map(|book| {
                let title = rows.iter().find(|r| r.id == book).map(|r| r.title.clone());
                json!({ "library": library.name, "id": book.0, "title": title })
            })
            .collect();
        libraries.push(json!({
            "info": to_json(&library),
            "stats": to_json(&client.library_stats(&id)?),
            "facets": to_json(&client.facets(&id)?),
            "syncs": to_json(&client.recent_syncs(&id, 20)?),
            "books": books,
            "offline": offline,
        }));
    }
    let offline: Vec<Value> = libraries
        .iter()
        .flat_map(|l| l["offline"].as_array().cloned().unwrap_or_default())
        .collect();
    Ok(json!({
        "libraries": libraries,
        "words": to_json(&client.my_words(None)?),
        "appearance": to_json(&client.appearance()?),
        "reader_settings": to_json(&client.reader_settings()?),
        "known_devices": to_json(&client.known_devices()?),
        "jobs": to_json(&client.jobs()?),
        "connection": client.connection().map(|c| to_json(&c)).unwrap_or(Value::Null),
        "macs": client.connected_macs().map(|m| to_json(&m)).unwrap_or(Value::Null),
        "offline": offline,
    }))
}

fn run(client: &Client, command: &str, arg: &mut dyn FnMut() -> String) -> ApiResult<Value> {
    Ok(match command {
        "connection" => to_json(&client.connection()?),
        "status" => to_json(&client.server_status()?),
        "code" => to_json(&client.new_pairing_code(level(&arg()))?),
        "connect" => to_json(&client.connect_to(&arg())?),
        "pair" => to_json(&client.pair_with_code(&arg())?),
        "ask" => to_json(&client.ask_to_pair()?),
        "check" => to_json(&client.check_connection()?),
        "this-mac" => to_json(&client.use_this_mac()?),
        "macs" => to_json(&client.connected_macs()?),
        "answer" => {
            let mac = arg();
            let allow = arg() == "allow";
            let level = level(&arg());
            let requests = client.connected_macs()?.requests;
            let Some(request) = requests.iter().find(|r| r.id == mac) else {
                return Err(ryn_api::ApiError::not_found(
                    "The request is no longer open.",
                ));
            };
            client.answer_request(&mac, request.at, allow, level)?;
            Value::Null
        }
        "ask-flood" => {
            let address = arg();
            let count = arg()
                .parse()
                .unwrap_or_else(|_| fail("ask-flood: the count is not a number"));
            ask_flood(&address, count)?
        }
        "level" => {
            let mac = arg();
            client.set_mac_level(&mac, level(&arg()))?;
            Value::Null
        }
        "remove" => {
            client.remove_mac(&arg())?;
            Value::Null
        }
        "listen" => {
            let address = match arg().as_str() {
                "all" => ListenAddress::AllNetworks,
                _ => ListenAddress::ThisMac,
            };
            let port = arg().parse().unwrap_or_else(|_| fail("listen: no port"));
            client.set_listen(address, port)?;
            to_json(&client.server_status()?)
        }
        "server" => {
            client.set_server_enabled(arg() == "on")?;
            to_json(&client.server_status()?)
        }
        "menu-bar" => {
            client.set_menu_bar_icon(arg() == "on")?;
            to_json(&client.server_status()?.menu_bar_icon)
        }
        "reader-apps" => to_json(&client.reader_apps()?),
        "opds" => {
            client.set_reader_app_sharing(arg() == "on")?;
            to_json(&client.reader_apps()?)
        }
        "opds-port" => {
            let port = arg().parse().unwrap_or_else(|_| fail("opds-port: no port"));
            client.set_reader_app_port(port)?;
            to_json(&client.reader_apps()?)
        }
        "add-reader-app" => {
            let name = arg();
            let reading = arg() == "reading";
            to_json(&client.add_reader_app(&name, reading)?)
        }
        "remove-reader-app" => {
            client.remove_reader_app(&arg())?;
            Value::Null
        }
        "shelf" => {
            let library = first_library(client)?;
            let id = book(&arg());
            client.set_shelf(&library, id, &arg(), true)?;
            Value::Null
        }
        "series" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let name = arg();
            let index = arg().parse().unwrap_or_else(|_| fail("series: no number"));
            let edit = ryn_api::BookEdit {
                series: Some(Some(ryn_api::SeriesRef { name, index })),
                ..ryn_api::BookEdit::default()
            };
            to_json(&client.edit_details(&library, id, &edit)?)
        }
        "libraries" => to_json(&client.libraries()?),
        "state" => state(client)?,
        "books" => {
            let library = first_library(client)?;
            let rows = client.list_books(&library, &BookQuery::default())?;
            Value::Array(
                rows.iter()
                    .map(|r| {
                        json!({
                            "id": r.id.0,
                            "title": r.title,
                            "status": r.status,
                            "percent": r.percent_read,
                        })
                    })
                    .collect(),
            )
        }
        "add" => {
            let library = first_library(client)?;
            to_json(&client.add_books(&library, &[PathBuf::from(arg())])?)
        }
        "new-library" => to_json(&client.create_library(&arg())?),
        "add-to" => {
            let library = named_library(client, &arg())?;
            to_json(&client.add_books(&library, &[PathBuf::from(arg())])?)
        }
        "read-in" => {
            let library = named_library(client, &arg())?;
            let id = book(&arg());
            let percent: f32 = arg()
                .parse()
                .unwrap_or_else(|_| fail("read-in: no percent"));
            client.record_progress(&library, id, percent)?;
            Value::Null
        }
        "open-file" => match client.open_file(Path::new(&arg()), None)? {
            ryn_api::FileOpening::InLibrary { library, book } => {
                let name = client
                    .libraries()?
                    .into_iter()
                    .find(|l| l.id == library)
                    .map(|l| l.name);
                json!({ "library": name, "book": book.0 })
            }
            ryn_api::FileOpening::Outside(file) => {
                let opened = json!({ "outside": file.copy });
                client.close_file(file.id)?;
                opened
            }
            ryn_api::FileOpening::AlreadyOpen(file) => json!({ "already_open": file.0 }),
        },
        "remove-book" => {
            let library = first_library(client)?;
            client.remove_book(&library, book(&arg()))?;
            Value::Null
        }
        "progress" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let percent: f32 = arg()
                .parse()
                .unwrap_or_else(|_| fail("progress: no percent"));
            client.record_progress(&library, id, percent)?;
            Value::Null
        }
        "set-status" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let text = arg();
            let status = match text.as_str() {
                "none" => None,
                _ => Some(
                    serde_json::from_value::<ryn_api::ReadingStatus>(json!(text))
                        .unwrap_or_else(|_| fail(&format!("no status {text}"))),
                ),
            };
            client.set_status(&library, id, status)?;
            Value::Null
        }
        "highlight" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let mut chapter = 0;
            // The end of the book, or the first chapter with text.
            let made = loop {
                match client.reader_chapter(&library, id, chapter) {
                    Ok(found) if found.length >= 20 => {
                        break Some(client.create_highlight(
                            &library,
                            id,
                            &NewHighlight {
                                chapter,
                                start: 0,
                                end: 20,
                                color: HighlightColor::Yellow,
                                note: Some("ryn-check".into()),
                            },
                        )?);
                    }
                    Ok(_) => chapter += 1,
                    Err(e) if chapter > 0 && e.kind == ErrorKind::NotFound => break None,
                    Err(e) => return Err(e),
                }
            };
            to_json(&made)
        }
        "highlight-text" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let text = arg();
            let color: HighlightColor = serde_json::from_value(json!(arg())).unwrap_or_else(|_| {
                fail("highlight-text: the colour is yellow, pink, blue, or green")
            });
            let note = Some(arg()).filter(|n| n != "-");
            let found = first_match(client, &library, id, &text)?;
            let made = client.create_highlight(
                &library,
                id,
                &NewHighlight {
                    chapter: found.chapter,
                    start: found.start,
                    end: found.end,
                    color,
                    note,
                },
            )?;
            to_json(&made)
        }
        "bookmark" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let found = first_match(client, &library, id, &arg())?;
            let position = position_of(client, &library, id, &found)?;
            to_json(&client.add_bookmark(&library, id, &position)?)
        }
        "position" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let found = first_match(client, &library, id, &arg())?;
            let position = position_of(client, &library, id, &found)?;
            client.set_reading_position(&library, id, &position)?;
            to_json(&position)
        }
        "save-word" => {
            let term = arg();
            let library = first_library(client)?;
            client.save_word(&term, &library, book(&arg()))?;
            Value::Null
        }
        "download-voice" => {
            let pack = arg();
            client.download_voice_pack(&pack)?;
            // The download runs in the background of the core: wait until the pack is ready,
            // at most 30 minutes.
            let mut state = Value::Null;
            for _ in 0..1800 {
                let settings = client.speak_settings(&[])?;
                let found = settings.packs.iter().find(|p| p.id == pack);
                state = to_json(&found.map(|p| &p.state));
                if found.is_some_and(|p| p.state == ryn_api::DictionaryState::Ready) {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
            state
        }
        "count-words" => {
            let library = first_library(client)?;
            to_json(&client.count_words(&library, book(&arg()))?)
        }
        "highlights" => {
            let library = first_library(client)?;
            to_json(&client.book(&library, book(&arg()))?.annotations)
        }
        "offline" => {
            let library = first_library(client)?;
            let id = book(&arg());
            client.set_available_offline(&library, id, arg() == "on")?;
            to_json(&client.offline_books(&library)?)
        }
        "open" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let reader = client.open_reader(&library, id)?;
            let chapter = client.reader_chapter(&library, id, 0)?;
            json!({ "chapters": reader.chapters.len(), "first_chapter_length": chapter.length, "position": to_json(&reader.position) })
        }
        "appearance" => to_json(&client.appearance()?),
        "set-accent" => {
            let name = arg();
            let accent: Accent = serde_json::from_value(Value::String(name.clone()))
                .unwrap_or_else(|_| fail(&format!("no accent {name}")));
            let mut appearance = client.appearance()?;
            appearance.accent = accent;
            client.set_appearance(appearance)?;
            to_json(&client.appearance()?)
        }
        "introduced" => {
            let mut appearance = client.appearance()?;
            appearance.accessibility.introduced = true;
            client.set_appearance(appearance)?;
            to_json(&client.appearance()?.accessibility)
        }
        "reader-settings" => to_json(&client.reader_settings()?),
        "set-text-size" => {
            let mut settings = client.reader_settings()?;
            settings.font_size = Some(arg().parse().unwrap_or_else(|_| fail("no size")));
            client.set_reader_settings(settings)?;
            to_json(&client.reader_settings()?)
        }
        "import" => {
            let folder = arg();
            let source = (folder != "default").then(|| PathBuf::from(folder));
            let report = client.import_calibre(source)?;
            json!({ "library": report.library.name, "books": report.books_imported })
        }
        "import-into" => {
            let library = named_library(client, &arg())?;
            let source = PathBuf::from(arg());
            let job =
                client.start_import(Some(source), &ryn_api::ImportInto::Library(library), &[])?;
            // The import runs as a job: wait for its end, at most 10 minutes.
            let mut last = to_json(&job);
            for _ in 0..1200 {
                let jobs = client.jobs()?;
                match jobs.iter().find(|j| j.id == job.id) {
                    Some(now) if now.state == ryn_api::JobState::Running => {
                        std::thread::sleep(Duration::from_millis(500));
                    }
                    Some(now) => {
                        last = to_json(now);
                        break;
                    }
                    None => break,
                }
            }
            last
        }
        "devices" => to_json(&client.detect_devices()?),
        "kobo-sync" => {
            let library = first_library(client)?;
            let mount = PathBuf::from(arg());
            let preview =
                client.preview_device_sync(&library, &mount, SyncDirection::FromDevice)?;
            let report = client.apply_device_sync(
                &library,
                preview.id,
                &ryn_api::SyncChoices {
                    merge: true,
                    unchecked: Vec::new(),
                },
            )?;
            json!({ "preview": to_json(&preview), "report": to_json(&report) })
        }
        "spine" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let spine = match arg().as_str() {
                "none" => None,
                "book-file" => Some(ryn_api::SpineSource::BookFile),
                file => Some(ryn_api::SpineSource::File(PathBuf::from(file))),
            };
            let edit = ryn_api::BookEdit {
                spine: Some(spine),
                ..ryn_api::BookEdit::default()
            };
            to_json(&client.edit_details(&library, id, &edit)?)
        }
        "detail" => {
            let library = first_library(client)?;
            let d = client.book(&library, book(&arg()))?;
            json!({
                "title": d.row.title,
                "spine": d.spine.map(|s| json!({"origin": s.origin, "width": s.width, "height": s.height})),
                "file_spine": d.file_spine,
                "authors": d.row.authors,
                "series": d.row.series.map(|s| json!({"name": s.name, "index": s.index})),
                "formats": d.row.formats,
                "readable": d.row.readable,
                "pages": d.page_count,
                "pages_estimated": d.page_count_estimated,
                "words": d.word_count,
                "publisher": d.publisher,
                "pubdate": d.pubdate,
                "languages": d.row.languages,
                "genres": d.genres,
                "extra": d.extra,
                "cover": d.row.cover_path,
                "files": d.files.iter().map(|f| json!({"format": f.format, "size": f.size})).collect::<Vec<_>>(),
            })
        }
        "comic" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let comic = client.open_comic(&library, id)?;
            let first = client.comic_page(&library, id, 0)?;
            client.close_reader(&library, id)?;
            json!({
                "pages": comic.pages.len(),
                "direction": comic.direction,
                "spreads": comic.pages.iter().enumerate().filter(|(_, p)| p.spread).map(|(i, _)| i).collect::<Vec<_>>(),
                "corrupt": comic.pages.iter().filter(|p| p.is_corrupt()).map(|p| p.name.clone()).collect::<Vec<_>>(),
                "names": comic.pages.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
                "first_page_file": first,
            })
        }
        "send" => {
            let library = first_library(client)?;
            to_json(&client.send_to_device(&library, &[book(&arg())])?)
        }
        "device-books" => {
            let library = first_library(client)?;
            to_json(&client.device_books(&library)?)
        }
        "remove-from-device" => {
            let library = first_library(client)?;
            let id = book(&arg());
            let mount = PathBuf::from(arg());
            client.remove_from_device(&library, id, &mount)?;
            to_json(&client.device_files(&library, id)?)
        }
        "stats" => {
            let range = match arg().as_str() {
                "week" => ryn_api::StatsRange::Week,
                "month" => ryn_api::StatsRange::Month,
                "year" => ryn_api::StatsRange::Year,
                "all" => ryn_api::StatsRange::AllTime,
                other => fail(&format!("no range {other}")),
            };
            let library = first_library(client)?;
            let started = std::time::Instant::now();
            let stats = client.reading_stats(&ryn_api::StatsQuery {
                scope: ryn_api::StatsScope::Library(library),
                range,
                day: None,
                zone: None,
                years_of: None,
            })?;
            json!({
                "ms": started.elapsed().as_secs_f64() * 1000.,
                "seconds": stats.seconds,
                "finished": stats.finished_count,
            })
        }
        "health" => {
            let library = first_library(client)?;
            let started = std::time::Instant::now();
            let health = client.library_health(&library)?;
            let first = health
                .checks
                .iter()
                .find(|c| c.count > 0)
                .map_or(ryn_api::health::Check::MissingDetails, |c| c.check);
            let findings = client.health_findings(&library, first)?;
            let open = started.elapsed();
            let started = std::time::Instant::now();
            client.library_health(&library)?;
            client.health_findings(&library, first)?;
            let again = started.elapsed();
            json!({
                "open_ms": open.as_secs_f64() * 1000.,
                "again_ms": again.as_secs_f64() * 1000.,
                "groups": health.duplicate_count,
                "unchecked": health.unchecked,
                "first_check": first.id(),
                "findings": findings.total,
                "checks": health
                    .checks
                    .iter()
                    .map(|c| (c.check.id(), c.count))
                    .collect::<std::collections::BTreeMap<_, _>>(),
            })
        }
        "check-files" => {
            let library = first_library(client)?;
            let started = std::time::Instant::now();
            let files = client.check_library_files(&library)?;
            json!({
                "files": files,
                "ms": started.elapsed().as_secs_f64() * 1000.,
            })
        }
        "wait" => {
            let seconds: u64 = arg().parse().unwrap_or(1);
            std::thread::sleep(Duration::from_secs(seconds));
            Value::Null
        }
        other => fail(&format!("unknown command {other}")),
    })
}

/// Asks the server at `address` to pair `count` times with one Mac ID and one key, and
/// counts the answers by their kind (`Waiting`, `Refused`, ...). Each request replaces
/// the request that waits, with a new pairing number and a new `at`: a request of the
/// same Mac ID with another key would not replace it (`docs/engine/server.md`, "Pairing").
/// The check pins no key: it is not a pairing.
fn ask_flood(address: &str, count: usize) -> ApiResult<Value> {
    let endpoint = Endpoint::tcp(address)?;
    let identity = Identity {
        mac_id: "ryn-check-ask-flood".into(),
        mac_name: "ryn-check".into(),
    };
    let key = ryn_protocol::keys::HybridKey::generate();
    let mut answers: std::collections::BTreeMap<String, usize> = Default::default();
    for _ in 0..count {
        let (failure, _) = Link::ask_to_pair(&endpoint, &identity, &key, &|_| None);
        let debug = format!("{failure:?}");
        let kind = debug
            .split(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or_default()
            .to_owned();
        *answers.entry(kind).or_default() += 1;
    }
    Ok(json!({ "asked": count, "answers": answers }))
}

/// The agent of the background server. On Linux, `server on` starts the server of the app
/// next to this program (`readwyn --server`), as the app does at "Readwyn server" on: a
/// task that answers a request to pair needs the server before the app starts
/// (`docs/ui/accessibility.md`, "The robots"). Elsewhere, `ryn-check` starts no server.
fn agent() -> Arc<dyn ryn_client::Agent> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(SiblingServer)
    }
    #[cfg(not(target_os = "linux"))]
    {
        Arc::new(NoAgent)
    }
}

/// Starts `readwyn --server` of the folder of this program, in a process group of its own,
/// so that the server runs after `ryn-check` ends.
#[cfg(target_os = "linux")]
struct SiblingServer;

#[cfg(target_os = "linux")]
impl ryn_client::Agent for SiblingServer {
    fn register(&self) -> ryn_api::ApiResult<()> {
        use std::os::unix::process::CommandExt;
        let me = std::env::current_exe().map_err(|e| ryn_api::ApiError::other(e.to_string()))?;
        let app = me.with_file_name("readwyn");
        std::process::Command::new(&app)
            .arg("--server")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .map(|_| ())
            .map_err(|e| ryn_api::ApiError::other(format!("{}: {e}", app.display())))
    }

    fn unregister(&self) -> ryn_api::ApiResult<()> {
        Ok(())
    }
}
