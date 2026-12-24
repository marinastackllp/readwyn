use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_marks_of_notes_in_brackets_are_not_expected() {
    assert_eq!(
        without_note_marks("He went home.[12] Then [A] he slept [*]."),
        "He went home. Then  he slept ."
    );
    assert_eq!(
        without_note_marks("[Exit] a [long note]"),
        "[Exit] a [long note]"
    );
}

#[test]
fn each_heard_word_goes_to_the_unit_of_its_expected_word() {
    let expected = vec![words("one two three"), words("four five")];
    let heard = words("one too three extra four five");
    let out = split(&expected, &heard);
    assert_eq!(out[0].1, words("one too three extra"));
    assert_eq!(
        out[0].2,
        vec![
            Edit::Substituted("two".into(), "too".into()),
            Edit::Inserted("extra".into())
        ]
    );
    assert_eq!(out[1].1, words("four five"));
    assert!(out[1].2.is_empty());
}

#[test]
fn a_unit_that_whisper_does_not_hear_has_its_words_deleted() {
    let expected = vec![words("a b"), words("c d")];
    let out = split(&expected, &words("a b"));
    assert!(out[0].2.is_empty());
    assert_eq!(
        out[1].2,
        vec![Edit::Deleted("c".into()), Edit::Deleted("d".into())]
    );
}

#[test]
fn the_marks_of_project_gutenberg_are_found() {
    assert!(gutenberg_start(
        "*** START OF THE PROJECT GUTENBERG EBOOK PRIDE AND PREJUDICE ***"
    ));
    assert!(gutenberg_end(
        "*** END OF THE PROJECT GUTENBERG EBOOK 1342 ***"
    ));
    assert!(!gutenberg_start("The start of the day."));
}

#[test]
fn an_earlier_run_gives_the_heard_words_of_each_unit_without_an_error() {
    let dir = std::env::temp_dir().join(format!("tts-check-earlier-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("units.json");
    let json = serde_json::json!({"voice": "natural-heart", "whisper": "small", "units": [
        {"book": "pg1", "chapter": 3, "text": "Chapter IV.", "input": "Chapter 4.",
         "heard": "chapter four", "seconds": 1.25, "error": null},
        {"book": "pg1", "chapter": 3, "text": "Gone.", "input": "Gone.",
         "heard": "", "seconds": 0.0, "error": "the voice failed"},
        {"book": "pg1", "chapter": 3, "text": "JUHANI.", "input": "Juhani.",
         "heard": "juhani", "seconds": 0.5, "error": null},
        {"book": "pg1", "chapter": 3, "text": "JUHANI.", "input": "Juhani.",
         "heard": "tuomas", "seconds": 0.75, "error": null},
    ]});
    std::fs::write(&path, json.to_string()).unwrap();
    let out = earlier(&path, "natural-heart", "small").unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let old = |index: &str, heard: &str, seconds: f64| {
        Some(Old {
            heard: words(heard),
            seconds,
            audio: dir.join("audio").join(index),
        })
    };
    let key = (
        "pg1".to_owned(),
        3,
        "Chapter IV.".to_owned(),
        "Chapter 4.".to_owned(),
    );
    assert_eq!(
        out.get(&key).map(|q| q.iter().cloned().collect::<Vec<_>>()),
        Some(vec![old("00000.opus", "chapter four", 1.25)])
    );
    let name = (
        "pg1".to_owned(),
        3,
        "JUHANI.".to_owned(),
        "Juhani.".to_owned(),
    );
    assert_eq!(
        out.get(&name)
            .map(|q| q.iter().cloned().collect::<Vec<_>>()),
        Some(vec![
            old("00002.opus", "juhani", 0.5),
            old("00003.opus", "tuomas", 0.75)
        ])
    );
    let failed = ("pg1".to_owned(), 3, "Gone.".to_owned(), "Gone.".to_owned());
    assert_eq!(
        out.get(&failed)
            .map(|q| q.iter().cloned().collect::<Vec<_>>()),
        Some(vec![None])
    );
    assert_eq!(out.len(), 3);
}

#[test]
fn the_expected_words_follow_the_reading_of_a_book() {
    assert_eq!(expected("en-GB", "CHAPTER II."), words("chapter 2"));
    assert_eq!(expected("es-ES", "D. Alonso"), words("don alonso"));
    assert_eq!(
        expected("en-GB", "He went home.[12]"),
        words("he went home")
    );
}

#[test]
fn a_dutch_year_before_an_article_is_heard_as_expected() {
    let text = "Toen in 1830 de opstand begon";
    assert_eq!(expected("nl-NL", text), words::normalize("nl", text));
}

#[test]
fn an_english_year_with_oh_is_heard_as_expected() {
    for text in ["In 1905", "From 1101 to 1909"] {
        assert_eq!(expected("en-GB", text), words::normalize("en", text));
    }
    assert_eq!(expected("en-GB", "Oh, five men"), words("oh 5 men"));
}

#[test]
fn a_rescore_aligns_the_heard_words_with_the_expected_words_of_today() {
    let dir = std::env::temp_dir().join(format!("tts-check-rescore-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let units = dir.join("units.json");
    let json = serde_json::json!({"voice": "standard-joe", "whisper": "large-v3-turbo", "units": [
        {"book": "pg1342", "chapter": 1, "heading": true, "text": "CHAPTER II.",
         "input": "CHAPTER II.", "heard": "chapter roman 2", "seconds": 1.5,
         "edits": [], "error": null},
    ]});
    std::fs::write(&units, json.to_string()).unwrap();
    let out = dir.join("out");
    rescore(&units, &out).unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("units.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        again["units"][0]["edits"],
        serde_json::json!(["(none) → roman"])
    );
}

#[test]
fn the_lines_of_a_play_in_a_table_are_text_of_the_chapter() {
    let cell = |text: &str| {
        vec![ryn_api::TextBlock {
            role: BlockRole::Paragraph,
            inlines: vec![ryn_api::Inline::Text(ryn_api::StyledRun {
                text: text.to_owned(),
                ..Default::default()
            })],
            ..Default::default()
        }]
    };
    let line = "(sedí u velikého amerického psacího stolu na otáčivé lenošce) Diktujte.";
    let chapter = RenderChapter {
        blocks: vec![RenderBlock::Table {
            rows: vec![vec![cell("Domin"), cell(line)]; 20],
            headers: Vec::new(),
            style: Default::default(),
        }],
        ..Default::default()
    };
    assert_eq!(paragraph_words(&chapter), 20 * 11);
    assert!(paragraph_words(&chapter) >= MIN_CHAPTER_WORDS);
}

#[test]
fn a_folder_images_that_is_already_in_the_output_folder_stays() {
    let out = tempfile::tempdir().unwrap();
    let picture = out.path().join("images").join("keep.png");
    std::fs::create_dir_all(out.path().join("images")).unwrap();
    std::fs::write(&picture, b"a picture of the developer").unwrap();
    let result = run(&Options {
        tools: out.path().join("tools"),
        voice: "natural-heart".to_owned(),
        books: Vec::new(),
        words: 100,
        chapter_words: 100,
        pack: 28.0,
        model: out.path().join("no-model"),
        model_name: "small".to_owned(),
        out: out.path().to_owned(),
        reuse: None,
    });
    assert_eq!(result, Err("no text to read".to_owned()));
    assert_eq!(
        std::fs::read(&picture).ok().as_deref(),
        Some(&b"a picture of the developer"[..])
    );
}

#[test]
fn a_run_of_another_voice_or_of_another_whisper_model_is_not_reused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("units.json");
    let json = serde_json::json!({"voice": "natural-george", "whisper": "large-v3-turbo", "units": [
        {"book": "pg1", "chapter": 1, "text": "Yes.", "input": "Yes.",
         "heard": "yes", "seconds": 0.5, "error": null},
    ]});
    std::fs::write(&path, json.to_string()).unwrap();
    let other_voice = earlier(&path, "natural-emma", "large-v3-turbo")
        .expect_err("the heard words of another voice");
    assert!(
        other_voice.contains("natural-george") && other_voice.contains("natural-emma"),
        "{other_voice}"
    );
    let other_model = earlier(&path, "natural-george", "small")
        .expect_err("the heard words of another Whisper model");
    assert!(
        other_model.contains("large-v3-turbo") && other_model.contains("small"),
        "{other_model}"
    );
    assert!(earlier(&path, "natural-george", "large-v3-turbo").is_ok());
}

fn kept_words(before: &[(&str, Option<&str>)], now: &[(&str, &str)]) -> Vec<Option<String>> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("units.json");
    let units: Vec<serde_json::Value> = before
        .iter()
        .map(|(text, heard)| {
            serde_json::json!({
                "book": "pg10481", "chapter": 1, "text": text, "input": text,
                "heard": heard.unwrap_or_default(), "seconds": 0.5,
                "error": heard.is_none().then_some("the voice failed"),
            })
        })
        .collect();
    let json = serde_json::json!({"voice": "v", "whisper": "small", "units": units});
    std::fs::write(&path, json.to_string()).unwrap();
    let keys: Vec<Key> = now
        .iter()
        .map(|(text, input)| {
            (
                "pg10481".to_owned(),
                1,
                (*text).to_owned(),
                (*input).to_owned(),
            )
        })
        .collect();
    keep(&keys, earlier(&path, "v", "small").unwrap())
        .into_iter()
        .map(|unit| unit.map(|old| old.heard.join(" ")))
        .collect()
}

#[test]
fn a_repeated_unit_keeps_its_own_words_after_one_that_the_voice_reads_again() {
    let before = [
        ("Dr. X.", Some("doctor x")),
        ("JUHANI.", Some("first")),
        ("B.", Some("b")),
        ("C.", Some("c")),
        ("D.", Some("d")),
        ("JUHANI.", Some("second")),
        ("E.", Some("e")),
        ("F.", Some("f")),
    ];
    let mut now = before.map(|(text, _)| (text, text));
    now[0].1 = "Doctor X.";
    let kept = kept_words(&before, &now);
    let kept: Vec<Option<&str>> = kept.iter().map(Option::as_deref).collect();
    assert_eq!(
        kept,
        [
            None,
            None,
            None,
            Some("c"),
            Some("d"),
            Some("second"),
            Some("e"),
            Some("f")
        ]
    );
}

#[test]
fn a_repeated_unit_keeps_its_own_words_after_one_that_failed() {
    let before = [
        ("JUHANI.", None),
        ("B.", Some("b")),
        ("C.", Some("c")),
        ("D.", Some("d")),
        ("JUHANI.", Some("second")),
    ];
    let kept = kept_words(&before, &before.map(|(text, _)| (text, text)));
    let kept: Vec<Option<&str>> = kept.iter().map(Option::as_deref).collect();
    assert_eq!(kept, [None, None, None, Some("d"), Some("second")]);
}

struct ShortVoice;

impl Synth for ShortVoice {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, ryn_tts::TtsError> {
        if text == "Fails." {
            return Err(ryn_tts::TtsError::Missing(text.to_owned()));
        }
        Ok(audio::silence(RATE, 0.1))
    }
}

#[test]
fn a_second_run_in_the_same_folder_leaves_each_unit_with_its_own_audio() {
    let out = tempfile::tempdir().unwrap();
    let folder = out.path().join("audio");
    std::fs::create_dir_all(&folder).unwrap();
    let before = ["One, two.", "B.", "C.", "D.", "E.", "F.", "G."];
    let mut units = Vec::new();
    for (index, text) in before.iter().enumerate() {
        units.push(serde_json::json!({
            "book": "pg1", "chapter": 1, "text": text, "input": text,
            "heard": text, "seconds": 0.5, "error": null,
        }));
        std::fs::write(folder.join(audio_name(index)), text).unwrap();
    }
    std::fs::write(folder.join("notes.txt"), "of the developer").unwrap();
    let path = out.path().join("units.json");
    let json = serde_json::json!({"voice": "v", "whisper": "small", "units": units});
    std::fs::write(&path, json.to_string()).unwrap();

    let now: Vec<Unit> = ["One,", "Fails.", "B.", "C.", "D.", "E."]
        .iter()
        .map(|text| Unit {
            book: "pg1".to_owned(),
            chapter: 1,
            heading: false,
            text: (*text).to_owned(),
        })
        .collect();
    let new = tempfile::tempdir_in(out.path()).unwrap();
    let mark = Mark {
        voice: "v".to_owned(),
        model: "m".to_owned(),
    };
    let (tx, _rx) = mpsc::sync_channel(16);
    let reused = earlier(&path, "v", "small").unwrap();
    speak_units(&mut ShortVoice, &now, reused, new.path(), &mark, &tx);
    place_audio(new.path(), &folder).unwrap();

    let file = |name: &str| std::fs::read(folder.join(name)).ok();
    let spoken = |index: usize| file(&audio_name(index)).is_some_and(|f| audio::is_marked(&f));
    assert_eq!(file("00004.opus"), Some(b"D.".to_vec()));
    assert_eq!(file("00005.opus"), Some(b"E.".to_vec()));
    assert!(spoken(0) && spoken(2) && spoken(3));
    assert_eq!(file("00001.opus"), None, "the voice failed");
    assert_eq!(file("00006.opus"), None, "the run has no such unit");
    assert_eq!(file("notes.txt"), Some(b"of the developer".to_vec()));
}

#[test]
fn each_unit_whose_audio_cannot_be_written_is_counted() {
    let dir = tempfile::tempdir().unwrap();
    let units: Vec<Unit> = ["One.", "Two."]
        .iter()
        .map(|text| Unit {
            book: "pg1".to_owned(),
            chapter: 1,
            heading: false,
            text: (*text).to_owned(),
        })
        .collect();
    let mark = Mark {
        voice: "v".to_owned(),
        model: "m".to_owned(),
    };
    std::fs::create_dir(dir.path().join(audio_name(1))).unwrap();
    let (tx, _rx) = mpsc::sync_channel(16);
    let speech = speak_units(
        &mut ShortVoice,
        &units,
        Earlier::new(),
        dir.path(),
        &mark,
        &tx,
    );
    assert!(dir.path().join(audio_name(0)).is_file());
    assert_eq!(speech.without_audio, 1);
}

#[test]
fn whisper_hears_all_the_audio_of_a_unit_of_more_than_30_seconds() {
    let second = whisper::RATE as usize;
    let voice = |seconds: f64| -> Vec<f32> {
        (0..(seconds * second as f64) as usize)
            .map(|i| if i % 40 < 20 { 0.3 } else { -0.3 })
            .collect()
    };
    let mut pcm = voice(24.0);
    pcm.extend(vec![0.0; second / 2]);
    pcm.extend(voice(20.5));
    let parts = whisper_parts(&pcm);
    assert!(
        parts.concat() == pcm,
        "Whisper hears {} of {} samples",
        parts.concat().len(),
        pcm.len()
    );
    assert_eq!(parts.len(), 2);
    let cut = parts[0].len();
    assert!(
        (24 * second..=24 * second + second / 2).contains(&cut),
        "the cut is at sample {cut}, not in the breath"
    );

    for seconds in [0.0, 5.0, 30.0, 30.1, 61.0, 95.0] {
        let pcm = voice(seconds);
        let parts = whisper_parts(&pcm);
        assert!(parts.concat() == pcm, "{seconds} s");
        assert!(parts.iter().all(|p| p.len() <= 30 * second), "{seconds} s");
    }
}
