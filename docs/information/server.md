# Readwyn server, pairing, reader apps, and `readwyn-cli`

Read this file if you change the server, the protocol, pairing, the offline queue, the OPDS catalogue, or the command-line program `readwyn-cli`.

Readwyn server gives the libraries of one computer to the apps on that computer, to paired devices, and to reader apps (OPDS). One process at a time holds the libraries: the app, the background server, or the command host of `readwyn-cli`. The lock `server.lock` decides which.

- `crates/ryn-protocol/src/`: the frames and the calls (`wire.rs`), TLS (`tls.rs`), the keys (`keys.rs`), and the exchange of the pairing code (`cpace.rs`).
- `crates/ryn-server/src/`: `server.rs`, the level and the route of each call (`server/dispatch.rs`), the paired devices (`macs.rs`), pairing (`pairing.rs`), and the catalogue (`opds/`).
- `crates/ryn-client/src/`: the connection (`conn.rs`), the choice of the process at the start (`start.rs`), and the offline queue (`offline.rs`).
- `crates/ryn-app/src/agent.rs`: the background server, `readwyn --server`. `crates/ryn-headless`: the headless server, `ryn-server`.
- `crates/ryn-view/src/server/`, `crates/ryn-ui/src/server/`, and `locales/en/server.ftl`: the UI.

For the check of each value that a caller sends, read also `docs/information/security.md`, "Calls of the core".

## Security of a connection and of pairing

- `greet` in `crates/ryn-client/src/conn.rs` must refuse a `Greeting` whose `server_id` differs from the one in `ServerProof`. The signatures and the key pin cover only the ID in the proof, and the client uses the ID of the greeting afterwards. No test covers a mismatch.
- `pairing_number` in `crates/ryn-server/src/pairing.rs` must keep the two random values and the commitment. Do not simplify it to a number that comes only from the TLS exporter. If you did, an attacker between the two computers could generate many TLS key shares within `HANDSHAKE_DEADLINE`, until the exporters of its two channels give the same 6 digits.
- The protocol port permits only `X25519MLKEM768` (`crates/ryn-protocol/src/tls.rs`), because an attacker can record traffic now and decrypt it later with a quantum computer. Do not add a classical group as a fallback.
- The keys of servers and paired devices (`crates/ryn-protocol/src/keys.rs`) include ML-DSA-65, because they stay in use for years and any peer can get the public key of a server. An Ed25519 key alone would give a future quantum computer a long-term target.
- Keep CPace (`crates/ryn-protocol/src/cpace.rs`) inside TLS. CPace has no post-quantum protection, because no standard post-quantum PAKE exists. This is accepted: the key exchange of the TLS channel is post-quantum, and each pairing code works once and for 10 minutes.

## What a level can see and do

- At the Guest level, a reply that gives one book, a series page, or the 3D library must hold no reading data of the owner. Each of these types has a `without_reading` that `crates/ryn-server/src/server/dispatch.rs` calls. If you add such a call, do the same there. The rows of `ListBooks` are the exception: they keep the status, the progress, and the rating, and the library board of a Guest shows the progress bars.
- If the level of a device (Guest, Read, or Admin) does not allow an action on the libraries of another computer, the UI leaves the control out. It does not show the control as disabled. Apply this to each new screen and menu.

## A change of the protocol

- If two builds of Readwyn have the same `PROTOCOL` (`crates/ryn-protocol/src/wire.rs`), they must work together in both directions: old app with new server, and new app with old server. Check each change of a frame, a call, or an answer against both directions.
- If a peer of an older build with the same number cannot read the changed frame, or cannot handle it safely, increase `PROTOCOL`. An example is a new variant of an enum that has no fallback for unknown values.
- If you add a field to a frame of `crates/ryn-protocol/src/wire.rs` or to a type of `ryn-api` that crosses the wire, give it `#[serde(default)]`, also when it is not an `Option`. The check in `tools/repo-rules/tests/sources.rs` counts only `Option` fields of `ryn-api`, so no check finds a missing default on another field.

## Queued changes after a merge

- If a merge of duplicates removed the book of a queued page turn, progress, or status, the server refuses that change on purpose, so the reading place of the kept book does not move. Do not add `live_book` (`crates/ryn-host/src/store.rs`) to these calls: only highlights, bookmarks, and saved words follow a merge.

## Reader apps (OPDS)

- The owner decided that the OPDS catalogue (`crates/ryn-server/src/opds/`) uses plain HTTP with Basic authentication on the home network, and gets no HTTPS. Many reader apps reject a self-signed certificate, and most of them support no authentication other than Basic. The password thus crosses the network unencrypted, and the notice under the address in Settings (`CatalogueNotice`) tells the user so.
- To check OPDS with KOReader on macOS, use a nightly `.7z` build from its GitHub release `ota` (unpack it with `7zz`): it has no stable macOS release. Do not open the Lua files in its app bundle: they are its source code (`docs/clean-room/README.md`). KOReader saves its catalogues only when it quits, so add the catalogue again after a crash of the VM.
- Cmd-V does not paste into KOReader in the macOS VM. To enter a catalogue address, put it on the guest clipboard, long-press the field with `mousedown 1 pause 1.5 mouseup 1`, and choose Paste in the clipboard dialog of KOReader.

## Words in the UI

- Call the part of Readwyn that holds the libraries a "server" only in Settings › Other devices, in the menu bar or tray icon, and in the notifications. On other screens, name the computer or the device. A message elsewhere can name the setting "Readwyn server", which never gets another name. The update notice of a server (`update-server-title` in `locales/en/update.ftl`) is an exception.
- Call another computer that connects to Readwyn server a "device", as in "Pair a device…" and "2 devices connected" (`server-devices-connected` in `locales/en/server.ftl`). The code and its comments call it a `Mac` or a paired Mac (`PairedMac`, `crates/ryn-server/src/macs.rs`). Do not copy that word into a label.

## The command-line program `readwyn-cli`

A person or an agent uses Readwyn without the window through `readwyn-cli`. A command connects to the process that holds the libraries. If no process holds them, the command starts the command host, `readwyn --cli-host`.

- `crates/ryn-cli/src/lib.rs`: the start of a command, its output, and its errors. The app binary runs this crate.
- `crates/ryn-cli/src/commands.rs`: the words, the options, and the help of each command. Other modules run the commands of one subject, for example `books.rs` and `devices.rs`.
- `crates/ryn-cli/src/host.rs`: the command host.
- `crates/ryn-cli-launcher`: the small program `readwyn-cli` of Windows and Linux, which starts the app binary with `--cli`.
- `crates/ryn-cli/tests/` and `crates/ryn-app/tests/cli.rs`: the tests.

### Decisions about the program

- The owner chose the command host (`readwyn --cli-host`) and rejected a queue that stores the commands of `readwyn-cli` until the app runs. A command must behave the same whether the app is open or closed.
- On macOS, `Contents/Helpers/readwyn-cli` is a link to the app binary, not a separate program, because a Keychain item opens without a prompt only for the signature of the app that wrote it.

### Add or change a command

- `readwyn-cli` has a command for each task of a library, not for each call of `Backend`. The app settings (voices included), listening, the 3D library, and the reader apps have no command on purpose. For example, sound that plays on the computer that holds the libraries is of no use to an agent.
- If `readwyn-cli` fails, its error JSON is the last line of the standard error. Other lines can come before it, for example the sign-in address of `service connect`, and a command that succeeds can write there too. A script parses only the last line, and new code writes nothing after `report` in `crates/ryn-cli/src/lib.rs`.
