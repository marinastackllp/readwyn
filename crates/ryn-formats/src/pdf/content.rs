//! Runs the content streams of a page and records what they draw: text spans with
//! their positions, images, and thin lines (rules).
//!
//! Coordinates are in points in the viewing space of the page: the origin is the top
//! left corner of the visible area after the page rotation, and y grows downward.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use parking_lot::Mutex;
use ryn_text::line_break::breaks_between_characters;

use super::document::{Document, Page};
use super::font::{Font, FontFace, FontStreams};
use super::object::{Dict, Lexer, MAX_OPERANDS, Object, Stream, Token, is_regular, is_whitespace};

/// The deepest nesting of form XObjects that the page interpreter runs: a form that a
/// form draws, and so on. A form below this depth does not run. The interpreter runs a
/// form by recursion, and a recursion stays under a depth limit
/// (`docs/information/security.md`, "A parser: limits, memory, and time").
const MAX_FORM_DEPTH: usize = 12;
/// The form XObjects that one page runs. A form after this limit does not run. Each run
/// of a form lexes all of its data again. [`MAX_DOCUMENT_FORM_RUNS`] bounds the runs of
/// all pages of a document.
const MAX_FORM_RUNS: usize = 2000;
/// The most rules (thin lines and thin rectangles, [`RULE_THICKNESS`]) that one page
/// keeps. A rule after this limit is left out.
const MAX_RULES: usize = 4000;
/// The largest joined content of one page (all streams of its `/Contents`), in bytes:
/// the size of the largest decoded stream. A real page has at most some megabytes of
/// content; a page that names one stream many times must not multiply it without a
/// limit.
pub(super) const MAX_PAGE_CONTENT: usize = super::document::MAX_STREAM_SIZE as usize;
/// The decoded bytes of the form XObjects that one page runs, counted again at each run,
/// as for the page content. Each run of a form lexes all of its data again, so this
/// bounds the work of a page that runs one large form many times. A real page runs some
/// kilobytes of forms.
pub(super) const MAX_FORM_BYTES: usize = 256 * 1024 * 1024;
/// The maximum number of images that one page places. A real page places a few images;
/// a scan cut into strips places some hundred.
const MAX_IMAGES: usize = 10_000;
/// The bytes of inline image data that one page holds. The PDF reference advises inline
/// images of at most 4 KB; an uncompressed full-page scan in colour is about 25 MB.
const MAX_INLINE_IMAGE_BYTES: usize = 64 * 1024 * 1024;
/// The maximum number of text spans of one page. A dense real page (a dictionary in
/// small type) has some thousand.
const MAX_SPANS: usize = 100_000;
/// The bytes of text of one page. A dense real page has some ten kilobytes of text.
pub(super) const MAX_PAGE_TEXT: usize = 16 * 1024 * 1024;
/// The points of the unpainted paths that one page holds at one time, over all form
/// levels. A path with more points is not a rule.
const MAX_PATH_POINTS: usize = 500_000;
/// How far outside its page a glyph may start and still be text of the page: 14,400
/// units, the largest side of a page in ISO 32000. A glyph farther out shows on no
/// screen and no print. A line of a million glyphs that runs off the page would else
/// make one word of a million characters, and the layout of the reader would take
/// minutes for it.
const MAX_OFF_PAGE: f64 = 14_400.0;
/// The bytes that the pages of one document hold in their [`PageContent`] (spans with
/// their text, placed images, inline images, and rules), over all its pages. The limits
/// above bound one page, but many page objects can name one small content stream, and
/// each page would hold its records again. The largest corpus PDF (a dictionary of 2,164
/// dense pages, 17 MB) holds some million spans of about 100 bytes each, far below this
/// limit.
const MAX_DOCUMENT_HELD: u64 = 2 * 1024 * 1024 * 1024;
/// The decoded content bytes (the joined page content and the form runs) that the pages
/// of one document run. A page after this limit runs nothing, and a form after it does
/// not run. Many page objects can name one content stream that inflates to
/// [`MAX_PAGE_CONTENT`] bytes, and each page would decode and run it again. The largest
/// corpus PDF (17 MB) decodes to less than some hundred megabytes of content.
pub(super) const MAX_DOCUMENT_CONTENT: u64 = 4 * 1024 * 1024 * 1024;
/// The form XObjects that the pages of one document run, over all pages. A form after
/// this limit does not run. `MAX_FORM_RUNS` bounds one page only, and many pages can name
/// one content stream whose forms draw each other: 30,000 pages ran 60 million small
/// forms, which [`MAX_DOCUMENT_CONTENT`] counts only by their few bytes. A real page runs
/// some forms, so a book of 2,000 pages runs some ten thousand.
pub(super) const MAX_DOCUMENT_FORM_RUNS: usize = 200_000;
/// A line or a rectangle at most this thick (in points) is a rule.
const RULE_THICKNESS: f64 = 3.0;
/// A gap between two glyphs of at least this share of the font size is a word space.
pub const WORD_GAP: f64 = 0.15;
/// The widest gap between two letters of one letter-spaced word, as a share of the median
/// word space of the text around it.
const MAX_LETTER_SPACING: f64 = 0.9;

/// An affine matrix `[a b c d e f]` as PDF writes it (row vectors).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix(pub [f64; 6]);

impl Matrix {
    pub const IDENTITY: Matrix = Matrix([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// `self` then `other`.
    pub fn then(&self, other: &Matrix) -> Matrix {
        let [a, b, c, d, e, f] = self.0;
        let [p, q, r, s, t, u] = other.0;
        Matrix([
            a * p + b * r,
            a * q + b * s,
            c * p + d * r,
            c * q + d * s,
            e * p + f * r + t,
            e * q + f * s + u,
        ])
    }

    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    fn from_operands(operands: &[Object]) -> Option<Matrix> {
        let v: Vec<f64> = operands.iter().filter_map(Object::as_f64).collect();
        (v.len() == 6 && v.iter().all(|x| x.is_finite()))
            .then(|| Matrix([v[0], v[1], v[2], v[3], v[4], v[5]]))
    }
}

/// A run of text in one font and size on one baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    pub text: String,
    /// The start of each character of `text` along the baseline, in the frame of `x0`.
    pub starts: Vec<f32>,
    /// The start and the end of the run along its baseline, and the baseline, in the
    /// frame where the text is upright (see [`TextSpan::rotation`]).
    pub x0: f64,
    pub x1: f64,
    pub baseline: f64,
    /// The font size in points.
    pub size: f64,
    pub face: Arc<FontFace>,
    /// Text render mode 3: the text is not painted (for example the text layer of a
    /// scan).
    pub invisible: bool,
    /// The direction of the text, clockwise in degrees: 0, 90, 180, or 270. Another
    /// angle is 1. For 90, the frame x is the page y and the frame y is the page width
    /// minus the page x; the other rotations follow the same pattern.
    pub rotation: u16,
}

impl TextSpan {
    fn push(&mut self, text: &str, x: f64) {
        self.text.push_str(text);
        self.starts.extend(starts_at(text, x));
    }
}

/// One start for each character of `text`, the text of one glyph at `x`.
fn starts_at(text: &str, x: f64) -> impl Iterator<Item = f32> + use<> {
    std::iter::repeat_n(x as f32, text.chars().count())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ImageSource {
    /// An image XObject, by object number.
    XObject(u32),
    /// The inline image of this page with this index in [`PageContent::inline_images`].
    Inline(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedImage {
    pub source: ImageSource,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// A thin line or rectangle that the page draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PageContent {
    pub width: f64,
    pub height: f64,
    pub spans: Vec<TextSpan>,
    pub images: Vec<PlacedImage>,
    /// The dictionary and the raw data of each inline image.
    pub inline_images: Vec<(Dict, Vec<u8>)>,
    pub rules: Vec<Rule>,
}

/// The fonts that the pages of one document use: by object number, and a font that the
/// resources give as a direct dictionary by the address of that dictionary in the
/// document. One cache serves one document, and the document does not change while the
/// cache lives, so an address names one dictionary.
///
/// The cache also counts the budgets of the document: the bytes that its pages hold
/// ([`MAX_DOCUMENT_HELD`]) and the content bytes that they ran
/// ([`MAX_DOCUMENT_CONTENT`]), over all pages and all reads of the pages. If the pages
/// are read on several threads, the pages that a spent budget cuts depend on the order of
/// the threads; only a hostile file reaches these budgets.
#[derive(Default)]
pub struct FontCache {
    fonts: Mutex<HashMap<u32, Arc<Font>>>,
    direct: Mutex<HashMap<usize, Arc<Font>>>,
    /// What the fonts read from their streams: many fonts can name one stream, and each
    /// stream decodes once.
    streams: FontStreams,
    /// The bytes that the pages of the document hold.
    held: AtomicU64,
    /// The decoded content bytes that the pages of the document ran.
    decoded: AtomicU64,
    /// The form XObjects that the pages of the document ran.
    form_runs: AtomicUsize,
}

impl FontCache {
    /// Takes `bytes` from the held budget of the document. Returns false, and takes
    /// nothing, if they do not fit in [`MAX_DOCUMENT_HELD`].
    fn hold(&self, bytes: usize) -> bool {
        self.held
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |held| {
                let next = held.checked_add(u64::try_from(bytes).ok()?)?;
                (next <= MAX_DOCUMENT_HELD).then_some(next)
            })
            .is_ok()
    }

    /// True if the pages of the document ran [`MAX_DOCUMENT_CONTENT`] bytes of content.
    fn content_spent(&self) -> bool {
        self.decoded.load(Ordering::Relaxed) >= MAX_DOCUMENT_CONTENT
    }

    /// Takes one form run from the budget of the document. Returns false, and takes
    /// nothing, if the pages ran [`MAX_DOCUMENT_FORM_RUNS`] forms.
    fn take_form_run(&self) -> bool {
        self.form_runs
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |runs| {
                (runs < MAX_DOCUMENT_FORM_RUNS).then_some(runs + 1)
            })
            .is_ok()
    }

    fn run_content(&self, bytes: usize) {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        let _ = self
            .decoded
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |decoded| {
                Some(decoded.saturating_add(bytes))
            });
    }

    /// The font of `reference`, an object of `doc`. Each font loads once, also a font
    /// that the resources give as a direct dictionary: a load can decode large streams.
    fn get(&self, doc: &Document, reference: &Object) -> Arc<Font> {
        if let Object::Ref(id, _) = reference {
            if let Some(font) = self.fonts.lock().get(id) {
                return font.clone();
            }
            let font = Arc::new(
                doc.resolve(reference)
                    .as_dict()
                    .map(|dict| Font::load_with(doc, dict, &self.streams))
                    .unwrap_or_default(),
            );
            // Another thread can load the same font at the same time: the first copy
            // stays, so every page gets the same font.
            return self.fonts.lock().entry(*id).or_insert(font).clone();
        }
        let Some(dict) = doc.resolve(reference).as_dict() else {
            return Arc::new(Font::default());
        };
        let address = std::ptr::from_ref(dict) as usize;
        if let Some(font) = self.direct.lock().get(&address) {
            return font.clone();
        }
        let font = Arc::new(Font::load_with(doc, dict, &self.streams));
        self.direct.lock().entry(address).or_insert(font).clone()
    }
}

#[derive(Clone)]
struct GraphicsState {
    ctm: Matrix,
    font: Arc<Font>,
    face: Arc<FontFace>,
    font_size: f64,
    char_spacing: f64,
    word_spacing: f64,
    horizontal_scaling: f64,
    leading: f64,
    rise: f64,
    render_mode: i64,
}

struct Interpreter<'d> {
    doc: &'d Document,
    cache: &'d FontCache,
    /// The fonts that this page already took from the cache, so that a change of font
    /// does not lock the cache.
    fonts: HashMap<u32, Arc<Font>>,
    /// The same for the fonts that the resources give as a direct object, by the address
    /// of that object in the document.
    direct_fonts: HashMap<usize, Arc<Font>>,
    faces: HashMap<*const Font, Arc<FontFace>>,
    out: PageContent,
    form_stack: Vec<*const Stream>,
    form_runs: usize,
    /// The decoded bytes of the form runs of this page so far.
    form_bytes: usize,
    /// The forms that do not decode, so that a page does not decode them again.
    failed_forms: HashSet<*const Stream>,
    /// The bytes of the inline images in `out`.
    inline_bytes: usize,
    /// The bytes of the text in `out` and in the current span.
    text_bytes: usize,
    /// The points of the unpainted paths of all runs that run now.
    path_points: usize,
    current: Option<TextSpan>,
    /// The word spaces that the gaps of the current span gave: the byte position of
    /// each in the span text, and the gap in ems.
    gaps: Vec<(usize, f64)>,
    /// The last letter of the current span: its rotation, start, end, and baseline.
    last_glyph: Option<(u16, f64, f64, f64)>,
    /// A spacing accent that waits for the letter it is drawn over.
    pending_accent: Option<PendingAccent>,
    /// The end of the last glyph of the current span, in its frame.
    width: f64,
    height: f64,
}

/// A spacing accent glyph, drawn before the letter that it goes over (as TeX does).
#[derive(Clone)]
struct PendingAccent {
    text: String,
    mark: char,
    start: (f64, f64),
    end: (f64, f64),
    rotation: u16,
    x0: f64,
    x1: f64,
    baseline: f64,
    size: f64,
}

/// Joins letter-spaced words (for example German emphasis, "d e m" for "dem"): a run of
/// three or more single letters that word gaps separate. Inside a run, the gaps close
/// to the smallest gap of the run are letter spacing; a clearly larger gap stays a
/// word space, and so does a gap that is not clearly smaller than the word spaces of the
/// text. Punctuation after a letter ends a run ("J. R. R."). `gaps` holds the byte
/// position of each space that a gap gave, and the gap in ems.
fn join_letter_spacing(text: &str, gaps: &[(usize, f64)]) -> String {
    let mut tokens: Vec<&str> = Vec::with_capacity(gaps.len() + 1);
    let mut start = 0;
    for &(at, _) in gaps {
        if at < start || at > text.len() || !text.is_char_boundary(at) {
            return text.to_owned();
        }
        tokens.push(&text[start..at]);
        start = at + 1;
    }
    tokens.push(&text[start.min(text.len())..]);
    let letter = |t: &str| {
        let core = t.trim_matches(|c: char| !c.is_alphanumeric());
        let mut chars = core.chars();
        matches!((chars.next(), chars.next()), (Some(c), None) if c.is_alphabetic())
            && !t.contains(' ')
    };
    let word = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).nth(1).is_some();
    let mut word_spaces: Vec<f64> = gaps
        .iter()
        .zip(tokens.windows(2))
        .filter(|(_, pair)| pair.iter().any(|t| word(t)))
        .map(|(gap, _)| gap.1)
        .collect();
    word_spaces.sort_by(f64::total_cmp);
    let widest = word_spaces
        .get(word_spaces.len() / 2)
        .map_or(f64::MAX, |median| median * MAX_LETTER_SPACING);
    // Whether the space after token i goes.
    let mut join = vec![false; gaps.len()];
    let mut i = 0;
    while i < tokens.len() {
        if !letter(tokens[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < tokens.len()
            && !tokens[j].ends_with(['.', ',', ';', ':', '!', '?', ')'])
            && letter(tokens[j + 1])
        {
            j += 1;
        }
        if j - i + 1 >= 3 {
            let run = &gaps[i..j];
            let smallest = run.iter().map(|g| g.1).fold(f64::MAX, f64::min);
            let writes_word_spaces = !tokens[i..=j]
                .iter()
                .any(|t| t.chars().any(breaks_between_characters));
            // Loose letter spacing can be as wide as the word spaces of a tight line
            // ("i h r e s"), and four lowercase words of one letter do not follow each other.
            let one_word = j - i + 1 >= 4
                && tokens[i + 1..=j]
                    .iter()
                    .all(|t| t.chars().any(char::is_lowercase));
            let widest = if writes_word_spaces && !one_word {
                widest
            } else {
                f64::MAX
            };
            for (k, g) in run.iter().enumerate() {
                join[i + k] = g.1 <= (smallest * 1.6).max(smallest + 0.12).min(widest);
            }
        }
        i = j + 1;
    }
    let mut out = String::with_capacity(text.len());
    for (k, token) in tokens.iter().enumerate() {
        out.push_str(token);
        if k < gaps.len() && !join[k] {
            out.push(' ');
        }
    }
    out
}

/// The combining mark of a spacing accent character.
fn combining_mark(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(match c {
        '`' | '\u{2CB}' => '\u{300}',
        '\u{B4}' | '\u{2CA}' => '\u{301}',
        '^' | '\u{2C6}' => '\u{302}',
        '~' | '\u{2DC}' => '\u{303}',
        '\u{AF}' | '\u{2C9}' => '\u{304}',
        '\u{2D8}' => '\u{306}',
        '\u{2D9}' => '\u{307}',
        '\u{A8}' => '\u{308}',
        '\u{2DA}' => '\u{30A}',
        '\u{2DD}' => '\u{30B}',
        '\u{2C7}' => '\u{30C}',
        '\u{B8}' => '\u{327}',
        '\u{2DB}' => '\u{328}',
        _ => return None,
    })
}

/// A letter with an accent, in composed form if Unicode has one. A dotless i or j under
/// an accent above becomes a plain i or j.
fn compose(letter: char, mark: char) -> String {
    use unicode_normalization::UnicodeNormalization;
    let above = !matches!(mark, '\u{327}' | '\u{328}');
    let base = match letter {
        '\u{131}' if above => 'i',
        '\u{237}' if above => 'j',
        c => c,
    };
    [base, mark].iter().collect::<String>().nfc().collect()
}

/// The view matrix of a page: from user space to viewing space.
fn view_matrix(area: [f64; 4], rotate: i64) -> (Matrix, f64, f64) {
    let [x0, y0, x1, y1] = area;
    match rotate {
        90 => (Matrix([0.0, 1.0, 1.0, 0.0, -y0, -x0]), y1 - y0, x1 - x0),
        180 => (Matrix([-1.0, 0.0, 0.0, 1.0, x1, -y0]), x1 - x0, y1 - y0),
        270 => (Matrix([0.0, -1.0, -1.0, 0.0, y1, x1]), y1 - y0, x1 - x0),
        _ => (Matrix([1.0, 0.0, 0.0, -1.0, -x0, y1]), x1 - x0, y1 - y0),
    }
}

/// The content streams of a page dictionary, decoded and joined with a newline after
/// each. A stream with an unsupported filter is skipped. A stream that the array names
/// again decodes once. The joined content stops at [`MAX_PAGE_CONTENT`] bytes: the last
/// stream is cut there, and the later streams are skipped.
pub(super) fn joined_contents(doc: &Document, page: &Dict) -> Vec<u8> {
    let streams: Vec<&Object> = match doc.get(page, b"Contents") {
        Some(Object::Array(items)) => items.iter().map(|i| doc.resolve(i)).collect(),
        Some(single) => vec![single],
        None => Vec::new(),
    };
    let mut content = Vec::new();
    // The place in `content` of the first copy of each stream; `None` for a stream that
    // does not decode.
    let mut seen: HashMap<*const Stream, Option<(usize, usize)>> = HashMap::new();
    for stream in streams {
        let Object::Stream(stream) = stream else {
            continue;
        };
        if content.len() >= MAX_PAGE_CONTENT {
            break;
        }
        let room = MAX_PAGE_CONTENT - content.len();
        let key: *const Stream = stream;
        match seen.get(&key).copied() {
            Some(None) => continue,
            Some(Some((start, end))) => {
                let end = start + (end - start).min(room);
                content.extend_from_within(start..end);
            }
            None => match doc.decode_stream(stream) {
                Ok(bytes) => {
                    let start = content.len();
                    content.extend_from_slice(&bytes[..bytes.len().min(room)]);
                    seen.insert(key, Some((start, content.len())));
                }
                Err(_) => {
                    seen.insert(key, None);
                    continue;
                }
            },
        }
        content.push(b'\n');
    }
    content
}

pub fn page_content(doc: &Document, cache: &FontCache, page: &Page<'_>) -> PageContent {
    let area = page.area.unwrap_or([0.0, 0.0, 612.0, 792.0]);
    let (view, width, height) = view_matrix(area, page.rotate);
    // After the content budget of the document, a page runs nothing.
    if cache.content_spent() {
        return PageContent {
            width,
            height,
            ..PageContent::default()
        };
    }
    let content = joined_contents(doc, page.dict);
    cache.run_content(content.len());
    let mut interpreter = Interpreter::new(doc, cache, width, height);
    let font = Arc::new(Font::default());
    let state = GraphicsState {
        ctm: view,
        face: Arc::new(font.face.clone()),
        font,
        font_size: 0.0,
        char_spacing: 0.0,
        word_spacing: 0.0,
        horizontal_scaling: 1.0,
        leading: 0.0,
        rise: 0.0,
        render_mode: 0,
    };
    interpreter.run(&content, page.resources, state.clone(), 0);
    interpreter.flush_accent(&state);
    interpreter.flush();
    interpreter.out
}

impl<'d> Interpreter<'d> {
    fn new(doc: &'d Document, cache: &'d FontCache, width: f64, height: f64) -> Interpreter<'d> {
        Interpreter {
            doc,
            cache,
            fonts: HashMap::new(),
            direct_fonts: HashMap::new(),
            faces: HashMap::new(),
            out: PageContent {
                width,
                height,
                ..PageContent::default()
            },
            form_stack: Vec::new(),
            form_runs: 0,
            form_bytes: 0,
            failed_forms: HashSet::new(),
            inline_bytes: 0,
            text_bytes: 0,
            path_points: 0,
            current: None,
            gaps: Vec::new(),
            last_glyph: None,
            pending_accent: None,
            width,
            height,
        }
    }

    fn resource(
        &self,
        resources: Option<&'d Dict>,
        category: &[u8],
        name: &[u8],
    ) -> Option<&'d Object> {
        let category = self.doc.get(resources?, category)?.as_dict()?;
        // An index of a large category: each `Tf` and `Do` must not search every name.
        self.doc.entry(category, name)
    }

    fn face(&mut self, font: &Arc<Font>) -> Arc<FontFace> {
        self.faces
            .entry(Arc::as_ptr(font))
            .or_insert_with(|| Arc::new(font.face.clone()))
            .clone()
    }

    fn flush(&mut self) {
        self.last_glyph = None;
        let gaps = std::mem::take(&mut self.gaps);
        if let Some(mut span) = self.current.take() {
            if gaps.len() >= 2 {
                let joined = join_letter_spacing(&span.text, &gaps);
                // `joined` is the text without some of its spaces.
                let (mut old, mut kept) = (span.text.chars(), joined.chars().peekable());
                span.starts
                    .retain(|_| old.next().is_some_and(|c| kept.next_if_eq(&c).is_some()));
                span.text = joined;
            }
            let trimmed = span.text.trim_end().len();
            let spaces = span.text[trimmed..].chars().count();
            span.text.truncate(trimmed);
            span.text.shrink_to_fit();
            span.starts
                .truncate(span.starts.len().saturating_sub(spaces));
            span.starts.shrink_to_fit();
            if !span.text.is_empty()
                && self.out.spans.len() < MAX_SPANS
                && self.cache.hold(
                    std::mem::size_of::<TextSpan>()
                        + span.text.capacity()
                        + span.starts.capacity() * std::mem::size_of::<f32>(),
                )
            {
                self.out.spans.push(span);
            }
        }
    }

    /// True if a glyph that starts at the view point `(x, y)` is text of the page: it
    /// starts at most [`MAX_OFF_PAGE`] units outside the page. A page of no finite size
    /// keeps each glyph.
    fn near_page(&self, (x, y): (f64, f64)) -> bool {
        let near = |at: f64, side: f64| {
            !side.is_finite()
                || (at >= side.min(0.0) - MAX_OFF_PAGE && at <= side.max(0.0) + MAX_OFF_PAGE)
        };
        near(x, self.width) && near(y, self.height)
    }

    /// The frame coordinates of a view point for a text rotation.
    fn frame(&self, rotation: u16, x: f64, y: f64) -> (f64, f64) {
        match rotation {
            90 => (y, self.width - x),
            180 => (self.width - x, self.height - y),
            270 => (self.height - y, x),
            _ => (x, y),
        }
    }

    /// Adds one glyph: its text, its origin and the origin of the next glyph (view
    /// space), and the text rendering matrix.
    fn glyph(
        &mut self,
        state: &GraphicsState,
        text: &str,
        start: (f64, f64),
        end: (f64, f64),
        trm: &Matrix,
    ) {
        let [a, b, c, d, _, _] = trm.0;
        let advance_len = (a * a + b * b).sqrt();
        let size = (c * c + d * d).sqrt() * state.font.size_scale;
        if !(size.is_finite() && size > 0.01) {
            return;
        }
        if !self.near_page(start) {
            return;
        }
        // The baseline direction, in view space (y down).
        let angle = if b == 0.0 && a > 0.0 {
            0.0
        } else if advance_len > 1e-9 {
            b.atan2(a).to_degrees()
        } else {
            0.0
        };
        let quantized = (angle / 90.0).round() * 90.0;
        let rotation = if (angle - quantized).abs() < 3.0 {
            quantized.rem_euclid(360.0) as u16
        } else {
            1
        };
        let (x0, y0) = self.frame(rotation, start.0, start.1);
        let (x1, _) = self.frame(rotation, end.0, end.1);
        let mut text = std::borrow::Cow::Borrowed(text);
        if let Some(mark) = combining_mark(&text) {
            let center = (x0 + x1) / 2.0;
            // An accent drawn after its letter, over it.
            if let (Some((r, gx0, gx1, gb)), Some(span)) = (self.last_glyph, &mut self.current)
                && r == rotation
                && center >= gx0 - 0.05 * size
                && center <= gx1 + 0.05 * size
                && y0 <= gb + 0.3 * size
                && y0 >= gb - 1.2 * size
                && let Some(letter) = span.text.pop()
            {
                let start = span.starts.pop().map_or(gx0, f64::from);
                span.push(&compose(letter, mark), start);
                return;
            }
            self.flush_accent(state);
            self.pending_accent = Some(PendingAccent {
                text: text.into_owned(),
                mark,
                start,
                end,
                rotation,
                x0,
                x1,
                baseline: y0,
                size,
            });
            return;
        }
        if let Some(accent) = self.pending_accent.take() {
            let center = (accent.x0 + accent.x1) / 2.0;
            let over = accent.rotation == rotation
                && center >= x0 - 0.05 * size
                && center <= x1 + 0.05 * size
                && accent.baseline <= y0 + 0.3 * size
                && accent.baseline >= y0 - 1.2 * size;
            match text.chars().next() {
                Some(letter) if over && letter.is_alphabetic() => {
                    let rest: String = text.chars().skip(1).collect();
                    text = (compose(letter, accent.mark) + &rest).into();
                }
                _ => {
                    self.pending_accent = Some(accent);
                    self.flush_accent(state);
                }
            }
        }
        let invisible = state.render_mode == 3 || state.render_mode == 7;
        let face = state.face.clone();
        if let Some(span) = &mut self.current {
            let same_line = span.rotation == rotation
                && (span.baseline - y0).abs() <= 0.2 * size.min(span.size)
                && (Arc::ptr_eq(&span.face, &face) || span.face == face)
                && (span.size - size).abs() <= 0.05 * size
                && span.invisible == invisible;
            let gap = x0 - span.x1;
            if same_line && gap > -0.3 * size && gap < 2.5 * size {
                if gap > WORD_GAP * size && !span.text.ends_with(' ') && !text.starts_with(' ') {
                    self.gaps.push((span.text.len(), gap / size));
                    span.push(" ", span.x1);
                }
                span.push(&text, x0);
                // A space does not extend the span: the gap to the next span shows it.
                if !text.trim().is_empty() {
                    span.x1 = span.x1.max(x1);
                    self.last_glyph = Some((rotation, x0, x1, y0));
                }
                return;
            }
        }
        self.flush();
        if text.trim().is_empty() {
            return;
        }
        if text.starts_with(' ') {
            text = text.trim_start().to_owned().into();
        }
        self.current = Some(TextSpan {
            starts: starts_at(&text, x0).collect(),
            text: text.into_owned(),
            x0,
            x1: x1.max(x0),
            baseline: y0,
            size,
            face,
            invisible,
            rotation,
        });
        self.last_glyph = Some((rotation, x0, x1, y0));
    }

    /// Adds a waiting accent as a character of its own.
    fn flush_accent(&mut self, state: &GraphicsState) {
        if let Some(accent) = self.pending_accent.take() {
            // The accent is text like any other glyph; it bypasses the accent check.
            self.glyph_plain(state, &accent);
        }
    }

    /// Adds a waiting accent glyph without the accent check.
    fn glyph_plain(&mut self, state: &GraphicsState, accent: &PendingAccent) {
        let (text, start, end, size, rotation) = (
            accent.text.as_str(),
            accent.start,
            accent.end,
            accent.size,
            accent.rotation,
        );
        let (x0, y0) = self.frame(rotation, start.0, start.1);
        let (x1, _) = self.frame(rotation, end.0, end.1);
        let invisible = state.render_mode == 3 || state.render_mode == 7;
        if let Some(span) = &mut self.current
            && span.rotation == rotation
            && (span.baseline - y0).abs() <= 0.2 * size.min(span.size)
            && x0 - span.x1 > -0.3 * size
            && x0 - span.x1 < 2.5 * size
        {
            if x0 - span.x1 > WORD_GAP * size && !span.text.ends_with(' ') {
                span.push(" ", span.x1);
            }
            span.push(text, x0);
            span.x1 = span.x1.max(x1);
            return;
        }
        self.flush();
        self.current = Some(TextSpan {
            starts: starts_at(text, x0).collect(),
            text: text.to_owned(),
            x0,
            x1: x1.max(x0),
            baseline: y0,
            size,
            face: state.face.clone(),
            invisible,
            rotation,
        });
    }

    fn show(&mut self, state: &GraphicsState, tm: &mut Matrix, bytes: &[u8]) {
        if self.text_bytes >= MAX_PAGE_TEXT {
            return;
        }
        state.font.each_code(bytes, |ch| {
            let trm = Matrix([
                state.font_size * state.horizontal_scaling,
                0.0,
                0.0,
                state.font_size,
                0.0,
                state.rise,
            ])
            .then(tm)
            .then(&state.ctm);
            let start = trm.apply(0.0, 0.0);
            let mut advance = ch.width * state.font_size + state.char_spacing;
            if ch.word_space {
                advance += state.word_spacing;
            }
            advance *= state.horizontal_scaling;
            *tm = Matrix([1.0, 0.0, 0.0, 1.0, advance, 0.0]).then(tm);
            let end_matrix = Matrix([1.0, 0.0, 0.0, 1.0, 0.0, state.rise])
                .then(tm)
                .then(&state.ctm);
            let end = end_matrix.apply(0.0, 0.0);
            let text: std::borrow::Cow<'_, str> = if ch
                .text
                .chars()
                .any(|c| c != ' ' && (c.is_whitespace() || c.is_control()))
            {
                ch.text
                    .chars()
                    .map(|c| if c.is_whitespace() { ' ' } else { c })
                    .filter(|c| !c.is_control())
                    .collect::<String>()
                    .into()
            } else {
                ch.text
            };
            if !text.is_empty() && self.text_bytes < MAX_PAGE_TEXT {
                self.text_bytes += text.len();
                self.glyph(state, &text, start, end, &trm);
            }
        });
    }

    fn adjust(&mut self, state: &GraphicsState, tm: &mut Matrix, amount: f64) {
        let tx = -amount / 1000.0 * state.font_size * state.horizontal_scaling;
        *tm = Matrix([1.0, 0.0, 0.0, 1.0, tx, 0.0]).then(tm);
    }

    fn rule(&mut self, points: &[(f64, f64)]) {
        if self.out.rules.len() >= MAX_RULES || points.is_empty() {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &(x, y) in points {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        if (x1 - x0 <= RULE_THICKNESS || y1 - y0 <= RULE_THICKNESS)
            && (x1 - x0).max(y1 - y0) >= 2.0
            && self.cache.hold(std::mem::size_of::<Rule>())
        {
            self.out.rules.push(Rule { x0, y0, x1, y1 });
        }
    }

    fn run(
        &mut self,
        content: &[u8],
        resources: Option<&'d Dict>,
        mut state: GraphicsState,
        depth: usize,
    ) {
        let mut lexer = Lexer::new(content, 0);
        let mut operands: Vec<Object> = Vec::new();
        let mut stack: Vec<GraphicsState> = Vec::new();
        let mut tm = Matrix::IDENTITY;
        let mut line = Matrix::IDENTITY;
        // The subpaths of the current path, in view space.
        let mut path: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut rects: Vec<Vec<(f64, f64)>> = Vec::new();
        // The points of `path` and `rects`, also counted in `self.path_points`.
        let mut points = 0usize;
        while let Some(operator) = lexer.next_operator(&mut operands, MAX_OPERANDS) {
            let number = |i: usize| operands.get(i).and_then(Object::as_f64);
            match operator {
                b"q" => {
                    if stack.len() < 256 {
                        stack.push(state.clone());
                    }
                }
                b"Q" => {
                    if let Some(saved) = stack.pop() {
                        state = saved;
                    }
                }
                b"cm" => {
                    if let Some(m) = Matrix::from_operands(&operands) {
                        state.ctm = m.then(&state.ctm);
                    }
                }
                b"BT" => {
                    tm = Matrix::IDENTITY;
                    line = Matrix::IDENTITY;
                }
                b"ET" => {}
                b"Tc" => state.char_spacing = number(0).unwrap_or(0.0),
                b"Tw" => state.word_spacing = number(0).unwrap_or(0.0),
                b"Tz" => state.horizontal_scaling = number(0).unwrap_or(100.0) / 100.0,
                b"TL" => state.leading = number(0).unwrap_or(0.0),
                b"Ts" => state.rise = number(0).unwrap_or(0.0),
                b"Tr" => state.render_mode = operands.first().and_then(Object::as_int).unwrap_or(0),
                b"Tf" => {
                    if let Some(name) = operands.first().and_then(Object::as_name)
                        && let Some(reference) = self.resource(resources, b"Font", name)
                    {
                        state.font = match reference {
                            Object::Ref(id, _) => self
                                .fonts
                                .entry(*id)
                                .or_insert_with(|| self.cache.get(self.doc, reference))
                                .clone(),
                            // A direct font, by the address of the object in the document,
                            // which stays while the page runs: each `Tf` must not load it
                            // again.
                            _ => self
                                .direct_fonts
                                .entry(std::ptr::from_ref(reference) as usize)
                                .or_insert_with(|| self.cache.get(self.doc, reference))
                                .clone(),
                        };
                        state.face = self.face(&state.font);
                    }
                    state.font_size = number(1).unwrap_or(0.0);
                }
                b"Td" | b"TD" => {
                    let (tx, ty) = (number(0).unwrap_or(0.0), number(1).unwrap_or(0.0));
                    if operator == b"TD" {
                        state.leading = -ty;
                    }
                    line = Matrix([1.0, 0.0, 0.0, 1.0, tx, ty]).then(&line);
                    tm = line;
                }
                b"Tm" => {
                    if let Some(m) = Matrix::from_operands(&operands) {
                        line = m;
                        tm = m;
                    }
                }
                b"T*" => {
                    line = Matrix([1.0, 0.0, 0.0, 1.0, 0.0, -state.leading]).then(&line);
                    tm = line;
                }
                b"Tj" => {
                    if let Some(bytes) = operands.last().and_then(Object::as_bytes) {
                        self.show(&state, &mut tm, bytes);
                    }
                }
                b"'" | b"\"" => {
                    if operator == b"\"" {
                        state.word_spacing = number(0).unwrap_or(state.word_spacing);
                        state.char_spacing = number(1).unwrap_or(state.char_spacing);
                    }
                    line = Matrix([1.0, 0.0, 0.0, 1.0, 0.0, -state.leading]).then(&line);
                    tm = line;
                    if let Some(bytes) = operands.last().and_then(Object::as_bytes) {
                        self.show(&state, &mut tm, bytes);
                    }
                }
                b"TJ" => {
                    let items = operands
                        .last()
                        .and_then(Object::as_array)
                        .unwrap_or_default();
                    for item in items {
                        match item {
                            Object::String(bytes) => self.show(&state, &mut tm, bytes),
                            other => {
                                if let Some(n) = other.as_f64() {
                                    self.adjust(&state, &mut tm, n);
                                }
                            }
                        }
                    }
                }
                b"Do" => {
                    let Some(name) = operands.first().and_then(Object::as_name) else {
                        continue;
                    };
                    let reference = self.resource(resources, b"XObject", name);
                    let id = match reference {
                        Some(Object::Ref(id, _)) => Some(*id),
                        _ => None,
                    };
                    let Some(Object::Stream(stream)) = reference.map(|r| self.doc.resolve(r))
                    else {
                        continue;
                    };
                    match stream.dict.get(b"Subtype").and_then(Object::as_name) {
                        Some(b"Image") => {
                            if let Some(id) = id {
                                self.place(ImageSource::XObject(id), &state.ctm);
                            }
                        }
                        Some(b"Form") if depth < MAX_FORM_DEPTH => {
                            let pointer: *const Stream = stream;
                            if self.form_stack.contains(&pointer)
                                || self.form_runs >= MAX_FORM_RUNS
                                || self.form_bytes >= MAX_FORM_BYTES
                                || self.failed_forms.contains(&pointer)
                                || self.cache.content_spent()
                                || !self.cache.take_form_run()
                            {
                                continue;
                            }
                            match self.doc.decode_stream(stream) {
                                Err(_) => {
                                    self.failed_forms.insert(pointer);
                                }
                                Ok(data) => {
                                    self.form_bytes = self.form_bytes.saturating_add(data.len());
                                    self.cache.run_content(data.len());
                                    let form_resources = self
                                        .doc
                                        .get(&stream.dict, b"Resources")
                                        .and_then(Object::as_dict)
                                        .or(resources);
                                    let mut inner = state.clone();
                                    if let Some(m) = self
                                        .doc
                                        .get(&stream.dict, b"Matrix")
                                        .and_then(Object::as_array)
                                        .and_then(Matrix::from_operands)
                                    {
                                        inner.ctm = m.then(&state.ctm);
                                    }
                                    self.form_runs += 1;
                                    self.form_stack.push(pointer);
                                    self.run(&data, form_resources, inner, depth + 1);
                                    self.form_stack.pop();
                                }
                            }
                        }
                        _ => {}
                    }
                }
                b"BI" => {
                    // The data is copied only while the page and the document have room
                    // for it; the lexer skips it in any case.
                    if let Some((dict, data)) = inline_image(&mut lexer)
                        && self.out.images.len() < MAX_IMAGES
                        && self.inline_bytes.saturating_add(data.len()) <= MAX_INLINE_IMAGE_BYTES
                        && self.cache.hold(
                            std::mem::size_of::<(Dict, Vec<u8>)>() + dict_size(&dict) + data.len(),
                        )
                    {
                        self.inline_bytes += data.len();
                        let index = self.out.inline_images.len();
                        self.out.inline_images.push((dict, data.to_vec()));
                        self.place(ImageSource::Inline(index), &state.ctm);
                    }
                }
                b"m" => {
                    if let (Some(x), Some(y)) = (number(0), number(1))
                        && self.path_points < MAX_PATH_POINTS
                    {
                        path.push(vec![state.ctm.apply(x, y)]);
                        points += 1;
                        self.path_points += 1;
                    }
                }
                b"l" => {
                    if let (Some(x), Some(y), Some(sub)) = (number(0), number(1), path.last_mut()) {
                        if self.path_points < MAX_PATH_POINTS {
                            sub.push(state.ctm.apply(x, y));
                            points += 1;
                            self.path_points += 1;
                        } else if let Some(last) = sub.last_mut() {
                            // A path with more points than the limit is not a rule.
                            *last = (f64::NAN, f64::NAN);
                        }
                    }
                }
                b"c" | b"v" | b"y" => {
                    // A curve is not a rule: the subpath gets a point far off.
                    if let Some(sub) = path.last_mut() {
                        if self.path_points + 2 <= MAX_PATH_POINTS {
                            let n = operands.len();
                            if let (Some(x), Some(y)) =
                                (number(n.wrapping_sub(2)), number(n.wrapping_sub(1)))
                            {
                                sub.push(state.ctm.apply(x, y));
                                points += 1;
                                self.path_points += 1;
                            }
                            sub.push((f64::NAN, f64::NAN));
                            points += 1;
                            self.path_points += 1;
                        } else if let Some(last) = sub.last_mut() {
                            *last = (f64::NAN, f64::NAN);
                        }
                    }
                }
                b"re" => {
                    if let (Some(x), Some(y), Some(w), Some(h)) =
                        (number(0), number(1), number(2), number(3))
                        && self.path_points + 4 <= MAX_PATH_POINTS
                    {
                        points += 4;
                        self.path_points += 4;
                        rects.push(vec![
                            state.ctm.apply(x, y),
                            state.ctm.apply(x + w, y),
                            state.ctm.apply(x + w, y + h),
                            state.ctm.apply(x, y + h),
                        ]);
                    }
                }
                b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" => {
                    for sub in path.drain(..).chain(rects.drain(..)) {
                        if sub.len() >= 2 && sub.iter().all(|(x, y)| x.is_finite() && y.is_finite())
                        {
                            self.rule(&sub);
                        }
                    }
                    self.path_points = self.path_points.saturating_sub(points);
                    points = 0;
                }
                b"n" => {
                    path.clear();
                    rects.clear();
                    self.path_points = self.path_points.saturating_sub(points);
                    points = 0;
                }
                _ => {}
            }
        }
        self.path_points = self.path_points.saturating_sub(points);
    }

    fn place(&mut self, source: ImageSource, ctm: &Matrix) {
        let corners = [
            ctm.apply(0.0, 0.0),
            ctm.apply(1.0, 0.0),
            ctm.apply(0.0, 1.0),
            ctm.apply(1.0, 1.0),
        ];
        let x0 = corners.iter().map(|p| p.0).fold(f64::MAX, f64::min);
        let x1 = corners.iter().map(|p| p.0).fold(f64::MIN, f64::max);
        let y0 = corners.iter().map(|p| p.1).fold(f64::MAX, f64::min);
        let y1 = corners.iter().map(|p| p.1).fold(f64::MIN, f64::max);
        if [x0, x1, y0, y1].iter().all(|v| v.is_finite())
            && self.out.images.len() < MAX_IMAGES
            && self.cache.hold(std::mem::size_of::<PlacedImage>())
        {
            self.out.images.push(PlacedImage {
                source,
                x0,
                y0,
                x1,
                y1,
            });
        }
    }
}

/// The bytes that `object` holds in memory, with the objects in it.
fn object_size(object: &Object) -> usize {
    std::mem::size_of::<Object>()
        + match object {
            Object::String(bytes) | Object::Name(bytes) => bytes.len(),
            Object::Array(items) => items.iter().map(object_size).sum(),
            Object::Dict(dict) => dict_size(dict),
            Object::Stream(stream) => dict_size(&stream.dict) + stream.data.len(),
            _ => 0,
        }
}

fn dict_size(dict: &Dict) -> usize {
    dict.0
        .iter()
        .map(|(key, value)| std::mem::size_of::<Vec<u8>>() + key.len() + object_size(value))
        .sum()
}

/// The end mark of the data of an inline image whose first filter is an ASCII filter.
fn ascii_end_mark(dict: &Dict) -> Option<&'static [u8]> {
    let filter = match dict.get(b"F").or_else(|| dict.get(b"Filter"))? {
        Object::Array(filters) => filters.first()?,
        filter => filter,
    };
    match filter.as_name()? {
        b"AHx" | b"ASCIIHexDecode" => Some(b">"),
        b"A85" | b"ASCII85Decode" => Some(b"~>"),
        _ => None,
    }
}

/// Reads an inline image after its `BI` operator: the dictionary up to `ID`, then the
/// data up to `EI`. White space comes before `EI`, or the end mark of an ASCII filter.
pub(super) fn inline_image<'a>(lexer: &mut Lexer<'a>) -> Option<(Dict, &'a [u8])> {
    let mut dict = Dict::default();
    loop {
        let token = lexer.next_token()?.ok()?;
        match token {
            Token::Keyword(b"ID") => break,
            Token::Name(key) => {
                let value_token = lexer.next_token()?.ok()?;
                let value = lexer.object_from(value_token, 1).ok()?;
                lexer.keep_item(&mut dict.0, (key, value));
            }
            _ => return None,
        }
    }
    let end_mark = ascii_end_mark(&dict);
    let data = lexer.data;
    let start = lexer.pos + 1;
    let mut i = start;
    while i + 2 <= data.len() {
        if &data[i..i + 2] == b"EI" && data.get(i + 2).is_none_or(|&b| !is_regular(b)) {
            let end = if is_whitespace(data[i - 1]) {
                Some(start.max(i - 1))
            } else {
                end_mark
                    .is_some_and(|mark| data[start..i].ends_with(mark))
                    .then_some(i)
            };
            if let Some(end) = end {
                lexer.pos = i + 2;
                return Some((dict, &data[start..end]));
            }
        }
        i += 1;
    }
    lexer.pos = data.len();
    None
}

#[cfg(test)]
#[path = "content_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "content_resource_lookup_and_form_budget_tests.rs"]
mod content_resource_lookup_and_form_budget_tests;

#[cfg(test)]
#[path = "content_off_page_glyphs_tests.rs"]
mod content_off_page_glyphs_tests;
