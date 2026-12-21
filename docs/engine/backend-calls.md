# Backend calls

This document tells how to add a call of `Backend`. `docs/architecture.md`, "Calls of `Backend`", gives the rule. The module documentation of `crates/ryn-api/src/calls.rs` gives the form of an entry, the paths of a plain call, and what each list generates.

## Add a plain call

1. Add one entry to the list `plain` of its area, at the level that `docs/engine/server.md` gives.
2. Write the logic. The compiler names the place: the `impl` of the area trait for `Core`. For the path `host`, add a method of the same name to `Server`, and return `no_server()` in `Core`.

## Add a special call

Any other call is a special call. A special call does one of these things: it uploads a file, works offline, belongs to a reading session, changes its answer on the way, or never goes over the wire. Do not bend such a call into a plain entry.

To add a special call:

1. Add one entry to the list `special` of its area.
2. State the method in the `impl` of the area trait for `Core`, `Wired`, and `Client`.
3. If the call goes over the wire, add its variant and its level to `define_call!` (`crates/ryn-protocol/src/wire.rs`), and add its route to `dispatch_with` (`crates/ryn-server/src/server/dispatch.rs`). The compiler refuses a call without an arm in either `match`.

## The call table

`crates/ryn-server/tests/call_table.txt` holds one line for one sample of each call: its level, `true` if the call is only for the local app (`Call::local_only`), and its JSON. A changed line is a change of the protocol. `crates/ryn-server/tests/call_table.rs` checks each line.

Known trap: JSON cannot tell `Some(None)` from `None`. Serde writes both as `null` and reads `null` as `None`. A field of the type `Option<Option<T>>` of an argument (for example `BookEdit::series`, where `Some(None)` removes the value) has `#[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "present")]` (`crates/ryn-api/src/details.rs`). Then `None` stays out of the JSON, and `null` reads as `Some(None)`. Without it, a removal is lost on the wire, with Readwyn server on and from a paired Mac.

## Fake backends

- The fake backends of the tests implement `ryn_api::PartialBackend` (the feature `test-support`).
- A fake states only the methods that its test needs. Give an entry an answer (`= ...`) where a sensible value exists.
- A method call on the fake itself is ambiguous if `PartialBackend` (also through `use ryn_api::*`) and `ryn_api::calls::*` are both in scope. Call the method through `dyn Backend`.
- `FirstLibrary` of `crates/ryn-app/tests/perf.rs` wraps the real client. A call that `FirstLibrary` does not pass on gets the answer of its entry. If the perf run measures a screen of a new call, pass the call on there. Otherwise the screen never shows, and its switch times out after 60 s ("no frame showed it").
- `crates/ryn-ui/tests/capture/backend_calls.rs` has one sample backend for every capture screen. A call that two areas need answers by screen. Do not add a second implementation of a call.
