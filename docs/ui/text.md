# The text of the UI

The app is in each language of `locales/`, and English is the language of each message that a translation does not have. Each text that the UI shows, and each text that it speaks to a screen reader, is a message of a Fluent file in `locales/`. The owner decided this, and a copy of the folder `locales/en/` starts a translation. The format is Fluent (https://projectfluent.org/). The crate `ryn-text` loads the files and gives each text.

The example to follow is About Readwyn: `crates/ryn-ui/src/about.rs`, `locales/en/about.ftl`, and `version_line` of `crates/ryn-view/src/settings/state.rs`.

## Where a text goes

- `locales/en/` has one file for each feature: `<feature>.ftl`. The feature is the name of the feature folder of `crates/ryn-view/src` and `crates/ryn-ui/src`, for example `library.ftl`, `book.ftl`, `reader.ftl`, and `settings.ftl`. A window without a feature folder takes the name of its file, for example `about.ftl` for `crates/ryn-ui/src/about.rs`. The shared widgets of `crates/ryn-ui/src` (the folder `ui/`, and the widget files directly in `crates/ryn-ui/src`, for example `chrome.rs`, `input.rs`, `keys.rs`, and `sheet.rs`) use `ui.ftl`. A file of `ryn-api` or `ryn-app` without a feature takes the name of its module, for example `login-item.ftl` for `crates/ryn-app/src/login_item.rs`.
- A crate of the backend uses a file with the name of the crate without `ryn-`: `client.ftl` (`crates/ryn-client`), `core.ftl`, `importer.ftl`, `kobo.ftl`, `kindle.ftl`, `dict.ftl`, `quicklook.ftl`, `tts.ftl`, `formats.ftl`, and `convert.ftl`. `crates/ryn-server` adds its messages to `server.ftl`, after the messages of `crates/ryn-api/src/server.rs`. `crates/ryn-reader` adds its messages to `reader.ftl`.
- `locales/en/shared.ftl` holds the words that many features use, and the terms. A term is a name that starts with `-`, for example `-brand-name`. A message uses a term (`About { -brand-name }`). The code never uses a term alone.
- `locales/en/package.ftl` holds the texts that the packages give the system: the name of the app, the lines of the launcher of Linux, and the question of macOS for the local network ("The declarations to the systems").
- Each message has a comment `#` that says where the text shows, if the id does not say it.
- The text of a message is the text of its board in `design/quire/`. If a test compares a board with the UI, it reads the message (`crates/ryn-ui/src/about_tests.rs`: `the_credit_is_the_text_of_the_boards`).

## Message ids

- An id names what the text is, not the words of the text. A change of the words keeps the id. A change of the meaning gives a new id, so that each translation sees the change.
- One message is one text in one place. Two places with the same words today use one message only if they must stay the same.

## Plurals

A plural is a selector of Fluent, not code:

```
library-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
```

- The code gives the number as a number (`count = n`), not as a string. Fluent chooses the variant by the plural rules of the language.
- A translation has the variants that its language needs. The variant `*` is the default.
- The code never adds "s" to a word, and never joins pieces of a sentence. A whole sentence is one message, with its arguments.

## Arguments

The rules of an argument are in `ryn_text::SYSTEM_ARGUMENT` (the argument `system`), `ryn_text::group_digits` (a number argument and its groups), `text!` (a number with a fraction), and `ryn_text::Texts::from_sources` (no isolation marks, which `an_argument_has_no_isolation_marks` of `crates/ryn-text/src/lib_tests.rs` checks).

- A word that the code puts into a sentence, for example the range of the stats ("None this week"), is a key of a selector, not a message: the code gives `range = "week"`, and the message chooses the words (`stats-none-this`).

## The language of the app

The rule of the language of the app is in `ryn_text::decide` and `ryn_text::language_of_system` (`crates/ryn-text/src/languages.rs`), the start of each process in `ryn_text::set_language`, and the offer of a language in that language in `ryn_text::texts_of`. The ties to each system are in `crates/ryn-platform/src/languages.rs`: the preferred languages of the system (`system_languages`), the choice (`chosen`), and the dialogs of the system (`use_in_process`, `ui_languages`).

- The processes: the app and the background server (`crates/ryn-app/src/main.rs`, `choose_language`), with a check of the fonts; the Linux server `ryn-server` (`crates/ryn-headless`), which draws nothing, so each language draws; and the Quick Look preview, which gets the preferred languages of its extension from `[NSLocale preferredLanguages]` (`ryn_preview_set_languages`).

### Numbers

The groups of the digits in each language are in `ryn_text::group_digits_in`, and the plural rules in `ryn_text::Texts::from_sources`. French groups its digits with a no-break space (U+00A0), and a French message uses U+00A0 too.

### Italics

The rule of italics in each language is in `ryn_text::writes_italics`.

## A translation

The owner decided that the app has 12 translations. Agents write them, and agents review them. No person reads a translation before its release. readwyn.com and the store listings stay in English.

| Language | Folder | Plural variants |
|---|---|---|
| Tamil | `ta` | `one`, `other` |
| German | `de` | `one`, `other` |
| French | `fr` | `one`, `many`, `other` |
| Spanish | `es` | `one`, `many`, `other` |
| Japanese | `ja` | `other` |
| Simplified Chinese | `zh-Hans` | `other` |
| Traditional Chinese | `zh-Hant` | `other` |
| Dutch | `nl` | `one`, `other` |
| Italian | `it` | `one`, `many`, `other` |
| Portuguese (Brazil) | `pt-BR` | `one`, `many`, `other` |
| Korean | `ko` | `other` |
| Polish | `pl` | `one`, `few`, `many`, `other` |

1. The glossary of a language is code: the constants of `crates/ryn-text/tests/translations.rs` give its terms (`TERMS`), its form of address (`ADDRESS_RULED_OUT`), the words that it rules out (`RULED_OUT`), and its punctuation. The current translations of the language show the rest of its style. A decision of a round on a term, an address, a word, or a punctuation goes into these constants.
2. For each file of `locales/en/`, copy the English file into the record of the English, `locales/<language>/source/<file>`. Then write `locales/<language>/<file>`.
3. Build the app. The build embeds every folder of `locales/` in the binary (`crates/ryn-text/build.rs`). The app reads no file of `locales/` at run time.
4. Start the debug build of the app (`cargo run -p ryn-app`) with `RYN_LANGUAGE=<language>`, for example `RYN_LANGUAGE=de`, or choose the language in Settings › Language. Without the variable, or with the name of a folder that does not exist, the app follows the rule of "The language of the app".

### The form of a translated file

The checks of a translated file are the tests of `crates/ryn-text/tests/translations.rs`: the order of its lines, its string placeables and keys, its record of the English, its faults against the English, and the list of its due messages.

- A translated file has the same lines as its English file, in the same order. The comments stay in English. Only the text of each message changes.
- The names of products stay: Readwyn, Kobo, Kindle, Tolino, the models of the devices, the fonts, and the file formats.
- In French and in Portuguese, the variant `[one]` also holds 0: it writes the variable, not "1". A number variant of English (`[0]`) stays if its words differ in the language.
- A translation does not cut, join, or change the case of a text in a way that the English does not show.
- If an English text has two meanings, and its comment and its board do not tell which, the translator improves the comment of the English message. The English text and the id do not change.

### The record of the English

`locales/<language>/source/<file>` holds the English text that the translator translated (`each_translated_message_has_its_record_of_the_english`).

### The rounds of a translation

1. A translator agent translates a group of files. It reads the English text, the comment, and the board of each message.
2. A reviewer agent that did not translate reads the English and the translation side by side. It reports each finding with the message id, the kind, and a better text: a change of meaning, a term that is not the term of the language, a missing id, variable, term, placeable, or variant, wrong plural variants, wrong Fluent syntax, a text that is not natural or has the wrong register, or a text that is too long for its place on the board.
3. The translator fixes each finding, or says why the text stays. A third agent decides a disagreement.
4. A new reviewer reads the changed messages and the messages next to them. The rounds stop when a review finds nothing.

After the rounds of all files, three checks read the whole language: a review of consistency (the same term, register, and form of labels in every file), a back-translation into English by an agent that never saw the English, compared with the English, and a check of completeness (each id of each English file, and no other id). Each finding goes back to the rounds. The language is complete when the three checks find nothing.

- A message that the translation does not have comes from `locales/en/` (`ryn_text::texts`).
- The names of the languages (`languages-name-*` of `locales/en/languages.ftl`) are the same in every language: a translation leaves them out.

### The check of the screens in each language

A translation is often longer than English: German, Dutch, and Polish by about a third, Tamil by more. If a screen does not fit a translation, the screen changes its layout. The translation does not change its meaning to fit. The check of the screens finds each place where a language breaks the layout. Agents capture and review. The check runs on Linux and Windows: no check covers the menu bar of macOS.

1. Capture each screen of the default list of `tools/readwyn-vm` in English and in each language, in the light theme: `THEMES=light tools/readwyn-linux box capture --language <language> <folder>` (`docs/platforms/vm-linux.md`). On Windows, capture the languages that Windows draws in other fonts than Linux, and the languages with the longest texts: `ta`, `ja`, `zh-Hans`, `zh-Hant`, `ko`, `pl`, and `de` (`tools/readwyn-windows capture --language <language>`, `docs/platforms/windows.md`). The other languages draw in the fonts of the app on both systems. Check one CJK language without a font of the system (`tools/readwyn-linux box fonts`, `docs/platforms/vm-linux.md`), and the dark theme once in Tamil and once in Japanese.
2. A reviewer agent reads about 40 screens: the capture in the language, the English capture of the same screen, and the board of the screen (`design/quire/`). A Windows capture has the Linux capture of the same language and commit as its reference. A reviewer reports each fault with the language, the screen, the kind, the place, and the message id.
3. Fix each fault of the layout. If a test can show the fault, write the failing test first: a test of a language sets the language before its first text, in a binary of its own (`crates/ryn-ui-layout/tests/in_<language>_<group>.rs`). A fault of the fonts of Windows has its test in `crates/ryn-ui/tests/text_windows.rs` (`tools/readwyn-windows test -p ryn-ui --test text_windows`), or a test of `crates/ryn-ui-layout` with the widths of each font. If a fix changes the design of a screen, change its board first. Send each fault of the words through "The rounds of a translation".
4. Capture again, and compare with the captures of the last review (`tools/capture-diff compare <old> <new>`). A new reviewer reads only the screens whose capture changed, and the screens that had a finding. Repeat until a review after the last fix finds no fault.

A capture has a fault if one of these conditions is true:

1. **Cut text:** text is cut without "…".
2. **Overlap:** text runs over other text, or out of its box, button, row, chip, popover, or window.
3. **Wrong glyph:** a box, a blank, or a wrong glyph shows instead of a letter.
4. **Clipped mark:** a Tamil vowel sign, an accent, or a tone mark is clipped above or below the line.
5. **English text:** English text shows on a screen in another language. The names of products, devices, fonts, and file formats, and the data of the user (the titles and authors of the sample books) are not faults.
6. **Bad fit of the words:** a translation does not fit its control, or the words do not fit what the screen shows, or the register differs from the rest of the language.
7. **Wrong form:** a number, a date, a plural, or a line break is wrong for the language ("Plurals", "Numbers", "Line breaks").

These are not faults: a break inside "裝置" or "デバイス" in a narrow label; a device name that breaks at its spaces; a Spanish or Dutch count that breaks from its noun, as English breaks; the scroll of the comic zoom and the page numbers of the reader, which differ from one capture to the next; on Windows, the look of the glyphs of its fonts, text up to about 5 % wider that still fits, and the caption buttons of the window. A fault that comes from the code, not from the translation (for example a text that the code puts together in the English way), is a fault of the code: fix the code.

A decision of the check: Microsoft JhengHei UI, the Traditional Chinese font of Windows, has the faces 290, 400, and 700, and DirectWrite draws weight 600 with the face 700, which is a light design. Windows draws its own UI with the same face. The app keeps the font of the system: no bold simulation for one font, and no other default font for Traditional Chinese.

## The declarations to the systems

The declarations of the languages to each system, and their rules, are in the crate docs of `tools/language-declarations` (`ryn_language_declarations`).

## The messages of the backend

The crates of the backend give the UI an `ApiError`, a reason in a report, a warning, or a name. The words of each such text come from `locales/en/` with `text!`, as in the UI.

- A message that the user reads moves to `locales/`: a sentence that says what happened or what to do ("The device is not connected."), and a reason that a report shows ("not an EPUB, MOBI, PDF, OEB, or comic file").
- An error that only a fault of the app or of a file gives stays in the code with the comment: the app names only a book of the list ("no book {book}"), a parse error of a file format, an error of a protocol, a limit of a call. The comment names the reason, for example `// Not UI text: an error for developers: the app names only a book of the list.`
- A message of `ryn-server` to another device: `ryn_api::system::of_this_device`.
- A text of the code that the code also compares or stores is a key, and another crate gives its words: the field of a fetch ("page count", `ryn_view::book::actions::field_words`), the accent of a voice ("American", `ryn_core::listening::accent_words`), the source of the credit of a voice ("hifi", `ryn_tts::catalog::Credit::source_words`), the step of an icon helper (`core-icon-helper-not-made`), and the kind of a download (`core-download-too-large`).
- A stored value stays in English: the title "Untitled" and the author "Unknown" of a book without them (`ryn_store::author_sort` compares "Unknown"), the name of a folder, a key of the keychain, a name of a file on a device. A screen does not show the stored author "Unknown" as a name: `ryn_api::details::named_authors` gives no author for it, and the book screen shows the message `book-unknown-author`.
- The text of a converted book file (the title "Untitled", "Table of Contents" of a MOBI file), the words of a book that a parser reads (the parts of speech of a dictionary, the publishers that tell the variety of English, the words of a number in the language of a book), and the names of products ("Kobo Clara BW", "Kokoro") are not UI text.

## Messages of failure

A message of failure tells the user that a step did not happen, or that a thing does not work: the toast of an error, a notice, an alert, the state of a row, and the state of a sync or a download. `docs/storage.md`, "Faults of the computer", gives the promise: "the user sees what happened and what to do". `docs/ui/components.md`, "The place of a failure", gives the place of each kind of failure. A message changes only the words and the place of a failure: it does not change what the app does after the failure, and a failure never destroys data (`docs/process.md`, "The data of the user").

### What the message says

- The first sentence says what happened, in the words of the user: the thing (a book, an e-reader, a download, another device, a file that the user chose) and what did not happen to it. "The highlight was not saved." "Can’t reach Sid’s iMac." (`LibraryOffline.dc.html`).
- The next sentence says what to do next, in one of these forms:
  - A step that the user takes: "Connect the e-reader again, then try again." "Choose the file that Export Library gives."
  - What Readwyn does by itself: "Readwyn tries again every 30 seconds." (`LibraryOffline.dc.html`), "The rest of the sync goes on."
  - What stays, if the user needs to do nothing: "The 7.9 MB so far are kept." (`SettingsWordNet.dc.html`), "Readwyn keeps the file as it is." (`SettingsMacsDamaged.dc.html`).
- If the place shows an action beside the message (a button "Try again", "Give access…", "Reset…"), the action is the step, and the message can leave the step out: "The Kindle is busy and does not answer. Wait a moment, then try again." with "Try again" (`SyncMtpBusy.dc.html`).
- The message of a `Fault` is whole: it says what happened and what to do (`locales/en/fault.ftl`). A message that a fault stopped says first what did not happen, then gives the message of the fault: "The highlight was not saved. The disk is full. Make space on the disk, then try again."
- The reason of one item of many (a book of an import, of a sync, of a send) is a short clause about that item: "Skipped “no-pages.cbz”: it has no page images." (`ComicImportError.dc.html`). The message of the whole step says what happened to the other items, and the item keeps its reason in its row.
- An input that the app does not take (a name that is too long, a code that is not right) says what the input must be: "The name of the shelf is too long. Use at most 100 characters."

### The words that a message does not use

- The words of the system: the text of an error of Rust, of the system, of SQLite, of a library, of a program, or of a server. For example "No space left on device (os error 28)", "database is locked", or "stream did not contain valid UTF-8".
- A code: a number of an error, a status of HTTP, or a name of an error type.
- A path that the user did not choose: a file of the app folder, of the cache, or of a library data folder. The message names such a file by what it holds: "the settings of Readwyn server", not `server.json`. A file or a folder that the user chose (a book file, a calibre library, an export, the folder of a library) shows by its name. A file of an e-reader that a step lists one by one (a file that a write-back left out, `mtp-changed`) shows by its path on the e-reader.
- The names of the parts inside Readwyn and the system: a job, an index, a cache, a socket, a call, a process, a thread, a lock, and the names of programs that the user did not start (`launchctl`).

### The action of a message

- If the user can fix the failure, the place shows the action beside the message: "Try again", "Give access…", "Reset…", "Choose another file…".
- The label of an action is a verb. Many places use the same label from `shared.ftl`.
- A toast of an error has "Dismiss". The step that stopped is still on the screen, so the message says "then try again", and the user starts the step again from its control. A failure that lasts (a notice, the state of a row, a download) has its action beside it.

### The arguments of a message

- A message takes the arguments of the world of the user: a title, the name of a book, an e-reader, a service, a library, another device, or a file that the user chose, a size, a count, a date, and `$system`.
- An argument that carries another message is `$reason`. Its value is a whole message of `locales/`: the message of a `Fault`, or of an error of the backend (`ApiError::message`). The comment of the message names the messages that it takes.
- No argument carries the words of the system: no `$error`, no `$detail`, no `to_string()` of an error, and no `format!` of an error. The words of the system go to the log of the app (`log::warn!`, `docs/build-and-test.md`, "The log of the app").
- `crates/ryn-text/tests/ui_text.rs`: `no_message_takes_the_words_of_the_system` fails for an argument of the names of `SYSTEM_WORDS`. `no_message_of_the_code_takes_the_text_of_an_error` fails for an argument of `text!` that is the text of an error. `tools/repo-rules/tests/sources.rs`: `the_ui_shows_no_text_of_an_error` fails for code of `ryn-view` and `ryn-ui` that gives the text of an error to the UI. A line that gives the text of an error only to the log or to developers has the comment `// Not UI text:` with the reason on the line before it.

## The test of the text in the code

`crates/ryn-text/tests/ui_text.rs`: `the_ui_text_of_the_code_is_only_in_the_files_of_the_list` reads each `.rs` file of the folders of `SCANNED`. The doc comment of `SCANNED` gives why each crate is in the list or not. A program of `src/bin/` of a scanned crate is a tool for developers (`ryn-check`, `split-combo`): the scan does not read the folder `src/bin/` (`a_program_of_src_bin_is_a_tool_and_the_scan_does_not_read_it`).

## Line breaks

The rule of a line break without a space is in the module `ryn_text::line_break` (`crates/ryn-text/src/line_break.rs`): Japanese, Chinese, and Korean, a hyphen, a hyphen between two scripts, a parenthesis after a letter, a no-break space, and the copy of the rule in GPUI. The units that a line does not break inside (a path, a name in a sentence, a separator dot, a word joiner) are in `ryn_api::text_units`. The name of a direction is in `ryn_view::sync::directions_whole`, letter spacing in `theme::tracked`, and one character alone on the last line in `fit::keep_company` of `ryn-ui`. The tests `a_format_name_keeps_its_version_number_on_its_line` and `a_hyphen_that_starts_a_word_keeps_the_word` of `crates/ryn-text/tests/translations.rs` hold the rules of a format name with a version number ("EPUB 3") and of a hyphen that starts a word.

- **A unit wider than its line** moves to the next line whole first. If it is still wider than the line, it breaks after its last path separator (`/` or `\`) or no-break space that fits, and inside a word only if it has no such place (`vendor/gpui/READWYN.md`, "The change: a unit wider than the line").
- **A number and its noun** stay on one line in Polish: a number at the end of a line reads as a fault. Each Polish message puts a no-break space (`{ "\u00A0" }` or the character U+00A0) after a count variable (`$count`, `$books`, `$pages`, `$n`, and the others) and after a literal number before a word: "3\u{a0}książki". A year keeps the word before it, not the word after it: "Twój rok\u{a0}2026 w\u{a0}książkach" (`stats-year-title`). Other languages break a count from its noun as English does.
- **A name of a file** has plain spaces only: a message that names a file (`stats-image-name`) gives no no-break space and no word joiner, because the name goes to the file system. The messages of `package.ftl` have none either: the system draws them, not GPUI.
- **A hyphen in "e-reader" and "e-book"** has a word joiner after it in the messages of German, Dutch, Polish, and Portuguese (Brazil): a line that ends with "e-" reads as a fault.
- **German quotation marks:** "„" and "‚" open a quote and never end a line. "“" and "‘" close a German quote („Middlemarch“): right after a word character, no break comes before them (`LineWrapper::may_break_before` of GPUI).
- **A mark at the end of a word:** a shaper can put a mark (the pulli of Tamil) right of the end of the advances of its line. A line of GPUI is as wide as the origin of each of its glyphs (`vendor/gpui/READWYN.md`, "The change: a line as wide as the origins of its glyphs"), so a box as wide as its line holds its last mark.

## Known traps

The rules of the helpers of UI text are in their doc comments: `text!` and `crates/ryn-text/build.rs`; `ryn_text::join_list`, `join_sentences`, `quoted`, `percent`, and `set_language`; `ryn_api::server::size_value_and_unit`; `ryn_view::format::books_text` and `page_count_estimated`; `ryn_view::book::join_and`; `ryn_view::library::import_stack_line` (two messages on one line); `ryn_view::reader::folio::spoken_place` (code that reads the words of its own text); `ryn_api::system` (the words of a system); `ryn_view::stats::month_alone`; the module `ryn_view::format` (the parts of a date); `choose_language` of `crates/ryn-app/src/main.rs` (the language of the background server); `MARKER` of `crates/ryn-text/tests/ui_text.rs` (the comment of a literal that is not UI text) and `the_scan_leaves_developer_text_tests_attributes_and_ids` (the attribute `#[error]`); `the_code_of_the_ui_changes_the_case_of_no_message` of `tools/repo-rules` (the case of a message); and `newer_category` of `crates/ryn-text/tests/translations.rs` (the `many` of a million in French, Spanish, Italian, and Portuguese).

- Fluent removes the spaces at the start and at the end of a message. A text that starts or ends with a space keeps the space in the code (`line.push(' ')`), or the message has a placeable: `{ " " }`. A no-break space is `{ "\u00A0" }` (`settings-devices-asks-to-connect`).
- A `match` pattern cannot be `text!`. Code that compared the words of another function ("Today", "just now") compares the values that make the words, for example the count of days (`ryn_view::sync::days_before`).
- Do not cut a message (`&name[..3]`): a translation can have other letters and other lengths. A short form is a message of its own (`stats-month-short-1`).
- A `const` array of labels (`ryn_view::state::status_tabs`, the slides of `ryn_view::intro`) becomes a function. If a test or another crate read the array, it reads the function. The slides keep their order as a list of pictures, and `Slide::of` gives the words.
- Code that sorts or chooses by a label compares a flag, not the words (`ryn_view::book::file_lines`).
- A debug selector or an element id that contains a label changes with the language. Mark the literal of the selector with the comment, and keep the selector of the tests in English.
- A literal of only placeholders and punctuation is not found by the scan, but it can hold words: ", now\u{a0}{now}" (`covers-now`). Move such a literal with the text of its screen.
- A helper that joins a count and a word (`count_text(n, "match", "matches")`) is a plural in code. The count is a selector of the message (`reader-find-matches`).
- A label that is also the id of a control keeps an English id. The segmented controls of the Text panel take the name of the row as their id and their debug selector (`reader-choice Line 0`): the literal of the id has the comment, and the row takes its label from `text!`.
- Code that reads the words of its own error breaks in a translation. `ryn-kobo` finds a failed check after the commit by the words "after the commit": that error stays in the code, with the comment.
- A sentence that the code made from parts by a condition becomes one message for each form: the offer of a dictionary has four (`reader-lookup-offer`, with and without the language and the size), and a sentence before it on every system other than macOS is one message with the offer as an argument (`reader-lookup-no-system-dictionary-offer`).
- A space at the end of a message that a bold text follows is a placeable: `reader-lookup-looked-up = Looked up{ " " }`, `listen-credit`.
- A gap of the layout between a bold part and the rest of a line puts a space where a language writes none: "8件の変更 （3冊の本）", "接続先：  Sid's iMac". Such a line is one message with the bold part as an argument, drawn as one text with a bold run, and the words give the space (`sync-direction-count`, `window-guest-connected-line`, `sync-device-only-line`).
- A message that the server of another device sends (an `ApiError`, the name of a step) is in the language of that server, not in the language of the app that shows it. The protocol sends words, not ids (`crates/ryn-server/tests/call_table.txt`). A limit, not a fault.
