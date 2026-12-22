# The journey tests

A journey test does what a user does, in the build that ships, in a desktop VM. It acts through the accessibility tree, as a screen reader does, and then it checks the saved data. North-star rule 5 (`north-star.md`) asks for it: no journey of a user loses data.

The crate is `tools/journeys` (`ryn-journeys`). The accessibility clients are in `tools/ax-probe`: AT-SPI on Linux (`src/linux.rs`), the AX API on macOS (`src/mac.rs`), and one tree of nodes for both (`src/tree.rs`).

## The journeys

Each journey is one JSON file: `tools/journeys/journeys/<id>.json`. The column "Piece" names the piece of the next work that writes the journey ("The pieces of the next work").

| ID | Steps of the user | Fault runs | Piece | Exists |
|---|---|---|---|---|
| `read-continue` | Open a book, larger text, turn 5 pages, quit, start, Continue. | K during the write of turn 3. | Done. | Yes: Linux and macOS. |
| `gate` | Empty library, Add books through the open dialog (1 EPUB), open it, turn 3 pages, quit, start, Continue: 1 book, the same page and place, its files. The step `journey` of each landing (`docs/process.md`, "Landing on main"). | None. | G | Linux; macOS not run. |
| `first-books` | First run, Add books through the open dialog: EPUB, KEPUB, MOBI, PDF, a duplicate, a broken file. The library shows 4 books; `books` gives the 4 titles. | K during the import of the MOBI (book 3). K at book 3 of 20 needs `open_file` with many files. D. | C | Yes: Linux and macOS. |
| `navigate` | Contents, Go to page, Find › Stay here, bookmark, quit, Continue, the bookmark in the panel. The footnote needs a book with footnotes (`books`). | K after the bookmark. | C | Yes: Linux and macOS. |
| `organize` | Status, rating, shelf, filter by the shelf, smart shelf, search, sort. | K after the rating. | C | Yes: Linux and macOS. |
| `edit-details` | Edit title, author, series, and remove the cover; series of 3 books at once, numbered in order. A chosen cover image needs an image file in the Downloads folder (`books`). | D in the cover save. | C | Yes: Linux and macOS. |
| `comic-pdf` | Read a CBZ (two pages side by side on Linux) and a PDF, zoom the comic, continue each later. | K during turn 3 of the comic. | C | Yes: Linux and macOS. |
| `highlight-note` | Select with Shift+arrows, highlight, colour, note; Notebook search; export. | K after the note; D in export. | D | Yes: Linux and macOS. |
| `listen` | Get a voice, Listen, speed, stop, start again. | N in the download; D. | D | Yes: Linux and macOS. |
| `lookup-words` | Look up a word, save it to My Words. | K. | D | Yes: Linux and macOS. |
| `libraries-many` | New library, select many › shelf › remove › Undo, switch, delete a library. | K in the delete. | D | Yes: Linux and macOS. |
| `kobo-sync` | Connect, send 2 books, review a highlight from the image, apply both ways, eject. | E in the send; K in the apply. | E | Linux; macOS not run. |
| `kindle-sync` | Connect, send MOBI and AZW3, collection, clippings, `vocab.db` into My Words, eject. The AZW3 needs an AZW3 writer in `crates/ryn-fixtures` (the journey sends an EPUB). The clippings need `My Clippings.txt` in the image (the journey takes the note of the `.mbp`). `vocab.db` needs an image of Kindle firmware 5 or later. | E in the send; K in the apply of the collection. | E | Partly: no AZW3, clippings, or `vocab.db`. Linux; macOS not run. |
| `calibre-import` | Import the calibre library of the Kobo image. The image has no calibre library: the journey imports the standard library of `crates/ryn-fixtures` (`calibre`). | K at 30 %; D. | E | Partly: the library of `crates/ryn-fixtures`, not of the image. Linux; macOS not run. |
| `share-pair` | Pair with a code, see 3 remote books, set the status of one, read it; after a restart the kept key connects. | N in the library after the read. | F | Linux; macOS not run. |
| `offline` | Available offline, cut the network, read, highlight, restart, restore; the queue empties. | K in the flush. | F | Linux; macOS not run. |
| `home-seed` | Five books of five formats, a rating, a shelf, a highlight with a note, a word of My Words, a finished book, a larger text, 3 pages, quit. The release step saves this home ("Old data"). | None. | I | Linux; macOS not run. |
| `old-data` | Start the new build on each saved home of the system: the count of the books, the saved page and place, the text size, and the facts of its record ("Old data"). | None. | I | Linux; macOS not run. |
| `device-smoke` | Connect a Kobo, see it in the sidebar, send one book, eject, and find the whole book on the Kobo. | None. | A | Yes: Linux and macOS. |
| `device-smoke-kindle` | Connect a Kindle, see it in the sidebar, send one book, eject, and find the whole book on the Kindle. | None. | A | Yes: Linux and macOS. |
| `fault-disk` | Add a comic, start, and add a long MOBI. | D during the import; the recovery adds it again. | B | Linux; macOS 1 run. |
| `fault-network` | Pair with the other computer, read its book. | N while its library shows. | B | Linux; macOS not run. |

## How to run a journey

Run the host role on the build server, in your own worktree:

```sh
cargo run -p ryn-journeys -- run linux read-continue --repeat 20
cargo run -p ryn-journeys -- run macos read-continue --fault K --repeat 5
cargo run -p ryn-journeys -- run linux read-continue --language de
cargo run -p ryn-journeys -- list
```

- Without an ID, `run` runs every journey. With `--fault NAME`, it runs the fault run NAME of each journey that has one. `--repeat N` runs each journey N times on one install. `--language L` runs in the language `L` of `locales/` in place of the language of the journey. `--screen 1024x768` (Linux) sets the screen of the VM (`xrandr`), so the window (95 %) is 973 px.
- `run` takes the leases of `dc-lease` itself. Start it as a background task of your tool: if every slot is in use, it waits in the queue. With `--slot-wait SECONDS` (Linux), a run that gets no desktop slot in that time after the build ends as `NOT RUN`.
- After the last Linux run, release the lease of the VM: `dc-lease release readwyn-linux-desktop --repo <worktree>`. A finished run keeps its slot until the lease ends. If you stop a macOS run, run `dc-lease release readwyn-macos --repo <worktree>`.
- Linux: `run` builds `readwyn`, `readwyn-cli`, and the programs of `GUEST_PROGRAMS` in release in a work container (`tools/readwyn-linux box cargo`), each in its own cargo run, so that no feature of the runner reaches the app. The work container then stages the content of the deb at the paths of the deb ("Settled facts"). Under the lease of the pool `readwyn-linux-desktop`, `run` starts the desktop VM, installs that content and the programs, and runs the guest as the desktop user through `incus exec`.
- macOS: with one lease for the build and one for each run (`tools/journeys/src/batch.rs`), `run` sends the changed files to the tree of the checkout in the VM (`mac_tree_script`), builds `tools/make-app --sandbox` and the programs there, installs `Readwyn.app` in `/Applications`, and runs the guest as a launchd job in the session of the user.
- `run` prints one line for each run of a journey (the result, the step, and the reason), then the count of each result.
- The guest role runs one journey in the VM: `ryn-journeys guest FILE --record DIR [--fault NAME] [--language L]`, only in a VM (`vm.rs`).
- `list` reads each journey file, resolves each name in each language of `locales/`, and prints the steps and the faults. Run it on the host before a VM run.

## The three results

A run of a journey ends with one of three results.

| Result | Meaning | Exit status |
|---|---|---|
| `PASS` | Each step and each check held. | 0 |
| `FAIL` | The app is wrong: a control did not show by its deadline, a check found other data, the app showed an error that no step expects, the app hung, the app or `readwyn-cli` of the package did not start, the release build or the package failed (`build: FAIL`). | 1 |
| `NOT RUN` | The machine is wrong: the empty home failed (the keyring, `busctl`, a kill), the VM had no session, the screen of the Linux session stayed black, the install failed, `incus` or `orchard` failed, the guest gave no answer by its deadline, or a part of the journey is not built yet. | 2 |

- The summary line of `run` names the count of each result. The exit status of `run` is 1 if a run failed, else 2 if a run did not run, else 0.
- A hung app is `FAIL` with a record: each step and each call of `readwyn-cli` has a deadline. A hung machine is `NOT RUN`: each call of `incus`, `orchard`, and the guest has a deadline, and `run` stops the other runs of the VM. No run holds a lease without an end.
- A failed copy of a record keeps the results of the other runs: the line of the run says "no record".

## The format of a journey

A journey file has these keys. `read-continue.json` is the example.

| Key | Value |
|---|---|
| `id` | The file name without `.json`. |
| `about` | One sentence: what the user does. |
| `language` | The language of the system and of the app. `en` if it is not there. |
| `books` | The books that the guest writes into the Downloads folder before the first step. |
| `calibre` | A folder of the Downloads folder, for example `"Calibre Library"`. The guest writes the standard calibre library of `crates/ryn-fixtures` (8 books) into it before the first step. |
| `device` | The e-reader of the journey: `{"image": "kobo-libra-colour"}` or `"kindle-classic"` (`device::IMAGES`). Each run gets a new copy. |
| `server` | The other computer: `ryn-server` with `books`, `allow`, and `code` (`tools/journeys/src/server.rs`). `{server}` is its address, and `{server-code}` a new pairing code. |
| `home` | The journey runs once on each saved home of its system ("Old data"): `{"values": ["title", "page"]}`. `values` are the saved values that its steps read from the record of the home. |
| `steps` | The steps of the user, in order. |
| `faults` | The fault runs, by name. |

A part that is not built gives `NOT RUN` with the reason "not built yet: ..." and the file and folder that will build it. A check that is not built makes the journey file fail its validation with the same reason.

### Books

A book has `file` (the name in the Downloads folder) and `format`: `epub` (the default), `kepub`, `mobi`, `pdf`, `cbz`, or `broken`. The bytes come from `crates/ryn-fixtures` (`tools/journeys/src/books.rs`).

- A book of prose has `title`, `author`, `chapters` (8 by default), and `paragraphs` (20 by default, for each chapter). `"headings": true` starts each chapter with its title as a heading.
- A `cbz` book has `chapters` pages.
- A `broken` book has the bytes of no book. It needs no title.
- A duplicate has `copy_of`: the file name of an earlier book that is not a copy. It gets the same bytes under its own name, and it has no title and no author.

### Steps

A step has `name`, exactly one verb, and the optional keys `checks`, `errors`, and `limit`.

- `name`: unique in the journey, also among the steps of the recoveries. A fault and the record name a step by its name.
- `limit`: the deadline of the wait of the step, in seconds (1 to 300). Without it, a step has 10 s, and `start`, `quit`, and `open_file` have 30 s.
- `errors`: the errors of the app that the journey expects from this step to its end ("Errors of the app").
- `checks`: the checks of the saved data. They run after the step, while the app is closed: a step with checks is a `quit` or comes after one.

| Verb | Value | What it does | What it waits for |
|---|---|---|---|
| `start` | `{}` | Starts the installed app with `READWYN_LOG=debug`. | The main window: a node `window` named by the message `window-title` or `window-title-remote`. |
| `quit` | `{}` | Presses Quit: Ctrl+Q on Linux, ⌘Q on macOS. | The end of the process. |
| `press` | target | Presses the control with the first action of the tree. | The control. |
| `click` | target | Clicks the middle of the bounds of the control with the pointer of the system. | The control. |
| `focus` | target | Gives the keyboard focus to the control. | The control has the focus in the tree. |
| `key` | `{"keys": K, "times": N}` | Sends the keys N times, for example `right` or `primary-k`. `primary` is Ctrl on Linux and ⌘ on macOS. The window of the app comes to the front first. | Nothing: the next step waits. |
| `type` | `{"text": T, "clears": B}` | Waits until a text field has the focus, then types the text. | The value of that control holds the text. With `clears`, no control holds it. |
| `select` | `{"keys": K, "times": N, "text": NAME}` | Selects text with keys, for example `shift-right` 12 times. | The control that has the focus has a selection, which matches `text` if it is there. |
| `open_file` | `{"file": F}` | Chooses the file F of the Downloads folder in the open dialog of the system, which the step before opened. | The dialog is gone. |
| `see` | target | Nothing. | The control. |
| `gone` | target | Nothing. | No such control in a tree that the app served whole, with its window. |
| `cli` | call | Runs `readwyn-cli` with `args`. | The answer: exit status 0 and each `expect`. |
| `wait` | `{"cli": call}`, `{"server": call}`, or `{"queue_empty": {}}` | Runs the call or the check again each 100 ms. | It holds, for example `jobs` shows no job. |
| `connect` | `{}` | Plugs the e-reader in, and on macOS gives the app access. | The mount: 30 s. |
| `eject` | `{}` | Ejects the e-reader as the file manager does. | No mount: 10 s. |
| `cut_network`, `restore_network` | `{}` | Cuts the network to the other computer as N does, or ends the cut. | Nothing. |

### Targets

A target finds one control by its role and its name, never by its place or its pixels.

| Key | Value |
|---|---|
| `role` | Required. A role of `tools/ax-probe/src/tree.rs`: `button`, `text`, `textfield`, `dialog`, `window`, `status`, `alert`, `radio`, `tab`, and others. |
| `name` | Required. A name (below). |
| `value` | A name that the value of the control matches: the text of a field, or the number of a slider. |
| `unlike` | A saved key: the name of the control differs from that saved value. Or a map from an argument of a hole to a saved key: the text of each hole differs from its saved value. `{"page": "page-number"}` waits for another page number, whatever the total. |
| `save` | A key. The step saves the name of the control under it. |
| `keep` | A map from an argument of a hole of the name to a key: `{"page": "page-number"}` saves the page number of "p. 6 of 66". A hole of a name inside the name counts too. |
| `nth` | Takes the n-th match (from 1), in the order of a screen reader. |

If two controls match a target without `nth`, the step fails at its deadline and names both. A target needs `role` and `name`: `{}` is an error of the file.

### Names

| Name | Matches |
|---|---|
| `{"id": "book-action-read-spoken", "args": {"title": "The Quiet Harbour"}}` | A message of `locales/<language>/`. So a change of the English words breaks no journey. |
| `{"text": "The Quiet Harbour", "part": true}` | Text of the data, for example the title of a book. With `part`, the name holds the text and more. `part` also works with `id`. |
| `{"saved": "page"}` | The value that an earlier step saved. |
| `{"any": [NAME, NAME]}` | One of the names. Use it if the app shows another control in another state: a narrow window shows the icon button "Text and layout" (`reader-text-tip`), and a wide window shows the button "Text" (`reader-text`). |
| `{"keys": "⌘F"}` | The label of a shortcut on the guest: "⌘F" on macOS, "Ctrl+F" on Linux (`ryn_text::keys::key_label`). A narrow window names an icon button by its tooltip: Find is `reader-find-tip` with `{"shortcut": {"keys": "⌘F"}}`. |

An argument of a message is one of these:

- `"#"`: a number. The guest formats the message with the sample numbers 0, 1, 2, 5, 22, and 1000000, so the hole matches each plural form of the language ("1 star" and "4 stars"). The hole takes digits in groups ("1,204", "1.204", "1 204").
- `"*"`: any text.
- A text, for example `"The Quiet Harbour"`. A text that is a number selects the plural form, as the app does.
- A name: a message that the app puts into this one. Example: the footer status "Pages 11 to 12, 12%" is `reader-spoken-place` with `pages` (`reader-spoken-pages-counting`) and `percent` (`shared-percent` with `"#"`). A saved value as an argument (`{"saved": "page-number"}`) puts that text into the message.

A failure shows the expected text with `#` and `…` in the holes, for example `button "p. # of #"`, and a saved value with its key: `"p. 11 of 84" (saved "page")`.

### Calls and checks

A call of `readwyn-cli` has `args` and `expect`. `{downloads}` in an argument is the Downloads folder, and `{device}` the mount of the connected e-reader (also in `type` and `open_file`: `{"file": "{device}/Books/A.kepub.epub"}` chooses a book on the e-reader). `{server}` and `{server-code}` are as in `type`. Each call has the deadline of its step: a command that does not answer fails the step.

An `expect` has a JSON `pointer` (RFC 6901) and exactly one test:

- `equals`: a JSON value.
- `above`: a number.
- `present`: `true` (there and not `null`) or `false`.
- `equals_saved`: a saved key. The value is the value that a step saved from the screen: the same number as the language writes it ("1.204" is 1204 in German), or the same text. Use it to check that the second data path holds what the journey changed on the screen.

The checks:

| Check | What it checks |
|---|---|
| `{"cli": call}` | `readwyn-cli` reads the libraries, as the verb. |
| `{"file": {"path": P, "expect": [...]}}` | A JSON file of the app folder, for example `settings.json`. P is relative and has no `..`. |
| `{"files": {}}` | The files of the libraries, with the code of `ryn-store` and without the core: each log line whole with its CRC-32, no partial last line, and each blob with the hash of its name. Then `readwyn-cli library check`. |
| `{"device_sql": {"sql": S, "expect": V}}` | The copy of the run, not read through the app: `PRAGMA integrity_check` for each database that the e-reader has, then S gives V. `files(path, size)` lists its files; `whole_book(path)` gives `ok` for a whole book; `file_text(path)` gives the text of a file, or `NULL`. |
| `{"server": call}` | `ryn-check` with `args` on the other computer (`Check::Server`). |
| `{"queue_empty": {}}` | No change waits for the other computer (`Check::QueueEmpty`). |

`read-continue` checks the place and the text size outside the window: it keeps the percent of the footer status and the size of the Text panel, and after Quit it compares them with `book show` (`/progress`) and with `settings.json` (`/reader/font_size`).

### Errors of the app

A journey fails if the app shows an error that the journey does not expect.

- Each read of the tree looks for a node `alert`: an error toast (`crates/ryn-ui/src/window/toast.rs`, `crates/ryn-ui/src/reader/source.rs`), an error notice (`ui::spoken_alert`), and the crash card. A status toast is `status`, not `alert`.
- After each step and at the end, the guest reads the new lines of each `app.log`: a line at the level `ERROR` (`ERROR target: message`) or a panic (`panicked at`) is an error.
- At the end, a file in `Crash Reports` of the app folder is an error.
- A step that makes an error names it in `errors`, and the error is allowed from that step to the end: `{"alert": NAME}` for an alert, `{"log": TEXT}` for a log line that holds the text.

### Faults

A fault run: `"faults": {"NAME": {"kind": KIND, "after": STEP}}`, or `{"kind": KIND, "during": STEP, "when": CONDITION}`. NAME is one word: it names the record folder.

- `after`: the fault happens after the step ends. After it the app runs.
- `during`: the fault happens during the step, when the condition holds. The step acts (`press`, `click`, `key`, `type`, `select`, `open_file`, `quit`, `connect`, `eject`, and the network verbs); a step that only waits cannot have a fault. A `quit`, `type`, or `select` sends only its keys, and the fault comes before the end of its wait.
- `when`: `{"write": {}}` (the first event of a file of a library from the start of the action; with `path`, of that folder of the app folder), `{"device_write": {}}` (the first event of a file of the connected e-reader from the start of the action; with `path`, of that folder of its volume, for example `Books`), or `{"cli": call}` (the answer of `readwyn-cli` holds each `expect`, for example `jobs` shows 3 of 20).
- `recover`: the steps of the recovery. They cannot `start`, and they have no checks.
- `checks`: the checks after the recovery.
- `message`: the message IDs of the fault; default: its kind.
- E needs a `device`, and the e-reader is connected at the fault.

Each fault run has the same recovery, which the runner owns (`tools/journeys/src/guest.rs`, `Runner::recover`):

1. The fault ends (`heal`; for example D gives the disk room again).
2. If the app still runs, the runner quits it and waits for its end.
3. The runner starts the app and waits for the main window.
4. The steps of `recover` run: they see the library and the book at the saved place.
5. The runner quits the app.
6. The checks of the steps before the fault, the checks of the fault, and the check of the files hold.

| Kind | What happens | Built |
|---|---|---|
| K | The app gets `SIGKILL`, as a crash or a power loss does. | Yes. |
| D | The disk is full. | Yes. |
| N | The network ends. | Yes. |
| E | The e-reader goes away: the app stops (`SIGSTOP`), the USB disk of the e-reader goes out (`device::pull_out`), and the app goes on. `heal` plugs it back (`device::plug_back`). | Yes. |

Each kind is an `Injector` of `tools/journeys/src/faults/`.

- `inject` ends when the app shows the message of the fault; then the runner heals.
- A run that leaves state in the VM is `NOT RUN` (`leftovers`).

### The rules of a journey file

`ryn-journeys list` and the unit tests of `tools/journeys` read each journey file. A file fails them if:

- a step has no name, two verbs, or an unknown key, or two steps have one name;
- a target has no role or no name, or a name is empty;
- `keep` names an argument that is no hole;
- `gone` has no earlier step that sees the same control (role and name);
- `unlike` names a hole that the name does not have;
- a step uses a saved key before a step saves it (in a name, `unlike`, or `equals_saved`);
- a step acts on the window while the app is closed, starts the app while it runs, or checks the data while it runs;
- an `expect` has no test or two tests;
- a book has no title, or copies a book that is not before it;
- `connect`, `eject`, `device_sql`, or `{device}` has no `device`, `{device}` comes while the e-reader is not connected, `{server}` or a network verb has no `server`, or `{server-code}` has no `code`;
- `open_file` names an absolute path or `..`;
- a fault names no step, has both `after` and `during`, has `during` without `when`, or names a kind or a check that is not built;
- a `device_write` has no `device`, names a folder outside the volume, or comes while the e-reader is not connected (before a `connect`, after an `eject`);
- a name does not resolve in a language of `locales/`: a wrong message ID or a missing argument fails on the host, not in the VM.

## How to write a journey

1. Read the boards of the screens and the code of the feature (`docs/map.md`). Find the role and the message of each control: `crates/ryn-ui` sets them with `gpui::A11y` and `text!`.
2. Write `tools/journeys/journeys/<id>.json`. Start with the steps of the user, then the checks of the data after each quit, then the faults.
3. Run `cargo run -p ryn-journeys -- list` and `cargo test -p ryn-journeys` on the host.
4. Run the journey once on macOS early, then on Linux: a role or a window size of one system often differs from the other ("Rules").
5. Read the record of each failure: `steps.md`, `tree.txt`, and `screen.png`.
6. Plant a fault in the app that the journey must catch, run the journey, see it fail with a clear record, and revert the fault. Do not commit the fault.
7. Run the journey 20 times on each system, and each fault run 5 times on each system.

## Old data

The list of the saved homes is `tools/journeys/homes/<system>/<build>/`: one folder for each released build and each system. The list gets its first home at the beta release (`docs/process.md`, "Before a release"). Until then it is empty.

- The save: `cargo run -p ryn-journeys -- run linux home-seed --save-home tools/journeys/homes`, and the same with `macos`. After a PASS, the guest saves the app folder as `home.tar.gz` (without the cache folder) and the record `home.json`: the build (`readwyn-cli version`), the system, the date, the saved values of the steps, and the facts. The facts are the answers of `readwyn-cli books`, `highlights`, `shelves`, `words`, and `book show` of each book, with the keys of `FACT_KEYS` in `tools/journeys/src/home.rs` only. The run refuses to replace a saved home.
- The run: `old-data` runs once for each saved home, with the label `old-data-<build>-<n>`. The guest empties the home, puts the archive in place of the app folder, and runs the steps with the saved values. After the steps, it compares the facts of the new build with the record. Each fact of the record must hold; a new key is no difference. `differences.txt` in the record names each difference with its call and its JSON pointer.
- An empty list gives `PASS old-data in 0.0 s: no saved home: the list gets its first home at the beta release`, without the build and the VM.
- A damaged archive or record, or a missing saved value, is a FAIL at the step `empty home and books`: never NOT RUN.
- The app folder holds absolute paths (`libraries.json`), so each system has its own home, and the VM of the run has the user of the save. On macOS, the install copies the list of the tree beside the guest; `--homes DIR` (another list) is for Linux only.
- One saved home of `home-seed` has about 30 KB on Linux (2026-12-19: an archive of 25 KB, a record of 5 KB), so a release adds about 60 KB to the repository for two systems. The list is in the repository because it is small, and because each build of the tree checks it.

## The pieces of the next work

The next agents start from this branch. Each piece writes only its own files: the journey files of its journeys, and the folder of its piece. No piece changes the shared code: `tools/journeys/src/` (except the folders below), `tools/ax-probe/src/`, and the format of this document.

| Piece | Work | Files that it writes |
|---|---|---|
| A | The e-reader staging: `device`, `connect`, `eject`, `device_sql`. | `tools/journeys/src/device/` and `tools/incus/src/`. |
| B | The faults E, D, and N, and the other computer (`server`, `{server}`). | `tools/journeys/src/faults/`, `tools/journeys/src/server.rs`. |
| C | `first-books`, `navigate`, `organize`, `edit-details`, `comic-pdf`. | Their journey files. |
| D | `highlight-note`, `listen`, `lookup-words`, `libraries-many`. | Their journey files. |
| E | `kobo-sync`, `kindle-sync`, `calibre-import`. | Their journey files. They need A (and E needs B). |
| F | `share-pair`, `offline`. | Their journey files. They need B. |

- If a piece needs a verb, a check, a role, or a field that the format does not have, it does not change the shared code. It writes the need in its report: the verb, what it does on Linux and on macOS, what it waits for, and the journey step that needs it. Until then, the piece writes the other steps of the journey, and leaves the step out.
- If a part of the app has no role or no name that a journey can find, the piece reports it. The fix is in the app (`docs/ui/accessibility.md`), in its own commit with its own test.

## Rules

- The app gets no test hook. The runner uses only what a shipping build offers: the accessibility tree, the keys and the pointer of the system, the open dialog of the system, `readwyn-cli`, and the files.
- The runner uses no developer variable (`RYN_LANGUAGE`, `READWYN_HOST_IDLE`). The language comes from the system: `LANG` on Linux, `AppleLanguages` on macOS.
- No step sleeps for a fixed time. Each step reads its condition each 100 ms until it holds or its deadline passes (`tools/journeys/src/wait.rs`).
- No step compares pixels. The screenshot is only for the record.
- Wait only for a change that always happens, and only for the change that the step makes. A larger text size can leave the page line as it was in a wide window (macOS: "p. 6 of 66" at 19 pt and at 20 pt), because the line of the text grows with the font. In a spread it can change only the total (Linux: "p. 11 of 78" became "p. 11 of 84"). So `read-continue` changes the size on page 1, where the page number is 1 at each size, and each turn waits for another page number (`unlike` with a hole), not for another line.
- Wait for the value that you save. If a step saves a value that changes later (the percent of the footer), the target names the state that it belongs to (the status of the page that the page line shows).
- Check each journey on macOS early. The macOS window of the VM is 974 × 680 and shows one page; the Linux window is 1216 × 720 and shows a spread of two pages. A narrow window names some buttons by their tooltip.
- A journey counts only after 20 passes on each system, and after a planted fault fails it with a clear record. A fault run counts after 5 passes on each system.
- Each journey starts from an empty home: the guest ends each process of the app of the user, stops the command host, removes the app folder and the cache folder, sets the language of the system, and writes the books again. On Linux it also gives the user a new login keyring (`new_keyring` in `tools/journeys/src/desktop/linux.rs`). On macOS it deletes the Keychain items of the app and gives the old language back at the end.

## Limits

- A step: 10 s. A start, a quit, or an open dialog: 30 s. A step can ask for up to 300 s (`limit`).
- A journey or a fault run: 10 minutes. The guest: 15 minutes.
- The message of a fault: 60 s.
- A build: 60 minutes. Another call of `incus` or `orchard`: 10 minutes.
- The desktop session of a VM after its start: 5 minutes.

## The record

Each run writes `target/journeys/<run>/<os>/<id>[-<build>][-<fault>][-<language>][-<screen>]-<n>/` (`<build>`: the saved home of a run of `old-data`). `<run>` is the start time in seconds since 1970 and the process id (`<seconds>-<pid>`).

- Always: `steps.md`, one row for each step with its result and its time. The row of a step with checks shows what each check read.
- At a failure or a run that did not run, the whole record of the guest: `tree.txt` (the tree at the failure, or the last tree if the app ended), `screen.png`, `app.log` (and `app-2.log` for the second start), `cli-host.log`, `settings.json`, `cli.txt` (each call of `readwyn-cli` and its answer), `files.txt` (the checks of the files), the crash reports of the app folder, `guest.err`, and `outcome.txt`.
- `target/journeys/<run>/linux/` holds `bin/` (the archive of the deb content and the guest) and, after a failed build, `build-error.log` (its whole error).

## Planted faults

To see that a journey catches a fault, plant the fault in the app, run the journey, and revert the fault. Do not commit the fault.

- 2026-12-18: the call of `ryn_view::reader::place::set_settings` removed from `set_settings` in `crates/ryn-ui/src/reader/place.rs`. The page showed the larger text, but the app saved nothing. The journey failed at the step `quit` on both systems: `/reader/font_size is null, not "20" (saved "size-number")`.
- 2026-12-18: `finish_turn` in `crates/ryn-ui/src/reader/place.rs` set `Notice::failure("Planted error")` after each turn. The journey failed at the step `see the page after turn 1` on both systems: `the app shows an error that no step expects: "Planted error"`.
- 2026-12-18, `first-books`: the duplicate check of `add_file` in `crates/ryn-add/src/books.rs` never matched. The journey failed on Linux at the step `see the duplicate skipped`: `no control: status "…1 already in the library.…"`.
- 2026-12-18, `navigate`: `add_bookmark` in `crates/ryn-core/src/calls/reader.rs` stored the bookmark at the start of its chapter. The journey failed on Linux at the step `see the bookmark added`: the app said "Bookmark added on page 14", not page 22.
- 2026-12-18, `navigate`: the contents rows took the page counts of the closed layout. At 973 px the journey failed on Linux at `see the page that the row named` (page 34, footer "p. 40 of 78").
- 2026-12-18, `organize`: `set_rating` in `crates/ryn-core/src/calls/reading.rs` stored no rating and gave `Ok`. The journey failed on Linux at the step `see the rating`: the page went back to "Your rating: No rating" after the reply.
- 2026-12-18, `edit-details`: `edit_details` in `crates/ryn-core/src/calls/detail.rs` dropped the new title and saved the other fields. The journey failed on Linux at the step `see the title is Lantern Night`: the page still showed "Read Lanterns".
- 2026-12-18, `comic-pdf`: `save_position` in `crates/ryn-view/src/comic/actions.rs` stored nothing and gave `Ok`. The comic turned its pages, and the journey failed on Linux at the step `quit`: `/progress is null, not "50" (saved "comic-percent")`.
- 2026-12-18, `fault-disk` D: no error in `apply_add_report`. Failed: no message.
- 2026-12-18, `fault-network` N: no notice in `library/grid.rs`. Failed: no message.
- 2026-12-18, `share-pair`: `set_status` of `Client` in `crates/ryn-client/src/client.rs` gave `Ok` and sent nothing for a remote library. The journey failed on Linux at the step `see the status Reading`: `no control: button "Status: Reading"`. The same fault in `Wired::set_status` alone did not fail it: a remote library sends the status with `send_queued`.
- 2026-12-18, `offline`: `Offline::flush` in `crates/ryn-client/src/offline.rs` dropped each highlight of the queue and sent the other changes. The journey failed on Linux at the step `quit`: `/ok/0 is nothing, not there`.
- 2026-12-19, `offline`: `send` in `crates/ryn-client/src/offline.rs` sent the text of each queued highlight reversed. The journey failed on Linux at the step `quit`: `/ok/0/text is "ah esuoh ehT", not "The house ha"`.
- 2026-12-19, `offline`: `Client::note` in `crates/ryn-client/src/client.rs` never cleared `Unreachable`. The journey failed on Linux at the step `see the other computer reached again`: "Can’t reach readwyn-linux-desktop-2." stayed. `share-pair` cannot catch it: its recovery starts the app again.
- 2026-12-18, `highlight-note`: `update_highlight` in `crates/ryn-core/src/calls/notebook.rs` dropped the note of each change. The journey failed on Linux at the step `see the highlight and its note`: `no control: button "Blue highlight, …, page #: …. Note: …"`.
- 2026-12-18, `listen`: the store of `listen_speed` removed from `ListenControl::Speed` in `crates/ryn-core/src/listening.rs`. The journey failed on Linux at the step `see the same speed`: `no control: button "Speed, 1.5×"`.
- 2026-12-18, `lookup-words`: `save_word` in `crates/ryn-core/src/calls/notebook.rs` saved the term in capitals. The journey failed on Linux at the step `quit`: `/words/0/term is "WATER", not "Water" (saved "word")`.
- 2026-12-18, `libraries-many`: `undo_held` in `crates/ryn-ui/src/window/toast_stack.rs` removed the books in place of the undo. The journey failed on Linux at the step `see the books back`: `no control: button "…Harbour Lights…"`.
- 2026-12-18, `device-smoke`: the Kobo send of `crates/ryn-device-sync/src/send_to_device.rs` wrote half of the bytes. `whole_book` failed the step `quit` on Linux.
- 2026-12-18, `device-smoke-kindle`: `write_book_with` in `crates/ryn-kindle/src/lib.rs` wrote the right length with the last 4 KiB zeroed. The journey failed on Linux at the step `quit`: `whole_book` gave `the last record is not the end-of-file record (e9 8e 0d 0a)`.
- 2026-12-18, `device-smoke-kindle`: `write_book_with` in `crates/ryn-kindle/src/lib.rs` left a temporary file beside the book. The journey failed on Linux at the step `quit`, and the check named the file `documents/.The Quiet Harbour - Mara Ellison.mobi.<pid>-<n>.tmp`.
- 2026-12-19, `kobo-sync`: `write_checked` in `crates/ryn-kobo/src/write.rs` cut the text of each new highlight to 7 characters. The journey failed on Linux at the step `see the changes for the Kobo applied`: the read-back check found the highlight not as written.
- 2026-12-19, `kindle-sync`: the write of `system/collections.json` (`crates/ryn-kindle/src/collections.rs`) wrote the item of the collection empty. The journey failed on Linux at the step `see the changes for the Kindle applied`: "The collections did not read back, so the old file is back."
- 2026-12-19, `kindle-sync`: `merge` in `crates/ryn-kindle/src/lib.rs` made the note of the guide empty. The journey failed on Linux at the step `see the note of the guide`.
- 2026-12-19, `calibre-import`: the import of `crates/ryn-importer` dropped the series of each book. The journey failed on Linux at the step `quit`: `/series is null, not {"index":1.0,"name":"Dune"}`.
- 2026-12-19, `calibre-import`: `crates/ryn-importer` took `kobo_percent_read` only with `kobo_time_spent_reading`. The journey failed on Linux at the step `quit`: `/progress is null, not 20.0`.
- 2026-12-19, `calibre-import`: `crates/ryn-importer` swapped the tags of the books 3 and 4. The journey failed on Linux at the step `quit`: `/tags is [], not ["Ciencia ficción"]`.

- 2026-12-19: `annotation_row` in `crates/ryn-store/src/cache.rs` read no note. `old-data` on a home that `home-seed` saved with the same build failed at the step `the data of the saved home` on Linux: `1 facts of build 0.1.0 differ: highlights /0/highlights/0/note: saved "Count the halls one day", now null`. The screen steps passed.

## Settled facts

- **The app on the Linux VM.** The runner installs the content of the deb at the paths of the deb, not the deb itself. Reason: `tools/make-linux-packages` needs `cargo-deb` and `cargo-zigbuild`, and the work containers have neither. The host role reads the `assets` of `[package.metadata.deb]` in `crates/ryn-app/Cargo.toml`, and the work container stages each of them as `tools/make-linux-packages` does: the release binaries `readwyn` and `readwyn-cli`, `libonnxruntime.so` of `.tools/linux-sysroot/x86_64/onnxruntime` (`tools/fetch-linux-sysroot`), the menu entry and the AppStream metadata (`tools/language-declarations`), the MIME type, the udev rule of the MTP e-readers, the icons, and the licences. Two differences from the deb: the binaries are built with the C library of the work container, not with `cargo zigbuild` for glibc 2.35, and espeak-ng is the build of the work container (`espeak-build container`), not the build of `zig cc`. The VM then refreshes the MIME database, the menu entries, the icon cache, and the udev rules, as the scripts of the package do. The snapshot `clean` of the desktop VM already has the libraries of the deb.
- **The language on Linux.** The guest sets only `LANG` (`System::command` in `tools/journeys/src/desktop/linux.rs`).
- **The language on macOS.** The app reads `AppleLanguages` of the global domain. The guest writes it (`defaults write -g AppleLanguages`) in the empty home of each journey, and gives the old value back at the end.
- **The tools in the Linux VM.** The guest needs no package that the snapshot does not have. It talks AT-SPI over D-Bus (`zbus`), sends keys through `GenerateKeyboardEvent` of AT-SPI (XTEST on X11), and reads the screen and the windows over X11 (`x11rb`). It needs no `xdotool`, no Python, and no internet at run time. The VM does reach the internet: the app checked readwyn.com for an update.
- **The focus on Linux.** The window of an app that a service starts does not get the focus of GNOME, and a key of XTEST goes to the window with the focus. So before a key, `App::key` of `tools/ax-probe` asks the window manager to activate the window of the app (`_NET_ACTIVE_WINDOW` from a pager) and waits until it is active.
- **A black session of the Linux VM.** After a start, the GNOME session of the desktop VM can draw nothing (`docs/platforms/vm-linux.md`, "Black captures of the desktop VM"): the app then draws no frame. The host runs `ryn-journeys screen` in the session after the install. While the screen is black (`ryn_vnc::framebuffer::shows_no_window`) for 60 s, the host restarts `gdm3` and waits for a new GNOME Shell, at most 3 times. A screen that stays black gives `NOT RUN`. The empty home of each journey checks the screen again: a session that goes black between two journeys gives `NOT RUN`, not `FAIL`.
- **The ONNX Runtime build in the macOS VM.** The `dist` profile of `tools/make-app --sandbox` builds ONNX Runtime once (`tools/ort-build`). It needs CMake and a Python of 3.10 or later; the VM has Python 3.9 in `/usr/bin` and none of CMake. The runner puts `~/journeys-venv/bin` first on the `PATH`: a venv of the Python of Homebrew with `cmake` and `ninja` from pip.
- **The accessibility tree in the macOS VM.** A launchd job in the session of the user (`launchctl bootstrap gui/501`) reads the AX tree of the app and posts keys, if TCC has rows for the path of the guest: `kTCCServiceAccessibility`, `kTCCServicePostEvent`, `kTCCServiceScreenCapture`, and `kTCCServiceSystemPolicyAllFiles` (to read the container of the sandboxed app). The runner writes the rows into the TCC database of the system before each run, for a signed copy of the guest in `/Users/admin/journeys-guest/`. A command of `orchard ssh` cannot do this: it is not in the session of the window server.
- **The screenshot in the macOS VM.** The guest runs `screencapture -x` from the launchd job. Each month macOS asks once more before a capture that bypasses the window picker, and the question stays on the screen. The runner writes far dates for the guest into `ScreenCaptureApprovals.plist` of `replayd` before each run, so the question does not come.
- **The app in the macOS VM.** The runner installs `Readwyn.app` of `tools/make-app --sandbox` in `/Applications`, and the guest starts its binary directly with `READWYN_LOG=debug`. On macOS, `app.log` holds few lines: the app, GPUI on Metal, and their crates log little at the level debug. Each ad hoc signature makes the Keychain items of the last build unreadable, so the runner deletes them. The first Quit shows the notification "Dock Tile Extension Added" at the top right of the screen; it takes no focus.
