//! The sample book of read-along audio: an EPUB 3 with media overlays that we make
//! (`docs/build-and-test.md`, "The sample books").
//!
//! The book is in English and has two chapters. Each heading and each sentence is a `span`
//! or a heading with an ID, and is one `par` of the SMIL file of its chapter. Each chapter
//! has one audio file, a PCM WAVE file at 22,050 Hz, and the clips of the pars follow each
//! other in it with no gap. An edition in AAC (in MP4) or in MP3 has the same audio in that
//! format ([`Audio`]): for the tone, the files of `data/narration`, which
//! `ryn-make-fixtures --narration-audio` makes with `afconvert` and `lame`.
//! The package has `media:duration` for each SMIL file and for the book, and
//! `media:active-class`. The text is synthetic.
//!
//! The tests use the tone, because its bytes are the same on every run. After a change of
//! the tone, run `cargo run -p ryn-fixtures --bin ryn-make-fixtures -- --narration-audio
//! crates/ryn-fixtures/data/narration` on macOS.
//!
//! The narration is a tone for each part ([`Voice::Tone`], the tests), or espeak-ng
//! ([`Voice::Espeak`], the checks in the VM). The owner allows espeak-ng as a separate
//! program (`docs/reading/listening.md`).

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use ryn_parse::wav::Wav;

/// The title of the sample book.
pub const TITLE: &str = "The Night Crossing";

/// The author of the sample book.
pub const AUTHOR: &str = "Wren Ashdown";

/// The sample rate of the audio files.
pub const RATE: u32 = 22_050;

/// The silence after each part, in seconds. It belongs to the clip of the part, so the
/// clips of a chapter follow each other with no gap.
const GAP: f32 = 0.35;

/// The text of the two chapters: the heading, then paragraphs of sentences. The text is
/// synthetic.
const CHAPTERS: [(&str, &[&[&str]]); 2] = [
    (
        "The Harbour at Dusk",
        &[
            &[
                "The ferry left the harbour as the last light faded from the hills.",
                "Mara stood at the rail and watched the town grow small behind her.",
                "Gulls followed the wake for a while and then turned back to the shore.",
                "A bell rang twice somewhere below the deck.",
            ],
            &[
                "The wind was cold, and it smelled of salt and diesel.",
                "She pulled her coat closer and counted the lights along the quay.",
                "There were eleven, and one of them blinked as if it could not decide.",
            ],
            &[
                "Her grandfather had made this crossing every week for forty years.",
                "He used to say that the sea kept its own calendar.",
                "Some nights it was a road, and some nights it was a wall.",
                "Tonight it looked like a sheet of dark glass.",
            ],
            &[
                "A man in a yellow jacket walked along the deck with a lamp.",
                "He checked each lifeboat and tapped its cover with his knuckles.",
                "When he passed Mara, he nodded and said that the weather would hold.",
            ],
            &[
                "Inside, the cabin was warm and smelled of tea and wet wool.",
                "A child slept across two seats with a map folded under her cheek.",
                "An old couple shared a newspaper, one page each, without a word.",
                "Mara found a seat by the window and opened her notebook.",
            ],
            &[
                "She wrote the time, the wind, and the colour of the water.",
                "It was a habit she had taken from her grandfather's logbooks.",
                "His notes were short, and they were never wrong.",
            ],
            &[
                "Halfway across, the engines slowed to a low and steady hum.",
                "The island lighthouse came into view, a white flash every ten seconds.",
                "Mara counted the seconds between the flashes and smiled.",
                "Ten, every time, just as the logbook said.",
            ],
        ],
    ),
    (
        "The Island Light",
        &[
            &[
                "The ferry reached the island a little after nine.",
                "A single lamp burned above the door of the harbour office.",
                "Mara carried her bag up the slipway and onto the stones of the pier.",
            ],
            &[
                "The keeper of the light was waiting for her at the gate.",
                "She held out a ring of keys and said that the stair had two hundred steps.",
                "Mara said that she knew, and that she had counted them as a child.",
            ],
        ],
    ),
];

/// The voice of the narration.
#[derive(Debug, Clone, PartialEq)]
pub enum Voice {
    /// A tone for each part, as long as the part would take to read aloud: the same bytes
    /// on every computer.
    Tone,
    /// The program espeak-ng at this path reads each part.
    Espeak(PathBuf),
}

/// The format of the audio files of the book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audio {
    /// PCM WAVE, 16-bit mono at [`RATE`].
    Wav,
    /// AAC in MP4 (a core media type of EPUB 3).
    Aac,
    /// MP3 (a core media type of EPUB 3).
    Mp3,
}

impl Audio {
    /// The extension of the audio files.
    pub fn extension(self) -> &'static str {
        match self {
            Audio::Wav => "wav",
            Audio::Aac => "m4a",
            Audio::Mp3 => "mp3",
        }
    }

    /// The media type of the manifest items of the audio files.
    pub fn media_type(self) -> &'static str {
        match self {
            Audio::Wav => "audio/wav",
            Audio::Aac => "audio/mp4",
            Audio::Mp3 => "audio/mpeg",
        }
    }
}

/// One part of the narration: its chapter (0 or 1), the ID of its element, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub chapter: usize,
    pub id: String,
    pub text: String,
    pub heading: bool,
}

/// The parts of the narration in reading order.
pub fn parts() -> Vec<Part> {
    let mut parts = Vec::new();
    for (c, (heading, paragraphs)) in CHAPTERS.iter().enumerate() {
        parts.push(Part {
            chapter: c,
            id: format!("c{}h", c + 1),
            text: (*heading).to_owned(),
            heading: true,
        });
        let mut n = 0;
        for paragraph in *paragraphs {
            for sentence in *paragraph {
                n += 1;
                parts.push(Part {
                    chapter: c,
                    id: format!("c{}s{n}", c + 1),
                    text: (*sentence).to_owned(),
                    heading: false,
                });
            }
        }
    }
    parts
}

/// The samples (-1 to 1, at [`RATE`]) of the tone of part `index` with the text `text`:
/// 0.06 s for each character, at least 0.6 s, with a fade in and out of 15 ms.
fn tone(index: usize, text: &str) -> Vec<f32> {
    let seconds = (text.chars().count() as f32 * 0.06).max(0.6);
    let len = (seconds * RATE as f32) as usize;
    let frequency = 220.0 + 30.0 * (index % 8) as f32;
    let fade = (0.015 * RATE as f32) as usize;
    (0..len)
        .map(|i| {
            let edge = i.min(len - 1 - i).min(fade) as f32 / fade as f32;
            let t = i as f32 / RATE as f32;
            0.25 * edge * (std::f32::consts::TAU * frequency * t).sin()
        })
        .collect()
}

/// The samples of espeak-ng reading `text`, at [`RATE`]. espeak-ng writes a WAVE file to
/// its standard output, with a data size that runs past the end of the stream.
fn espeak(program: &Path, text: &str) -> Result<Vec<f32>, String> {
    let output = std::process::Command::new(program)
        .args(["-v", "en-gb", "-s", "160", "--stdout"])
        .arg(text)
        .output()
        .map_err(|e| format!("espeak-ng does not start: {e}"))?;
    if !output.status.success() {
        return Err(format!("espeak-ng failed: {}", output.status));
    }
    let wav = Wav::parse(&output.stdout)?;
    if wav.rate() != RATE {
        return Err(format!("espeak-ng wrote {} Hz, not {RATE} Hz", wav.rate()));
    }
    Ok(wav.clip(0, None))
}

/// A PCM WAVE file of 16-bit mono samples at [`RATE`].
fn wave(samples: &[f32]) -> Vec<u8> {
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes())
        .collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend(b"RIFF");
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

/// The time of `samples` at [`RATE`] in milliseconds.
fn ms(samples: usize) -> u64 {
    (samples as u64 * 1_000 + u64::from(RATE) / 2) / u64::from(RATE)
}

/// A clock value: the full form ("0:00:03.250") for even parts, a timecount ("3.25s")
/// for odd parts, so the book has both forms.
fn clock(ms: u64, odd: bool) -> String {
    if odd {
        format!("{}.{:03}s", ms / 1_000, ms % 1_000)
    } else {
        format!(
            "{}:{:02}:{:02}.{:03}",
            ms / 3_600_000,
            ms / 60_000 % 60,
            ms / 1_000 % 60,
            ms % 1_000
        )
    }
}

/// The clips of one chapter: the ID of each part with its start and end in milliseconds.
pub type Clips = Vec<(String, u64, u64)>;

/// The audio file of each chapter and the clips of its parts.
fn narrate(voice: &Voice) -> Result<Vec<(Vec<u8>, Clips)>, String> {
    let mut chapters = Vec::new();
    let all = parts();
    for c in 0..CHAPTERS.len() {
        let mut samples: Vec<f32> = Vec::new();
        let mut clips = Vec::new();
        for (index, part) in all.iter().enumerate().filter(|(_, p)| p.chapter == c) {
            let begin = samples.len();
            samples.extend(match voice {
                Voice::Tone => tone(index, &part.text),
                Voice::Espeak(program) => espeak(program, &part.text)?,
            });
            samples.extend(std::iter::repeat_n(0.0, (GAP * RATE as f32) as usize));
            clips.push((part.id.clone(), ms(begin), ms(samples.len())));
        }
        chapters.push((wave(&samples), clips));
    }
    Ok(chapters)
}

fn smil(chapter: usize, clips: &Clips, audio: Audio) -> String {
    let extension = audio.extension();
    let n = chapter + 1;
    let pars: String = clips
        .iter()
        .enumerate()
        .map(|(i, (id, begin, end))| {
            let odd = i % 2 == 1;
            format!(
                "   <par id=\"p{n}-{i}\">\n    <text src=\"../text/chapter{n}.xhtml#{id}\"/>\n    \
                 <audio src=\"../audio/chapter{n}.{extension}\" clipBegin=\"{}\" clipEnd=\"{}\"/>\n   </par>\n",
                clock(*begin, odd),
                clock(*end, odd)
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <smil xmlns=\"http://www.w3.org/ns/SMIL\" xmlns:epub=\"http://www.idpf.org/2007/ops\" version=\"3.0\">\n\
         <body>\n  <seq id=\"seq{n}\" epub:textref=\"../text/chapter{n}.xhtml\" epub:type=\"bodymatter chapter\">\n\
         {pars}  </seq>\n </body>\n</smil>\n"
    )
}

fn chapter_document(chapter: usize) -> String {
    let all = parts();
    let mut body = String::from("<section epub:type=\"chapter\" role=\"doc-chapter\">\n");
    let (title, paragraphs) = CHAPTERS[chapter];
    let mut ids = all.iter().filter(|p| p.chapter == chapter);
    if let Some(heading) = ids.next() {
        body.push_str(&format!("<h1 id=\"{}\">{title}</h1>\n", heading.id));
    }
    for paragraph in paragraphs {
        let spans: Vec<String> = paragraph
            .iter()
            .filter_map(|text| {
                ids.next()
                    .map(|part| format!("<span id=\"{}\">{text}</span>", part.id))
            })
            .collect();
        body.push_str(&format!("<p>{}</p>\n", spans.join(" ")));
    }
    body.push_str("</section>\n");
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>{title}</title><link rel=\"stylesheet\" type=\"text/css\" href=\"../styles/book.css\"/></head>\n\
         <body>\n{body}</body>\n</html>\n"
    )
}

fn nav() -> String {
    let items: String = CHAPTERS
        .iter()
        .enumerate()
        .map(|(i, (title, _))| {
            format!(
                "<li><a href=\"text/chapter{}.xhtml\">{title}</a></li>\n",
                i + 1
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>Contents</title></head>\n<body>\n\
         <nav epub:type=\"toc\" id=\"toc\"><h1>Contents</h1>\n<ol>\n{items}</ol>\n</nav>\n</body>\n</html>\n"
    )
}

fn package(chapters: &[(Vec<u8>, Clips)], audio: Audio) -> String {
    let (extension, media_type) = (audio.extension(), audio.media_type());
    let duration = |clips: &Clips| clips.last().map_or(0, |c| c.2);
    let total: u64 = chapters.iter().map(|(_, clips)| duration(clips)).sum();
    let mut manifest = String::new();
    let mut durations = String::new();
    let mut spine = String::new();
    for (i, (_, clips)) in chapters.iter().enumerate() {
        let n = i + 1;
        manifest.push_str(&format!(
            "    <item id=\"c{n}\" href=\"text/chapter{n}.xhtml\" media-type=\"application/xhtml+xml\" media-overlay=\"mo{n}\"/>\n\
             \x20   <item id=\"mo{n}\" href=\"smil/chapter{n}.smil\" media-type=\"application/smil+xml\"/>\n\
             \x20   <item id=\"a{n}\" href=\"audio/chapter{n}.{extension}\" media-type=\"{media_type}\"/>\n"
        ));
        durations.push_str(&format!(
            "<meta property=\"media:duration\" refines=\"#mo{n}\">{}</meta>\n",
            clock(duration(clips), false)
        ));
        spine.push_str(&format!("    <itemref idref=\"c{n}\"/>\n"));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\" xml:lang=\"en\">\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         <dc:identifier id=\"uid\">urn:uuid:5a1e0b0c-7d2f-4c1e-9a3b-000000000c0c</dc:identifier>\n\
         <dc:title>{TITLE}</dc:title>\n<dc:creator>{AUTHOR}</dc:creator>\n<dc:language>en</dc:language>\n\
         <meta property=\"dcterms:modified\">2026-11-20T00:00:00Z</meta>\n\
         <meta property=\"media:duration\">{}</meta>\n{durations}\
         <meta property=\"media:active-class\">-epub-media-overlay-active</meta>\n\
         </metadata>\n<manifest>\n\
         <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
         <item id=\"css\" href=\"styles/book.css\" media-type=\"text/css\"/>\n\
         {manifest}</manifest>\n<spine>\n{spine}</spine>\n</package>\n",
        clock(total, false)
    )
}

const CSS: &str = "p { margin: 0; text-indent: 1.5em }\n\
                   h1 { text-indent: 0 }\n\
                   .-epub-media-overlay-active { background-color: #fde68a }\n";

/// The files of the book with PCM WAVE audio: the path in the archive and the bytes,
/// `mimetype` first.
pub fn files(voice: &Voice) -> Result<Vec<(String, Vec<u8>)>, String> {
    files_in(voice, Audio::Wav)
}

/// The files of the book with its audio in the format `audio`: the path in the archive and
/// the bytes, `mimetype` first. The tone comes from the files of `data/narration`; espeak-ng
/// is encoded with the tool of the system ([`encode`]).
pub fn files_in(voice: &Voice, audio: Audio) -> Result<Vec<(String, Vec<u8>)>, String> {
    let chapters = narrate(voice)?;
    let mut files = vec![
        ("mimetype".to_owned(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".to_owned(),
            b"<?xml version=\"1.0\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n</container>\n".to_vec(),
        ),
        ("OEBPS/content.opf".to_owned(), package(&chapters, audio).into_bytes()),
        ("OEBPS/nav.xhtml".to_owned(), nav().into_bytes()),
        ("OEBPS/styles/book.css".to_owned(), CSS.as_bytes().to_vec()),
    ];
    for (i, (wav, clips)) in chapters.into_iter().enumerate() {
        let n = i + 1;
        files.push((
            format!("OEBPS/text/chapter{n}.xhtml"),
            chapter_document(i).into_bytes(),
        ));
        files.push((
            format!("OEBPS/smil/chapter{n}.smil"),
            smil(i, &clips, audio).into_bytes(),
        ));
        let bytes = match (voice, tone_file(audio, i)) {
            (_, None) => wav,
            (Voice::Tone, Some(bytes)) => bytes.to_vec(),
            (Voice::Espeak(_), Some(_)) => encode(audio, &wav)?,
        };
        files.push((
            format!("OEBPS/audio/chapter{n}.{}", audio.extension()),
            bytes,
        ));
    }
    Ok(files)
}

/// The EPUB file of the sample book with PCM WAVE audio, read by `voice`.
pub fn epub(voice: &Voice) -> Result<Vec<u8>, String> {
    epub_in(voice, Audio::Wav)
}

/// The EPUB file of the sample book with its audio in the format `audio`, read by `voice`.
pub fn epub_in(voice: &Voice, audio: Audio) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let deflated = crate::zip_options();
    for (path, bytes) in files_in(voice, audio)? {
        let options = if path == "mimetype" { stored } else { deflated };
        zip.start_file(path, options).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

/// The PCM WAVE file of the tone of each chapter: the input of the files of
/// `data/narration` (`ryn-make-fixtures --narration-audio`).
pub fn tone_waves() -> Vec<Vec<u8>> {
    narrate(&Voice::Tone)
        .map(|chapters| chapters.into_iter().map(|(wav, _)| wav).collect())
        .unwrap_or_default()
}

/// The audio file of chapter `chapter` (0 or 1) read by the tone, in the format `audio`:
/// the files of `data/narration`. `None` for PCM WAVE, which the fixture makes itself.
pub fn tone_file(audio: Audio, chapter: usize) -> Option<&'static [u8]> {
    let files: [&'static [u8]; 2] = match audio {
        Audio::Wav => return None,
        Audio::Aac => [
            include_bytes!("../data/narration/tone-chapter1.m4a"),
            include_bytes!("../data/narration/tone-chapter2.m4a"),
        ],
        Audio::Mp3 => [
            include_bytes!("../data/narration/tone-chapter1.mp3"),
            include_bytes!("../data/narration/tone-chapter2.mp3"),
        ],
    };
    files.get(chapter).copied()
}

/// The PCM WAVE file `wav` in the format `audio`, encoded by a tool of the system as a black
/// box: `afconvert` (macOS) for AAC in MP4, `lame` for MP3. Mono, at about 16 kbit/s.
pub fn encode(audio: Audio, wav: &[u8]) -> Result<Vec<u8>, String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let input = dir.path().join("in.wav");
    let output = dir.path().join(format!("out.{}", audio.extension()));
    std::fs::write(&input, wav).map_err(|e| e.to_string())?;
    let mut command = match audio {
        Audio::Wav => return Ok(wav.to_vec()),
        Audio::Aac => {
            let mut c = std::process::Command::new("afconvert");
            c.args(["-f", "m4af", "-d", "aac", "-b", "16000"]);
            c
        }
        Audio::Mp3 => {
            let mut c = std::process::Command::new("lame");
            // Variable bit rate: its first frame holds the LAME tag with the encoder delay. A
            // frame of a low constant bit rate is too small for the tag.
            c.args(["--quiet", "-m", "m", "-V", "9"]);
            c
        }
    };
    let status = command
        .arg(&input)
        .arg(&output)
        .status()
        .map_err(|e| format!("the encoder of {audio:?} does not start: {e}"))?;
    if !status.success() {
        return Err(format!("the encoder of {audio:?} failed: {status}"));
    }
    std::fs::read(&output).map_err(|e| e.to_string())
}

/// The clips of each chapter of the book read by `voice`: the ID of each part with its
/// start and end in milliseconds. The tests compare the marks of the reader with them.
pub fn clips(voice: &Voice) -> Result<Vec<Clips>, String> {
    Ok(narrate(voice)?
        .into_iter()
        .map(|(_, clips)| clips)
        .collect())
}

#[cfg(test)]
#[path = "narration_tests.rs"]
mod tests;
