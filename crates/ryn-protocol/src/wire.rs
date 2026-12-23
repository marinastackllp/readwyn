//! The protocol between the app and a server.
//!
//! A connection is a byte stream: TCP for another Mac, a Unix socket for the app of the
//! same user on the same Mac. Every TCP connection runs inside TLS 1.3 ([`crate::tls`]);
//! the Unix socket has no TLS. Each message is one frame:
//!
//! ```text
//! u32 (big endian)  length of the header
//! header            JSON
//! u64 (big endian)  length of the body
//! body              raw bytes: a file, or nothing
//! ```
//!
//! The body carries file content; most frames have an empty body. A header has at most
//! `MAX_HEADER` bytes and a body at most `MAX_BODY` bytes: a longer frame ends the
//! connection. The frame format is the same on the Unix socket and inside TLS.
//!
//! A TCP connection starts with TLS, and the server sends [`ServerProof`]. Then, on both
//! kinds of connection, the Mac sends [`Hello`], the server answers with [`Greeting`],
//! the Mac sends an [`Opening`], and the server answers with an [`Admission`]. A pairing
//! sends more frames ([`PairStep`] from the Mac, [`Admission`] from the server). After
//! an [`Admission::Welcome`], the Mac sends [`Call`]s and the server answers each with a
//! [`Reply`], in order. `docs/engine/server.md` ("Handshake") gives the order.

use std::io::{self, Read, Write};
use std::path::PathBuf;

use ryn_api::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::keys::{PublicKey, Signature};
use crate::tls::Exporter;

/// The version of the protocol. A server answers a Mac with another version with
/// [`Admission::Refused`] (`server-other-version`: "This Mac has another version of
/// Readwyn."). A client of version 2 sends a plain frame where the server waits for TLS,
/// and the server closes the connection.
///
/// Version 3 runs every TCP connection inside TLS 1.3, with hybrid keys (Ed25519 and
/// ML-DSA-65), the pinned key of the server, CPace for the pairing code, and the pairing
/// number of a request to pair (`docs/engine/server.md`, "Protocol version 3"). It replaces
/// version 2.
pub const PROTOCOL: u32 = 3;

/// The largest header: a chapter's render tree can take a few megabytes.
const MAX_HEADER: u32 = 256 << 20;
/// The largest body: a book file.
const MAX_BODY: u64 = 4 << 30;
/// The most JSON values that the header of one frame holds: each number, string, array,
/// object, and member counts. The decode keeps each value in a node of about 32 bytes
/// before it builds the type of the frame, so a header of short values takes about 16
/// times its length in memory: 128 million zeros in [`MAX_HEADER`] would take 4 GiB. A
/// header with more values is refused before the decode. The largest real frames stay far
/// under it: the spines of one `library_3d_spines` answer are about 9 million numbers,
/// and a pasted cover has one value for each byte (`docs/security.md`).
pub const MAX_VALUES: usize = 16 << 20;
/// The longest ID of a Mac or of a server, in bytes. A real ID is the device ID of a Mac:
/// 32 lower-case hexadecimal digits.
pub const MAX_ID: usize = 128;

/// True if `id` can be the ID of a Mac or of a server: 1 to [`MAX_ID`] lower-case ASCII
/// letters, digits, `-`, or `_`. The ID goes into names of the Keychain, keys of
/// `macs.json`, and paths, so an ID with `/`, `.`, a line break, or another character is
/// refused before it is used. An upper-case letter is refused too: on a volume that
/// ignores letter case, `A` and `a` would name the same folder (`docs/security.md`).
pub fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// True if the JSON text `json` holds at most `max` values, by a scan of its bytes that
/// allocates nothing: each `,`, `:`, `[`, and `{` outside a string counts, so the count is
/// about the number of values. A string escape (`\"`) does not end the string.
pub fn values_within(json: &[u8], max: usize) -> bool {
    let mut count = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for &b in json {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b',' | b':' | b'[' | b'{' => {
                count += 1;
                if count > max {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

fn too_many_values() -> io::Error {
    // Not UI text: an error of the protocol, for developers.
    io::Error::new(
        io::ErrorKind::InvalidData,
        "the message holds too many values",
    )
}

pub fn write_frame(w: &mut impl Write, header: &impl Serialize, body: &[u8]) -> io::Result<()> {
    let head = frame_head(header, body.len() as u64)?;
    w.write_all(&head)?;
    w.write_all(body)?;
    w.flush()
}

/// Writes one frame as [`write_frame`] does, with a body of `len` bytes that comes from
/// `body`: the bytes on the wire are the same. The body goes from `body` to `w` in small
/// pieces, so a file is never whole in memory. If `body` ends before `len` bytes, the
/// frame is cut, and the error is [`io::ErrorKind::UnexpectedEof`]: the caller must close
/// the connection. Bytes of `body` after `len` stay unread.
pub fn write_frame_from(
    w: &mut impl Write,
    header: &impl Serialize,
    len: u64,
    body: &mut impl Read,
) -> io::Result<()> {
    let head = frame_head(header, len)?;
    w.write_all(&head)?;
    let copied = io::copy(&mut body.take(len), w)?;
    if copied != len {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    w.flush()
}

/// The length of the header, the header, and the length of the body of a frame.
fn frame_head(header: &impl Serialize, body_len: u64) -> io::Result<Vec<u8>> {
    let json = serde_json::to_vec(header).map_err(io::Error::other)?;
    if json.len() as u64 > MAX_HEADER as u64 {
        // Not UI text: an error of the protocol, for developers.
        return Err(io::Error::other("the message is too large"));
    }
    let mut head = Vec::with_capacity(json.len() + 12);
    head.extend_from_slice(&(json.len() as u32).to_be_bytes());
    head.extend_from_slice(&json);
    head.extend_from_slice(&body_len.to_be_bytes());
    Ok(head)
}

/// The largest header of a frame of the handshake ([`Hello`], [`Opening`]): a peer that
/// has not signed in cannot make the server read or keep more.
pub const MAX_HANDSHAKE_HEADER: u32 = 64 << 10;
/// The largest body of a frame of the handshake. The handshake sends no file.
pub const MAX_HANDSHAKE_BODY: u64 = 0;

pub fn read_frame<T: DeserializeOwned>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HEADER, MAX_BODY)
}

/// Reads one frame, as [`read_frame`], whose body has at most `max_body` bytes (and never
/// more than [`MAX_BODY`]). A longer announced body is an error before a byte of the body
/// is read, so a client can refuse a large answer that it does not expect, for example a
/// huge image (`docs/security.md`).
pub fn read_frame_with_body_limit<T: DeserializeOwned>(
    r: &mut impl Read,
    max_body: u64,
) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HEADER, max_body.min(MAX_BODY))
}

pub fn read_handshake_frame<T: DeserializeOwned>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HANDSHAKE_HEADER, MAX_HANDSHAKE_BODY)
}

/// The largest header of a call of a paired Mac below the Admin level. These calls carry
/// IDs, a reading position, a note or a review, the terms of one lookup, or one chunk of
/// the matches of a find: a few KiB. The largest that a test sends, `WordsSaved` with
/// 200,000 terms (`crates/ryn-server/tests/protocol.rs`), has about 2.6 MiB. An Admin
/// and the app of this Mac keep [`MAX_HEADER`]: a pasted cover goes in the header
/// (`CoverSource::Pasted`). `docs/security.md` gives the limits of the protocol.
pub const MAX_CALL_HEADER: u32 = 4 << 20;

/// The start of one call that the server reads: the header, and the length of the body.
/// The body stays in the stream: the server writes the body of a [`Call::PutFile`]
/// straight into its file, and never keeps a whole body in memory.
#[derive(Debug, Clone, PartialEq)]
pub enum CallHead {
    /// A call, and the length of its body. Only a [`Call::PutFile`] has a body.
    Call { call: Box<Call>, body: u64 },
    /// A header over the limit of `level` ([`MAX_CALL_HEADER`] below Admin), but within
    /// [`MAX_HEADER`]. Only its length was read: its `len` bytes and the length of its
    /// body are still in the stream. The server answers it with `ErrorKind::Forbidden`, as
    /// a call over the level, before a byte of the header is read, and then reads the
    /// rest to nothing with [`skip_call`].
    TooLarge { level: Level, len: u32 },
    /// A header with more than [`MAX_VALUES`] JSON values. It was not decoded. The
    /// header was read, but its body (`body` bytes) is still in the stream.
    TooManyValues { body: u64 },
    /// A header of JSON that is no [`Call`] of this version: a call of a newer app, or a
    /// known call with a value of a newer app. A header that is no JSON is an error. The
    /// header was read, but its body
    /// (`body` bytes) is still in the stream. The server answers it with
    /// `ErrorMark::UnknownCall`, and the connection goes on (`docs/engine/server.md`,
    /// "Versions").
    Unknown { body: u64 },
}

/// Reads the start of one call of a session: the header, and the length of the body.
///
/// `level` gives the level of the Mac of the session (the app of this Mac is an Admin).
/// The server asks it when the length of the header arrives, not before the wait for
/// the call: a connection that waited for minutes reads with the level of now. The
/// header has at most [`MAX_HEADER`] bytes for an Admin and [`MAX_CALL_HEADER`] bytes
/// below; a longer header within [`MAX_HEADER`] is not read ([`CallHead::TooLarge`]).
/// A header with more than [`MAX_VALUES`] values is not decoded
/// ([`CallHead::TooManyValues`]). A header that is no call of this version is
/// [`CallHead::Unknown`]. The server decodes the header before the body: a body over
/// [`MAX_BODY`], and a body of any known call but [`Call::PutFile`], is an error before a
/// byte of the body is read, so a Mac cannot make the server wait for a body that no
/// call uses. The body of an unknown call goes to nothing, as the body of a `PutFile`
/// that the level does not allow: a newer call can have a body.
pub fn read_call_head(r: &mut impl Read, level: impl FnOnce() -> Level) -> io::Result<CallHead> {
    let len = read_header_len(r)?;
    let level = level();
    let max_header = if level >= Level::Admin {
        MAX_HEADER
    } else {
        MAX_CALL_HEADER
    };
    if len > max_header {
        return Ok(CallHead::TooLarge { level, len });
    }
    let json = read_header_bytes(r, len)?;
    if !values_within(&json, MAX_VALUES) {
        drop(json);
        let body = read_body_len(r, MAX_BODY)?;
        return Ok(CallHead::TooManyValues { body });
    }
    let call = serde_json::from_slice::<Call>(&json);
    // A header that is no JSON ends the connection: no app of any version sends it.
    if let Err(error) = &call
        && serde_json::from_slice::<serde::de::IgnoredAny>(&json).is_err()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            error.to_string(),
        ));
    }
    drop(json);
    let body = read_body_len(r, MAX_BODY)?;
    // The frame was whole: the next call starts after its body.
    let Ok(call) = call else {
        return Ok(CallHead::Unknown { body });
    };
    if body != 0 && !matches!(call, Call::PutFile { .. }) {
        return Err(a_body_without_a_call());
    }
    Ok(CallHead::Call {
        call: Box::new(call),
        body,
    })
}

/// Reads the rest of a call that [`read_call_head`] gave as [`CallHead::TooLarge`] to
/// nothing: its header of `len` bytes and the length of its body, which must be 0. The
/// server calls it after its answer, so the Mac reads the answer also if the rest never
/// comes. An end of the stream before the rest is an error.
pub fn skip_call(r: &mut impl Read, len: u32) -> io::Result<()> {
    let skipped = io::copy(&mut (&mut *r).take(u64::from(len)), &mut io::sink())?;
    if skipped != u64::from(len) {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    if read_body_len(r, MAX_BODY)? != 0 {
        return Err(a_body_without_a_call());
    }
    Ok(())
}

fn a_body_without_a_call() -> io::Error {
    // Not UI text: an error of the protocol, for developers.
    io::Error::new(io::ErrorKind::InvalidData, "this call takes no body")
}

fn read_header(r: &mut impl Read, max_header: u32) -> io::Result<Vec<u8>> {
    let len = read_header_len(r)?;
    if len > max_header {
        return Err(too_large());
    }
    read_header_bytes(r, len)
}

fn read_header_len(r: &mut impl Read) -> io::Result<u32> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len);
    if len > MAX_HEADER {
        return Err(too_large());
    }
    Ok(len)
}

fn too_large() -> io::Error {
    // Not UI text: an error of the protocol, for developers.
    io::Error::new(io::ErrorKind::InvalidData, "the message is too large")
}

/// The pieces in which [`read_up_to`] reads.
const READ_PIECE: usize = 64 << 10;

/// Reads at most `len` bytes of `r`, until its end, into a new buffer that reserves at most
/// `reserve` bytes in advance and grows with the bytes that come. It reads in pieces of
/// [`READ_PIECE`] bytes into a buffer of its own: `read_to_end` through the `BufReader` of
/// a session of the server took a time that grew with the square of the length (a header
/// of 120 MB took 12 s).
fn read_up_to(r: &mut impl Read, len: u64, reserve: usize) -> io::Result<Vec<u8>> {
    let whole = usize::try_from(len).unwrap_or(usize::MAX);
    let mut out = Vec::with_capacity(reserve.min(whole));
    // A small frame gets a piece of its own size.
    let mut piece = vec![0u8; READ_PIECE.min(whole)];
    let mut left = len;
    while left > 0 {
        let want = usize::try_from(left).map_or(piece.len(), |left| left.min(piece.len()));
        let n = match r.read(&mut piece[..want]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        out.extend_from_slice(&piece[..n]);
        left -= n as u64;
    }
    Ok(out)
}

/// Reads the `len` bytes of a header. The buffer reserves at most 1 MiB in advance and
/// grows with the bytes that come.
fn read_header_bytes(r: &mut impl Read, len: u32) -> io::Result<Vec<u8>> {
    let json = read_up_to(r, u64::from(len), 1 << 20)?;
    if json.len() != len as usize {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(json)
}

fn read_body_len(r: &mut impl Read, max_body: u64) -> io::Result<u64> {
    let mut body_len = [0u8; 8];
    r.read_exact(&mut body_len)?;
    let body_len = u64::from_be_bytes(body_len);
    if body_len > max_body {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            // Not UI text: an error of the protocol, for developers.
            "the file is too large",
        ));
    }
    Ok(body_len)
}

/// Reads the length and the bytes of the body of a frame, at most `max_body` bytes. The
/// buffer reserves nothing in advance and grows with the bytes that come.
fn read_body(r: &mut impl Read, max_body: u64) -> io::Result<Vec<u8>> {
    let body_len = read_body_len(r, max_body)?;
    let body = read_up_to(r, body_len, 0)?;
    if body.len() as u64 != body_len {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(body)
}

/// Reads one frame whose header has at most `max_header` bytes and whose body has at
/// most `max_body` bytes. The buffers grow with the bytes that come, not with the
/// announced lengths.
fn read_frame_within<T: DeserializeOwned>(
    r: &mut impl Read,
    max_header: u32,
    max_body: u64,
) -> io::Result<(T, Vec<u8>)> {
    let json = read_header(r, max_header)?;
    let body = read_body(r, max_body)?;
    if !values_within(&json, MAX_VALUES) {
        return Err(too_many_values());
    }
    let header =
        serde_json::from_slice(&json).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok((header, body))
}

/// The first frame of a TCP connection, from the server, right after TLS: the server ID,
/// the public key of the server, and the signatures of
/// [`crate::keys::server_message`] by both parts of that key. The Ed25519 part is the
/// raw public key of the TLS handshake. Before it pairs, the Mac checks the signatures
/// with the key of the TLS handshake and of this frame; after it paired, with the pinned
/// key. The Mac sends no frame before a correct proof (`docs/engine/server.md`, "Handshake").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerProof {
    pub server_id: String,
    pub public_key: PublicKey,
    pub signature: Signature,
}

impl ServerProof {
    pub fn new(key: &crate::keys::HybridKey, exporter: &Exporter, server_id: &str) -> ServerProof {
        ServerProof {
            server_id: server_id.to_owned(),
            public_key: key.public(),
            signature: key.sign(&crate::keys::server_message(exporter, server_id)),
        }
    }

    /// True if the key of the proof is the key `tls_key` of the TLS handshake and both
    /// signatures are correct for the channel of `exporter`.
    pub fn proves(&self, exporter: &Exporter, tls_key: &[u8; 32]) -> bool {
        self.public_key.ed25519_bytes() == Some(*tls_key)
            && crate::keys::verify(
                &self.public_key,
                &crate::keys::server_message(exporter, &self.server_id),
                &self.signature,
            )
    }
}

/// The first message of a Mac.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    pub mac_id: String,
    /// The name of the Mac, for the list of connected Macs.
    pub mac_name: String,
    /// The version of the app, for example `0.1.0`. Empty from an app before the field.
    #[serde(default)]
    pub version: String,
    /// The build of the app (`ryn_core::updates::build`). Empty from an app before the
    /// field.
    #[serde(default)]
    pub build: String,
}

/// What the server knows about the Mac of a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacStatus {
    /// The Mac paired. It proves its key with [`Opening::Prove`].
    Paired,
    /// The server does not know the Mac. It must pair.
    Unknown,
    /// The Mac asked to pair; the owner has not answered.
    Waiting,
    /// The owner denied the request of the Mac.
    Denied,
    /// The owner removed the Mac. It must pair again.
    Removed,
    /// A status of a newer server that this version does not know. The app says that it
    /// cannot read the answer, and to update Readwyn on both devices.
    #[serde(other)]
    Other,
}

/// The answer of the server to [`Hello`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Greeting {
    pub protocol: u32,
    /// The ID of the server: the device ID of its Mac.
    pub server_id: String,
    pub server_name: String,
    pub status: MacStatus,
    /// Set if the connection needs no proof: the app of the same macOS user on the same
    /// Mac, through the Unix socket. That app is always an Admin.
    pub local: bool,
    /// The version of the server, for example `0.1.0`: the app says when a new package
    /// of a Linux server is out (`docs/platforms/linux.md`, "Updates").
    pub version: String,
    /// The system of the server: `macos`, `linux`, or `windows` (`std::env::consts::OS`).
    pub platform: String,
    /// Set if the server runs without the app: `ryn-server` on a machine without a display
    /// (the module doc of `crates/ryn-headless/src/main.rs`). Its owner makes a pairing code
    /// with `ryn-server code`, not in Settings.
    pub headless: bool,
    /// The build of the server (`ryn_core::updates::build`): the app of this Mac starts a
    /// background server of another build again (`docs/engine/server.md`, "Versions"). Empty
    /// from a server before the field, and for another user of the computer.
    #[serde(default)]
    pub build: String,
}

/// The second message of a Mac.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Opening {
    /// A paired Mac signs [`crate::keys::login_message`] with both parts of its key.
    Prove { signature: Signature },
    /// The Mac pairs with a code that the server shows: the CPace message of the Mac
    /// (Ya, hexadecimal; `ryn_server::pairing`).
    PairWithCode { message: String },
    /// The Mac asks the owner to allow it, with its public key. It connects again later
    /// to learn the answer.
    AskToPair { public_key: PublicKey },
    /// The local app through the Unix socket: no proof.
    Local,
}

/// The frames of a Mac after [`Opening::PairWithCode`] and [`Opening::AskToPair`]
/// (`docs/engine/server.md`, "Pairing").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum PairStep {
    /// The key confirmation of CPace of the Mac (hexadecimal).
    Confirm { confirmation: String },
    /// After a correct CPace run: the public key of the Mac, a MAC of it under the key of
    /// CPace, and the signatures of [`crate::keys::login_message`] by the key.
    Keys {
        public_key: PublicKey,
        proof: String,
        signature: Signature,
    },
    /// The random value of the Mac for the pairing number (32 bytes, hexadecimal).
    Value { value: String },
}

/// The answer of the server to an [`Opening`], and to a [`PairStep`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Admission {
    /// The connection is open for calls, with the level of the Mac.
    Welcome { level: Level },
    /// The request to pair waits for the owner. The server closes the connection.
    Waiting,
    /// The server closes the connection.
    Refused { status: MacStatus, message: String },
    /// The CPace message of the server (Yb, hexadecimal).
    Cpace { message: String },
    /// The key confirmation of CPace of the server, and a MAC of the public key of the
    /// server under the key of CPace (both hexadecimal).
    Confirmed { confirmation: String, proof: String },
    /// The commitment of the server to its random value for the pairing number
    /// (SHA-512, hexadecimal).
    Commitment { commitment: String },
    /// The random value of the server for the pairing number (32 bytes, hexadecimal).
    Reveal { value: String },
}

/// What the server says about the Mac of a connection, for [`Call::Standing`]: its level
/// now, and its access request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub level: Level,
    /// The level of the access request that waits, if any.
    pub asked_for: Option<Level>,
    /// The level of the last access request that the owner denied, until the Mac asks
    /// again or gets another level.
    pub denied: Option<Level>,
}

/// The answer to a [`Call`]. The value is the JSON of the result; a file comes in the
/// body of the frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reply {
    Ok(serde_json::Value),
    Err(ApiError),
}

/// A [`Reply`] whose value stays the text of its JSON: the same bytes on the wire. The server
/// answers and the client reads a result with it, so a large result never becomes a tree
/// of `serde_json::Value`, which takes many times the memory of its JSON: the books of a
/// Kindle of 100,000 books took more than 1 GiB (`docs/security.md`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RawReply {
    Ok(Box<serde_json::value::RawValue>),
    Err(ApiError),
}

impl RawReply {
    /// The [`Reply`] of this answer: its value as a tree. A value whose JSON does not parse
    /// is an error.
    pub fn into_reply(self) -> Reply {
        match self {
            RawReply::Ok(value) => match serde_json::from_str(value.get()) {
                Ok(value) => Reply::Ok(value),
                // Not UI text: an error of the protocol, for developers.
                Err(error) => Reply::Err(ApiError::other(format!("a bad answer: {error}"))),
            },
            RawReply::Err(error) => Reply::Err(error),
        }
    }
}

/// Defines [`Call`] and [`Call::level`] from the list of `ryn_api::backend_calls!`: the
/// plain calls come from the list, and the other calls stand here beside them.
#[rustfmt::skip]
macro_rules! define_call {
    ($(
        $area:ident {
            $(#[$area_doc:meta])*
            plain {$(
                $(#[$doc:meta])*
                $level:ident $path:ident $variant:ident
                fn $method:ident(
                    &$self_:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
                ) -> $answer:ty $(= $fake:expr)?;
            )*}
            special $special:tt
        }
    )*) => {
        /// One call of the business logic, or of the server. Each [`ryn_api::Backend`] method
        /// that a server answers has a call, with owned arguments. A path in a call is a path on
        /// the server: the Mac uploads a file first with [`Call::PutFile`].
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case", tag = "call")]
        #[allow(clippy::large_enum_variant)]
        pub enum Call {
            /// Keeps the connection alive. The answer is `null`.
            Ping,
            /// The bytes of a file on the server, in the body. Only files of the libraries, the
            /// caches, and the uploads.
            GetFile {
                path: PathBuf,
            },
            /// Stores the body in the server's upload folder. The answer is its path there.
            /// `name` may be a relative path; the files with the same `dir` go in one folder, so
            /// a folder (a calibre library) uploads file by file.
            ///
            /// `modified` is the modification time of the file on the Mac, in milliseconds
            /// since 1970: the server gives it to the stored file, because a device sync reads
            /// the time of a file (a Kindle's reading time). With `folder`, `name` is a folder
            /// without files that the server makes, and the body is empty: an empty folder of
            /// a device copy (`documents/` of a Kindle) reaches the server too. An older
            /// server ignores both fields.
            PutFile {
                name: String,
                #[serde(default)]
                dir: Option<String>,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                modified: Option<i64>,
                #[serde(default, skip_serializing_if = "std::ops::Not::not")]
                folder: bool,
            },

            Libraries,
            DefaultCalibreLibrary,
            ImportCalibre {
                source: Option<PathBuf>,
            },
            ScanCalibre {
                source: Option<PathBuf>,
            },
            StartImport {
                source: Option<PathBuf>,
                into: ImportInto,
                /// The calibre IDs of the books that the import leaves out.
                skip: Vec<BookId>,
            },

            Jobs,
            StopJob {
                job: JobId,
            },

            ListBooks {
                library: LibraryId,
                query: BookQuery,
            },
            PreviewSmartShelf {
                library: LibraryId,
                rules: SmartRules,
            },
            /// The page of a series. At the Guest level, the server leaves out the reading
            /// values.
            SeriesPage {
                library: LibraryId,
                series: String,
            },
            Book {
                library: LibraryId,
                book: BookId,
            },
            /// Every book of a library for the 3D library. At the Guest level, the server leaves
            /// out the reading values.
            Library3dBooks {
                library: LibraryId,
            },
            AddBooks {
                library: LibraryId,
                files: Vec<PathBuf>,
            },
            /// What a run of `AddBooks` or `AddReviewed` in the library does now, or `null` if
            /// no run goes on.
            AddProgress {
                library: LibraryId,
            },
            BookFile {
                library: LibraryId,
                book: BookId,
            },

            SetStatus {
                library: LibraryId,
                book: BookId,
                status: Option<ReadingStatus>,
            },
            RecordProgress {
                library: LibraryId,
                book: BookId,
                percent: f32,
            },

            EditDetails {
                library: LibraryId,
                book: BookId,
                edit: BookEdit,
            },
            CoverImage {
                library: LibraryId,
                book: BookId,
                source: CoverSource,
            },
            /// A new spine image for Edit details. A `SpineSource::File` is a file that the Mac
            /// sent with `PutFile`.
            SpineImage {
                library: LibraryId,
                book: BookId,
                source: SpineSource,
            },

            SetBooksStatus {
                library: LibraryId,
                books: Vec<BookId>,
                status: Option<ReadingStatus>,
            },

            // Devices: the server works on a copy of the device that the Mac uploads.
            SendToDevice {
                library: LibraryId,
                books: Vec<BookId>,
                device: PathBuf,
                options: DeviceOptions,
            },
            PreviewDeviceSync {
                library: LibraryId,
                device: PathBuf,
                direction: SyncDirection,
                options: DeviceOptions,
            },
            ApplyDeviceSync {
                library: LibraryId,
                preview: u64,
                choices: SyncChoices,
            },
            DeviceBooks {
                library: LibraryId,
                device: PathBuf,
            },
            /// The change counts of both directions, with the options of the Mac that the
            /// device is connected to.
            SyncCounts {
                library: LibraryId,
                device: PathBuf,
                options: DeviceOptions,
            },
            RemoveFromDevice {
                library: LibraryId,
                book: BookId,
                device: PathBuf,
            },
            /// The devices of every library, without the mark of a connected device: the Mac
            /// that the device is connected to marks it.
            KnownDevices,
            ForgetDevice {
                key: String,
            },
            /// The recorded device paths of a book: the device key, the path, and the device
            /// name. The Mac that the device is connected to finds the files.
            BookDevicePaths {
                library: LibraryId,
                book: BookId,
            },

            OpenReader {
                library: LibraryId,
                book: BookId,
                /// The user reads privately. A Guest device always does.
                #[serde(default, skip_serializing_if = "std::ops::Not::not")]
                private: bool,
            },
            /// The book of `OpenReader` without a reading session.
            ReaderBook {
                library: LibraryId,
                book: BookId,
            },
            ReaderChapter {
                library: LibraryId,
                book: BookId,
                index: u32,
            },
            CloseReader {
                library: LibraryId,
                book: BookId,
            },
            // Comics (`docs/reading/comics.md`).
            OpenComic {
                library: LibraryId,
                book: BookId,
                /// As for `OpenReader`.
                #[serde(default, skip_serializing_if = "std::ops::Not::not")]
                private: bool,
            },
            ComicPage {
                library: LibraryId,
                book: BookId,
                index: u32,
            },
            SetReadingPosition {
                library: LibraryId,
                book: BookId,
                position: ReadingPosition,
            },
            ReadingTimeLeft {
                library: LibraryId,
                book: BookId,
                position: ReadingPosition,
            },

            // Reading stats and year in review: reading data, at the Read level.
            ReadingStats {
                query: ryn_api::StatsQuery,
            },
            YearReview {
                query: ryn_api::StatsQuery,
                year: i32,
            },

            CreateHighlight {
                library: LibraryId,
                book: BookId,
                highlight: NewHighlight,
            },
            UpdateHighlight {
                library: LibraryId,
                book: BookId,
                id: String,
                change: HighlightChange,
            },
            DeleteHighlight {
                library: LibraryId,
                book: BookId,
                id: String,
            },
            RestoreHighlight {
                library: LibraryId,
                book: BookId,
                annotation: ryn_api::Annotation,
            },

            AddBookmark {
                library: LibraryId,
                book: BookId,
                position: ReadingPosition,
            },
            RemoveBookmark {
                library: LibraryId,
                book: BookId,
                id: String,
            },

            SaveWord {
                term: String,
                library: LibraryId,
                book: BookId,
            },
            MyWords {
                book: Option<WordBook>,
            },

            /// One change of the offline queue of the Mac, with the unique ID of its line. The
            /// server applies each `mark` once (`docs/engine/server.md`, "When the server cannot be
            /// reached"). It needs the level of the call of the change.
            SendQueued {
                mark: String,
                change: Queued,
            },

            SearchBook {
                library: LibraryId,
                book: BookId,
                query: String,
            },
            MatchContexts {
                library: LibraryId,
                book: BookId,
                matches: Vec<BookMatch>,
            },

            /// The BCP 47 tag that the speech of a book asks for. The Mac speaks it with its own
            /// voices.
            SpeechTag {
                book: WordBook,
            },
            /// For each term, true if My Words has it in any case.
            WordsSaved {
                terms: Vec<String>,
            },
            /// The files that the server changed in its copy of a device, relative to the copy.
            DeviceChanges {
                device: PathBuf,
            },

            ServerStatus,
            ConnectedMacs,
            /// Allows or denies the request to pair of Mac `id` that the owner saw: the request
            /// whose `at` is `at`.
            AnswerRequest {
                id: String,
                at: ryn_api::Timestamp,
                allow: bool,
                level: Level,
            },
            /// The level of the Mac of the connection now, and the state of its access request.
            /// The answer is a [`Standing`].
            Standing,
            /// The Mac of the connection asks for a higher level: an access request.
            AskForLevel {
                level: Level,
            },
            /// Allows or denies the access request of Mac `id` that the owner saw: the request
            /// for `level` whose `at` is `at`.
            AnswerAccessRequest {
                id: String,
                allow: bool,
                level: Level,
                at: ryn_api::Timestamp,
            },
            /// The local app takes the server's libraries back: the background server stops.
            /// Only the local app can send it.
            StopServer,
            /// `readwyn-cli` asks the command host with process `pid` to give up the
            /// libraries (`docs/engine/cli.md`, "The command host"). Every other server
            /// refuses it: a command host that stopped before the call came cannot make the
            /// call turn off Readwyn server in the background server that took its place.
            /// Only the local app can send it.
            StopCommandHost {
                pid: u32,
            },
            /// A second start of the app hands its files and links to the app that runs. The
            /// paths name files of this Mac, so only the local app can send it.
            ShowUrls {
                urls: Vec<String>,
            },
            /// "Reset…" of a file of this computer that does not parse
            /// (`ryn_api::calls::ServerCalls::reset_damaged_file`). Only the local app can send
            /// it: a reset is for this computer only.
            ResetDamagedFile {
                file: ryn_api::DamagedFile,
            },

            // The OPDS catalogue of the server (`docs/engine/server.md`, "Reader apps").
            ReaderApps,
            FoundCovers {
                job: JobId,
            },

            // Library health (`docs/library/health.md`). Seeing needs Read; a change needs Admin.
            LibraryHealth {
                library: LibraryId,
            },
            HealthFindings {
                library: LibraryId,
                check: ryn_api::health::Check,
            },
            AddReviewed {
                library: LibraryId,
                choices: Vec<ryn_api::health::AddChoice>,
            },
            FoundDetails {
                job: JobId,
            },

            $($(
                $variant $({ $($arg: ryn_api::call_arg!(field $mode $($ty)?)),+ })?,
            )*)*
        }

        impl Call {
            /// The lowest level that may make this call.
            pub fn level(&self) -> Level {
                use Call::*;
                match self {
                    Ping
                    | GetFile { .. }
                    | Libraries
                    | ListBooks { .. }
                    | SeriesPage { .. }
                    | Book { .. }
                    | Library3dBooks { .. }
                    | BookFile { .. }
                    | KnownDevices
                    | BookDevicePaths { .. }
                    | OpenReader { .. }
                    | ReaderBook { .. }
                    | ReaderChapter { .. }
                    | CloseReader { .. }
                    | OpenComic { .. }
                    | ComicPage { .. }
                    | MyWords { .. }
                    | ReadingTimeLeft { .. }
                    | SearchBook { .. }
                    | MatchContexts { .. }
                    | SpeechTag { .. }
                    | WordsSaved { .. }
                    | Standing
                    | Jobs
                    | AskForLevel { .. } => Level::Guest,
                    // The close of a reading is `CloseReader`; every other change of the
                    // queue changes the reading data.
                    SendQueued { change: Queued::Close { .. }, .. } => Level::Guest,
                    SendQueued { .. } => Level::Reading,
                    PutFile { .. }
                    | SetStatus { .. }
                    | SetBooksStatus { .. }
                    | RecordProgress { .. }
                    | SetReadingPosition { .. }
                    | CreateHighlight { .. }
                    | UpdateHighlight { .. }
                    | DeleteHighlight { .. }
                    | RestoreHighlight { .. }
                    | AddBookmark { .. }
                    | RemoveBookmark { .. }
                    | SaveWord { .. }
                    | SendToDevice { .. }
                    | PreviewDeviceSync { .. }
                    | ApplyDeviceSync { .. }
                    | DeviceBooks { .. }
                    | SyncCounts { .. }
                    | RemoveFromDevice { .. }
                    | DeviceChanges { .. }
                    | ReadingStats { .. }
                    | YearReview { .. }
                    | LibraryHealth { .. }
                    | HealthFindings { .. }
                    | PreviewSmartShelf { .. } => Level::Reading,
                    DefaultCalibreLibrary
                    | ImportCalibre { .. }
                    | ScanCalibre { .. }
                    | StartImport { .. }
                    | StopJob { .. }
                    | AddBooks { .. }
                    | AddProgress { .. }
                    | EditDetails { .. }
                    | CoverImage { .. }
                    | SpineImage { .. }
                    | ForgetDevice { .. }
                    | ServerStatus
                    | ConnectedMacs
                    | AnswerRequest { .. }
                    | AnswerAccessRequest { .. }
                    | StopServer
                    | StopCommandHost { .. }
                    | ShowUrls { .. }
                    | ResetDamagedFile { .. }
                    | ReaderApps
                    | FoundCovers { .. }
                    | AddReviewed { .. }
                    | FoundDetails { .. } => Level::Admin,
                    $($(Call::$variant { .. } => Level::$level,)*)*
                }
            }
        }
    };
}

ryn_api::backend_calls!(define_call);

impl Call {
    /// True if only the app of the same user on the same Mac may make this call.
    pub fn local_only(&self) -> bool {
        matches!(
            self,
            Call::StopServer
                | Call::StopCommandHost { .. }
                | Call::ShowUrls { .. }
                | Call::ResetDamagedFile { .. }
        )
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "wire_streamed_body_tests.rs"]
mod wire_streamed_body_tests;

#[cfg(test)]
#[path = "wire_hostile_frames_tests.rs"]
mod wire_hostile_frames_tests;

#[cfg(test)]
#[path = "wire_raw_reply_tests.rs"]
mod raw_reply_tests;
