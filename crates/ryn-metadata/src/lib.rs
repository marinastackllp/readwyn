//! Metadata sources: Open Library and Google Books.
//!
//! A source fetches the description, page count, genres, and cover URLs of a book. Genres
//! go in a genre field. This crate has no tags field, because the app does not add tags
//! automatically.
//!
//! No source reads the web pages of Goodreads: its Terms of Use forbid data mining, robots,
//! and the collection of book listings and descriptions. The link "Open in Goodreads" of
//! the Details tab only opens the page in the browser (`ryn_api::facts::identifier_link`).
//!
//! A fetch ([`fetch_each`]) takes the tallest cover of the sources and scales it down to
//! the cap [`MAX_COVER_SIDE`] ([`cap_cover`]). It gives each failure as a [`SourceError`]:
//! the caller gives its words.
//!
//! Every network call goes through [`ryn_http::HttpClient`] and names the app in the
//! `User-Agent` header ([`user_agent`]). Tests use [`ryn_http::FakeHttp`].

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ryn_formats::image_end::{ImageEnd, MAX_JPEG_SCANS, image_end};
use ryn_http::{HttpClient, HttpError, Request, Response};

pub use ryn_http::NetFault;

mod google;
mod json;
mod open_library;

pub use google::GoogleBooksSource;
pub use open_library::OpenLibrarySource;

/// The `User-Agent` header of every request: `Readwyn/<version> (https://readwyn.com)`.
/// Open Library asks each app to name itself and a contact.
pub fn user_agent() -> String {
    format!(
        "Readwyn/{} (https://readwyn.com)",
        env!("CARGO_PKG_VERSION")
    )
}

/// What to look up. The keys of `identifiers` are source ids such as `"openlibrary"` and
/// `"google"`, and `"isbn"`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupQuery {
    pub title: String,
    pub authors: Vec<String>,
    pub identifiers: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchedMetadata {
    /// The id of the source, for example `"openlibrary"`.
    pub source: String,
    /// The identifiers that the source found, for example the Open Library edition ID and
    /// the ISBN.
    pub identifiers: BTreeMap<String, String>,
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    /// The URLs of the cover of the book, the largest first. Each URL is the fallback of
    /// the URL before it: the fetch downloads the first URL that gives an image.
    pub cover_urls: Vec<String>,
    /// The error of a request for more cover URLs that failed: the source then gives
    /// only the covers that it had without it. [`fetch_all`] reports it as a cover error
    /// of the source, so that a caller can tell a whole answer from a partial one.
    pub cover_error: Option<MetadataError>,
}

impl FetchedMetadata {
    /// The answer under the clean text rule (`ryn_parse::clean`, `docs/security.md`,
    /// "Clean text"): the genres and the values of the identifiers. A value of only such
    /// characters goes. The description is text of the book, and keeps its lines.
    ///
    /// A genre also goes if it has no letter and no digit (for example a lone combining
    /// mark, which looks empty), or if it is longer than [`MAX_GENRE_CHARS`]. Of two genres
    /// that differ only in case, the first stays.
    pub fn cleaned(self) -> FetchedMetadata {
        use ryn_parse::clean::clean_value;
        let mut seen = std::collections::HashSet::new();
        FetchedMetadata {
            identifiers: self
                .identifiers
                .into_iter()
                .filter_map(|(scheme, value)| Some((scheme, clean_value(&value)?)))
                .collect(),
            genres: self
                .genres
                .iter()
                .map(String::as_str)
                .filter_map(clean_value)
                .filter(|genre| {
                    genre.chars().any(char::is_alphanumeric)
                        && genre.chars().count() <= MAX_GENRE_CHARS
                        && seen.insert(genre.to_lowercase())
                })
                .collect(),
            ..self
        }
    }
}

/// Plain text as the HTML of a description: each `<`, `>`, and `&` is escaped, so no part
/// of the text becomes markup. A blank line starts a paragraph, and a line break stays one.
/// `None` for a text without words.
///
/// The HTML has at most `ryn_parse::markup::MAX_DESCRIPTION_BYTES` (1 MiB): a longer text
/// is cut first (`ryn_parse::cut::cut_text`), and HTML that its escapes make longer is cut
/// too (`ryn_parse::markup::cut_markup`). Each cut ends in "…" (`docs/security.md`).
pub fn text_html(text: &str) -> Option<String> {
    use ryn_parse::markup::{MAX_DESCRIPTION_BYTES, cut_markup};
    let text = ryn_parse::cut::cut_text(text, MAX_DESCRIPTION_BYTES);
    let mut html = String::with_capacity(text.len() + text.len() / 8);
    let mut open = false;
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            if open {
                html.push_str("</p>");
                open = false;
            }
            continue;
        }
        html.push_str(if open { "<br />" } else { "<p>" });
        open = true;
        ryn_parse::escape::write_text(line, &mut html);
    }
    if open {
        html.push_str("</p>");
    }
    (!html.is_empty()).then(|| cut_markup(&html, MAX_DESCRIPTION_BYTES))
}

/// The longest genre of an answer that a source keeps, in characters. A longer one is left
/// out: a genre is a short label (`docs/security.md`). The longest category of Google Books
/// that the code records, "Juvenile Fiction / Science & Technology", has 38 characters.
pub const MAX_GENRE_CHARS: usize = 100;

/// The most genres that a source gives. The subjects of a work of Open Library run to
/// hundreds, and a hostile answer of Google Books can have any number of categories.
pub(crate) const MAX_GENRES: usize = 5;

/// An ISBN of an answer ([`ryn_formats::checked_isbn`]). The check runs on the value as the
/// source sends it.
pub(crate) use ryn_formats::checked_isbn;

/// The ID of a book of a reading service (Goodreads) in an answer: 1 to 20 ASCII digits.
/// The sync sends it in its requests, so another form is left out.
pub(crate) fn service_id(value: &str) -> Option<String> {
    let id = value.trim_matches(' ');
    ((1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub bytes: Vec<u8>,
    /// `"jpg"`, `"png"`, `"gif"`, or `"webp"`. The magic bytes of the body decide it.
    pub extension: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MetadataError {
    /// A request failed, and the failure is not a fault of the network.
    #[error("network error: {0}")]
    Network(String),
    /// A fault of the network stopped a request: the connection dropped or was too slow,
    /// a name did not resolve, or a portal answered with a web page. `detail` is for
    /// developers; the core gives the user the message of the fault.
    #[error("network error: {detail}")]
    Net { fault: NetFault, detail: String },
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("parse error: {0}")]
    Parse(String),
}

impl MetadataError {
    /// The fault of the network that stopped the fetch, if it was one.
    pub fn net_fault(&self) -> Option<NetFault> {
        match self {
            MetadataError::Net { fault, .. } => Some(*fault),
            _ => None,
        }
    }
}

/// The failure of one source in [`fetch_each`]: of its lookup, or of a cover that it
/// gave. The caller gives the words of the UI (`ryn-core`); the [`std::fmt::Display`]
/// form is the line for developers that [`fetch_all`] gives.
#[derive(Debug)]
pub struct SourceError {
    /// The id of the source, for example `"google"`.
    pub source: &'static str,
    /// The name of the source, for example `"Google Books"`.
    pub name: &'static str,
    /// `true` if the lookup of the source answered and only a cover of it failed.
    pub cover: bool,
    pub error: MetadataError,
}

impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.cover {
            // Not UI text: an error of a metadata source, for developers.
            true => write!(f, "{} cover: {}", self.name, self.error),
            false => write!(f, "{}: {}", self.name, self.error),
        }
    }
}

/// The error of a request that failed: a fault of the network keeps its kind.
fn network(error: HttpError) -> MetadataError {
    match error {
        HttpError::Net { fault, detail } => MetadataError::Net { fault, detail },
        HttpError::Transport(detail) => MetadataError::Network(detail),
    }
}

/// The error of an answer with status `status` outside 2xx. Status 511 (Network
/// Authentication Required) is the answer of a portal.
fn status_error(status: u16) -> MetadataError {
    match status {
        511 => portal(),
        status => MetadataError::Status(status),
    }
}

/// The error of an answer of a portal of the network.
fn portal() -> MetadataError {
    MetadataError::Net {
        fault: NetFault::Portal,
        // Not UI text: an error of a metadata source, for developers.
        detail: "a portal of the network answered with a web page".to_owned(),
    }
}

pub trait MetadataSource: Send + Sync {
    /// The stable id of the source, for example `"openlibrary"`. [`FetchedMetadata::source`]
    /// holds this value.
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// Looks up a book. `Ok(None)` means that the source does not know the book.
    fn fetch(&self, query: &LookupQuery) -> Result<Option<FetchedMetadata>, MetadataError>;
    /// The same source, sending its requests through `http`. "Find better covers" sends
    /// the requests of a run through a [`Paced`] client.
    fn with_http(&self, http: Arc<dyn HttpClient>) -> Arc<dyn MetadataSource>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Merged {
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    pub cover: Option<Cover>,
    /// The identifiers that the sources found. For each key, the first source wins.
    pub identifiers: BTreeMap<String, String>,
    /// The ids of the sources that returned metadata, in query order.
    pub sources_used: Vec<String>,
    /// The id of the source of each value, by field: `description`, `pages`, `genres`,
    /// `cover`, and `<scheme> identifier` (for example `isbn identifier`).
    pub field_sources: BTreeMap<String, String>,
}

/// Queries every source in order; first source with a value wins per field (sources are
/// given in preference order: Open Library first, then Google Books); genres come from the
/// first source that has any. A failing source is skipped, and its error recorded.
///
/// The cover: the fetch downloads one cover of each source, the first of its
/// [`FetchedMetadata::cover_urls`] that gives an image that decodes and scales down to the
/// cap ([`cap_cover`]). The tallest of these covers, by its height before the cap, wins;
/// of two covers of the same height, the cover of the earlier source wins.
///
/// The errors are in query order. A source whose lookup fails gives one error. A source
/// whose every cover URL fails gives one cover error, of its last URL. A source that could
/// not get all its cover URLs ([`FetchedMetadata::cover_error`]) gives a cover error too.
/// A source that does not know the
/// book (`Ok(None)`) does not fail: it is neither in [`Merged::sources_used`] nor in the
/// errors.
///
/// A fault of the network ([`MetadataError::net_fault`]) ends the fetch at once: the
/// function returns that error, of a source or of a cover, and no half of the answer. The
/// network that dropped one request fails the next ones too, and a caller must not change
/// a book with the values of only some sources.
///
/// A later source gets the identifiers that earlier sources found, if `query` does not
/// already have them. For example, Google Books searches by the ISBN that Open Library
/// found, not by the title.
pub fn fetch_each(
    sources: &[Arc<dyn MetadataSource>],
    http: &dyn HttpClient,
    query: &LookupQuery,
) -> Result<(Merged, Vec<SourceError>), MetadataError> {
    let mut merged = Merged::default();
    let mut errors = Vec::new();
    let mut query = query.clone();
    let mut found = Vec::new();

    for source in sources {
        match source.fetch(&query) {
            Ok(Some(metadata)) => {
                // What a source answers is a text that the user sees.
                let metadata = metadata.cleaned();
                for (key, value) in &metadata.identifiers {
                    query
                        .identifiers
                        .entry(key.clone())
                        .or_insert_with(|| value.clone());
                    if !merged.identifiers.contains_key(key) {
                        merged.identifiers.insert(key.clone(), value.clone());
                        merged
                            .field_sources
                            // Not UI text: the key of a source of a field.
                            .insert(format!("{key} identifier"), source.id().to_owned());
                    }
                }
                merged.sources_used.push(source.id().to_owned());
                found.push((source.id(), source.name(), metadata));
            }
            Ok(None) => {}
            Err(error) if error.net_fault().is_some() => return Err(error),
            Err(error) => errors.push(SourceError {
                source: source.id(),
                name: source.name(),
                cover: false,
                error,
            }),
        }
    }

    for (_, _, metadata) in &found {
        let mut from = |field: &str| {
            merged
                .field_sources
                .insert(field.to_owned(), metadata.source.clone());
        };
        if merged.description.is_none() && metadata.description.is_some() {
            merged.description = metadata.description.clone();
            from("description");
        }
        if merged.page_count.is_none() && metadata.page_count.is_some() {
            merged.page_count = metadata.page_count;
            from("pages");
        }
        if merged.genres.is_empty() && !metadata.genres.is_empty() {
            merged.genres = metadata.genres.clone();
            from("genres");
        }
    }
    let cover_error = |source: &'static str, name: &'static str, error| SourceError {
        source,
        name,
        cover: true,
        error,
    };
    // The height of each cover as it shows, before the cap, with the cover as stored.
    let mut tallest: Option<(u32, Cover, &str)> = None;
    for (id, name, metadata) in &found {
        let (id, name) = (*id, *name);
        if let Some(error) = &metadata.cover_error {
            errors.push(cover_error(id, name, error.clone()));
        }
        let mut last_error = None;
        for url in &metadata.cover_urls {
            // A cover counts only if it decodes: a header can claim a size that its data
            // does not have, so the tallest header alone could win with no cover at all.
            let stored = download_cover(http, url).and_then(|cover| {
                let height = cover.height;
                cap_cover(cover).map(|cover| (height, cover))
            });
            match stored {
                Ok((height, cover)) => {
                    last_error = None;
                    if tallest.as_ref().is_none_or(|(t, _, _)| height > *t) {
                        tallest = Some((height, cover, &metadata.source));
                    }
                    break;
                }
                Err(error) if error.net_fault().is_some() => return Err(error),
                Err(error) => last_error = Some(error),
            }
        }
        if let Some(error) = last_error {
            errors.push(cover_error(id, name, error));
        }
    }
    if let Some((_, cover, source)) = tallest {
        merged.cover = Some(cover);
        merged
            .field_sources
            .insert("cover".to_owned(), source.to_owned());
    }
    Ok((merged, errors))
}

/// [`fetch_each`], with each error as a line for developers, such as
/// `"Open Library: HTTP status 500"` or `"Open Library cover: parse error: ..."`
/// (`examples/cover_sizes.rs`). If every source fails, the function returns the error of
/// the first source. A fault of the network returns its error, as [`fetch_each`] does.
pub fn fetch_all(
    sources: &[Arc<dyn MetadataSource>],
    http: &dyn HttpClient,
    query: &LookupQuery,
) -> Result<(Merged, Vec<String>), MetadataError> {
    let (merged, errors) = fetch_each(sources, http, query)?;
    let failures = errors.iter().filter(|e| !e.cover).count();
    let every_source_failed = failures > 0 && failures == sources.len();
    let mut lines = Vec::new();
    for error in errors {
        if every_source_failed {
            return Err(error.error);
        }
        lines.push(error.to_string());
    }
    Ok((merged, lines))
}

/// The longest side of a stored cover, in pixels. A fetched cover that is higher or wider
/// is scaled down ([`cap_cover`]).
pub const MAX_COVER_SIDE: u32 = 1200;

/// The longest side of a fetched cover that [`cap_cover`] decodes, in pixels. A longer side
/// is refused before the decode (`docs/security.md`). The largest cover image of the corpus
/// is 2560 × 4093, and its largest image of any kind is 5000 × 1826.
pub const MAX_SOURCE_SIDE: u32 = 10_000;

/// The most bytes that a fetched cover may take when it decodes in full, by its header
/// (`ryn_formats::raster::decoded_bytes`): 64 MiB, for example 4096 × 4096 pixels in RGBA.
/// A cover over the cap that takes more decodes at a reduced size if its format allows it
/// (a JPEG at 1/2, 1/4, or 1/8 of its size, a PNG row by row), and is refused otherwise
/// ([`cap_cover`]). The largest cover of the corpus takes 42 MB (`docs/security.md`).
pub const MAX_DECODE_BYTES: u64 = 64 << 20;

const CAP_QUALITY: u8 = 88;

/// The orientation that the image asks for (EXIF), and its size as it shows: a quarter
/// turn swaps the sides.
fn orientation_and_size(bytes: &[u8]) -> Option<(image::metadata::Orientation, u32, u32)> {
    use image::ImageDecoder;
    use image::metadata::Orientation;
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_decoder()
        .ok()?;
    let (width, height) = decoder.dimensions();
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let turned = matches!(
        orientation,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    Some(if turned {
        (orientation, height, width)
    } else {
        (orientation, width, height)
    })
}

/// The size of an image as it shows, with its EXIF orientation: width and height.
pub fn upright_size(bytes: &[u8]) -> Option<(u32, u32)> {
    orientation_and_size(bytes).map(|(_, width, height)| (width, height))
}

/// The cover as Readwyn stores it, by one rule for every fetch:
///
/// - A cover with a side over [`MAX_SOURCE_SIDE`], or with more pixels than
///   `ryn_formats::MAX_COVER_PIXELS`, is refused by its header, before the decode. A JPEG
///   with more than [`MAX_JPEG_SCANS`] scans is refused before the decode too.
/// - Every cover decodes first: a cover whose data does not decode is refused, so the fetch
///   takes the next cover. The decode is the checked decode of `ryn_formats::raster`. A
///   cover inside the cap, or one that takes at most [`MAX_DECODE_BYTES`] by its header,
///   decodes in full. A larger cover over the cap decodes at a reduced size near the size
///   that it is stored at: a JPEG at 1/2, 1/4, or 1/8 of its size, a PNG row by row
///   (`ryn_formats::raster::decode_within`). A larger cover of another format is refused.
/// - A JPEG or PNG inside the cap, shown as stored, keeps its bytes up to the end of its
///   image (the JPEG end marker, the PNG `IEND` chunk): bytes after it, for example a whole
///   EPUB, never reach the library.
/// - Another cover inside the cap (a GIF, a WebP, or a JPEG or PNG without a clean end)
///   becomes a PNG, as a chosen cover does.
/// - A cover over the cap is scaled down so that no side is longer than
///   [`MAX_COVER_SIDE`], and stored as a JPEG. The aspect ratio stays. A transparent part
///   of the image becomes white.
/// - A cover with an EXIF turn is stored upright, as a JPEG: the app draws covers without
///   the EXIF orientation.
pub fn cap_cover(cover: Cover) -> Result<Cover, MetadataError> {
    use image::ImageFormat;
    use image::metadata::Orientation;
    use ryn_formats::raster;
    // Not UI text: an error of a metadata source, for developers.
    let undecodable = || MetadataError::Parse("the cover does not decode".into());
    let (orientation, width, height) =
        orientation_and_size(&cover.bytes).ok_or_else(undecodable)?;
    if width.max(height) > MAX_SOURCE_SIDE {
        return Err(MetadataError::Parse(format!(
            // Not UI text: an error of a metadata source, for developers.
            "the cover is {width} × {height} pixels, over {MAX_SOURCE_SIDE} on a side"
        )));
    }
    if u64::from(width) * u64::from(height) > ryn_formats::MAX_COVER_PIXELS {
        return Err(MetadataError::Parse(format!(
            // Not UI text: an error of a metadata source, for developers.
            "the cover is {width} × {height} pixels, over {} pixels",
            ryn_formats::MAX_COVER_PIXELS
        )));
    }
    let format = raster::header(&cover.bytes).ok_or_else(undecodable)?.format;
    let upright = orientation == Orientation::NoTransforms;
    let inside = width.max(height) <= MAX_COVER_SIDE;
    // The end of the image in the bytes, if the format has a clean end. Another format
    // becomes a PNG below.
    let end = match image_end(&cover.bytes) {
        ImageEnd::TooManyScans => {
            return Err(MetadataError::Parse(format!(
                // Not UI text: an error of a metadata source, for developers.
                "the cover has over {MAX_JPEG_SCANS} scans"
            )));
        }
        ImageEnd::End(end) if matches!(format, ImageFormat::Jpeg | ImageFormat::Png) => {
            usize::try_from(end).ok()
        }
        _ => None,
    };
    // The size of the stored cover, as it shows.
    let (stored_width, stored_height) = if inside {
        (width, height)
    } else {
        let scale = (MAX_COVER_SIDE as f64 / width.max(height) as f64).min(1.0);
        (
            ((width as f64 * scale).round() as u32).clamp(1, MAX_COVER_SIDE),
            ((height as f64 * scale).round() as u32).clamp(1, MAX_COVER_SIDE),
        )
    };
    let in_full =
        raster::decoded_bytes(&cover.bytes).is_some_and(|bytes| bytes <= MAX_DECODE_BYTES);
    let decoded = if inside || in_full {
        raster::decode(&cover.bytes, MAX_DECODE_BYTES)
    } else if matches!(format, ImageFormat::Jpeg | ImageFormat::Png) {
        let pixels = u64::from(stored_width) * u64::from(stored_height);
        raster::decode_within(&cover.bytes, pixels)
    } else {
        return Err(MetadataError::Parse(format!(
            // Not UI text: an error of a metadata source, for developers.
            "the cover takes more than {MAX_DECODE_BYTES} bytes in full, and its format \
             does not decode at a reduced size"
        )));
    };
    let mut decoded = decoded.ok_or_else(undecodable)?;
    decoded.apply_orientation(orientation);
    if upright
        && inside
        && let Some(end) = end
    {
        let mut bytes = cover.bytes;
        bytes.truncate(end);
        return Ok(Cover {
            bytes,
            width,
            height,
            ..cover
        });
    }
    if upright && inside {
        let mut png = std::io::Cursor::new(Vec::new());
        decoded
            .write_to(&mut png, ImageFormat::Png)
            // Not UI text: an error of a metadata source, for developers.
            .map_err(|e| MetadataError::Parse(format!("the cover does not encode: {e}")))?;
        return Ok(Cover {
            bytes: png.into_inner(),
            extension: "png".to_owned(),
            width,
            height,
        });
    }
    let (width, height) = (stored_width, stored_height);
    // A reduced decode can give a picture of a few pixels less than the stored size.
    let small = if (decoded.width(), decoded.height()) == (width, height) {
        decoded.into_rgba8()
    } else {
        decoded
            .resize_exact(width, height, image::imageops::FilterType::Lanczos3)
            .into_rgba8()
    };
    let mut rgb = image::RgbImage::new(width, height);
    for (x, y, pixel) in small.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        let on_white = |c: u8| ((c as u32 * a as u32 + 255 * (255 - a as u32)) / 255) as u8;
        rgb.put_pixel(x, y, image::Rgb([on_white(r), on_white(g), on_white(b)]));
    }
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, CAP_QUALITY)
        .encode_image(&rgb)
        // Not UI text: an error of a metadata source, for developers.
        .map_err(|e| MetadataError::Parse(format!("the cover does not encode: {e}")))?;
    Ok(Cover {
        bytes,
        extension: "jpg".to_owned(),
        width,
        height,
    })
}

/// An HTTP client that sends at most one request per interval to Open Library
/// (`openlibrary.org` and its subdomains, for example `covers.openlibrary.org`). The
/// Covers API asks apps not to download in bulk. A request to another host does not
/// wait.
pub struct Paced {
    inner: Arc<dyn HttpClient>,
    /// The pace of the requests to Open Library.
    pace: ryn_http::Pace,
}

impl Paced {
    pub fn new(inner: Arc<dyn HttpClient>, interval: Duration) -> Paced {
        Paced {
            inner,
            pace: ryn_http::Pace::new(interval),
        }
    }

    /// A client whose pace reads and waits with `clock` ([`ryn_http::PaceClock`]).
    pub fn with_clock(
        inner: Arc<dyn HttpClient>,
        interval: Duration,
        clock: Arc<dyn ryn_http::PaceClock>,
    ) -> Paced {
        Paced {
            inner,
            pace: ryn_http::Pace::with_clock(interval, clock),
        }
    }
}

fn is_open_library(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = rest.split(['/', '?', ':']).next().unwrap_or_default();
    host == "openlibrary.org" || host.ends_with(".openlibrary.org")
}

impl HttpClient for Paced {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if !is_open_library(&request.url) {
            return self.inner.send(request);
        }
        self.pace.wait();
        self.inner.send(request)
    }
}

/// The smallest body that [`download_cover`] accepts as a cover. Smaller bodies are
/// placeholders or errors.
pub const MIN_COVER_BYTES: usize = 1000;

/// Downloads a cover image. The function rejects a body that is smaller than
/// [`MIN_COVER_BYTES`] or that is not a JPEG, PNG, GIF, or WebP image with a size. A web
/// page instead of the image is the answer of a portal of the network
/// ([`NetFault::Portal`]).
pub fn download_cover(http: &dyn HttpClient, url: &str) -> Result<Cover, MetadataError> {
    let response = send_get(http, url, cover_hosts(url))?;
    if !response.is_success() {
        return Err(status_error(response.status));
    }
    if response.is_web_page() {
        return Err(portal());
    }
    if response.body.len() < MIN_COVER_BYTES {
        return Err(MetadataError::Parse(format!(
            // Not UI text: an error of a metadata source, for developers.
            "the cover at {url} has only {} bytes",
            response.body.len()
        )));
    }
    // Not UI text: an error of a metadata source, for developers.
    let not_an_image = || MetadataError::Parse(format!("the body at {url} is not an image"));
    let extension = image_extension(&response.body).ok_or_else(not_an_image)?;
    // The size as the cover shows: the tallest cover wins by it.
    let (width, height) = upright_size(&response.body).ok_or_else(not_an_image)?;
    Ok(Cover {
        bytes: response.body,
        extension: extension.to_owned(),
        width,
        height,
    })
}

/// The file extension that the magic bytes of `bytes` give, or `None` if `bytes` is not
/// a JPEG, PNG, GIF, or WebP image.
fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        Some("jpg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// Sends a GET request for a source. Status 404 gives `Ok(None)`. Another status outside
/// 2xx gives [`MetadataError::Status`].
fn get_found(
    http: &dyn HttpClient,
    url: &str,
) -> Result<Option<ryn_http::Response>, MetadataError> {
    let response = send_get(http, url, &[])?;
    match response.status {
        404 => Ok(None),
        _ if response.is_success() => Ok(Some(response)),
        status => Err(status_error(status)),
    }
}

/// The answer as a bounded tree of the fields that the sources read (`json.rs`). A web page
/// instead of the JSON is the answer of a portal of the network ([`NetFault::Portal`]), not
/// an error of the source.
fn parse_json(response: &ryn_http::Response) -> Result<serde_json::Value, MetadataError> {
    if response.is_web_page() {
        return Err(portal());
    }
    json::parse(&response.body)
}

/// The trimmed string value of `value`, or `None` if `value` is not a non-empty string.
fn non_empty_str(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn page_count(value: &serde_json::Value) -> Option<u32> {
    value
        .as_u64()
        .filter(|&n| n > 0)
        .and_then(|n| u32::try_from(n).ok())
}

/// Sends a GET request that names the app ([`user_agent`]). A redirect of the request goes
/// only to the host of `url` and the hosts of `hosts` (`ryn_http::Redirects::Within`): an
/// answer of a source comes from the source. A failed request becomes
/// [`MetadataError::Net`] for a fault of the network, else [`MetadataError::Network`]. The
/// caller checks the status.
fn send_get(
    http: &dyn HttpClient,
    url: &str,
    hosts: &[&str],
) -> Result<ryn_http::Response, MetadataError> {
    let request = Request::get(url)
        .header("User-Agent", &user_agent())
        .redirects_within(hosts);
    http.send(&request).map_err(network)
}

/// The hosts besides its own that a redirect of a cover at `url` may go to: Open Library
/// keeps its covers on the hosts of archive.org, and Google Books on
/// `books.googleusercontent.com`. Another cover host has none.
fn cover_hosts(url: &str) -> &'static [&'static str] {
    if url.starts_with("https://covers.openlibrary.org/") {
        &[".archive.org"]
    } else if url.starts_with("https://books.google.com/") {
        &["books.googleusercontent.com"]
    } else {
        &[]
    }
}

#[cfg(test)]
#[path = "lib_image_extension_tests.rs"]
mod image_extension_tests;

#[cfg(test)]
#[path = "lib_clean_text_tests.rs"]
mod lib_clean_text_tests;

#[cfg(test)]
#[path = "lib_text_html_tests.rs"]
mod text_html_tests;

#[cfg(test)]
#[path = "lib_cover_end_tests.rs"]
mod cover_end_tests;
