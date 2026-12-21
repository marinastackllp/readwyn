use super::*;

#[test]
fn each_part_has_one_clip_and_the_clips_of_a_chapter_follow_each_other() {
    let clips = clips(&Voice::Tone).unwrap();
    let parts = parts();
    assert_eq!(clips.len(), 2);
    assert_eq!(clips.iter().map(Vec::len).sum::<usize>(), parts.len());
    for chapter in &clips {
        assert_eq!(chapter[0].1, 0);
        for pair in chapter.windows(2) {
            assert_eq!(pair[0].2, pair[1].1, "no gap between {pair:?}");
            assert!(pair[0].1 < pair[0].2);
        }
    }
    // The first chapter is long enough for more than one page.
    assert!(parts.iter().filter(|p| p.chapter == 0).count() > 20);
}

#[test]
fn the_audio_file_of_a_chapter_is_as_long_as_its_clips() {
    let files = files(&Voice::Tone).unwrap();
    let clips = clips(&Voice::Tone).unwrap();
    for (n, chapter) in clips.iter().enumerate() {
        let name = format!("OEBPS/audio/chapter{}.wav", n + 1);
        let (_, bytes) = files.iter().find(|(path, _)| *path == name).unwrap();
        let wav = Wav::parse(bytes).unwrap();
        assert_eq!(wav.rate(), RATE);
        let ms = wav.frames() as u64 * 1_000 / u64::from(RATE);
        let last = chapter.last().unwrap().2;
        assert!(ms.abs_diff(last) <= 1, "{ms} and {last}");
    }
}

#[test]
fn the_smil_file_and_the_chapter_name_each_part_and_the_package_links_them() {
    let files = files(&Voice::Tone).unwrap();
    let text = |name: &str| {
        let (_, bytes) = files.iter().find(|(path, _)| path == name).unwrap();
        String::from_utf8(bytes.clone()).unwrap()
    };
    let smil = text("OEBPS/smil/chapter1.smil");
    let chapter = text("OEBPS/text/chapter1.xhtml");
    for part in parts().iter().filter(|p| p.chapter == 0) {
        assert!(
            smil.contains(&format!("chapter1.xhtml#{}\"", part.id)),
            "{}",
            part.id
        );
        assert!(chapter.contains(&format!("id=\"{}\">{}<", part.id, part.text)));
    }
    // Both forms of a clock value.
    assert!(smil.contains("clipBegin=\"0:00:00.000\""));
    assert!(smil.contains("s\" clipEnd=\""));
    let package = text("OEBPS/content.opf");
    assert!(package.contains("media-overlay=\"mo1\""));
    assert!(package.contains("<meta property=\"media:active-class\">"));
    assert!(package.contains("<meta property=\"media:duration\" refines=\"#mo2\">"));
}

#[test]
fn the_tone_book_is_the_same_on_every_run() {
    assert_eq!(epub(&Voice::Tone).unwrap(), epub(&Voice::Tone).unwrap());
}

#[test]
fn a_missing_espeak_gives_an_error() {
    let voice = Voice::Espeak(PathBuf::from("/nonexistent/espeak-ng"));
    assert!(epub(&voice).is_err());
}

#[test]
fn an_edition_in_aac_or_mp3_names_its_audio_files_with_their_media_type() {
    for (audio, extension, media_type) in [
        (Audio::Aac, "m4a", "audio/mp4"),
        (Audio::Mp3, "mp3", "audio/mpeg"),
    ] {
        let files = files_in(&Voice::Tone, audio).unwrap();
        let text = |name: &str| {
            let (_, bytes) = files.iter().find(|(path, _)| path == name).unwrap();
            String::from_utf8(bytes.clone()).unwrap()
        };
        let package = text("OEBPS/content.opf");
        assert!(package.contains(&format!(
            "href=\"audio/chapter1.{extension}\" media-type=\"{media_type}\""
        )));
        assert!(!package.contains(".wav"));
        let smil = text("OEBPS/smil/chapter2.smil");
        assert!(smil.contains(&format!("src=\"../audio/chapter2.{extension}\"")));
        for n in 1..=2 {
            let name = format!("OEBPS/audio/chapter{n}.{extension}");
            let (_, bytes) = files.iter().find(|(path, _)| *path == name).unwrap();
            // The tone of the tests is in the files of `data/narration`.
            assert_eq!(bytes.as_slice(), tone_file(audio, n - 1).unwrap());
        }
    }
    // The MP4 file starts with its `ftyp` box; the MP3 file with its ID3 tag or a frame.
    assert_eq!(&tone_file(Audio::Aac, 0).unwrap()[4..8], b"ftyp");
    let mp3 = tone_file(Audio::Mp3, 0).unwrap();
    assert!(mp3.starts_with(b"ID3") || (mp3[0] == 0xFF && mp3[1] & 0xE0 == 0xE0));
    assert!(tone_file(Audio::Wav, 0).is_none());
}
