use ryn_fixtures::narration::{self, Voice};

use super::*;

fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn the_parts_of_a_narrated_chapter_are_its_pars_on_the_canonical_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "book.epub", &narration::epub(&Voice::Tone).unwrap());
    let book = BookNarration::open(&path).expect("a narration");
    let sentences = book.sentences(0).unwrap().unwrap();
    let parts: Vec<_> = narration::parts()
        .into_iter()
        .filter(|p| p.chapter == 0)
        .collect();
    assert_eq!(sentences.len(), parts.len());
    // The canonical text of the chapter gives the range of each part.
    let mut epub = Epub::open(&path).unwrap();
    let html = decode_text_file(
        &epub
            .read_entry("OEBPS/text/chapter1.xhtml")
            .unwrap()
            .unwrap(),
    );
    let text = ChapterText::parse_for_reading(&html);
    for (sentence, part) in sentences.iter().zip(&parts) {
        assert_eq!(sentence.text, part.text);
        assert_eq!(
            text.element(&part.id),
            Some(sentence.start as usize..sentence.end as usize)
        );
        assert_eq!(sentence.chapter, 0);
    }
    assert_eq!(book.sentences(1).unwrap().unwrap().len(), 7);
    // After the last chapter.
    assert_eq!(book.sentences(2).unwrap(), None);
}

#[test]
fn the_clip_of_a_part_is_its_audio_at_the_rate_of_the_narrator() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "book.epub", &narration::epub(&Voice::Tone).unwrap());
    let book = BookNarration::open(&path).unwrap();
    let clips = narration::clips(&Voice::Tone).unwrap();
    for (chapter, index) in [(0u32, 0usize), (0, 5), (1, 6)] {
        let (_, begin, end) = &clips[chapter as usize][index];
        let expected = (end - begin) as f64 * f64::from(RATE) / 1_000.0;
        let pcm = book.clip(chapter, index).unwrap();
        assert!(
            (pcm.len() as f64 - expected).abs() < 30.0,
            "{chapter}/{index}: {} for {expected}",
            pcm.len()
        );
        // A tone, then the silence after the part (0.35 s). The clip times count to the
        // millisecond, so the last samples can hold the start of the next tone.
        assert!(pcm.iter().take(pcm.len() / 2).any(|v| v.abs() > 0.1));
        let gap = &pcm[pcm.len() - 6_000..pcm.len() - 100];
        assert!(gap.iter().all(|v| v.abs() < 1e-3));
    }
    assert!(book.clip(0, 999).is_err());
}

#[test]
fn a_book_without_media_overlays_or_with_audio_that_does_not_play_has_no_narration() {
    let dir = tempfile::tempdir().unwrap();
    let plain = write(&dir, "plain.epub", &ryn_fixtures::structure::epub());
    assert!(BookNarration::open(&plain).is_none());
    assert!(BookNarration::open(&dir.path().join("missing.epub")).is_none());

    // The same book with MP3 bytes in place of its first WAVE file.
    let files = narration::files(&Voice::Tone).unwrap();
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        use std::io::Write;
        zip.start_file(name.clone(), zip::write::SimpleFileOptions::default())
            .unwrap();
        if name == "OEBPS/audio/chapter1.wav" {
            zip.write_all(b"ID3\x04\0\0\0\0\0\0").unwrap();
        } else {
            zip.write_all(&bytes).unwrap();
        }
    }
    let mp3 = write(&dir, "mp3.epub", &zip.finish().unwrap().into_inner());
    assert!(BookNarration::open(&mp3).is_none());
}

#[test]
fn the_last_narration_is_kept_for_its_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "book.epub", &narration::epub(&Voice::Tone).unwrap());
    let last = LastNarration::default();
    let first = last.of(&path).unwrap();
    let again = last.of(&path).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    let plain = write(&dir, "plain.epub", &ryn_fixtures::structure::epub());
    assert!(last.of(&plain).is_none());
}

#[test]
fn an_edition_in_aac_or_mp3_plays_its_narration_at_the_rate_of_the_narrator() {
    use ryn_fixtures::narration::Audio;
    let dir = tempfile::tempdir().unwrap();
    let clips = narration::clips(&Voice::Tone).unwrap();
    for audio in [Audio::Aac, Audio::Mp3] {
        let name = format!("book-{}.epub", audio.extension());
        let path = write(
            &dir,
            &name,
            &narration::epub_in(&Voice::Tone, audio).unwrap(),
        );
        let book = BookNarration::open(&path).expect("a narration");
        assert_eq!(book.sentences(1).unwrap().unwrap().len(), 7);
        for (chapter, index) in [(0u32, 0usize), (0, 12), (1, 6)] {
            let (_, begin, end) = &clips[chapter as usize][index];
            let expected = (end - begin) as f64 * f64::from(RATE) / 1_000.0;
            let pcm = book.clip(chapter, index).unwrap();
            assert!(
                (pcm.len() as f64 - expected).abs() < 60.0,
                "{audio:?} {chapter}/{index}: {} for {expected}",
                pcm.len()
            );
            assert!(pcm.iter().take(pcm.len() / 2).any(|v| v.abs() > 0.1));
        }
    }
}
