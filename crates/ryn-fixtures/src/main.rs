//! Writes synthetic fixtures to a folder.
//!
//! Usage:
//! - `ryn-make-fixtures <folder>` writes the standard calibre library.
//! - `ryn-make-fixtures --kobo <folder>` writes a Kobo device root that holds books of the
//!   standard library, as calibre would have put them there.
//! - `ryn-make-fixtures --structure-book <file>` writes the sample book of the structure of a
//!   page (`ryn_fixtures::structure`), an EPUB 3. In the macOS VM, `tools/readwyn-vm deploy`
//!   copies `/tmp/ryn-make-fixtures`: run `tart exec readwyn-vm /tmp/ryn-make-fixtures
//!   --structure-book /tmp/structure.epub` and `tools/readwyn-vm check add-to "My library"
//!   /tmp/structure.epub`. In a Linux VM, push the file and run `tools/readwyn-linux run
//!   /tmp/readwyn /tmp/structure.epub`.
//! - `ryn-make-fixtures --claims-books <folder>` writes the two sample books of the
//!   accessibility claims (`ryn_fixtures::claims`): `with-claims.epub` and
//!   `without-claims.epub`.
//! - `ryn-make-fixtures --narration-book [--tone] [--aac | --mp3] <file>` writes the sample
//!   book of read-along audio (`ryn_fixtures::narration`), an EPUB 3 with media overlays,
//!   read by espeak-ng, or by a tone with `--tone` or without espeak-ng. Its audio is PCM
//!   WAVE, or AAC in MP4 with `--aac`, or MP3 with `--mp3`. AAC needs `afconvert` (macOS),
//!   and MP3 needs `lame`, for espeak-ng.
//! - `ryn-make-fixtures --narration-audio <folder>` writes the tone of each chapter of that
//!   book in AAC and in MP3: the files of `crates/ryn-fixtures/data/narration`.

use std::path::{Path, PathBuf};

use ryn_fixtures::calibre::standard_books;
use ryn_fixtures::kobo::{
    CalibreDeviceEntry, KoboBook, KoboHighlight, write_calibre_device_files, write_device,
};

fn kobo(folder: &Path) {
    let books = standard_books();
    let on_device = |id: i64| books.iter().find(|b| b.id == id).expect("a standard book");
    let mut device = Vec::new();
    let mut entries = Vec::new();
    // Book ID, read status, percent, last read, time spent, rating.
    let reading = [
        (
            1,
            2,
            100,
            "2024-03-01T20:15:00Z",
            36000,
            Some((5, "2024-03-02T08:00:00Z")),
        ),
        (2, 1, 70, "2024-08-01T10:00:00Z", 9000, None),
        (4, 1, 5, "2024-04-01T00:00:00Z", 600, None),
        (
            7,
            2,
            100,
            "2024-08-15T21:00:00Z",
            20000,
            Some((4, "2024-08-16T09:00:00Z")),
        ),
        (9, 1, 25, "2024-08-02T10:00:00Z", 1800, None),
    ];
    for (id, status, percent, last_read, spent, rating) in reading {
        let book = on_device(id);
        // calibre's default Kobo path: author sort/title - authors. Piranesi went over
        // as a KEPUB.
        let extension = if id == 7 { "kepub.epub" } else { "epub" };
        let lpath = format!("{}/{}.{extension}", book.spec.authors[0], book.file_stem);
        let mut kobo = KoboBook::new(&lpath, &book.spec.title, &book.spec.authors[0]);
        kobo.read_status = status;
        kobo.percent_read = percent;
        kobo.date_last_read = Some(last_read.to_owned());
        kobo.time_spent_reading = spent;
        kobo.rating = rating.map(|(r, at)| (r, at.to_owned()));
        if id == 1 {
            kobo.chapters = vec![
                ("text/chapter1.xhtml".into(), Some("Book One: Dune".into())),
                (
                    "text/chapter2.xhtml".into(),
                    Some("Book Two: Muad'Dib".into()),
                ),
            ];
            let mut litany = KoboHighlight::new(
                "dune-1",
                "text/chapter1.xhtml",
                "I must not fear. Fear is the mind-killer.",
                Some("The litany against fear.\nRead it again before the exam."),
            );
            litany.chapter_progress = 0.3;
            litany.start = Some(("kobo.2.1".into(), 0));
            litany.end = Some(("kobo.2.2".into(), 24));
            let mut spice = KoboHighlight::new(
                "dune-2",
                "text/chapter2.xhtml#p12",
                "The spice must flow.",
                None,
            );
            spice.chapter_progress = 0.6;
            spice.created = "2025-04-02T08:00:00.000".to_owned();
            spice.start = Some(("kobo.1.2".into(), 0));
            spice.end = Some(("kobo.1.2".into(), 20));
            // The device copy is a KEPUB, so the highlights have surrounding text.
            let mut spec =
                ryn_fixtures::books::BookSpec::new(&book.spec.title, &book.spec.authors[0]);
            spec.chapters = vec![
                vec![
                    "The test began at dawn. The old woman waited by the door.".into(),
                    "I must not fear. Fear is the mind-killer.".into(),
                    "He said the words again. The pain faded.".into(),
                ],
                vec!["The desert was quiet. The spice must flow. The guild agreed.".into()],
            ];
            spec.page_breaks = vec![(0, 1, "14".into()), (1, 0, "27".into())];
            spec.footnotes = vec![(0, 1, "The litany is said to calm the mind.".into())];
            kobo.file = Some(ryn_fixtures::books::kepub(&spec, ""));
            kobo.highlights = vec![spice, litany];
        }
        if id == 7 {
            // The KEPUB of the library's own EPUB, as Kobo or calibre makes it, with
            // highlights at exact span positions. They anchor in the library EPUB, so the
            // reader shows them in place.
            let spec = &book.spec;
            kobo.opf_folder = Some("OEBPS".into());
            kobo.file = Some(ryn_fixtures::books::kepub(spec, "OEBPS"));
            kobo.chapters = spec
                .toc
                .iter()
                .map(|(c, title)| (format!("text/chapter{}.xhtml", c + 1), Some(title.clone())))
                .collect();
            let spans = ryn_fixtures::books::kepub_spans(&spec.chapters[0]);
            let sentence = |paragraph: usize, sentence: usize| {
                let (id, text) = spans[paragraph][sentence].clone();
                let text = text.trim_end().to_owned();
                let end = text.chars().count() as u32;
                (id, text, end)
            };
            // One highlight in each colour of a Kobo Libra Colour (Color 0 to 3).
            let mut highlights = Vec::new();
            for (n, (paragraph, index, note, color)) in [
                (0, 1, None, 0),
                (2, 0, Some("The tide tables are in the second notebook."), 1),
                (5, 1, None, 2),
                (7, 2, Some("Count the statues again."), 3),
            ]
            .into_iter()
            .enumerate()
            {
                let (span, text, end) = sentence(paragraph, index);
                let mut highlight = KoboHighlight::new(
                    &format!("piranesi-{}", n + 1),
                    "text/chapter1.xhtml",
                    &text,
                    note,
                );
                highlight.chapter_progress = 0.1 + 0.1 * n as f64;
                highlight.created = format!("2025-05-0{}T09:00:00.000", n + 1);
                highlight.start = Some((span.clone(), 0));
                highlight.end = Some((span, end));
                highlight.color = color;
                highlights.push(highlight);
            }
            kobo.highlights = highlights;
        }
        if id == 9 {
            kobo.chapters = vec![("ch1.xhtml".into(), Some("முதல் பகுதி".into()))];
            kobo.highlights = vec![KoboHighlight::new(
                "aram-1",
                "ch1.xhtml",
                "அறம் என்பது ஒரு கதை",
                None,
            )];
        }
        device.push(kobo);
        entries.push(CalibreDeviceEntry {
            lpath,
            uuid: Some(format!("00000000-0000-4000-8000-{id:012}")),
            application_id: Some(id),
            title: book.spec.title.clone(),
            authors: book.spec.authors.clone(),
        });
    }
    // A book that is not in the library.
    let mut stranger = KoboBook::new("Books/Someone - A Stranger.epub", "A Stranger", "Someone");
    stranger.read_status = 1;
    stranger.percent_read = 10;
    stranger.date_last_read = Some("2024-09-01T10:00:00Z".to_owned());
    device.push(stranger);
    write_device(folder, &device);
    // A Libra Colour, so the device box shows its drawing.
    std::fs::write(
        folder.join(".kobo/version"),
        "N0000000000000,4.9.77,4.45.23792,4.9.77,4.9.77,00000000-0000-0000-0000-000000000390\n",
    )
    .unwrap();
    write_calibre_device_files(folder, "main", &entries);
    println!(
        "wrote a Kobo with {} books to {}",
        device.len(),
        folder.display()
    );
}

/// Writes the sample book of read-along audio to `file`, with its audio in the format
/// `audio`: read by espeak-ng (`READWYN_ESPEAK`, else `espeak-ng` on the `PATH`), or by a
/// tone with `tone` or without espeak-ng.
fn narration_book(file: &str, tone: bool, audio: ryn_fixtures::narration::Audio) {
    use ryn_fixtures::narration::{self, Voice};
    // A tool, not the app: it reads the variable in every build.
    let espeak = std::env::var_os(ryn_knobs::ESPEAK.name())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("PATH").and_then(|paths| {
                std::env::split_paths(&paths)
                    .map(|dir| dir.join("espeak-ng"))
                    .find(|path| path.is_file())
            })
        });
    let voice = match espeak {
        Some(program) if !tone => Voice::Espeak(program),
        _ => Voice::Tone,
    };
    match narration::epub_in(&voice, audio) {
        Ok(bytes) => {
            std::fs::write(file, bytes).unwrap();
            println!(
                "wrote {} ({voice:?}, {audio:?}) to {file}",
                narration::TITLE
            );
        }
        Err(e) => {
            eprintln!("the narration failed: {e}");
            std::process::exit(1);
        }
    }
}

/// Writes the tone of each chapter of the sample book of read-along audio in AAC (in MP4)
/// and in MP3 to `folder`: the files of `crates/ryn-fixtures/data/narration`.
fn narration_audio(folder: &Path) {
    use ryn_fixtures::narration::{self, Audio};
    std::fs::create_dir_all(folder).unwrap();
    for (i, wav) in narration::tone_waves().iter().enumerate() {
        for audio in [Audio::Aac, Audio::Mp3] {
            let name = format!("tone-chapter{}.{}", i + 1, audio.extension());
            match narration::encode(audio, wav) {
                Ok(bytes) => std::fs::write(folder.join(&name), bytes).unwrap(),
                Err(e) => {
                    eprintln!("{name}: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    println!("wrote the audio of the tone to {}", folder.display());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, folder] if flag == "--kobo" => kobo(&PathBuf::from(folder)),
        [flag, file] if flag == "--structure-book" => {
            std::fs::write(file, ryn_fixtures::structure::epub()).unwrap();
            println!("wrote {} to {file}", ryn_fixtures::structure::TITLE);
        }
        [flag, folder] if flag == "--claims-books" => {
            let folder = PathBuf::from(folder);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(
                folder.join("with-claims.epub"),
                ryn_fixtures::claims::epub_with_claims(),
            )
            .unwrap();
            std::fs::write(
                folder.join("without-claims.epub"),
                ryn_fixtures::claims::epub_without_claims(),
            )
            .unwrap();
            println!(
                "wrote the two sample books of the claims to {}",
                folder.display()
            );
        }
        [flag, rest @ .., file] if flag == "--narration-book" => {
            use ryn_fixtures::narration::Audio;
            let mut tone = false;
            let mut audio = Audio::Wav;
            for option in rest {
                match option.as_str() {
                    "--tone" => tone = true,
                    "--aac" => audio = Audio::Aac,
                    "--mp3" => audio = Audio::Mp3,
                    other => {
                        eprintln!("unknown option {other}");
                        std::process::exit(2);
                    }
                }
            }
            narration_book(file, tone, audio)
        }
        [flag, band, folder] if flag == "--mtp-device" => {
            let Some(band) = ryn_fixtures::mtp::Band::parse(band) else {
                let names: Vec<&str> = ryn_fixtures::mtp::Band::ALL
                    .iter()
                    .map(|b| b.name())
                    .collect();
                eprintln!("unknown band {band}: use one of {}", names.join(", "));
                std::process::exit(2);
            };
            let folder = PathBuf::from(folder);
            ryn_fixtures::mtp::write_device(band, &folder).unwrap();
            println!(
                "wrote the MTP test device {} to {}",
                band.name(),
                folder.display()
            );
        }
        [flag, folder] if flag == "--narration-audio" => narration_audio(&PathBuf::from(folder)),
        [folder] => {
            let folder = PathBuf::from(folder);
            if folder.join("metadata.db").exists() {
                eprintln!("{} already holds a calibre library", folder.display());
                std::process::exit(1);
            }
            let books = ryn_fixtures::calibre::write_standard_library(&folder);
            println!("wrote {} books to {}", books.len(), folder.display());
        }
        _ => {
            eprintln!(
                "usage: ryn-make-fixtures [--kobo] <folder> | --structure-book <file> | --claims-books <folder> | --narration-book [--tone] [--aac | --mp3] <file> | --narration-audio <folder> | --mtp-device <5.16.3 | 5.16.6 | 5.17.1 | 5.20 | tolino-a4> <folder>"
            );
            std::process::exit(2);
        }
    }
}
