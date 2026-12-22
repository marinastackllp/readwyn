# Readwyn server

Readwyn separates the server from the app. The server keeps the libraries in one place. The app shows the libraries of one server. Other Macs connect to that server. Macs therefore have nothing to sync with each other.

This document gives the rules of the server, the pairing, the levels, the client, and the OPDS catalogue for reader apps. `docs/features.md` rows 20, 21, 22, and 25 tell what the user sees. `docs/storage.md` gives the files.

## Terms

| Term | Meaning |
|---|---|
| Server | The part of Readwyn that holds the libraries: the books, the reading data, the highlights, and My Words. |
| The server of this Mac | The server of the macOS user who is logged in on this Mac. |
| Connected server | The server that the app shows. By default, it is the server of this Mac. |
| Paired Mac | Another Mac that the owner allowed to connect to a server. The UI calls it a "device". |
| Owner | The person to whom a server belongs. |
| Level | What a paired Mac can do: Guest, Read, or Admin. The stored name of Read is `reading` (`Level::Reading`). |
| Access request | A paired Mac asks the server for a higher level ("Ask for Read access…"). The owner allows or denies it. |
| Private reading | Reading that saves nothing (`docs/features.md` row 21). |
| Readwyn server | The setting that lets other Macs connect, and keeps the server of this Mac running after the app quits. |
| Background server | The process `readwyn --server`. It holds the libraries while Readwyn server is on, and it has no window. |
| Agent | The job that starts the background server at login: a launch agent on macOS, the autostart entry on Linux. |
| Reader app | An app on a phone, a tablet, or an e-reader that reads an OPDS catalogue, for example KOReader, Thorium, Moon+ Reader, Panels, or Chunky. It is not a paired Mac. |
| Catalogue | The OPDS catalogue of the server: the feeds that a reader app browses and the files that it downloads. |

## Product rules

- At the first launch, the app starts the server of this Mac and connects to it. The user does no setup and sees no prompt.
- The process that holds the libraries makes the first library, "My library", if the server has no library (`Core::ensure_a_library`).
- The app shows the word "server" only in Settings › Other devices, in the menu bar icon, and in its notifications. The setting keeps the name "Readwyn server".
- The UI says "device" for another Mac: "Pair a device…", "Paired devices", "2 devices connected".
- With the default setup, the app is as fast as without a server (see "Which process holds the libraries").
- Each macOS user on a Mac has their own server and their own libraries. One server holds all the libraries of its owner.
- The app shows one server at a time. It never merges two servers.
- When the app shows another server, the libraries on this Mac stay unchanged, and the user can switch back.
- The connection of this Mac to another server does not depend on the setting Readwyn server.
- While the app shows the libraries of another Mac, the setting cannot turn on: `set_server_enabled(true)` returns `ErrorKind::Invalid`. If the setting was on before, it stays on, and the server of this Mac still shares its libraries. Settings says which of the two cases applies (`SettingsRemoteServerOn.dc.html`).

### The setting Readwyn server

- While the setting is on, the server of this Mac listens on the network, runs after the app quits, and starts when the user logs in. macOS shows its own notice that Readwyn added a background item. The menu bar icon shows.
- While the setting is on, the note under the switch tells whether the server keeps running after the app quits. If the server runs in a process of its own (the background server or the headless server), it does. If the server runs in the app (for example, the app started with the setting on and found no background server), it does not, and the note tells the user to turn the setting off and on again (`SettingsMacsInApp.dc.html`).
- While the setting is on and "Network" is this Mac only, a line under the note tells the user that no other device can reach the server, and to choose a network in "Network" to share the libraries.
- A click on the switch moves it at once. Until a status of the server shows the new setting, the state line says "Starting…" or "Stopping…", and the page shows nothing else under the switch (`SettingsState::server_switch`, `SettingsMacsStarting.dc.html`). If the call fails, the switch shows the setting again, with the message of the error.
- While the setting is off, the server of this Mac accepts no connection from another Mac, also while the app is open. It does not listen on the network, and it makes no pairing code.
- While the setting is off, the paired Macs stay paired. They connect again when the user turns it on.
- While the setting is off, the state line says "Off", and the page tells the user to turn on Readwyn server in place of "Pair a device…".
- If a paired Mac has an open connection when the setting turns off, its next call gets `ErrorKind::Network`: "<name> stopped sharing its libraries." The connection then ends.
- The advanced configuration (the connected server, the listening address and port, the connected Macs, and the menu bar icon) is available also while the setting is off. Reason: the user can connect to another server at any time.
- macOS can ask for permission: on the server's Mac, to accept incoming connections; on the other Mac, to use the local network. The product expects these prompts.

### Limits

- Readwyn server is for the Readwyn app on macOS, from the Mac App Store, and on Linux, from the packages of `docs/platforms/linux.md`, "Packages". There are no mobile apps and no other desktop platforms. The one exception is the OPDS catalogue: reader apps on other devices browse the libraries and download books (see "Reader apps").
- It works on the home network only. It gives no access from outside the home network.
- The user types the address of another server. The app does not find servers on the network by name.
- A server has one person: the owner. Each paired Mac acts for the owner. "The owner" tells how the data prepares for more people.
- Readwyn runs no servers for users (no hosted option). The server does not depend on a Mac, so a hosted option can come later.
- An upload of a paired Mac (`PutFile`) must leave at least `server::UPLOAD_RESERVE_PERCENT` percent of the size of the volume of the cache folder free (`docs/security.md`, "The Readwyn server").
  - The server reads the free space with `statvfs` before it writes the file. The bytes of the uploads that are in progress count as written: the free space less these bytes less the size of the upload must leave the reserve. An upload gives its bytes back when its write ends, also after an error.
  - If the upload leaves less, the call gets an `ErrorKind::Io` error: "<name of the server's Mac> is almost out of space."
  - The server reads and drops the body of the call, and the connection goes on.
  - The app of the server's Mac has no reserve.
  - "Files of another server" tells when the server removes the uploads.

### Design

The boards of Readwyn server are in `design/quire/`. Their source is the design canvas "Readwyn redesign" (https://claude.ai/artifact/G1VgnXReU8G6AnfkwMR7vF). Settings › Other devices is a tab of the Settings window.

- `Change::Connection` (`crates/ryn-ui/src/shared.rs`) gives how the library window and the Settings window share the connection.
- The library window reads the connection and the requests to pair of the sidebar card at a fixed interval. `Connection::checks_at` gives how often it checks the link.
- The `readwyn://server` URLs open the Settings window at Other devices. `readwyn://server/pair` also opens the pairing sheet.
- While the tab shows, it reads the server and its devices at a fixed interval. While the pairing sheet is open, it reads them more often, so the sheet says at once when the device paired.

## Which process holds the libraries

- One process holds the libraries of a user: the process that holds the lock file `server.lock` (`LibraryLock`). If Readwyn server is off, the app holds them and runs the server in the app (`Host::InProcess`), so the default setup is as fast as without a server. If Readwyn server is on, the background server holds them, and the app connects to it through the Unix socket (`Host::Socket`). While no app and no background server runs, the command host of `readwyn-cli` (`readwyn --cli-host`, `Server::for_command_host`) can hold them for the commands. `docs/engine/cli.md`, "The command host" and "The defences of the command host", gives how the app, the background server, and the headless server ask it for the libraries (`StopCommandHost { pid }`), and why every other server refuses that call.
- The doc comments of these items give the steps, the waits, and the messages of each move of the libraries: `ryn_client::host_of_this_mac` (the start of the app), `run` in `crates/ryn-app/src/agent.rs` (the background server waits for the lock), `Client::hand_over_to_agent` and `Client::take_back_from_agent` (the setting on and off), `Client::taking_back`, `Client::recovered_host`, `Client::recover_host`, and `Client::take_back_in_process` (`crates/ryn-client/src/client.rs`). The files of the server follow the libraries: `Server::with_lock`, `Server::release`, and `Client::server_call`.
- Before the stores close, the release ends every open reading session and writes its time (`docs/reading/time.md`). From the release on, the core of the app opens no library, no store of My Words, and changes no list of libraries until its process holds the libraries again (`Core::release_libraries`, `Core::hold_libraries` in `Server::with_lock`). A call that reaches it meanwhile gets a network error: "The libraries are moving to or from Readwyn server. Try again in a moment." The release closes each store: a call that took a store before and locks it after gets the same error, and the release waits until a call that holds a store ends. So no call of the app writes a library next to the background server.
- A job that a process stops when it releases the libraries moves to the process that takes them next: from the app to the background server when the user turns on Readwyn server, and back to the app when the user turns it off (`StopServer`, or "Turn off Readwyn server" in the menu). The user sees one job that goes on in the list of jobs. A job that the user stopped does not move. The doc comments of `Core::close_all` (`crates/ryn-core/src/lib.rs`), `Handed`, `Core::hand_over_jobs`, `Core::continue_handed_jobs` (`crates/ryn-core/src/jobs.rs`), and `LibraryCalls::import_calibre` (`crates/ryn-api/src/calls.rs`) give `jobs-to-continue.json` (`docs/storage.md`, "Readwyn server"), the jobs that go on and how, a file that does not read, and the call `import_calibre`, which does not move.
- While the background server holds the libraries, the core of the app opens no library. The card of year in review takes the season and the closed cards from the settings of this Mac, and the figures from the summary card of the story of the background server (`Backend::year_review`), as it does for another Mac.
- The window checks `Backend::version` every 2 s, and loads again when it changes (`watch_server`, `crates/ryn-ui/src/server/mod.rs`).

## The drain

The process that gives up the libraries drains first (`Server::drain`, `crates/ryn-server/src/server/drain.rs`). `Server::release` drains before it stops the listeners, so the app, the background server, and the command host all drain.

`Server::drain` and `DRAIN_LIMIT` give the steps of the drain, its time limit of 10 s, and the count of a call that runs. A call that comes while the server drains gets the network error `core-call-not-run` (`ryn_host::store::call_not_run`), and the connection ends. `runs_again` in `crates/ryn-client/src/client.rs` gives which calls the client sends again to the next holder after a network error, and why; `Pool::call_raw` (`crates/ryn-client/src/conn.rs`) follows the same rule. The client reads the mark of the error (`ApiError::mark`), not the message. `Server::activity` gives the open connections of the Unix socket, the calls that run, and the quiet time: the idle stop of the command host reads it.

## Connections

### The Unix socket

- The doc comments of `ryn_server::socket_path`, `user_socket_folder`, and `prepare_socket_folder` (`crates/ryn-server/src/server.rs`) give the path of the socket, its folder, and the checks of the folder.
- The server reads the user ID of the peer with `getpeereid` on macOS and `SO_PEERCRED` on Linux. A peer of the same macOS user opens with `Opening::Local` and gets the Admin level without pairing. A peer of another user is refused: "Another macOS user cannot use these libraries."
- The client checks the other end too. It connects only to a socket file that this user owns (`crates/ryn-client/src/start.rs`), and only to a peer of this user (`peer_uid` in `crates/ryn-client/src/conn.rs`). If a check fails, the connection fails before the client sends a frame: "<path>: the socket belongs to another user". Both ends therefore check the user.
- On Windows, the socket is an AF_UNIX socket of Windows (`ryn_protocol::local`). The folder of the socket has a protected ACL that allows only its owner, and the server checks that this user owns the folder. The server compares the user SID of the process at the other end with its own SID. The client connects only to a socket file whose owner is this user, and checks the peer in the same way.

### TCP

- These items give the rules of the TCP port: `ServerConfig::enabled` (no port while Readwyn server is off), `ryn_api::server::DEFAULT_PORT` and `ListenAddress`, `ryn_server::config::networks` (the networks of the menu), `Server::set_listen` (a new address closes the connections of the paired Macs), `ServerStatus::listen_error`, `MAX_CONNECTIONS_PER_MAC`, and `ryn_protocol::local::keep_alive` (a Mac whose network goes away drops within about 11 s or 15 s).
- Every TCP connection runs inside TLS 1.3 ("Protocol version 3") and must pair, also a connection from this Mac.
- If the listening address is not this Mac only, Settings warns that anything on that network can reach this Mac, and that only paired devices can open the libraries.

### A listener that did not start

The module doc of `crates/ryn-server/src/server/network_watch.rs` gives the watch of the networks: every 5 s, it starts again a TCP port or an OPDS catalogue that did not start.

### Sharing pauses on another network

If Readwyn server is on and "Network" is "All networks" or one network, sharing pauses when the Mac joins a network that the user did not share on: the TCP port and the OPDS catalogue close. The module docs of `crates/ryn-server/src/server/network_watch.rs` and `crates/ryn-server/src/network_marks.rs` give the marks of a network, the shared networks, and the limits.

- Settings shows the note "Sharing is paused" with the button "Share on this network" in place of the warning of the network (`SettingsMacsPaused.dc.html`). The button sends "Network" and the port again (`Server::set_listen`): the server adds the marks of now.

### Frames

Each message is one frame. On a TCP connection, every frame goes inside TLS ("Protocol version 3"). The module doc of `crates/ryn-protocol/src/wire.rs` gives the frame and its limits (`docs/security.md`, "The Readwyn server"), and `ryn_protocol::wire::PROTOCOL` (now 3) gives the answer to a Mac of another version.

### Versions

Two builds of Readwyn with the same protocol version talk to each other: an older app and a newer server, and a newer app and an older server. These rules keep both directions working without a new protocol version:

- A new field of a frame has a default (`#[serde(default)]`). A frame of an earlier build without the field reads, and a peer of an earlier build ignores the field. Examples: `Hello::version`, `Hello::build`, `Greeting::build`, `ServerStatus::network_paused`.
- A new `ErrorMark` reads as `ErrorMark::Unknown` in an earlier build, and a new `ErrorKind` reads as `ErrorKind::Other`.
- A new `MacStatus` of `Greeting` reads as `MacStatus::Other` in an earlier build: the app shows "Update Readwyn on both devices" (`client-bad-answer`), and the state of the connection is `unreachable`. A new `Level` reads as `guest`, the lowest level. `Hello` and `Greeting` have no other enum: `Greeting::platform` is text.
- A value of an enum of a row, of a detail, or of a job that an earlier build does not know does not make the whole answer unreadable (`ryn_api::newer`). The interface shows the rest:

  | Value | An earlier build reads it as | The interface shows |
  |---|---|---|
  | `BookRow::status`, `Library3dBook::status` | No status | The book without a status. |
  | `BookRow::formats` | The formats that the build knows | The book with the known formats. |
  | `BookDetail::files` | The files of the formats that the build knows | The book screen without the file of the new format. |
  | `Job::kind` | `JobKind::Other` | The job with its progress. A failure shows its reason alone. |
  | `Job::state` | `JobState::Other` | The job as not running: the app waits for no end of it. |
  | `Job::step` | No step | The import without its step. |
  | `Target` | `Target::ThisMac` | The libraries of this Mac. `connection.json` keeps the target of the newer build until the user chooses a server. |
  | `Level`, `ListenAddress`, `ErrorKind`, `ErrorMark`, `MacStatus` | The rules above, and `docs/storage.md` | |

  Every other enum stays strict: an earlier build cannot read the answer ("An answer that the client cannot read" below). A record of the log of a library is not an answer: its rules are in `docs/storage.md`.
- A call that the server does not know (a call of a newer app) gets `ErrorKind::Invalid` with `ErrorMark::UnknownCall`: "<name> has an older version of Readwyn and cannot do this. Update Readwyn on <name>." The server reads the body of the call to nothing, runs nothing, and the connection goes on (`CallHead::Unknown`).
- An answer that the client cannot read gives "<name> sent an answer that this version of Readwyn cannot read. Update Readwyn on both devices." The error of the parser goes to the log only (`Pool::bad_answer`).
- A change that an earlier build cannot read or answer safely needs a new protocol version.

`Hello` gives the version of the app (`ryn_core::updates::VERSION`) and its build, and `Greeting` gives the build of the server. A build is the version and the identity of the binary (`ryn_core::updates::build`): the `LC_UUID` of the Mach-O image, the GUID of the PDB on Windows, or the device, inode, size and time of the executable on Linux. Two builds of one version therefore differ.

When the app starts, it compares the build of the background server of this Mac with its own build (`Client::restart_server_of_another_build`). If they differ, the app stops that server, takes the libraries back, and starts the agent again: the agent runs the binary of the new app. Example: the user updates Readwyn while the background server of the old build runs. The command host and the headless server do not restart.

### Protocol version 3

Protocol version 3 applies to TCP connections. The Unix socket keeps `Opening::Local`, with the peer checks of "The Unix socket", and has no TLS.

| Use | Choice |
|---|---|
| The channel | TLS 1.3 with `rustls` 0.23 and the provider `aws-lc-rs` (`crates/ryn-protocol/src/tls.rs`). TLS 1.3 cipher suites only. No session tickets, no resumption, no server name. |
| The key exchange | `X25519MLKEM768` (0x11EC) only: X25519 and ML-KEM-768 (FIPS 203) together. An attacker must break both. A peer that offers no such group fails the handshake. |
| The identity of a server and of a Mac | A hybrid key of the type `ed25519+mldsa65`: an Ed25519 key and an ML-DSA-65 key (FIPS 204). A proof holds a signature of each key, and both must be correct (`crates/ryn-protocol/src/keys.rs`). |
| The authentication of TLS | The Ed25519 part of the key of the server, as a raw public key (RFC 7250). TLS has no certificates. |
| The pairing code | CPace on ristretto255 with SHA-512 (`CPACE-RISTR255-SHA512`, draft-irtf-cfrg-cpace-21; "CPace"). |
| The binding to the channel | The TLS exporter (`export_keying_material`, RFC 8446 section 7.5) with the label `EXPORTER-readwyn-protocol-3`, 32 bytes (`tls::EXPORTER_LABEL`). |

- Readwyn needs `aws-lc-sys` 0.38.0 or later: the earlier versions have the advisories of March 2026.
- The key exchange is post-quantum: a recording of the traffic today does not open with a quantum computer later.
- A peer in the middle sees only TLS records: no frame header, no Mac ID, no pairing code, and no answer is readable. A plain frame that it writes into the stream ends the connection, and the server runs no call of it.
- The signatures are post-quantum too. Reason: the keys of a server and of a Mac live for years, and the server shows its public key to every peer.
- CPace is not post-quantum. No standard post-quantum PAKE exists. CPace runs inside the TLS channel, so a recording of the traffic does not show its messages. A code works once and ends after 10 minutes.
- The Ed25519 part is `ed25519-dalek`. The server and the client check its signatures with `verify_strict`.
- The ML-DSA-65 part is the ML-DSA of `aws-lc-rs` (AWS-LC), which the TLS provider links already. AWS-LC tests its ML-DSA with the vectors of NIST.
- A private key is stored as its type and the seed of each part: 32 bytes for Ed25519 and 32 bytes for ML-DSA-65 (the seed of FIPS 204 key generation).
- A public key is stored as its type and both parts in hexadecimal. The only key type is `ed25519+mldsa65`. A later key type needs no new storage format.
- "Known traps of the AWS-LC build", "Two providers in one build", tells how each TLS config gets its provider.
- The server makes its key at its first start. It keeps the private key with its other secrets: the secret `server-identity` (`server::SERVER_KEY_SECRET`) of the Keychain on macOS, of the Secret Service on a Linux desktop, or of `secrets.json` of the headless server.
- If the secrets cannot be read, the server makes a key for that run only and says so on stderr. The paired Macs then refuse it ("The pinned server key").
- If `server-identity` reads but does not parse, the server also makes a key for that run only, and it stores no key over the item. "Reset…" in Settings › Other devices (`reset_damaged_file`, local only) keeps the item as `server-identity.damaged-<time>`, stores a new key, and replaces the key of the running server (`docs/storage.md`, "A reset of a file that does not parse").
- A thread reads or makes the key and the TLS config of the protocol port. The Keychain and the key generation are therefore not on the start path of the app: only network peers use them.
- A TLS connection that comes before the thread ends waits for the key. The wait counts against the deadline of the handshake.
- `Server::release` waits for the key before it gives up the lock of the libraries. Reason: a second server of the process cannot then store another key.

### Handshake

1. The client opens TCP and TLS 1.3. The server signs the TLS handshake with the Ed25519 part of its key. The client waits at most 4 s for the TCP connection.
2. The server sends `ServerProof`: its server ID, its public key, and the Ed25519 signature and the ML-DSA-65 signature of `readwyn-server\n<exporter>\n<server_id>` (the exporter in hexadecimal).
   - The Ed25519 part of the key must be the key of the TLS handshake.
   - The client checks the signatures, and then the key: with the pinned key after a pairing ("The pinned server key"), else with the key of the TLS handshake.
   - The client sends no frame before a correct `ServerProof`.
3. The client sends `Hello` with the protocol version, the ID and the name of its Mac, and the version and the build of the app ("Versions").
4. The server sends `Greeting`: the protocol version, its server ID, its Mac name, the status of the client's Mac (`Paired`, `Unknown`, `Waiting`, `Denied`, or `Removed`), `local` if the peer is the same user on the socket, its version and system (`version`, `platform`), its build (`build`, empty for another user on the socket), and `headless` if it is the headless server.
   - The server ID must be the server ID of `ServerProof`.
   - A server ID has 1 to `wire::MAX_ID` lower-case ASCII letters, digits, `-`, or `_` (`wire::plain_id`) (`docs/security.md`, "The Readwyn server"). The client refuses any other server ID.
5. The client sends one `Opening`:
   - `Local`: only on the socket, for the same user.
   - `Prove { signature }`: a paired Mac signs `readwyn-login\n<exporter>\n<server_id>\n<mac_id>` with both parts of its key. A signature that a relay takes on one TLS channel does not sign in on another channel.
   - `PairWithCode { message }`: the CPace message of the Mac ("Pair with a code").
   - `AskToPair { public_key }`: the commit and reveal of the pairing number follows ("Ask to pair").
6. The server sends `Admission`: `Welcome { level }`, `Waiting`, or `Refused { status, message }`. A pairing sends more frames before it: `PairStep` from the Mac, and the steps `Cpace`, `Confirmed`, `Commitment`, and `Reveal` of `Admission` from the server.

The Unix socket has no TLS and no `ServerProof`: the handshake starts at step 3.

The server refuses `PairWithCode` and `AskToPair` from the network if the name of the Mac (`Hello::mac_name`) has more than `server::MAX_MAC_NAME` bytes (`docs/security.md`, "The Readwyn server"): "The name of this device is too long. Give it a shorter name." The app of this Mac and `Prove` are not affected.

For `PairWithCode` and `AskToPair` from the network, the server also refuses them if the Mac ID (`Hello::mac_id`) is not plain by the rule of a server ID (`wire::plain_id`): "The ID of this device is not valid." The app makes its Mac ID from hexadecimal digits. The server replaces each control character of the name (a line feed, a tab, an escape) with a space, and it stores the name under the clean text rule (`docs/security.md`, "Clean text"), on one line; a name of only hidden characters gives the Mac ID. So the name of a request shows on one line in Settings, in the notification, and in `ryn-server devices`. A device cannot print a pairing number of its choice on the line of its request, or push the real number onto a line of a device that does not exist.

Limits of the handshake (the comments of the constants give the values and the reasons; `docs/security.md`, "The Readwyn server", gives the rules):

- The handshake, with the TLS handshake, must end within `server::HANDSHAKE_DEADLINE` of the connect. The TLS handshake reads through the deadline too.
- The frames of the handshake have a header of at most `wire::MAX_HANDSHAKE_HEADER` bytes and no body.
- At most `server::MAX_HANDSHAKES` TCP connections wait for their handshake, and at most `server::MAX_HANDSHAKES_PER_ADDRESS` of one address.
- If an address is at its limit, a new connection closes the oldest waiting connection of that address. If the gate is full, a new connection closes the oldest waiting connection of the address with the most waiting connections.
- A connection that waits in TLS counts as a waiting connection.
- After `Welcome`, the frames have the normal limits and no deadline.
- The header buffer of a frame reserves a fixed amount in advance (`read_header_bytes`), and at most `wire::MAX_HANDSHAKE_HEADER` bytes in the handshake. Beyond that, it grows only with the bytes that come.
- The body buffer reserves nothing in advance and grows only with the bytes that come.

After `Welcome`, the client sends `Call` frames. The server answers each with `Reply`: `Ok(value)` or `Err(ApiError)`.

- The server decodes the header before the body.
- A call header of a paired Mac below Admin has at most `wire::MAX_CALL_HEADER` bytes (`docs/security.md`, "The Readwyn server"). An Admin and the app of this Mac keep the limit of `wire::MAX_HEADER`, because a pasted cover goes in the header. The server answers a header over the limit with `Forbidden` as soon as its length comes, and then reads the header and the length of its body to nothing. The connection goes on.
- A header of any frame has at most `wire::MAX_VALUES` JSON values. The server answers a call with more with "This call holds too many values", and the connection goes on; the client refuses such a reply.
- Each write of an answer to another device has a time limit (`server::SESSION_WRITE_TIMEOUT`). A device that does not read its answers loses the connection.
- A longer header within `wire::MAX_HEADER` is read and dropped, and the call gets `ErrorKind::Forbidden`.
- Only `PutFile` takes a body, of at most `wire::MAX_BODY` bytes. A body of another call ends the connection before a byte of the body is read.
- The body of `PutFile` goes straight into its file.
- If the level does not allow a `PutFile`, the body is read and dropped, and the call gets `ErrorKind::Forbidden`.
- An answer with `ErrorKind::NotConnected` or `ErrorKind::Network` ends the connection. An e-reader that left during the call (`Fault::DeviceGone`, also `NotConnected`) stops only the call: the connection goes on (`ends_connection`).
- A call that the server does not know gets `ErrorMark::UnknownCall`, and the connection goes on ("Versions").

The check of a stalled connection of the client ("When the server cannot be reached") opens TLS and reads `ServerProof` only. It sends no `Hello`. The check passes only if the server proves the server ID and the key that the stalled connection proved.

The client accepts `local` in a `Greeting` only on the Unix socket. Over TCP, a greeting with `local` fails as a device that does not answer as Readwyn server does, before the client sends an `Opening`.

`ryn_server::client_side` holds the steps of the Mac as plain functions (open, sign in, pair with a code, ask to pair). The tests of the server and the tools that speak the protocol use it. The client of the app (`crates/ryn-client/src/conn.rs`) runs the same steps with its own rules: the pinned key, the messages, and the states of a connection.

## Pairing

- Each Mac has one hybrid key for each server. The client makes the key. The server stores only the public key: both parts, with the type, in `macs.json`.
- The client keeps one Keychain item for each server that it paired with: `server-key:<server_id>`. The item holds the key of this Mac for that server and the pinned key of the server, with the name of the server ("The pinned server key").
- While a request to pair waits, the key of the request is in `pending-key:<address>`. Once the server took the request, the item also holds the pairing number and the key of the server.
- The server ID is the device ID of the server's Mac.
- A pairing code has 6 digits. It works once, for 10 minutes. Done of the sheet "Pair a device" closes only the sheet: the code stays open, and the sheet says so. The code has the level that the owner chose for it. The default level is Read. A new code replaces the open code: CPace runs with one code, so one code is open at a time.
- A request to pair waits for 24 hours. The owner answers it with Allow (and a level) or Deny. The requests live in memory only.
- An answer carries the time `at` of the request that the owner saw (`Backend::answer_request`, `Call::AnswerRequest`). If another request of the same Mac ID replaced that request, the server refuses the answer with `ErrorKind::Invalid` ("The request changed."), and nothing changes. Settings › Other devices and the status card then load the requests again and show the request that waits now. No call answers a request by the Mac ID alone.
- At most `macs::MAX_REQUESTS` requests to pair wait, and at most `macs::MAX_REQUESTS_PER_ADDRESS` from one address (`docs/security.md`, "The Readwyn server"). A newer request from that address replaces its oldest. A request of a new Mac over the limit is refused: "<name> has too many requests to pair. Pair with a code instead." ("Wrong codes and requests" gives the last place.)
- A request of the same Mac ID with another key does not replace a waiting request, because the owner may have seen its pairing number. The server refuses it: "Another request of this Mac waits on <name>. Answer it there first."
- A request of the same Mac ID with the same key replaces the waiting request, with a new pairing number and a new `at`. Each new request to pair or access request of one Mac ID gets a time `at` that no earlier request of that ID had, also in the same millisecond (`next_at` in `crates/ryn-server/src/macs.rs`).
- On the Mac that asks, `connection.json` keeps the address while the request waits (`waiting`). If the app quits and opens again, the request still waits with its pairing number, and the app checks it again.
- A removed Mac is in the list `removed` of `macs.json`. It cannot sign in. It must pair again. A new pairing takes it off the list.
- A new pairing of a Mac ID ends the access request, the denied request, the device previews, the notes of the device copies, and the upload folder of that ID, also with another key.
- The server keeps the public key that signed in on each connection. If the Mac is no longer paired with that key (removed, or paired again with another key), the next call of the connection gets `ErrorKind::NotConnected`.
- When the owner removes a Mac, the server closes the signed-in TCP connections of that Mac at once. When Readwyn server turns off, or the server gives up the libraries, it closes the signed-in TCP connections of every paired Mac. Each closed connection then runs the cleanup of a last connection ("Files of another server"): the uploads go, and the open books close.
- A call that the client sends on a connection that the server closed just before gets no answer. The client does not send the call again. It opens a new handshake: if the server refuses this Mac, the call gets the refusal (`ErrorKind::NotConnected`); else it gets `ErrorKind::Network`.
- The messages of a pairing that fails show in red under the address (`Connection::message`). The headless server gives its own text for the messages that tell the user to make a code: they name `ryn-server code` (`PairHeadless.dc.html`).
- The state `LinkState::NeedsPairing` ("Found Sid’s iMac. It needs to know this Mac first.") is not an error: Settings shows it in green with a check, and `Connection::message` stays empty, so the sentence shows once.
- The app shows the libraries of another Mac only after the pairing succeeds (`Connection::shows_another_mac`: the state `Connected` or `Unreachable`).
- While this Mac pairs (`NeedsPairing`), waits for Allow (`Waiting`), is refused (`Denied`, `Removed`), or gets no answer at the address (`NoAnswer`), the client keeps no connection to the other Mac. The window, the sidebar, and the library switcher show the libraries of this Mac at the Admin level, and Settings › Other devices shows the state. Settings › Other devices keeps the parts of the server of this Mac ("Readwyn server", "Network", "Paired devices", "Reader apps", and the menu bar icon) until the app shows the libraries of the other device (`SettingsState::shows_server_of_this_mac`, `PairEnter.dc.html`).
- The code entry shows for `NeedsPairing` and for `Removed`: a removed Mac pairs again with a new code.
- If the app restores a connection and the Keychain has no key for that server (`server-key:<server_id>`; for example after a reinstall, or after a new signature made the old item unreadable), the state is `NeedsPairing` with no level. The app does not contact the other Mac at its start. At launch, the library window opens Settings › Other devices at the code entry.
- The other Mac can stop letting this Mac in during a session: it removed this Mac, or it forgot this Mac while the app was closed. The first call then fails with `ErrorKind::NotConnected`.
  - A device or a reading service that is not connected gives the same `ErrorKind::NotConnected`. The client therefore opens a new handshake to tell the cases apart.
  - If the other Mac refuses the handshake, the client drops the connection.
  - The window then shows the libraries of this Mac, and the library window opens Settings › Other devices at the code entry.

### CPace

`crates/ryn-protocol/src/cpace.rs` implements CPace with the cipher suite `CPACE-RISTR255-SHA512` of draft-irtf-cfrg-cpace-21 (IRTF CFRG, 23 April 2026). It does not use the crate `pake-cpace`: `pake-cpace` 0.1.7 follows an early draft and does not give the test vectors of draft 21.

- The explicit key confirmation is the one of section 10.4 of the draft. The MAC key is SHA-512 of `CPaceMac`, the session identifier, and the ISK. Each side sends HMAC-SHA-512 over its own message and associated data (`SharedKey::confirmation`). `SharedKey::verify_confirmation` checks the tag of the peer in constant time.

### The pinned server key

- At pairing, the client stores the public key of the server in the Keychain item `server-key:<server_id>`, with its own key for that server.
- Choice: one item, not a second item `server-pin:<server_id>`. The pin is deleted with the key of this Mac. A Mac without its key pairs again and pins the key of the new pairing. A connection reads one item.
- At each later connection to that server, the client compares the server ID and the key of `ServerProof` (whose Ed25519 part is the key of the TLS handshake) with the pinned key.
- If the server ID or a key differs, or a signature is wrong, the client closes the connection before it sends `Hello`.
  - The connection fails with the message "This is not the <name> that this Mac paired with." and the state of a refused connection (`LinkState::Denied`).
  - The connection has `Connection::sent_nothing`. Settings shows "Readwyn closed the connection and sent nothing to it." under the message (`Connection::message_note`, `PairWrongServer.dc.html`).
  - A refusal of the other Mac ("… did not allow this Mac.") has no such line.
- Without a pinned key, a wrong signature fails as a device that does not answer as Readwyn server does (`LinkState::NoAnswer`).
- `connect_to` (an address that the user types) learns the server ID from `ServerProof`, before `Hello`. If this Mac has a pinned key for that server ID, the key must match.
- The client flushes the offline queue only after `Welcome` on a connection with the pinned key: `Link::open` with the pinned key is the only way to `Client::connected`.
- A pairing again with a server ID that has a pinned key replaces the key only if the new connection proves the pinned key. `Link::pair_with_code` and `Link::ask_to_pair` refuse a server whose ID has a pinned key and whose key differs, before `Hello`. A removed Mac that pairs again with the same server proves the same key.
- Every Mac that pinned the old key refuses a server that lost its key (a new key after a reinstall, or a Keychain that refused the old signature). On such a Mac, the user forgets the pin, then pairs again.
- Forget:
  - If the pinned key of a paired server refused the device at the address, the connection has `Connection::refused_pin`, the server ID of that pin.
  - Settings › Other devices then shows "Forget <name>…" (a small danger button) under the two lines of the refusal (`PairWrongServer.dc.html`).
  - The button asks first, with Forget and Cancel (`PairForgetServer.dc.html`).
  - Forget calls `Backend::forget_server(server_id)`. The client deletes the Keychain item `server-key:<server_id>` (the key of this Mac for that server and the pin) and no other item.
  - The connection then has the state `NeedsPairing` at the same address, without a message. Settings shows the code entry with the six boxes and "Ask … to allow this Mac instead", as for a Mac that lost its key.
  - The client does not contact the device until the user pairs. The next pairing (with a code or by asking) pins the key that the server shows then.
- `forget_server` works only for the pin that refused the current connection: the state is `LinkState::Denied` and `Connection::refused_pin` is that server ID.
  - In any other state (for example a connected server, or a refusal of the other Mac: "… did not allow this Mac."), and for another server ID, the call fails with `ErrorKind::Invalid`: "This Mac can forget only a device that showed another key.", and nothing changes. A click therefore cannot forget a good pin.
  - A refusal of the key of a server that took a request to pair ("This is not the <name> that this Mac asked to pair with.") has no `refused_pin`: no item `server-key:` holds that key.
- Disconnect does not delete the pin. A Mac that connects to the same server again checks the pinned key.

### Pair with a code

1. The Mac starts CPace as the initiator. The password is the code. The channel identifier is `readwyn-pair\n<server_id>\n<mac_id>`. The session identifier is the TLS exporter. The associated data is `readwyn-mac`. The Mac sends Ya in `Opening::PairWithCode`.
2. The server takes the open code for the address of the peer (`Macs::code_for`), starts CPace as the responder with the associated data `readwyn-server`, and sends Yb in `Admission::Cpace`. A message that is not a point refuses the pairing and counts nothing.
3. The Mac sends its key confirmation (`PairStep::Confirm`). The server checks it. A wrong confirmation is a wrong code of the address ("Wrong codes and requests"): "The code is not right. Check it on <name>."
4. The server sends its own key confirmation and HMAC-SHA-512 under the ISK over `readwyn-pair-server`, the exporter, the server ID, and its public key (`Admission::Confirmed`). The Mac checks both. The key of `ServerProof` is therefore bound to the code.
5. The Mac sends its public key, HMAC-SHA-512 under the ISK over `readwyn-pair-mac`, the exporter, the Mac ID, and that key, and the signatures of the login message by the key (`PairStep::Keys`). The server checks all three, and pairs the Mac (`Macs::pair_with_code`). The code must still be open, and the address must not be blocked.
6. The server sends `Welcome`. The client pins the key of the server.

The session identifier is the exporter, and the key confirmation covers it. A peer in the middle runs two TLS channels with two exporters. It therefore runs two CPace runs, and each run tests one code. A peer cannot search the messages of CPace offline for the code. A server at a wrong address learns only if its one guess was the code.

### Ask to pair

1. The Mac sends `Opening::AskToPair` with its public key.
2. The server sends a commitment to a random value of 32 bytes: SHA-512 over `readwyn-pairing-commitment\n`, the exporter, and the value (`Admission::Commitment`).
3. The Mac sends its random value of 32 bytes (`PairStep::Value`).
4. The server stores the request with the pairing number, reveals its value (`Admission::Reveal`), and sends `Waiting`.
5. The Mac checks the commitment and makes the same number.

- The pairing number has 6 digits: the first 8 bytes of SHA-512 over `readwyn-pairing-number\n`, the exporter, the value of the server, and the value of the Mac, as a big-endian number modulo 10^6.
- A peer in the middle cannot choose its values so that the numbers of its two channels match. Each try succeeds with a chance of 1 in 10^6.
- A peer in the middle can try again: it holds the Mac with one number and asks the server again and again, until the number of a new request matches. The server therefore stores at most `macs::MAX_ASKS` requests to pair (new or replaced, of any Mac ID and any address) since the owner last answered a request to pair with Allow or Deny, or within 24 hours of the first of them. An ask over the limit gets "<name> has too many requests to pair. Pair with a code instead." So a peer in the middle has at most 50 tries of 10^6 for each answer of the owner, as with the wrong codes ("Wrong codes and requests").
- A number from the exporter alone is not safe: the peer in the middle can try many key shares before the deadline of the handshake (`server::HANDSHAKE_DEADLINE`).
- The Mac that asks shows the number while it waits (`Connection::pairing_number`).
- The request in Settings › Other devices and the notification of the request show the same number. The owner allows the request only if the two numbers match.
- The client stores the number, the server ID, and the key of the server with the key of the request (`pending-key:<address>`). A later check of the waiting request compares the server ID and the key of `ServerProof` with the stored ones. Another server gets no `Hello` and the message "This is not the <name> that this Mac asked to pair with." After Allow, the client pins the stored key.

### Wrong codes and requests

- A wrong proof is a failed key confirmation of CPace (step 3 of "Pair with a code"). The server counts the wrong proofs of each address (`Macs::wrong_code`). The counts start again with each new code.
- After 5 wrong proofs of one address (`macs::MAX_WRONG_CODES_PER_ADDRESS`), that address cannot pair with a code until the owner makes a new code: "Too many wrong codes from this Mac. Make a new code on <name>." Another address still pairs with the code.
- After 50 wrong proofs in all (`macs::MAX_WRONG_CODES`), the open code closes. `ConnectedMacs::codes_closed` is set until the owner makes a new code, and Settings › Other devices shows `ConnectedMacs::code_message`: "Too many wrong codes. Make a new code."
- A wrong proof of a code that is no longer open counts for nothing.
- A run of CPace counts as a wrong proof of its address from its start (`Macs::code_for`) until it ends. It becomes a wrong proof on a wrong key confirmation. It stops to count when it ends in another way: a message that is not a point, a closed connection, no key after the right code, or a pairing. So the runs that one address starts at once cannot make more than 5 wrong proofs, and the runs of all addresses not more than 50. A run that proved the code is refused only for real wrong proofs.
- One place of `MAX_REQUESTS` stays free for an address that has no request. An address with a request can fill every place except the last, and only an address without a request takes the last place. A Mac that asks again takes the place of its own request.

## Levels

### Access requests

- A paired Mac asks for a higher level with `Backend::ask_for_level` (`Call::AskForLevel`). Every level can send it. The server refuses a level that is not higher than the level of the Mac (`ErrorKind::Invalid`). The app of this Mac sends none.
- The server keeps one access request for each Mac, in memory, for 24 hours. A new request replaces the old one.
- The owner answers with `Backend::answer_access_request` (Admin). The answer carries the level and the time `at` of the request that the owner saw (`AccessRequest::level`, `AccessRequest::at`). Allow gives that level. Deny keeps the level.
- If the Mac asked again since (for example for a higher level, also in the same millisecond), the server refuses the answer with `ErrorKind::Invalid` ("The request changed."), and nothing changes. Settings › Other devices and the status card then load the requests again.
- A new level from the list of devices (`set_mac_level`), or Remove, also ends the request.
- `Call::Standing` gives the Mac its level, the level that it asked for, and the level of the last denied request. The message of a denial ("Sid’s iMac did not allow Read access.") stays until the Mac asks again or gets another level.

## Reader apps

The server has an OPDS catalogue. A reader app on a phone, a tablet, or an e-reader shows the libraries of the owner and downloads books from them over the home network. The reader app needs no Readwyn app on the device.

### Rules

- The catalogue is OPDS 1.2 (Atom, https://specs.opds.io/opds-1.2) over HTTP/1.1. The server does not serve OPDS 2.0.
- The catalogue is read only. A reader app downloads books and covers. It changes nothing in the library: the server answers GET and HEAD only, and any other method gets HTTP 405.
- The catalogue uses its own port (`ServerConfig::opds_port`, default 7314, `ryn_api::DEFAULT_OPDS_PORT`), on the listening address of Readwyn server ("Network"). The Readwyn protocol keeps port 7313.
- The catalogue listens only while Readwyn server and "Share with reader apps (OPDS)" (`ServerConfig::opds`, off by default) are both on, and while the process holds the libraries (`Server::restart_opds`). A request that comes after one of them turns off gets HTTP 503, and the connection ends.
- The catalogue answers only a request under a name of this Mac (`opds::names::host_allowed`). The name is the `Host` header without its port. These names are names of this Mac: an IP address, `localhost`, a name that ends in `.local`, a name without a dot, and each name of the setting "Other names" (`ServerConfig::opds_names`). A request without `Host` (HTTP/1.0) is also answered. A request under another name gets HTTP 421, before the authentication and with no `WWW-Authenticate`, and the connection ends. Reason: a web page in a browser on the home network can point a name of its own at this Mac (DNS rebinding) and send requests under that name. Without the check, the browser shows a password box for that page. Only the home network resolves the four kinds of names above, so no web page on the internet can use them (`docs/security.md`, "The Readwyn server"). The owner decided on this check, with a list of other names.
- Each request needs HTTP Basic authentication with the user name and the password of one reader app. A request without them, or with a wrong pair, gets HTTP 401 with `WWW-Authenticate: Basic realm="Readwyn", charset="UTF-8"`. Reason: most reader apps support only Basic authentication.
- The owner decided on plain HTTP with Basic authentication for the home network, with no HTTPS. Reason: many reader apps refuse a self-signed certificate. The password goes in clear on the home network, and the notice under the address says so.
- A reader app has the level Guest (see "Levels"). The feeds show no status, progress, rating, or review.
- Exception: each reader app has the setting "Currently reading" (`ReaderApp::currently_reading`), off by default.
  - The owner chooses it in "Add a reader app…" ("Show Currently reading") and changes it in the list of reader apps.
  - A reader app with the setting sees the feed "Currently reading": the books with the status Reading, the last read first. The feed lists the books only: no progress.
  - For a reader app without the setting, the root does not list the feed, and its path gets HTTP 404.
  - The owner decided this: a reader app stays at the Guest level, and the owner sets each app.
- Remove… stops a reader app at once: its next request gets HTTP 401, also over a connection that stays open.
- One reader app holds at most `opds::MAX_CONNECTIONS_PER_APP` of the `opds::MAX_CONNECTIONS` signed-in connections (`docs/security.md`, "The Readwyn server"). A connection that signs in over the share of its app gets HTTP 503 and ends. So one reader app, or a person who learned its password on the network, cannot keep the other reader apps out.
- The catalogue works on the home network only, as Readwyn server does.

### Reader apps and their passwords

- "Add a reader app…" (`Backend::add_reader_app`) makes a user name and a password for one reader app. The sheet shows the address, the user name, and the password once, each with Copy.
- The module doc of `crates/ryn-server/src/opds/apps.rs` gives the password, its hash, the check, and the time of the last request.

### The feeds

The address of the catalogue is `http://<address of this Mac>:<port>/opds` (`ryn_api::catalogue_address`). The module doc of `crates/ryn-server/src/opds/catalogue.rs` gives the paths and the rules of the feeds: the feeds of a library, the search, the links, the pages, the IDs, the book entries, and the downloads. `description_html` gives the clean description. `Server::restart_opds` opens the store of each library when the catalogue starts.

### Settings

The module doc of `crates/ryn-ui/src/settings/reader_apps.rs` gives the part "Reader apps" of Settings › Other devices: its boards, what shows while a setting is off, the notice under the address, and the field "Other names".

## The owner

`owner_id` (`crates/ryn-core/src/config.rs`) gives the owner ID, the field `by` of each log record, and the reason.

## What goes where

The module doc of `crates/ryn-client/src/client.rs` gives the calls that go to the connected server and the calls that go to the local `Core` of this Mac.

## Files of another server

- The module doc of `crates/ryn-client/src/files.rs` gives where the client keeps the files of another server, and `kept_extension`, `MAX_IMAGE_BYTES`, and `MAX_CONNECTIONS` (`crates/ryn-client/src/conn.rs`) give the extension of a copy and the limits of the client.
- The server sends only files under its cache folder, its uploads folder, and the data folders of its libraries.
- A paired Mac gets less: `Server::open_file` (`crates/ryn-server/src/server/files.rs`) gives the folders of the files that the answers of the server name, and the same answer for each path outside them, so a paired Mac cannot tell which files and folders of the Mac exist (`docs/security.md`, "The Readwyn server").
- Paths on the wire: no absolute path of the server's Mac goes to a paired Mac (`docs/security.md`, "The Readwyn server"). The server names each file in a reply by its wire name, and resolves the wire name in a call (`crates/ryn-server/src/server/wire_names.rs`):
  - `Server::wire_names` gives each root of the server's Mac with its wire name. The doc comments of `WireNames` give how the server replaces each root in a reply and in the message of an error. `Server::get_file` streams the file into the answer.
  - `WireNames::resolve` gives the roots under which a call resolves a wire name, and the names that it refuses.
  - The replies of `libraries`, `create_library`, and `rename_library` keep the data folder of each library: only a Mac of the level Admin gets it ("Levels").
  - The paths of the files of an e-reader in a device copy are relative to the copy (`DeviceChanges`): they are no paths of the server's Mac.
  - `KnownDevices` gives a paired Mac no mark of a device that is connected to the server's Mac (`KnownDevice::connected` is empty): the mount is a path of the server's Mac, and the Mac that a device is connected to marks it itself.
- The spine image of Edit details (`BookDetail::spine`) is a blob of the library: the client replaces its path with the local copy (`crates/ryn-client/src/wired.rs`). The spine images of the 3D library (`Library3dSpines`) and the cover of a book that the user takes out (`Library3dCover`) come in the answer, not as files.
- The module doc of `crates/ryn-server/src/server/uploads.rs` gives the uploads of a paired Mac (`PutFile`): their folders, when the server removes them, the interrupted uploads, and the uploads at the start of the server. `upload_folder` (`crates/ryn-client/src/files.rs`) gives what the client sends of a folder.
- `Server::check_sent` (`crates/ryn-server/src/server/uploads.rs`) gives the files that a paired Mac can name in a call: only the files in its upload folder.
- The comment in `Client::scan_calibre` (`crates/ryn-client/src/client.rs`) gives the calibre library of a paired Mac.

## A Kobo or a Kindle on a Mac that is connected to another server

- The Kobo works with the Mac that it is connected to. The level of that Mac applies.
- The client makes a copy of the Kobo files that the sync needs in `~/Library/Caches/readwyn/Device copies/`, sends it to the server, and writes the changed files back to the device. The module doc of `crates/ryn-client/src/device.rs` gives what the copy holds, the long names that it leaves out, the stand-ins, the write-back, and why the client makes these choices.
  - The client finds the file at the recorded path as the FAT volume finds it (`DeviceSync::device_files_of`, `DeviceSync::device_files_of_checked`, `crates/ryn-device-sync/src/devices.rs`; `ryn_device::files::found_device_file`). The copy holds it under the names that the device stores (`ryn_device::files::stored_file`, through one `FileFinder` for the copy), so the placeholder walk adds no second file, and the server and the write-back name the file of the book. A client on Linux or on Windows compares names byte for byte, so an exact path does not find a name that macOS wrote in NFD. The server reads the copy in the same compare as the FAT volume: the check whether a path of a send is free reads the folder that the volume finds (`docs/devices/kobo.md`, "KEPUB conversion"), and a removal from a Kindle finds the other book of the base name and the files beside the book in any letter case (`docs/devices/kindle.md`, "Removing a book from the device").
  - The card of a Kobo is a second folder beside the copy of the device: its calibre files, its annotated book files, and its other book files as on the device. The client uploads the folder that holds both, and the device path of the calls is the copy of the device in it. The server finds the card beside the device by its calibre location code, as on a Mac (`ryn_kobo::detect_in`). It notes the files of both volumes (`Server::note_device_copy`), and the client asks for the changes of each (`DeviceChanges`) and writes the changes of the card to the card. A card without a note fails the write-back of the client. A device path at another place of the uploads is no copy: the server notes nothing, and its write-back fails.
  - The comment in `Client::send_to_device` gives the device paths that a send through another computer looks up.
- A Kindle works in the same way: the same module doc gives its copy, and `DeviceCopy::check_and_back_up_kindle` the check and the backup before the write-back.
- A device call of a paired Mac (`SendToDevice`, `PreviewDeviceSync`, `DeviceBooks`, `SyncCounts`, `RemoveFromDevice`, `DeviceChanges`) works only on a path in the upload folder of that Mac, with plain path parts only, also with its symbolic links resolved. `ApplyDeviceSync` works only on the latest preview of each direction of that Mac (the review of a sync shows both directions of one device); after an apply, the preview of the other direction is out of date. Through another Mac, each preview reads a new copy of the device: the core knows the copies as one device by its ID (`.readwyn/device-id`). A device that no sync met has no ID until its first apply, so its preview of the other direction is out of date, and the review says to open the sync again. Any other path gets `ErrorKind::Forbidden`, also a Kobo that is connected to the server.
- The client marks the Kobo as written to (`DeviceInfo::writing`) while it sends books, applies a sync, or removes a book, for every server, so the app warns before the user unplugs it.
- A Kindle that connects over MTP (`docs/devices/kindle.md`, "Kindles that connect over MTP") works in the same way through its mirror (the comment in `Client::on_device_copy`, `crates/ryn-client/src/client.rs`).

## When the server cannot be reached

- A call that fails with a network error marks the connection `Unreachable`. The library screen shows "Can’t reach <name>." with "Try again".
- The books that are not available offline show dimmed.
- These items give the rules of the connection: `ErrorKind::Network` (a network error, and the error of a web service), `Watched`, `STALL`, and `PROBE_TIMEOUT` (`crates/ryn-client/src/conn.rs`: the check of a connection that moves no byte for 4 s), `ryn_protocol::local::keep_alive` (a dead connection drops within about 11 s or 15 s), `Pool::call_raw` (a call that went out is not sent again), and `ryn_api::server::RETRY_SECONDS` (the window tries again every 30 s with `Backend::check_connection`; "Try again" tries at once).
- The module doc of `crates/ryn-client/src/offline.rs` and these items give the books available offline and the queue of the changes: `Offline::rows` (the last lists and their search), `Offline::keep_book` (a kept copy, and the copy for the reader), `Client::follow_reading` and `Offline::remember_server_position` (the last position of a copy), `Offline::remember_detail`, `Offline::detail_with_queue`, `append_lines`, `Offline::flush` (the order, the refused changes, and the file `sent`), `Client::change` and `Client::change_once` (a change waits behind the queue, with its mark), `Client::after_queue` and `Client::change_after_queue` (the calls that fail while the queue cannot go), `Offline::keep_sent`, `Offline::read_pending`, and `Offline::queue_bookmark` (a bookmark offline, and of a comic).
- A book that is open can go on without the server: its next page waits, or it opens from its copy. The comments in `Client::open_reader`, `Client::open_comic`, `Client::close_reader`, and `Client::reader_chapter` give the open and the close of a book, which first try to send the queue. `Offline::close_on_server`, `Offline::queue_close`, `Offline::open_reader`, and the comment in `Offline::flush` (`crates/ryn-client/src/offline.rs`) give the close of its reading that the client queues, and the reading that opens on the server again after the flush. `docs/reading/time.md` gives the time that a drop of the connection counts.
- A queued status, also of several books at once, shows at once in the book screen and in the list.
- A highlight made offline has a local ID. The queue keeps the highlight as this Mac made it, and the client stores it on the server with that ID (`Backend::restore_highlight`). A highlight that goes again after a stop or a lost answer is the same highlight. If the book on the server has a highlight with that ID, the server keeps that highlight as it is: a note or a colour that it got since (on the server, or on another Mac) stays (`put_back_highlight`, `crates/ryn-reading/src/highlights.rs`).
- A queued change of a highlight or a bookmark can name a book that a merge of Clean up removed after this Mac queued it. The server then applies the change to the kept book (`docs/library/health.md`, "Merge"). A queued save of a word goes to the kept book too. A word of a book or a library that was deleted since stays in My Words without a book (`save_term` of `crates/ryn-words/src/words.rs`, `docs/storage.md`, "My Words"). A queued page turn, progress, or status of a removed book is refused with `ErrorKind::NotFound` and leaves the queue: the kept book keeps its own reading place.
- Each queued change has a unique ID, its mark. The flush sends each change with its mark (`OfflineCalls::send_queued`, `Call::SendQueued`). `SendQueued` needs the level of the call of the change: Guest for the close of a reading, Read for every other change.
- The module doc of `crates/ryn-core/src/queued.rs` and `KEPT_MARKS` give the marks that the server keeps for each Mac: a change whose answer was lost goes again with the same mark and changes nothing.
- A queued page turn and a queued progress hold the time of the change on this Mac (`Queued::Position::at`, `Queued::Progress::at`). If the book on the server has a newer place or progress (another Mac or an e-reader read it since), the server keeps it: the page turn changes no place, no progress, and no status, and only its time read goes in (`set_reading_position_at` of `crates/ryn-reading/src/reading_time.rs`, `ryn_host::reading::has_newer_place`). Else the place and the progress take the time of the change, at most the time of the server. A change sent online has no time: the server dates it. A line of a newer version with a field that this version does not know still reads. The server dates a queued status when the queue is sent.
- Lists, details, and the edits of the metadata do not wait for the queue.

## The background server

- `readwyn --server` holds the libraries and serves the socket and TCP, with no window. On macOS, a launch agent runs it: `Readwyn.app` has the agent `com.readwyn.Readwyn.agent` at `Contents/Library/LaunchAgents/com.readwyn.Readwyn.agent.plist` (`macos/server-agent.plist`). The module doc of `crates/ryn-app/src/login_item.rs` gives the agents, their labels and the trap of Background Task Management, the registration, and the keys of the plist.
- `cannot_start` (`crates/ryn-app/src/agent.rs`) gives the exit of a background server that cannot start, and `crates/ryn-app/src/server_log.rs` gives its log, `server.log`.
- The module doc of `crates/ryn-app/src/agent.rs` gives the menu bar icon and its menu (`MenuBar.dc.html`), the notifications of the requests, and how the background server opens the app (`ServerStatus::show`, the waits of 0.5 s, 1.5 s, and 10 s).

### A Kindle that connects over MTP and the background server

An MTP device accepts one session at a time. `DeviceSync::use_usb_for_mtp` (`crates/ryn-device-sync/src/mtp.rs`) gives the process that opens the MTP e-readers (`crates/ryn-app/src/main.rs` calls it), the mirror of each device in `<app folder>/MTP devices/` (`crates/ryn-mtp`, `docs/storage.md`), and the process that refreshes and writes back the mirror.

### The background server on Linux

The autostart of the desktop runs `readwyn --server` at login (`crates/ryn-app/src/login_item.rs`). The icon is a StatusNotifierItem over D-Bus (`ksni`, pure Rust over zbus), and the notifications go to `org.freedesktop.Notifications` (pure Rust over zbus). The module doc of `crates/ryn-app/src/agent_linux.rs` gives the icon, the menu, the notifications, and the start of the app; `crates/ryn-app/src/waiters.rs` gives the waiter of each request.

### The background server on Windows

The startup task `ReadwynServer` of the package runs `readwyn.exe --server` at login (`crates/ryn-app/src/login_item.rs`, `docs/platforms/windows.md`, "The package"). The module docs of `crates/ryn-app/src/login_item.rs` and `crates/ryn-app/src/agent_windows.rs` give the task, the icon in the notification area (`WindowsTray.dc.html`), the toasts, and the start of the app. `limits::WAKE` (`crates/ryn-server/src/limits.rs`) gives why a connection reads with a timeout of 1 s on Windows.

## The headless server

`ryn-server` (crate `crates/ryn-headless`) is the server without the app, for a Linux machine without a display. The Readwyn apps connect to it as they connect to a Mac. The module doc of `crates/ryn-headless/src/main.rs` gives its routes and levels, why reader apps cannot use it yet, its commands, its first start, its secrets, its systemd unit, and its packages (`docs/platforms/linux.md`, "Packages").

## The App Sandbox

The Mac App Store build runs in the App Sandbox. `tools/make-app --sandbox` signs the app with `macos/Readwyn.entitlements`.

- The app reads a folder outside its container only after the user selects it in a Finder dialog.
- After the user selects a folder, the UI calls `Backend::remember_folder`. The core keeps a security-scoped bookmark of the folder in `access.json` in the app folder, with the access of the feature (`ryn_api::FolderUse`). Before the core reads a calibre library or a device, it opens each bookmark that holds the path. The background server runs the same app in the same container, so it opens the same bookmarks.
- The open of a bookmark never mounts a volume and shows no UI (`NSURLBookmarkResolutionWithoutMounting`, `NSURLBookmarkResolutionWithoutUI`): the bookmark of a Kobo that is not connected, or of a share of the network that is not mounted, does not open. If the system says that a bookmark that opened is stale (`bookmarkDataIsStale`), the core makes the bookmark again while it has the access, and saves the new bookmark in `access.json` in place of the stale one (`FolderAccess::open`). If that fails, the stale bookmark stays, and the next open tries again.
- The save and open panels of the app start in the folders of the user (for example `~/Documents` and `~/Pictures`), not in the folders of the container: `crates/ryn-ui/src/start_folder.rs` takes the home of the user from a `HOME` of the form `<home>/Library/Containers/<bundle id>/Data`.
- calibre import: "Import from calibre…" opens the Finder dialog. The Finder dialog opens at the default calibre library of the real home folder (`HOME` is the container in the sandbox). `import_calibre(None)` returns an error.
- A Kobo: `DeviceInfo::needs_access` is true until the user selects the device. The Sync screen then shows the access notice and "Select <name>…". The Finder dialog opens at the device with the button "Allow".
- Books to add go over the connection to the background server (`PutFile`), because only the app process can read the files that the user selected or dropped.
- A book file from the desktop: the system gives the app read access to a file of a document type when it opens the file with the app. The app therefore reads it without a selection in a Finder dialog (`docs/reading/reader.md`, "A book file from the desktop"). The core copies the file into the cache folder at once, and the reader and "Add" use the copy.
- If the system gave the file to the background server, only that process has the access. It stores a security-scoped bookmark of the file in `access.json` (`remember_folder`, read-only) and hands the file to the app. The app opens the bookmark, reads the file, and removes the bookmark (`FolderAccess::forget`).
- macOS ignores the arguments of `NSWorkspaceOpenConfiguration` for a sandboxed caller, so a new instance of the app gets no `--open URL` there. The background server sets `ServerStatus::show`, and the window reads it with its first status.
- The socket is in the container if `server.sock` in the app folder is too long, because the sandbox does not allow `/tmp`.
- A Kindle that connects over MTP: the entitlement `com.apple.security.device.usb` lets the app open the USB device (`macos/Readwyn.entitlements`). Only the process of the app opens the device (`Core::use_usb_for_mtp`, `crates/ryn-app/src/main.rs`). The background server reads the mirror of the device as a folder in the container ("A Kindle that connects over MTP and the background server" below).

## Checks on two Macs

A check that needs two Macs runs on two tart VMs, Mac A (`readwyn-vm`) and Mac B (`readwyn-vm-b`), each with 6 GB of memory. No check needs a physical Mac other than the host. A check with a Kobo uses a clone of `~/kobo/kobo.img` on Mac B, not the physical Kobo.

- `ryn-check` is the app without the window: the module doc of `crates/ryn-client/src/bin/ryn-check.rs` gives its commands, how it reaches the server of the guest, how to serve a test home from Mac A, the check of protocol version 3 on two Macs and of its traffic, and the switch Readwyn server in a guest. `tools/readwyn-vm check ARGS` runs it in the guest.
- `docs/platforms/vm-macos.md`, "`ryn-check` and the keychain of the app" and "VMs cannot reach each other", gives how `ryn-check` on Mac B reaches Mac A: the prompt for the key of the app, and `tools/readwyn-vm relay 7313`, whose address Mac B connects to.
- Mac B pairs in its own window: Settings › Other devices › Another device, the address, Connect, and then the six digits. Mac B can use a new test home (`run-app HOME=/Users/admin/<new folder>`), so that no connection of an earlier check is restored.
- After a `deploy` or an `app` of one Mac, the other Mac refuses the new key of its server (`docs/platforms/vm-macos.md`, "The key of the server after `deploy` or `app`").

## Known traps of the AWS-LC build

`aws-lc-sys` compiles the C code and the assembly of AWS-LC in the build, with the `cc` crate (no CMake). "Protocol version 3" tells what the protocol between Macs takes from it.

- **Two providers in one build:** `ryn-protocol` and `ryn-server` give `rustls` the feature `aws_lc_rs`. `ureq` (`ryn-http`) and `reqwest` (GPUI) give it `ring`. With both features, `rustls` cannot choose a provider for the process: `ClientConfig::builder()` and `ServerConfig::builder()` without a provider panic at run time. Build every config with `builder_with_provider` (`crates/ryn-protocol/src/tls.rs`). Never call `install_default`: `ureq` and `reqwest` take the process provider before their own fallback to `ring`, and the provider of the protocol has only the key exchange group of "Protocol version 3". `cargo tree -i rustls -e features` shows the features.
- **kache:** the first build of `aws-lc-sys` prints the warnings of `dsymutil` that `docs/fuzzing.md`, "kache and `cargo fuzz`", describes.
- **The fuzz build:** `tools/fuzz build ryn-server` builds `aws-lc-sys` with the flags of cargo-fuzz and links.
- **The Linux builds:** `tools/readwyn-linux build` (`cargo zigbuild` for glibc 2.35) compiles and links `aws-lc-sys` for aarch64 and x86_64 without extra setup. `tools/make-linux-packages` makes every package with it. Do not set `CARGO_TARGET_DIR` for `tools/make-linux-packages`: it copies the binary of the server tar file from `target/<triple>/release/` of the repository, and fails with "No such file or directory" for another target folder.
