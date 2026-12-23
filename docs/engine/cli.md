# The command-line program

`readwyn-cli` is the command-line program of the Readwyn app. A person or an agent that runs commands uses Readwyn with it, without the window: an agent can find a book, read its text, keep the reading status, the shelves, the highlights, and My Words, import, and send books to an e-reader for its user. This document gives the rules and the design of the program. The manual page is `site/content/help/command-line.md`. `docs/features.md` row 48 tells what the user gets.

## The program

- The crate `crates/ryn-cli` holds the program. It is a library: the program `readwyn` of `crates/ryn-app` runs it (`ryn_cli::wanted`, `ryn_cli::main`).
  - Reason: a second program with `ryn-core` would add the size of the business logic to the app (the size target of the Mac app is 50 MB installed). The program `readwyn` already holds it.
- `readwyn` runs the command-line program in two cases:
  - The name of the program, without its extension, is `readwyn-cli`, without regard to case. A link `readwyn-cli` to `readwyn` gives this name.
  - The first argument is `--cli`. The arguments after it are the command line.
- `main` of `crates/ryn-app/src/main.rs` checks this first: before the log of the app, the crash report hook, the language of the app, and the one-instance check of Windows. A command therefore opens no window and writes no crash report for the card of the app.
- Where the program is:

| System | Path | What it is |
|---|---|---|
| macOS | `Readwyn.app/Contents/Helpers/readwyn-cli` | A symbolic link to `../MacOS/readwyn` (`tools/make-app`). |
| Linux | `/usr/bin/readwyn-cli` | The launcher of `crates/ryn-cli-launcher` in the deb and the rpm (`crates/ryn-app/Cargo.toml`, `tools/make-linux-packages`). |
| Windows | `readwyn-cli.exe` next to `readwyn.exe`, and the alias `readwyn-cli.exe` on the `Path` | The launcher of `crates/ryn-cli-launcher` (`tools/make-windows-packages`). The manifest of the package gives the alias (`docs/platforms/windows.md`, "The package"). |

- On macOS the program is the program of the app with its signature. So the Keychain items of the app open without a prompt.
- The launcher `readwyn-cli` is a console program: it starts `readwyn --cli ARGS` from its own folder with its terminal, and exits with its exit status. The module doc of `crates/ryn-cli-launcher/src/main.rs` gives why Windows and Linux use it.
- The Linux and Windows packages put the program on the `PATH`. On macOS, Settings › Libraries puts it there ("On the PATH of a Mac").

## On the PATH of a Mac

Terminal finds `Contents/Helpers/readwyn-cli` by its name only through a link in a folder of the `PATH`. The group "Command line" of Settings › Libraries makes the link `/usr/local/bin/readwyn-cli` (`ryn_api::command_line::LINK`). The boards are `SettingsLibrariesCommandLine.dc.html` and `SettingsLibrariesCommandLineStore.dc.html`.

- `AppCalls::command_line` and "Install…" (`AppCalls::install_command_line`): the doc comments of `status` and `install` (`crates/ryn-platform/src/command_line.rs`). The calls never go over the wire: the program is on the computer of the app, not on the server. `ryn_api::command_line` gives the states of the link and the command for Terminal of the App Sandbox build.
- The link leads to the program in the app, so an update of the app keeps it. If the user moves the app, the state is `other`, and "Install…" makes the link again.

## In the App Sandbox

Every macOS build runs in the App Sandbox (`docs/engine/server.md`, "The App Sandbox"). The program is the program of the app (`Contents/Helpers/readwyn-cli` is a link to `Contents/MacOS/readwyn`), so it runs in the sandbox of the app also when Terminal starts it, with the container of the app. A path on a command line gives no access to its file: only a Finder dialog or a drag does.

- The program reads the files of the Downloads folder without a folder that the user allowed: `macos/Readwyn.entitlements` has `com.apple.security.files.downloads.read-only`.
- The group "Command line" of Settings › Libraries lists the folders that the program can use (`SettingsLibrariesCommandLineFolders.dc.html`). "Add Folder…" opens the folder dialog of macOS, and the app keeps a bookmark of the chosen folder (`FolderAccess::allow`, `crates/ryn-platform/src/access.rs`). "Remove" takes the folder from the list. A process that opened the folder keeps the access of the system until it ends.
- The calls `command_line_folders`, `allow_command_line_folder`, and `remove_command_line_folder` of `AppCalls` never go over the wire: the bookmarks are in the container of this Mac.
- The program opens the allowed folder of a path before it reads or writes the file itself (`ryn_platform::access::open_in_this_process`). The process that holds the libraries opens the allowed folder of each file of an add (`add_in_modes` of `crates/ryn-health/src/lib.rs`), of a calibre library, and of an e-reader (`Core::open_access`), because a holder on this Mac reads the path itself.
- A file that the sandbox refuses fails with `core-command-line-no-access`, which names its folder and Settings › Libraries › Command line. `book add` reports it in `failed` and adds the other files. `import calibre FOLDER`, `calibre scan FOLDER`, `--out`, and `--rules` fail with the kind `io`.

## Which process holds the libraries

- A command never holds the libraries itself. Every command is a client of the process that holds them, through its Unix socket, with the Admin level of the same user. So the program behaves the same whether the app is open or closed.
- If the app or the background server runs, a command connects to it. The window shows each change at once.
- If no process holds the libraries, the command starts the command host and connects to it ("The command host").
- If the holder goes away during a command (the command host gives the libraries to the app, or stops), the client finds the next holder in the same way (`Client::set_host_finder`), and runs the call again if the call did not run ("The drain" of `docs/engine/server.md`).
- Commands at the same time work, whether the app is open or closed. `books` works while an import runs.
- A job of a command goes on after the command ends. `--no-wait` works in every case, and `jobs`, `job wait`, and `job stop` find the job.
- The commands show the libraries that the app shows: if the app is connected to another computer, the commands go to that server too.
- `status` gives the holder of the libraries (its doc comment in `crates/ryn-cli/src/other.rs`).

## The command host

The command host is the process `readwyn --cli-host` (`crates/ryn-cli/src/host.rs`). It holds the libraries for the commands while no app and no background server runs. The owner chose it over a queue of commands: with a queue, the program behaves differently when the app is closed.

- The module documentation, the functions, and the constants of `crates/ryn-cli/src/host.rs` give how a command starts the command host (its program file, its one argument, the detach, its folder, the files and handles that it keeps), how long a command waits for its socket, the log `cli-host.log`, and the wait of a new command host for the lock.
- The command host runs the server of the app with the role of the command host (`Server::for_command_host`): the Unix socket only ("The defences of the command host"). If the Unix socket does not start (for example, its folder is not private), the command host releases the libraries and exits, and the reason goes into its log.
- The command host accepts the calls that change the settings of Readwyn server and of the reader apps (`SetListen`, `AddReaderApp`, `SetReaderAppSharing`). They write `server.json` and `reader-apps.json`, and they take effect when the app or the background server holds the libraries. Only a process of the same user can make them.
- The command host stops in these cases:
  - The idle time passes with no connection, no call, and no running job (`host::IDLE`, `READWYN_HOST_IDLE`). The command host reads the activity of its server (`Server::activity`).
  - The app starts. The app asks the command host for the libraries (`host_of_this_mac` in `crates/ryn-client/src/start.rs`). The window shows the jobs that the command host hands over.
  - The background server and the headless server `ryn-server` ask for the libraries in the same way, every 5 s while they wait for the lock (`ryn_client::stop_command_host`).
  - `readwyn-cli host stop`.
- Before the command host gives up the libraries, it drains: it takes no new connection, ends each running call and sends its answer, and then releases the libraries (`Server::release`, "The drain" of `docs/engine/server.md`). After the release, it waits up to 5 s for its open connections to close, and exits.
- `book open` sends the URL of the book to the command host (`Wired::show_urls`). The command host gives up the libraries, then starts the app with the URL, as the background server does ("The app"). Only `file://` and `readwyn://` URLs go to the app (`app_url` in `crates/ryn-cli/src/lib.rs`). On Linux, the background server finds the app with a window by `app_processes` in `crates/ryn-app/src/agent_linux.rs`.

### The defences of the command host

| Risk | Defence |
|---|---|
| Another user of the computer connects. | The command host uses the Unix socket of the app (`docs/engine/server.md`, "The Unix socket"): mode `0600` in a private folder, and on Windows a folder with an ACL for its owner only. If the mode does not change, the socket does not start. If the folder is not private, the command host does not start. Both ends check the user of the other end. The greeting to a process of another user has no ID, name, version, or system of the server. |
| Another user makes a socket at the path first. | The client connects only to a socket that this user owns, and only to a peer of this user. |
| A peer on the network reaches the libraries. | The server of the command host never opens a TCP port or the catalogue of the reader apps, whatever `ServerConfig::enabled` says, makes no pairing code, and refuses `set_enabled` (`Server::for_command_host`, `Server::shares_network`). The role is fixed when the server is made: no call changes it. The server announces nothing on the network. |
| Another program starts in place of Readwyn. | The command starts `current_exe` with fixed arguments. On macOS this is the signed program of the app. The command host starts the app only with `file://` and `readwyn://` URLs. |
| The stop reaches another server. | `StopCommandHost { pid }`: only the command host with that process ID stops. The background server refuses the call, so a stop that comes after the command host left does not turn off Readwyn server. |
| A command holds the libraries itself. | A client with a host finder (a command) refuses `set_server_enabled`: it never takes the libraries back in its own process (`client-server-switch-in-the-app`). |
| A forgotten process runs on. | The idle stop (at most 1 hour, whatever `READWYN_HOST_IDLE` says), the stop when the app, the background server, or `ryn-server` starts, `host stop`, and `holder` with `command_host_pid` in `status`. |
| Two processes write the libraries. | The library lock, as before. |
| A call is lost when the holder changes. | The drain. A call that the draining server refused before it ran (`ErrorMark::NotRun`) runs again at the next holder. A call that ran in part (`ErrorMark::LibrariesClosed`) does not run again (`docs/engine/server.md`, "The drain"). |

A program that runs as the same user is out of scope: it can read the files of the libraries directly, and it can use the socket of the app whenever the app runs (`docs/security.md`).

## The command line

- `readwyn-cli COMMAND [ARGUMENTS] [OPTIONS]`. A command is one word (`books`) or two words (`book edit`). `readwyn-cli help`, `--help`, or no argument prints the help with every command. `readwyn-cli help COMMAND` and `COMMAND --help` print the help of one command. A group without its second word (`readwyn-cli book`) prints the commands of the group as an error.
- The doc comments of `crates/ryn-cli/src/args.rs` (the options and the options of every command), `find_library` (a library), `book_id`, `Ctx::books_in`, and `read_ids` (the book IDs, `ID...`, and `-`), `one_or_many` (the answer for many books), `Ctx::require_yes` (`--yes`), and `books::edit` give the rules of the arguments.

## The output

- A command prints one JSON value on the standard output. The JSON is compact, one line, unless `--pretty` or the standard output is a terminal.
- `book text` and `highlights export` print text. With `--json` they print JSON.
- The JSON uses these forms:
  - The forms of a book, a time, a rating, `progress`, and a status are in the module doc of `crates/ryn-cli/src/json.rs`.
- The commands of the stats, the jobs, the devices, the services, the health, and the server print the answers of `Backend` as their serde form.
- An error prints `{"error":{"kind":KIND,"message":TEXT}}` on the standard error. KIND is `usage` for a wrong command line, `timeout` for a wait that reached its limit, else the kind of the `ApiError`: `not-found`, `invalid`, `io`, `network`, `not-connected`, `forbidden`, or `other`.
- The JSON of the error is the last line of the standard error. A line before it is a warning of Readwyn, for example "the key of the server cannot be read" on a Linux computer without a Secret Service. A command that succeeds can also print a warning there.
- The exit status tells the kind of the error ("Exit status").
- The messages of Readwyn are in the language of the app (`docs/ui/text.md`, "The language of the app"). The help, the usage errors, and the keys of the JSON are English: an agent reads them.

## Exit status

Each kind of error gets its own exit status: `ryn_cli::status_of` gives the status of each kind. The JSON of the error on the standard error does not change.

## Lists

The module doc of `crates/ryn-cli/src/lists.rs` gives `--fields` and `--jsonl`, which every command that prints a list takes.

## Jobs

`Ctx::wait_job` in `crates/ryn-cli/src/commands.rs` gives the wait of a command for its job, `--no-wait`, and `--timeout`.

## Smart shelves

The module doc of `crates/ryn-cli/src/smart.rs` gives the JSON of the rules, `--rules`, the check of each rule, and how a smart shelf is found.

## Health and duplicates

The module doc of `crates/ryn-cli/src/health.rs` gives the IDs of the findings and of the groups of duplicates, and `--apply`.

## Details and covers

The module doc of `crates/ryn-cli/src/details.rs` gives the jobs, the review, and the files of the covers.

## E-readers and reading services

The module doc of `crates/ryn-cli/src/devices.rs` gives `--device`, SERVICE, and the developer key of `service key`.

## Audiobooks and dictionaries

The module doc of `crates/ryn-cli/src/extras.rs` gives the wait of `audiobook create` and `dictionary download`, and the voice of an audiobook.

## Comics

The module doc of `crates/ryn-cli/src/comics.rs` gives the usage error of a comic in `book text` and `book search`, and the file of `comic page`.

## Another computer

- The commands follow the server that the app shows: the client of the program reads `connection.json` (`Client::restore`). `connect`, `pair`, and `server forget` change `connection.json`, so they change the server of the app too. A running app keeps the server that it shows until it starts again. So `connect ADDRESS` needs `--yes`.
- The module doc of `crates/ryn-cli/src/remote.rs` gives `computers` and `offline`.

## Shell completion

The module doc of `crates/ryn-cli/src/complete.rs` gives the scripts of `completions`, the hidden command `__complete`, its answer, the values that it completes, and its wait for the libraries.

## The text of a book

- `book text`, `book search`, `book toc`, `highlight add`, and `bookmark add` read the book as the reader does (`reader_book`), and open no session of it.
- So a command records no reading time, and the session of the book in an open window (`docs/reading/time.md`) goes on. `tests/reading.rs` and `tests/reading_beside_the_app.rs` check it.
- The doc comments of `text`, `toc`, and `Open::find` in `crates/ryn-cli/src/reading.rs` give `--chapter`, `--all`, the chapter numbers, and the place of `highlight add` and `bookmark add`. The module doc of `crates/ryn-cli/src/markdown.rs` gives the text: Markdown or plain.

## Commands

`readwyn-cli help` lists every command with its arguments and options, and `COMMAND --help` gives the help of one command (`COMMANDS` in `crates/ryn-cli/src/commands.rs`). The run of each command names the calls of `Backend` that it makes. The commands:

- The program and the libraries: `status`, `host stop`, `completions`, `version`, `libraries`, `library create`, `library rename`, `library delete`, `library order`, `library check`, `library compact`, `library convert`.
- The books: `books`, `book show`, `book add`, `book remove`, `book edit`, `book status`, `book rate`, `book review`, `book progress`, `book file`, `book cover`, `book merge`, `book lookup`, `book split`, `book toc`, `book text`, `book search`, `book open`, `book fetch-details`, `book count-words`.
- Comics and audiobooks: `comic pages`, `comic page`, `audiobook`, `audiobook create`, `audiobook stop`, `audiobook remove`.
- Shelves and facets: `shelves`, `shelf add`, `shelf remove`, `shelf rename`, `shelf delete`, `smart-shelf show`, `smart-shelf preview`, `smart-shelf save`, `smart-shelf delete`, `facets`, `series`.
- Highlights, bookmarks, and words: `highlights`, `highlights export`, `highlight add`, `highlight edit`, `highlight delete`, `highlight restore`, `bookmarks`, `bookmark add`, `bookmark remove`, `words`, `word save`, `word remove`, `define`, `dictionaries`, `dictionary download`, `dictionary stop`, `dictionary remove`, `dictionary order`.
- Stats and jobs: `stats`, `year-review`, `jobs`, `job wait`, `job stop`, `calibre scan`, `import calibre`.
- E-readers: `devices`, `device books`, `device send`, `device import`, `device sync`, `device remove`, `device rename`, `device forget`, `device options`, `device backups`, `device restore`, `device eject`.
- Reading services: `services`, `service sync`, `service connect`, `service key`, `service disconnect`, `service history`.
- Library health: `health`, `health findings`, `health fix`, `health ignore`, `duplicates`, `duplicates merge`, `duplicates ignore`, `duplicates unignore`, `details fetch`, `details found`, `details apply`, `covers find`, `covers found`, `covers apply`.
- Another computer: `server status`, `server code`, `server forget`, `connect`, `pair`, `computers`, `computer allow`, `computer deny`, `computer level`, `computer remove`, `offline`, `offline add`, `offline remove`, `offline clear`.

The rules of a command that its help does not give are in the doc comment of its function `run` in `COMMANDS`, for example `books::edit` for `book edit`.

## The app

- `book open` hands the URL of the book file to the app (`ryn_api::file_url`). The app opens the book of the library in the reader (`docs/reading/reader.md`, "A book file from the desktop").
- The URL goes through the socket of the process that holds the libraries (`Wired::show_urls`).
  - The app opens the book.
  - The background server starts the app if it does not run.
  - The command host gives up the libraries first, so that the app can take them (`Server::set_on_show`). Then it starts the app with the URL: `open -a` of the bundle on macOS, the program `readwyn` on Linux and Windows.

## Known limits

- The program has a command for each task of a library, not for each call of `Backend`. The settings of the app (also the voices), the listening, the 3D library, and the reader apps have no command: a command that plays sound on the computer that holds the libraries does not help an agent.
- A running app does not see a change of `connection.json` by `connect`, `pair`, or `server forget` until it starts again ("Another computer").
- The checks of the program run on Linux. The tests of `crates/ryn-app/tests/cli.rs` start processes and read `/proc`, so they run on Linux only.
