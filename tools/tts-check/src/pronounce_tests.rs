use super::*;

fn result_of(sentences_heard: &[usize]) -> VoiceResult {
    let voice = catalog::voices()
        .iter()
        .find(|v| catalog::primary(v.tag) == "en")
        .unwrap();
    let reference = sentences("en");
    VoiceResult {
        voice,
        heard: sentences_heard
            .iter()
            .map(|&sentence| Heard {
                sentence,
                heard: reference[sentence].to_owned(),
                words: words::normalize("en", reference[sentence]).len(),
                edits: Vec::new(),
                seconds: 1.0,
                error: None,
            })
            .collect(),
        synth_seconds: 1.0,
        audio_seconds: 1.0,
        error: None,
    }
}

fn row(report: &str, voice: &VoiceResult) -> String {
    let start = format!("| `{}` |", voice.voice.id);
    report
        .lines()
        .find(|l| l.starts_with(&start))
        .unwrap()
        .to_owned()
}

#[test]
fn a_sentence_that_the_voice_cannot_speak_counts_as_lost_words_and_the_report_names_its_error() {
    let mut voice = result_of(&[0]);
    let spoken = voice.words();
    let lost = words::normalize("en", sentences("en")[1]).len();
    voice.fail(Some(1), "espeak-ng: no answer".to_owned());
    let results = [voice];
    let report = report(&results, "small", 1.0);
    let row = row(&report, &results[0]);
    let wer = pct(lost as f64 / (spoken + lost) as f64);
    assert!(
        row.contains(&format!("| {} | {lost} | {wer} | 1 of 2 |", spoken + lost)),
        "{row}"
    );
    assert!(
        report.contains("- 2 fails: espeak-ng: no answer"),
        "{report}"
    );
}

#[test]
fn a_voice_that_does_not_load_has_no_word_error_rate() {
    let mut voice = result_of(&[]);
    voice.fail(None, "no model.onnx".to_owned());
    let results = [voice];
    let report = report(&results, "small", 1.0);
    let row = row(&report, &results[0]);
    assert!(row.contains("fails: no model.onnx"), "{row}");
    assert!(!row.contains('%'), "{row}");
}

fn options(dir: &Path) -> Options {
    Options {
        tools: dir.join("tools"),
        voices: Some(vec!["natural-heart".to_owned()]),
        model: dir.join("no-model"),
        model_name: "small".to_owned(),
        out: dir.join("pronounce.md"),
        wav: None,
    }
}

#[test]
fn a_wav_file_that_cannot_be_written_is_an_error_that_names_it() {
    let dir = tempfile::tempdir().unwrap();
    save_wav(dir.path(), "voice", 0, &[0.0; 4]).unwrap();
    assert!(dir.path().join("voice-01.wav").is_file());

    std::fs::create_dir(dir.path().join("voice-02.wav")).unwrap();
    let error = save_wav(dir.path(), "voice", 1, &[0.0; 4]).unwrap_err();
    assert!(error.contains("voice-02.wav"), "{error}");
}

#[test]
fn a_wav_folder_that_cannot_be_made_is_an_error_before_the_work_starts() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("a-file");
    std::fs::write(&wav, "of the developer").unwrap();
    let error = run(&Options {
        wav: Some(wav),
        ..options(dir.path())
    })
    .unwrap_err();
    assert!(error.contains("a-file"), "{error}");
}

#[test]
fn the_folder_of_the_report_is_there_before_the_work_starts() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("missing").join("pronounce.md");
    let error = run(&Options {
        out: out.clone(),
        ..options(dir.path())
    })
    .unwrap_err();
    assert!(error.contains("no-model"), "{error}");
    assert!(out.parent().unwrap().is_dir());
}

#[test]
fn a_report_path_that_is_a_folder_is_an_error_before_the_work_starts() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("a-folder");
    std::fs::create_dir(&out).unwrap();
    let error = run(&Options {
        out,
        ..options(dir.path())
    })
    .unwrap_err();
    assert!(error.contains("a-folder"), "{error}");
}
