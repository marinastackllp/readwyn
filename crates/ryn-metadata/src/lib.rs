//! Metadata sources: Open Library and Google Books.
//! No source reads the web pages of Goodreads: its Terms of Use forbid robots, data mining, and the
//! collection of book listings and descriptions.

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
mod title;

pub use google::GoogleBooksSource;
pub use open_library::OpenLibrarySource;

pub fn user_agent() -> String {
    format!(
        "Readwyn/{} (https://readwyn.com)",
        env!("CARGO_PKG_VERSION")
    )
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupQuery {
    pub title: String,
    pub authors: Vec<String>,
    pub identifiers: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchedMetadata {
    pub source: String,
    pub identifiers: BTreeMap<String, String>,
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    /// The largest first: the fetch takes the first URL that gives an image.
    pub cover_urls: Vec<String>,
    pub cover_error: Option<MetadataError>,
}

impl FetchedMetadata {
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

/// In characters. A longer genre is left out. The longest known category of Google Books has 38.
pub const MAX_GENRE_CHARS: usize = 100;

/// A work of Open Library can have hundreds of subjects.
pub(crate) const MAX_GENRES: usize = 5;

pub(crate) fn is_known_genre(text: &str) -> bool {
    // The table needs quadratic time for a long text of a hostile answer.
    if text.chars().count() > MAX_GENRE_CHARS {
        return false;
    }
    let class = ryn_library3d::genre::Table::standard().classify(text);
    class.subject.is_some() || class.audience.is_some() || class.fiction || class.marker.is_some()
}

pub(crate) use ryn_formats::checked_isbn;

pub(crate) fn service_id(value: &str) -> Option<String> {
    let id = value.trim_matches(' ');
    ((1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub bytes: Vec<u8>,
    pub extension: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MetadataError {
    #[error("network error: {0}")]
    Network(String),
    #[error("network error: {detail}")]
    Net { fault: NetFault, detail: String },
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("parse error: {0}")]
    Parse(String),
}

impl MetadataError {
    pub fn net_fault(&self) -> Option<NetFault> {
        match self {
            MetadataError::Net { fault, .. } => Some(*fault),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceError {
    pub source: &'static str,
    pub name: &'static str,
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

fn network(error: HttpError) -> MetadataError {
    match error {
        HttpError::Net { fault, detail } => MetadataError::Net { fault, detail },
        HttpError::Transport(detail) => MetadataError::Network(detail),
    }
}

fn status_error(status: u16) -> MetadataError {
    match status {
        511 => portal(),
        status => MetadataError::Status(status),
    }
}

fn portal() -> MetadataError {
    MetadataError::Net {
        fault: NetFault::Portal,
        // Not UI text: an error of a metadata source, for developers.
        detail: "a portal of the network answered with a web page".to_owned(),
    }
}

pub trait MetadataSource: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// `Ok(None)`: the source does not know the book.
    fn fetch(&self, query: &LookupQuery) -> Result<Option<FetchedMetadata>, MetadataError>;
    fn with_http(&self, http: Arc<dyn HttpClient>) -> Arc<dyn MetadataSource>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Merged {
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    pub cover: Option<Cover>,
    pub failed_larger_covers: Vec<SourceError>,
    pub identifiers: BTreeMap<String, String>,
    pub sources_used: Vec<String>,
    pub field_sources: BTreeMap<String, String>,
}

/// A fault of the network ends the fetch with an error: a caller must not change a book with the
/// values of only some sources.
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
    // The height is the one before the cap.
    let mut tallest: Option<(u32, Cover, &str)> = None;
    for (id, name, metadata) in &found {
        let (id, name) = (*id, *name);
        if let Some(error) = &metadata.cover_error {
            errors.push(cover_error(id, name, error.clone()));
        }
        let mut failed = Vec::new();
        let mut downloaded = false;
        for url in &metadata.cover_urls {
            // Decode before the comparison: a header can claim a size that its data does not have.
            let stored = download_cover(http, url).and_then(|cover| {
                let height = cover.height;
                cap_cover(cover).map(|cover| (height, cover))
            });
            match stored {
                Ok((height, cover)) => {
                    downloaded = true;
                    if tallest.as_ref().is_none_or(|(t, _, _)| height > *t) {
                        tallest = Some((height, cover, &metadata.source));
                    }
                    break;
                }
                Err(error) if error.net_fault().is_some() => return Err(error),
                Err(MetadataError::Status(404)) => {}
                Err(error) => failed.push(error),
            }
        }
        if downloaded {
            let again = failed.into_iter().filter(is_temporary);
            let again = again.map(|error| cover_error(id, name, error));
            merged.failed_larger_covers.extend(again);
        } else if let Some(error) = failed.pop() {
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

/// A failure that a new try does not change would keep the book in the Small cover check for ever.
fn is_temporary(error: &MetadataError) -> bool {
    !matches!(error, MetadataError::Parse(_))
}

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

/// The longest side of a stored cover, in pixels. A larger cover is scaled down.
pub const MAX_COVER_SIDE: u32 = 1200;

/// In pixels. A fetched cover with a longer side is refused before the decode. The largest cover of
/// the corpus is 2560 × 4093.
pub const MAX_SOURCE_SIDE: u32 = 10_000;

/// A cover that takes more memory decodes at a reduced size, or is refused. The largest cover of
/// the corpus takes 42 MB.
pub const MAX_DECODE_BYTES: u64 = 64 << 20;

const CAP_QUALITY: u8 = 88;

pub fn upright_size(bytes: &[u8]) -> Option<(u32, u32)> {
    ryn_formats::raster::orientation_and_size(bytes).map(|(_, width, height)| (width, height))
}

/// A cover with an EXIF turn is stored upright: the app draws covers without the EXIF orientation.
pub fn cap_cover(cover: Cover) -> Result<Cover, MetadataError> {
    cap_cover_within(cover, MAX_DECODE_BYTES)
}

fn cap_cover_within(cover: Cover, max_bytes: u64) -> Result<Cover, MetadataError> {
    use image::ImageFormat;
    use image::metadata::Orientation;
    use ryn_formats::raster;
    // Not UI text: an error of a metadata source, for developers.
    let undecodable = || MetadataError::Parse("the cover does not decode".into());
    let (orientation, width, height) =
        raster::orientation_and_size(&cover.bytes).ok_or_else(undecodable)?;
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
    let (stored_width, stored_height) = if inside {
        (width, height)
    } else {
        let scale = (MAX_COVER_SIDE as f64 / width.max(height) as f64).min(1.0);
        (
            ((width as f64 * scale).round() as u32).clamp(1, MAX_COVER_SIDE),
            ((height as f64 * scale).round() as u32).clamp(1, MAX_COVER_SIDE),
        )
    };
    let in_full = raster::decoded_bytes(&cover.bytes).is_some_and(|bytes| bytes <= max_bytes);
    let decoded = if inside || in_full {
        raster::decode(&cover.bytes, max_bytes)
    } else if matches!(format, ImageFormat::Jpeg | ImageFormat::Png) {
        let pixels = u64::from(stored_width) * u64::from(stored_height);
        raster::decode_within(&cover.bytes, pixels, max_bytes)
    } else {
        return Err(MetadataError::Parse(format!(
            // Not UI text: an error of a metadata source, for developers.
            "the cover takes more than {max_bytes} bytes in full, and its format \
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

/// The Covers API asks apps not to download in bulk.
pub struct Paced {
    inner: Arc<dyn HttpClient>,
    pace: ryn_http::Pace,
}

impl Paced {
    pub fn new(inner: Arc<dyn HttpClient>, interval: Duration) -> Paced {
        Paced {
            inner,
            pace: ryn_http::Pace::new(interval),
        }
    }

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
        self.inner.send_hops(request, &|url| {
            if is_open_library(url) {
                self.pace.wait();
            }
        })
    }
}

/// A smaller body is a placeholder or an error, not a cover.
pub const MIN_COVER_BYTES: usize = 1000;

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
    let (width, height) = upright_size(&response.body).ok_or_else(not_an_image)?;
    Ok(Cover {
        bytes: response.body,
        extension: extension.to_owned(),
        width,
        height,
    })
}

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

fn parse_json(response: &ryn_http::Response) -> Result<serde_json::Value, MetadataError> {
    if response.is_web_page() {
        return Err(portal());
    }
    json::parse(&response.body)
}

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

/// Open Library redirects its covers to hosts of archive.org.
fn cover_hosts(url: &str) -> &'static [&'static str] {
    if url.starts_with("https://covers.openlibrary.org/") {
        &["archive.org", ".archive.org"]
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

#[cfg(test)]
#[path = "lib_cover_decode_limit_tests.rs"]
mod cover_decode_limit_tests;
