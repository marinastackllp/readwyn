# Crates, layers, and code rules

Read this file if you add or move Rust code: a type, a call, an action, a crate, or a use of a lock or a system program.

The app has a front end, a public API, and the business logic. `crates/ryn-api/` holds the domain types and the trait `Backend`, whose area traits are in `crates/ryn-api/src/calls.rs`. `crates/ryn-core/` implements them: `src/calls/` has the calls, and `src/hosts/` has one glue file for each area crate (such as `ryn-reading` or `ryn-health`). An area crate depends on `crates/ryn-host/`, never on `ryn-core`. `crates/ryn-client/` is the backend that the UI gets. It uses `ryn-core` in its own process, or another server (`crates/ryn-server/`) through `crates/ryn-protocol/`. `crates/ryn-view/` holds the view state and the actions without GPUI, and `crates/ryn-ui/` draws the screens. `crates/ryn-app/src/main.rs` builds the parts and starts the app.

To find the modules of a feature in each layer, start with `docs/map.md`. For the job of a crate, read the head of its `src/lib.rs`.

If the code writes data of the user or takes a lock of the core, read also `docs/information/storage.md`. If it reads data from outside, read also `docs/information/security.md`.

## Data that a user can lose

- If a type that goes over the wire gets an `Option<Option<T>>` field, give the field the three serde attributes of `BookEdit::series` in `crates/ryn-api/src/details.rs`: `default`, `skip_serializing_if`, and `deserialize_with = "present"`. Without them, JSON turns `Some(None)` (remove the value) into `None` (keep it), and the removal that the user made is lost without an error.
- If the user changes a setting that a running part of the app also uses, store the setting before you give it to that part. Otherwise the store can wait for a lock of that part, and the choice is saved seconds late. `ListenControl::Speed` in `crates/ryn-listening/src/listening.rs` shows the order.
- If a background call stores a change of the user, begin it with `open_stores` of `crates/ryn-ui/src/shared.rs`, or with `background::run_past_close`, which does this. Then a quit waits for the store. No check finds a call without it. A note, a review, and the turn of a page do not use the list: the quit stores a note and a review itself, and gives the last place of an open book to the list.
- If the store changes a field of one or more books, begin it with `begin_change_of_books` when the user makes the change, also if its call must wait. Then a newer change of the books of that library is always stored after it.

## Panics and untrusted values

- In production code, a place that a file, a network message, a database row, an environment variable, a path, a user action, or a failed call (I/O, thread start, serialization, FFI) can reach returns an error. It never panics. The lint `clippy::unwrap_used` catches only `unwrap`: check `expect`, indexing, slicing, and arithmetic yourself.
- In production code, use `.expect`, `panic!`, or `unreachable!` only where a failure is impossible, and write the reason there: the message of `.expect` names the invariant. No lint checks this.
- In `ryn-client` and in the code that uses the reply, treat each reply of a paired server as untrusted input: the server can run another version or be another implementation. Check the reply once on entry, as `Wired::reader_chapter` does with `runs_fit`. If no single check covers all uses, use `get`, `checked_*`, or `saturating_*` at each use.
- Seconds, word counts, timestamps, and other counts of the library can hold the largest or smallest value of their type, from a damaged cache, a hostile log, or a server reply. If new code adds or rounds them, use saturating arithmetic, unless the read already caps them (as `Cache::stats_sessions` does).
- In `ryn-store`, `ryn-core`, `ryn-convert`, and `ryn-formats`, use an `as` cast only if no real input can make it lose a value or a sign. Else use `try_from`, `checked_*`, or `saturating_*`, and return an error or a clamped value. No lint checks this. The rule does not cover the 3D crates `ryn-render3d`, `ryn-scene3d`, and `ryn-library3d`.

## A panic audit

- No lint in `Cargo.toml` finds all possible panics. After a large change, run this command for each production crate, and judge each reported line: `cargo clippy -p <production crate> --message-format=json -- -W clippy::indexing_slicing -W clippy::string_slice -W clippy::arithmetic_side_effects -W clippy::panic -W clippy::expect_used -W clippy::unreachable -W clippy::integer_division`.
- Repair each place where real input causes a panic or, in a release build, a wrong result from an overflow. Let a separate check confirm the fault first, and add a test that fails before the repair. A fuzz target alone does not excuse a possible panic on the UI thread.

## Locks and system programs

- Guard small state in memory with a `parking_lot` lock, not a `std` lock: the deadlock check of the test builds sees only `parking_lot` locks. Two locks stay `std` locks, so that a call after a panic gets an error: the store of a library (`StoreLock` in `crates/ryn-host/src/store.rs`, which gives the reason) and the slot of the store of My Words.
- If production code or a tool starts a system program and waits for its end, use `ryn_api::child::run` with a deadline, not `Command::output` or `Command::status`: the program can hang. No check finds a direct wait. Do not copy the old calls that still have one, such as `launchctl` in `crates/ryn-app/src/login_item.rs` and `scutil` in `crates/ryn-server/src/config.rs`.

## Where new code goes

- Do not put a rule that a second front end would also need into `ryn-ui`. A rule of the view state goes to `ryn-view`, a rule of the data goes to `ryn-api` (as in `ryn_api::edit_form`), and a rule of the 3D library goes to `ryn-library3d`.
- Keep state that only the desktop needs, such as hover, keyboard focus, and open menus, out of `ryn-view`. It belongs in a desk struct of `ryn-ui`, such as `LibraryDesk` in `crates/ryn-ui/src/window/desk.rs`. No test finds such state: `crates/ryn-ui/tests/boundary.rs` checks `ryn-view` only for things such as GPUI types, threads, tasks, and timers.
- If a feature needs a service of the operating system (for example speech, secrets, or the eject of a device), give the service one public API in a crate of the business logic. Put the implementations for macOS, Linux, and Windows behind that API, not in `ryn-ui`. The UI gets the service through `ryn-api`, never from the code of one system.
- Only `ryn-mtp` may depend on `mtp-rs`. If another crate needs something from an MTP device, add it to the API of `ryn-mtp`.

## A new action of `ryn-view`

- Build each new action in three steps.
  1. A method of the feature state makes a request.
  2. A function in `<feature>/actions.rs` sends the request through `&dyn Backend` and returns `ApiResult`.
  3. A method `apply_<name>` takes the reply and returns what the front end does next.

## `ryn-core` and the area crates

- Keep the fields of the state struct of an area (for example `ReadingFields`) `pub(crate)`. Production code of `ryn-core` calls a function of the area crate, and a test of `ryn-core` uses a helper behind the feature `test-support`. A field can be `pub` only if `ryn-core` just calls `pub` methods of its type, as with `LibraryListFields::kept_rows`.
- If a module moves from `ryn-core` to an area crate, keep its old path in `crates/ryn-core/src/lib.rs`. Re-export the whole module, or list its items by name. Use `pub` only for a name that another crate uses, else `pub(crate)`. Do not re-export a name that has no user.

## Comments in code

- Write a comment only if it is one of these, in one or two lines: a surprising behaviour of a system, a device, a format, or a library; the reason for a choice that a reader would otherwise correct; a condition that the code does not show (an order, a lock, a unit, a range); a `SAFETY` note; or text that a tool reads.
- If you cannot name what breaks without the comment, leave it out.

## The crates

The crates of the workspace that each crate may depend on, and the others that only its tests use. `tools/repo-rules/tests/crates.rs` compares the table with the manifests, and refuses a cycle. If you add a crate or a dependency, change the row in the same commit. `docs/map.md`, "The crates", gives the job of each crate.

| Crate | Depends on | Tests also use |
|---|---|---|
| `app-store` | – | – |
| `espeak-build` | `ryn-hash` | – |
| `ort-build` | `ryn-api`, `ryn-hash`, `ryn-http`, `ryn-tts` | `ryn-test-rules` |
| `ryn-agent-guard` | – | – |
| `ryn-add` | `ryn-api`, `ryn-convert`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-match`, `ryn-parse`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-api` | `ryn-math`, `ryn-parse`, `ryn-search`, `ryn-text` | – |
| `ryn-app` | `ryn-api`, `ryn-cli`, `ryn-client`, `ryn-core`, `ryn-formats`, `ryn-knobs`, `ryn-parse`, `ryn-server`, `ryn-store`, `ryn-text`, `ryn-ui` | `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-protocol`, `ryn-speech`, `ryn-test-rules`, `ryn-view` |
| `ryn-assets` | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-http`, `ryn-library3d`, `ryn-text` | `ryn-test-rules` |
| `ryn-ax-probe` | `ryn-api` | – |
| `ryn-book-styles` | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-reader`, `ryn-test-rules`, `ryn-ui`, `ryn-view` | `ryn-fixtures` |
| `ryn-capture-diff` | – | – |
| `ryn-cli` | `ryn-api`, `ryn-client`, `ryn-core`, `ryn-dict`, `ryn-knobs`, `ryn-server`, `ryn-store`, `ryn-text`, `ryn-view` | `ryn-fixtures`, `ryn-http`, `ryn-speech`, `ryn-sync`, `ryn-test-rules` |
| `ryn-cli-launcher` | – | `ryn-test-rules` |
| `ryn-client` | `ryn-add`, `ryn-api`, `ryn-core`, `ryn-covers`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-kindle`, `ryn-kobo`, `ryn-parse`, `ryn-protocol`, `ryn-reader`, `ryn-reading`, `ryn-search`, `ryn-server`, `ryn-store`, `ryn-text` | `ryn-convert`, `ryn-device-sync`, `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-mtp`, `ryn-speech`, `ryn-sync`, `ryn-test-rules`, `ryn-tts` |
| `ryn-convert` | `ryn-api`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-hash`, `ryn-kobo`, `ryn-reader`, `ryn-test-rules` |
| `ryn-core` | `ryn-add`, `ryn-api`, `ryn-assets`, `ryn-covers`, `ryn-details`, `ryn-device`, `ryn-device-sync`, `ryn-dict`, `ryn-formats`, `ryn-hash`, `ryn-health`, `ryn-host`, `ryn-http`, `ryn-importer`, `ryn-library-list`, `ryn-library3d`, `ryn-listening`, `ryn-metadata`, `ryn-mtp`, `ryn-omnibus`, `ryn-parse`, `ryn-platform`, `ryn-reader`, `ryn-reading`, `ryn-secrets`, `ryn-speech`, `ryn-spines`, `ryn-stats`, `ryn-store`, `ryn-sync`, `ryn-sync-services`, `ryn-text`, `ryn-tts`, `ryn-words` | `ryn-convert`, `ryn-fixtures`, `ryn-kindle`, `ryn-kobo`, `ryn-search`, `ryn-test-rules`, `ryn-view` |
| `ryn-covers` | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-store`, `ryn-text` | `ryn-fixtures` |
| `ryn-details` | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-http`, `ryn-metadata`, `ryn-parse`, `ryn-speech`, `ryn-store`, `ryn-text`, `ryn-tts` | – |
| `ryn-device` | `ryn-api`, `ryn-hash`, `ryn-parse`, `ryn-search` | `ryn-test-rules` |
| `ryn-device-sync` | `ryn-api`, `ryn-convert`, `ryn-covers`, `ryn-device`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-kindle`, `ryn-kobo`, `ryn-mtp`, `ryn-parse`, `ryn-reader`, `ryn-store`, `ryn-text` | `ryn-fixtures` |
| `ryn-dict` | `ryn-api`, `ryn-http`, `ryn-parse`, `ryn-search`, `ryn-text` | `ryn-test-rules` |
| `ryn-fetch-linux-sysroot` | `ryn-hash`, `ryn-http`, `ryn-test-rules` | – |
| `ryn-fixtures` | `ryn-knobs`, `ryn-parse` | – |
| `ryn-formats` | `ryn-api`, `ryn-hash`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-fuzz` | `ryn-api`, `ryn-test-rules` | – |
| `ryn-hash` | – | – |
| `ryn-headless` | `ryn-api`, `ryn-client`, `ryn-core`, `ryn-formats`, `ryn-server`, `ryn-store`, `ryn-text` | `ryn-protocol` |
| `ryn-health` | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-match`, `ryn-store`, `ryn-text` | – |
| `ryn-host` | `ryn-api`, `ryn-convert`, `ryn-device`, `ryn-formats`, `ryn-http`, `ryn-parse`, `ryn-speech`, `ryn-store`, `ryn-test-rules`, `ryn-text` | `ryn-hash` |
| `ryn-http` | `ryn-parse` | – |
| `ryn-importer` | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-incus` | `ryn-api`, `ryn-knobs`, `ryn-test-rules` | – |
| `ryn-journeys` | `ryn-api`, `ryn-ax-probe`, `ryn-device`, `ryn-fixtures`, `ryn-formats`, `ryn-incus`, `ryn-kindle`, `ryn-kobo`, `ryn-land`, `ryn-parse`, `ryn-store`, `ryn-test-rules`, `ryn-text`, `ryn-vnc` | `ryn-hash` |
| `ryn-kindle` | `ryn-api`, `ryn-convert`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-knobs` | – | – |
| `ryn-kobo` | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-land` | `ryn-api`, `ryn-test-rules` | – |
| `ryn-language-declarations` | `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-library-list` | `ryn-api`, `ryn-covers`, `ryn-host`, `ryn-store`, `ryn-text` | `ryn-test-rules` |
| `ryn-library3d` | `ryn-api`, `ryn-hash`, `ryn-search`, `ryn-text` | `ryn-test-rules` |
| `ryn-linux-box` | `ryn-api`, `ryn-incus`, `ryn-knobs`, `ryn-land`, `ryn-test-rules` | – |
| `ryn-listening` | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-http`, `ryn-parse`, `ryn-speech`, `ryn-text`, `ryn-tts` | `ryn-fixtures`, `ryn-hash` |
| `ryn-make-brand` | `ryn-hash`, `ryn-test-rules` | – |
| `ryn-make-comics` | `ryn-test-rules` | – |
| `ryn-make-fonts` | `ryn-hash`, `ryn-parse`, `ryn-test-rules`, `ryn-text` | – |
| `ryn-make-library` | `ryn-api`, `ryn-core`, `ryn-dict`, `ryn-http`, `ryn-parse`, `ryn-speech`, `ryn-store` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-make-windows-packages` | `ryn-api`, `ryn-language-declarations`, `ryn-parse`, `ryn-text` | – |
| `ryn-match` | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-parse`, `ryn-store`, `ryn-text` | – |
| `ryn-math` | `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-metadata` | `ryn-formats`, `ryn-http`, `ryn-library3d`, `ryn-parse` | `ryn-fixtures` |
| `ryn-mtp` | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-kindle`, `ryn-text` | `ryn-fixtures` |
| `ryn-omnibus` | `ryn-api`, `ryn-convert`, `ryn-formats`, `ryn-host`, `ryn-store`, `ryn-text` | – |
| `ryn-parse` | – | – |
| `ryn-pdf-baseline` | `ryn-test-rules` | – |
| `ryn-pdf-eval` | `ryn-convert`, `ryn-formats`, `ryn-test-rules` | `ryn-api`, `ryn-fixtures`, `ryn-hash`, `ryn-kobo`, `ryn-reader` |
| `ryn-perf-table` | `ryn-test-rules` | – |
| `ryn-platform` | `ryn-api`, `ryn-host`, `ryn-http`, `ryn-knobs`, `ryn-text` | – |
| `ryn-protocol` | `ryn-api` | `ryn-test-rules` |
| `ryn-quicklook` | `ryn-api`, `ryn-formats`, `ryn-knobs`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-reader` | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-reading` | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-parse`, `ryn-reader`, `ryn-search`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-realism` | `ryn-http`, `ryn-parse`, `ryn-test-rules` | – |
| `ryn-render3d` | `ryn-api`, `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-render3d-demo` | `ryn-render3d` | – |
| `ryn-repair` | `ryn-api`, `ryn-hash`, `ryn-land`, `ryn-test-rules` | – |
| `ryn-repo-rules` | `ryn-test-rules` | `ryn-knobs` |
| `ryn-scene3d` | `ryn-api`, `ryn-hash`, `ryn-knobs`, `ryn-library3d`, `ryn-parse`, `ryn-render3d` | `ryn-test-rules` |
| `ryn-search` | `ryn-parse` | – |
| `ryn-secrets` | `ryn-api`, `ryn-host`, `ryn-text` | `ryn-test-rules` |
| `ryn-serve` | `ryn-parse`, `ryn-test-rules` | – |
| `ryn-server` | `ryn-api`, `ryn-core`, `ryn-covers`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-parse`, `ryn-protocol`, `ryn-store`, `ryn-text` | `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-speech`, `ryn-sync`, `ryn-test-rules` |
| `ryn-site` | `ryn-hash`, `ryn-parse`, `ryn-test-rules` | – |
| `ryn-speech` | `ryn-api` | – |
| `ryn-spines` | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-library3d`, `ryn-store`, `ryn-text` | – |
| `ryn-stats` | `ryn-api`, `ryn-covers`, `ryn-host`, `ryn-library3d`, `ryn-store` | `ryn-test-rules` |
| `ryn-store` | `ryn-api`, `ryn-hash`, `ryn-parse`, `ryn-search` | `ryn-store`, `ryn-test-rules` |
| `ryn-sync` | `ryn-api`, `ryn-http`, `ryn-parse` | `ryn-test-rules` |
| `ryn-sync-services` | `ryn-api`, `ryn-host`, `ryn-http`, `ryn-match`, `ryn-secrets`, `ryn-store`, `ryn-sync`, `ryn-text` | – |
| `ryn-test-rules` | – | – |
| `ryn-text` | `ryn-knobs` | `ryn-test-rules` |
| `ryn-tts` | `ryn-api`, `ryn-hash`, `ryn-knobs`, `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-ui` | `ryn-api`, `ryn-knobs`, `ryn-library3d`, `ryn-render3d`, `ryn-scene3d`, `ryn-text`, `ryn-view` | `ryn-parse`, `ryn-test-rules` |
| `ryn-ui-layout` | – | `ryn-api`, `ryn-fixtures`, `ryn-library3d`, `ryn-reader`, `ryn-test-rules`, `ryn-text`, `ryn-ui`, `ryn-view` |
| `ryn-uinput-mouse` | – | – |
| `ryn-view` | `ryn-api`, `ryn-knobs`, `ryn-library3d`, `ryn-text` | `ryn-test-rules` |
| `ryn-vm-relay` | `ryn-parse` | – |
| `ryn-vnc` | – | `ryn-test-rules` |
| `ryn-win-session` | – | – |
| `ryn-windows` | `ryn-hash`, `ryn-incus`, `ryn-knobs`, `ryn-test-rules` | `ryn-land`, `ryn-repo-rules` |
| `ryn-words` | `ryn-api`, `ryn-covers`, `ryn-dict`, `ryn-host`, `ryn-http`, `ryn-store`, `ryn-text` | – |
| `tts-check` | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-http`, `ryn-reader`, `ryn-test-rules`, `ryn-tts` | – |
