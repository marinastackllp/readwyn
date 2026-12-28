# Security: hostile input, secrets, and the sandbox

Read this file if you change a parser, a limit, the handling of a secret, or code that uses data from a file, a device, or a server.

Readwyn reads data that a hostile person can make: books, device files, and requests and answers of other computers. This area gives the rules for that data, for the secrets, and for the sandbox of macOS.

- `crates/ryn-parse/src/`: `clean.rs` removes characters that hide or move text, and `escape.rs` writes text into markup.
- `crates/ryn-api/src/fs_open.rs`: the opens of a file from outside.
- `crates/ryn-formats`, `crates/ryn-kindle`, `crates/ryn-kobo`, `crates/ryn-convert`: the parsers and the writers of book files.
- `crates/ryn-secrets/src/secrets.rs`: the trait `SecretStore` and its store on each system.
- `crates/ryn-protocol/src/local.rs`: the local socket and the check of the user at its other end.
- `macos/*.entitlements`: the sandbox of the app, the helper, and the preview. `crates/ryn-quicklook` and `macos/preview/` are the preview.
- `fuzz/` and `tools/fuzz-tool`: the fuzz targets and their tool.

For the security of a connection and of pairing, read `docs/information/server.md`. For the build with the App Sandbox, read `docs/information/mac-app.md`.

## Decisions and trust boundaries

- The owner accepted two risks of `com.apple.security.files.user-selected.executable`. First, a program that a user unpacks from a book copied back from an e-reader starts without the Gatekeeper check. Second, if a crafted book takes over the app, the app can put a runnable file without quarantine into each place with read-write access: e-readers, command-line folders, and files that the user opened, saved, or dragged onto the app.
- The threat model of the Unix socket and the command host does not cover a hostile program that runs as the user of Readwyn. Such a program can already open the library files, and it can call the app through its socket.
- Do not add `com.apple.security.temporary-exception.sbpl` to `macos/Preview.entitlements` to permit `lsopen`. The Mac App Store refuses this entitlement, and it weakens the sandbox of the process that parses untrusted book files.

## Secrets

- If the app stores a secret (a private key, a token, a password, or the credentials of a service), write it only through `SecretStore` of `crates/ryn-secrets`. Never write a secret into the data folder of a library. The developer keys in `config.json` are no exception: the user writes them there, and the app only reads them.
- Assume that other people read the logs, the error messages, and the crash reports. A token, key, or password must never get into one of them, also not through a `Debug` output or a quoted answer of a service.

## What a file or a message from outside can never do

- Code that reads outside data must assume that the sender wants to harm the app. If the data is bad, return an error. Never panic, abort, loop forever, leave the permitted folder, or size an allocation from an unchecked length field. Outside data is:
  - book, font, and image files, imported libraries and exports, and e-reader files
  - requests of paired devices at any level and of reader apps
  - answers and downloads of any server
  - a library folder that another device wrote
  - text taken from these
- The reader never executes a script that a book file contains. Do not add a way to execute one: a book file is hostile input.
- A file from outside must never cause a write beyond the folders of the app, or a network connection. This applies to each place that reads the file: import, conversion, reader, and preview.
- A hostile file must not damage the library: after the app reads it, each other book still opens, and the SQLite integrity check of the database passes.
- If a safe form of a hostile file exists, the app accepts the file in that form: no script runs, no remote resource loads, and names pass through `ryn_parse::clean`. The app refuses a file only if it has no safe form, and then a message from `locales/en/` tells the user the reason.

## A parser: limits, memory, and time

- The budget of each step that handles a file from outside is at most 30 seconds, under 1 GiB of memory, and under 100 MB of writes to the disk. Choose the limit of a new parser so that a hostile file stays inside this budget. The limits of `tools/fuzz-tool` (2048 MB, 10 seconds) are not this budget.
- A limit on outside data is a named constant. Its comment says what it bounds and the reason for the value. Choose a value far above the largest real example, measured mostly on `corpus/` and `crates/ryn-kindle/tests/real/`. If a genuine file hits the limit, increase the constant and update its comment.
- If the size of a file, a stream, or an archive entry is untrusted, read it through `Read::take(limit + 1)` and refuse it if the extra byte arrives. Never reserve memory from a declared size without a small bound.
- Calculate with values from untrusted data only through checked or saturating operations, so that an extreme value gives an error or a clamped result. No lint enforces this. The `dist` profile does not turn overflow checks on: a plain overflow panics in a debug build and wraps silently in the shipped app.
- Each parser that builds a tree from untrusted data has a limit for the depth. Code that walks such a tree uses a loop. It recurses only if the depth is limited or the thread has a large stack, because a stack overflow aborts the whole app.
- The work on untrusted data stays linear in its size. Look items up through a map or an index, not a scan of the list for each item. Visit each tree node a fixed number of times, not once more for each ancestor. If a file names the same resource many times (a spine item, a style sheet, a font, an image, a content stream), read that resource once.

## Text from outside, and files that the app writes

- If code writes a value from a book (for example a title, an author, a language, or a contents label) into markup, escape the value with a function of `ryn_parse::escape`. Without this, a hostile book can add a script or an attribute to the file that the app writes.
- If you add a place where a name from outside enters the app, add a `*_clean_text_tests.rs` file beside that code. If you add a writer that makes a file from a book, add an `*_active_content_tests.rs` file beside the writer. No check finds a missing file.

## Files and folders of an e-reader or another program

- Code that reads a file of an e-reader or of another program's folder accepts only a regular file, lets no symbolic link lead out of the folder, does not wait on a pipe, and checks the type again on the open handle. `ryn_api::fs_open` has the open options. The test `a_file_of_a_device_opens_through_fs_open` (`tools/repo-rules/tests/checks/sources.rs`) covers only `ryn-kobo`, `ryn-kindle`, and `ryn-device`: other code must keep the rule itself.
- A walk of an e-reader folder or a library folder takes the type of each entry from `DirEntry::file_type` and skips symbolic links. `Path::is_dir` and `fs::metadata` follow links, so a walk with them can leave the folder or loop. No check enforces this.

## Calls of the core

- Each call of the core checks the values that its caller gives (their length, count, and form) before it takes the library lock and before it appends to the log. A paired device or a reader app can send any value, so a late check lets it hold the lock or save a bad value. `book_scope` in `crates/ryn-library-list/src/lib.rs` is an example.
