use std::io::{self, Read, Write};
use std::path::PathBuf;

use ryn_api::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::keys::{PublicKey, Signature};
use crate::tls::Exporter;

pub const PROTOCOL: u32 = 9;

/// The largest header: the render tree of a chapter can take a few megabytes.
const MAX_HEADER: u32 = 256 << 20;
/// The largest body: a book file.
pub const MAX_BODY: u64 = 4 << 30;
/// The most JSON values in the header of one frame. The decode takes about 32 bytes for each value,
/// so 128 million zeros in [`MAX_HEADER`] would take 4 GiB.
pub const MAX_VALUES: usize = if cfg!(test) { 256 << 10 } else { 16 << 20 };
/// The most bytes of the pictures in one header: each byte is a JSON value. The rest of
/// [`MAX_VALUES`] is for the other values of the message.
pub const MAX_PICTURES: usize = MAX_VALUES - (64 << 10);
/// The longest ID of a Mac or of a server, in bytes. A real ID has 32.
pub const MAX_ID: usize = 128;

/// The ID goes into names of the Keychain, keys of `macs.json`, and paths.
/// No upper-case letters: on a volume that ignores letter case, `A` and `a` would name the same
/// folder.
pub fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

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

/// If `body` ends before `len` bytes, the frame is cut: the caller must close the connection.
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

/// The largest header of a handshake frame: a peer that has not signed in cannot make the server
/// keep more.
pub const MAX_HANDSHAKE_HEADER: u32 = 64 << 10;
/// The handshake sends no file.
pub const MAX_HANDSHAKE_BODY: u64 = 0;

pub fn read_frame<T: DeserializeOwned>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HEADER, MAX_BODY)
}

pub fn read_frame_with_body_limit<T: DeserializeOwned>(
    r: &mut impl Read,
    max_body: u64,
) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HEADER, max_body.min(MAX_BODY))
}

pub fn read_handshake_frame<T: DeserializeOwned>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    read_frame_within(r, MAX_HANDSHAKE_HEADER, MAX_HANDSHAKE_BODY)
}

/// The largest header of a call below the Admin level. Such calls have a few KiB; `WordsSaved` with
/// 200,000 terms has about 2.6 MiB.
/// An Admin keeps [`MAX_HEADER`]: a pasted cover goes in the header (`CoverSource::Pasted`).
pub const MAX_CALL_HEADER: u32 = if cfg!(test) { 128 << 10 } else { 4 << 20 };

/// The `body` bytes are still in the stream. After `TooLarge`, the `len` bytes of the header and
/// the length of the body are too.
#[derive(Debug, Clone, PartialEq)]
pub enum CallHead {
    Call { call: Box<Call>, body: u64 },
    TooLarge { level: Level, len: u32 },
    TooManyValues { body: u64 },
    Unknown { body: u64 },
}

/// Ask for `level` only when the length of the header arrives: a connection that waited for minutes
/// reads with the level of now.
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

const READ_PIECE: usize = 64 << 10;

/// Never reserve all of `len`: the peer announces it.
/// Not `read_to_end`: through the `BufReader` of a session, its time grew with the square of the
/// length (120 MB took 12 s).
fn read_up_to(r: &mut impl Read, len: u64, reserve: usize) -> io::Result<Vec<u8>> {
    let whole = usize::try_from(len).unwrap_or(usize::MAX);
    let mut out = Vec::with_capacity(reserve.min(whole));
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

fn read_body(r: &mut impl Read, max_body: u64) -> io::Result<Vec<u8>> {
    let body_len = read_body_len(r, max_body)?;
    let body = read_up_to(r, body_len, 0)?;
    if body.len() as u64 != body_len {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(body)
}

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

    pub fn proves(&self, exporter: &Exporter, tls_key: &[u8; 32]) -> bool {
        self.public_key.ed25519_bytes() == Some(*tls_key)
            && crate::keys::verify(
                &self.public_key,
                &crate::keys::server_message(exporter, &self.server_id),
                &self.signature,
            )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    pub mac_id: String,
    pub mac_name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub build: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacStatus {
    Paired,
    Unknown,
    Waiting,
    Denied,
    Removed,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Greeting {
    pub protocol: u32,
    pub server_id: String,
    pub server_name: String,
    pub status: MacStatus,
    pub local: bool,
    pub version: String,
    pub platform: String,
    pub headless: bool,
    #[serde(default)]
    pub build: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Opening {
    Prove { signature: Signature },
    PairWithCode { message: String },
    AskToPair { public_key: PublicKey },
    Local,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum PairStep {
    Confirm {
        confirmation: String,
    },
    Keys {
        public_key: PublicKey,
        proof: String,
        signature: Signature,
    },
    Value {
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Admission {
    Welcome { level: Level },
    Waiting,
    Refused { status: MacStatus, message: String },
    Cpace { message: String },
    Confirmed { confirmation: String, proof: String },
    Commitment { commitment: String },
    Reveal { value: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub level: Level,
    pub asked_for: Option<Level>,
    pub denied: Option<Level>,
    #[serde(default)]
    pub guest_sees: GuestSees,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reply {
    Ok(serde_json::Value),
    Err(ApiError),
}

/// The value stays JSON text: as a tree of `serde_json::Value`, the books of a Kindle of 100,000
/// books took more than 1 GiB.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RawReply {
    Ok(Box<serde_json::value::RawValue>),
    Err(ApiError),
}

impl RawReply {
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
        /// A path in a call is a path on the server: the Mac uploads a file first with
        /// [`Call::PutFile`].
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case", tag = "call")]
        #[allow(clippy::large_enum_variant)]
        pub enum Call {
            Ping,
            GetFile {
                path: PathBuf,
            },
            /// `modified` is in milliseconds since 1970: a device sync reads the time of a file.
            /// With `folder`, `name` is a folder without files, and the body is empty.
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
            SeriesPage {
                library: LibraryId,
                series: String,
            },
            Book {
                library: LibraryId,
                book: BookId,
            },
            Library3dBooks {
                library: LibraryId,
            },
            AddBooks {
                library: LibraryId,
                files: Vec<PathBuf>,
            },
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

            SendToDevice {
                library: LibraryId,
                books: Vec<BookId>,
                device: PathBuf,
                options: DeviceOptions,
                #[serde(default)]
                replace_other: bool,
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
            KnownDevices,
            ForgetDevice {
                key: String,
            },
            BookDevicePaths {
                library: LibraryId,
                book: BookId,
            },

            OpenReader {
                library: LibraryId,
                book: BookId,
                #[serde(default, skip_serializing_if = "std::ops::Not::not")]
                private: bool,
            },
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
            OpenComic {
                library: LibraryId,
                book: BookId,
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

            WordsSaved {
                terms: Vec<String>,
            },
            DeviceChanges {
                device: PathBuf,
            },

            ServerStatus,
            ConnectedMacs,
            AnswerRequest {
                id: String,
                at: ryn_api::Timestamp,
                allow: bool,
                level: Level,
            },
            Standing,
            AskForLevel {
                level: Level,
            },
            AnswerAccessRequest {
                id: String,
                allow: bool,
                level: Level,
                at: ryn_api::Timestamp,
            },
            StopServer,
            StopCommandHost {
                pid: u32,
            },
            ShowUrls {
                urls: Vec<String>,
            },
            ResetDamagedFile {
                file: ryn_api::DamagedFile,
            },

            ReaderApps,
            FoundCovers {
                job: JobId,
            },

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
                    | WordsSaved { .. }
                    | Standing
                    | Jobs
                    | AskForLevel { .. } => Level::Guest,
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
#[path = "wire_large_header_speed_tests.rs"]
mod large_header_speed_tests;

#[cfg(test)]
#[path = "wire_raw_reply_tests.rs"]
mod raw_reply_tests;
