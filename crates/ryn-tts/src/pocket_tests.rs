use std::collections::HashMap;
use std::path::PathBuf;

use super::*;
use crate::audio::RATE;
use crate::catalog;

fn german() -> Rules {
    Rules {
        language: "german".to_owned(),
        remove_semicolons: true,
        pad_short: false,
    }
}

fn italian() -> Rules {
    Rules {
        language: "italian".to_owned(),
        remove_semicolons: false,
        pad_short: false,
    }
}

fn prepared(text: &str, rules: &Rules) -> (String, usize) {
    let p = prepare(text, rules).expect(text);
    (p.text, p.words)
}

#[test]
fn the_examples_of_the_specification_prepare_as_it_says() {
    let cases = [
        ("der Zug kommt", "Der Zug kommt.", 3),
        ("Er sagte: „Komm her“", "Er sagte: Komm her.", 4),
        (
            "Wir brauchen drei Dinge – Brot, Käse, Wein",
            "Wir brauchen drei Dinge , Brot, Käse, Wein.",
            8,
        ),
        ("Ist das wahr?“ – „Ja", "Ist das wahr? Ja.", 4),
        ("eins; zwei:", "Eins, zwei.", 2),
        ("Das kostet 50%", "Das kostet 50%.", 3),
    ];
    for (input, text, words) in cases {
        assert_eq!(
            prepared(input, &german()),
            (text.to_owned(), words),
            "{input}"
        );
    }
}

#[test]
fn the_first_letter_takes_its_full_upper_case() {
    assert_eq!(prepared("über alles", &german()).0, "Über alles.");
    assert_eq!(prepared("ßa", &german()).0, "SSa.");
    assert_eq!(prepared("3 Äpfel", &german()).0, "3 Äpfel.");
}

#[test]
fn a_final_mark_inside_closing_quotes_is_kept_or_replaced() {
    assert_eq!(prepared("Er sagte 'nein'", &german()).0, "Er sagte 'nein'.");
    assert_eq!(
        prepared("Er fragte 'wer?'", &german()).0,
        "Er fragte 'wer?'"
    );
    assert_eq!(
        prepared("Er sagte 'nein,'", &german()).0,
        "Er sagte 'nein.'"
    );
    assert_eq!(prepared("Und dann —", &italian()).0, "Und dann.");
    assert_eq!(prepared("Warte…", &german()).0, "Warte…");
}

#[test]
fn the_character_map_follows_the_language() {
    // German maps the em dash to a comma; Italian keeps it.
    assert_eq!(prepared("Ja — gut", &german()).0, "Ja , gut.");
    assert_eq!(prepared("Sì — bene", &italian()).0, "Sì — bene.");
    // Curly single quotes become straight; brackets go.
    assert_eq!(prepared("l’uomo (forse)", &italian()).0, "L'uomo forse.");
    // Italian keeps the semicolon, German replaces it.
    assert_eq!(prepared("uno; due", &italian()).0, "Uno; due.");
    assert_eq!(prepared("eins; zwei", &german()).0, "Eins, zwei.");
}

#[test]
fn whitespace_and_a_mark_after_a_sentence_end_are_reduced() {
    assert_eq!(prepared("  Ja!, sagte er  ", &german()).0, "Ja! sagte er.");
    assert_eq!(
        prepared("eins\nzwei\r\n  drei", &german()).0,
        "Eins zwei drei."
    );
}

#[test]
fn a_text_with_nothing_to_say_prepares_to_nothing() {
    assert!(prepare("", &german()).is_none());
    assert!(prepare("  „“ ", &german()).is_none());
}

#[test]
fn a_short_text_is_padded_only_if_the_bundle_says_so() {
    let mut rules = german();
    rules.pad_short = true;
    assert_eq!(prepared("ja", &rules).0, "        Ja.");
    assert_eq!(
        prepared("eins zwei drei vier fünf", &rules).0,
        "Eins zwei drei vier fünf."
    );
}

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[test]
fn a_text_under_the_limit_is_one_chunk() {
    let text = "Eins zwei. Drei vier.";
    assert_eq!(chunks(text, 4, &words), [text]);
}

#[test]
fn a_long_text_splits_at_sentences_then_commas_then_words() {
    let text = "Eins zwei drei. Vier fünf, sechs sieben acht neun. Zehn.";
    assert_eq!(
        chunks(text, 3, &words),
        [
            "Eins zwei drei.",
            "Vier fünf,",
            "sechs sieben acht",
            "neun. Zehn."
        ]
    );
}

#[test]
fn a_closing_quote_stays_with_its_sentence_and_a_decimal_with_the_next() {
    let text = "Er sagte 'ja.' Dann ging er. Es kostet 3,50. Das ist viel.";
    assert_eq!(
        chunks(text, 3, &words),
        [
            "Er sagte 'ja.'",
            "Dann ging er.",
            "Es kostet 3,50. Das ist viel."
        ]
    );
}

#[test]
fn the_end_rule_waits_six_steps_then_counts_the_frames_after_the_end() {
    let mut ending = Ending::new(3, 100);
    // A high logit in the first six steps does not count.
    for step in 0..6 {
        assert!(!ending.stop(step, 5.0), "{step}");
    }
    assert!(!ending.stop(6, -9.0));
    assert!(!ending.stop(37, -3.9));
    // The end step stays even if the logit falls again.
    assert!(!ending.stop(38, -12.0));
    assert!(!ending.stop(39, -12.0));
    assert!(ending.stop(40, -12.0));
    // A logit equal to the threshold does not cross it.
    let mut ending = Ending::new(3, 100);
    assert!(!ending.stop(10, END_THRESHOLD));
    assert!(!ending.stop(13, END_THRESHOLD));
}

#[test]
fn the_maximum_number_of_frames_stops_generation_first() {
    let mut ending = Ending::new(5, 34);
    assert!(!ending.stop(32, 0.0));
    assert!(!ending.stop(33, 0.0));
    assert!(ending.stop(34, 0.0));
}

#[test]
fn the_limits_follow_the_tokens_and_the_words() {
    assert_eq!(max_frames(2), 34);
    assert_eq!(max_frames(15), 88);
    assert_eq!(max_frames(17), 96);
    assert_eq!(max_frames(50), 234);
    assert_eq!(frames_after_end(4, None), 5);
    assert_eq!(frames_after_end(5, None), 3);
    assert_eq!(frames_after_end(1, Some(7)), 7);
}

const BUNDLE: &str = r#"{
  "schema_version": 2, "language": "german", "tokenizer_file": "tokenizer.model",
  "remove_semicolons": true, "pad_with_spaces_for_short_inputs": false,
  "model_recommended_frames_after_eos": null, "max_token_per_chunk": 50,
  "sample_rate": 24000, "samples_per_frame": 1920, "latent_dim": 32,
  "conditioning_dim": 1024,
  "flow_lm_state_manifest": [
    {"index": 0, "input_name": "state_0", "output_name": "out_state_0",
     "module": "transformer.layers.0.self_attn", "key": "cache", "dtype": "float32",
     "shape": [2, 1, 4, 2, 3], "fill": "nan"},
    {"index": 1, "input_name": "state_1", "output_name": "out_state_1",
     "module": "transformer.layers.0.self_attn", "key": "current_end",
     "dtype": "float32", "shape": [0], "fill": "empty"},
    {"index": 2, "input_name": "state_2", "output_name": "out_state_2",
     "module": "transformer.layers.0.self_attn", "key": "step", "dtype": "int64",
     "shape": [1], "fill": "zeros"}
  ],
  "mimi_state_manifest": [
    {"index": 0, "input_name": "state_0", "output_name": "out_state_0",
     "module": "decoder.model.0", "key": "first", "dtype": "bool", "shape": [1],
     "fill": "ones"},
    {"index": 1, "input_name": "state_1", "output_name": "out_state_1",
     "module": "decoder.model.0", "key": "previous", "dtype": "float32",
     "shape": [1, 2, 0], "fill": "empty"},
    {"index": 2, "input_name": "state_2", "output_name": "out_state_2",
     "module": "decoder.model.2", "key": "partial", "dtype": "float32",
     "shape": [1, 2, 3], "fill": "zeros"}
  ]
}"#;

#[test]
fn bundle_json_gives_the_rules_and_the_first_states() {
    let bundle = Bundle::parse(BUNDLE).expect("bundle");
    assert_eq!(bundle.rules(), german());
    assert_eq!(bundle.max_token_per_chunk, 50);
    assert_eq!(bundle.model_recommended_frames_after_eos, None);

    let flow: Vec<State> = bundle
        .flow_lm_state_manifest
        .iter()
        .map(initial)
        .collect::<Result<_, _>>()
        .expect("states");
    assert_eq!(flow[0].shape, [2, 1, 4, 2, 3]);
    assert!(matches!(&flow[0].data, Data::F32(v) if v.len() == 48 && v.iter().all(|x| x.is_nan())));
    assert_eq!(flow[1].shape, [0]);
    assert_eq!(flow[1].data, Data::F32(Vec::new()));
    assert_eq!(flow[2].data, Data::I64(vec![0]));

    let mimi: Vec<State> = bundle
        .mimi_state_manifest
        .iter()
        .map(initial)
        .collect::<Result<_, _>>()
        .expect("states");
    assert_eq!(mimi[0].data, Data::Bool(vec![true]));
    assert_eq!(mimi[1].data, Data::F32(Vec::new()));
    assert_eq!(mimi[2].data, Data::F32(vec![0.0; 6]));
}

#[test]
fn a_manifest_entry_with_an_unknown_fill_or_type_is_an_error() {
    let mut spec = Bundle::parse(BUNDLE)
        .expect("bundle")
        .flow_lm_state_manifest[2]
        .clone();
    spec.fill = "random".to_owned();
    assert!(initial(&spec).is_err());
    spec.fill = "zeros".to_owned();
    spec.dtype = "float16".to_owned();
    assert!(initial(&spec).is_err());
}

fn voice_file(cache_name: &str, offset: Option<i64>) -> Vec<u8> {
    use safetensors::tensor::{Dtype, TensorView};
    // A cache of 2 voice positions: [2, 1, 2, 2, 3], values 1 to 24.
    let cache: Vec<u8> = (1..=24).flat_map(|v| (v as f32).to_le_bytes()).collect();
    let mut tensors = vec![(
        cache_name.to_owned(),
        TensorView::new(Dtype::F32, vec![2, 1, 2, 2, 3], &cache).expect("view"),
    )];
    let offset_bytes = offset.map(i64::to_le_bytes).unwrap_or_default();
    let pad = 0i64.to_le_bytes();
    if offset.is_some() {
        tensors.push((
            "transformer.layers.0.self_attn/offset".to_owned(),
            TensorView::new(Dtype::I64, vec![1], &offset_bytes).expect("view"),
        ));
    }
    tensors.push((
        "transformer.layers.0.self_attn/pad".to_owned(),
        TensorView::new(Dtype::I64, vec![1], &pad).expect("view"),
    ));
    safetensors::serialize(tensors, None).expect("serialize")
}

#[test]
fn a_voice_file_fills_the_first_positions_of_the_cache_and_sets_the_step() {
    let bundle = Bundle::parse(BUNDLE).expect("bundle");
    let bytes = voice_file("transformer.layers.0.self_attn/cache", Some(2));
    let states = voice_states(&bundle.flow_lm_state_manifest, &bytes).expect("voice");
    assert_eq!(states[0].shape, [2, 1, 4, 2, 3]);
    let Data::F32(cache) = &states[0].data else {
        panic!("not f32")
    };
    // Keys: positions 0 and 1 hold 1 to 12; positions 2 and 3 stay NaN.
    let as_f32 = |r: std::ops::Range<i32>| r.map(|v| v as f32).collect::<Vec<_>>();
    assert_eq!(cache[0..12], as_f32(1..13)[..]);
    assert!(cache[12..24].iter().all(|x| x.is_nan()));
    // Values: the second half of the first dimension.
    assert_eq!(cache[24..36], as_f32(13..25)[..]);
    assert!(cache[36..48].iter().all(|x| x.is_nan()));
    assert_eq!(states[1].data, Data::F32(Vec::new()));
    assert_eq!(states[2].data, Data::I64(vec![2]));
    assert_eq!(voice_positions(&states), Some(2));
}

#[test]
fn an_old_voice_file_takes_its_offset_from_current_end() {
    use safetensors::tensor::{Dtype, TensorView};
    let bundle = Bundle::parse(BUNDLE).expect("bundle");
    let cache: Vec<u8> = (1..=24).flat_map(|v| (v as f32).to_le_bytes()).collect();
    let end = [0u8; 8];
    let bytes = safetensors::serialize(
        vec![
            (
                "transformer.layers.0.self_attn/cache",
                TensorView::new(Dtype::F32, vec![2, 1, 2, 2, 3], &cache).expect("view"),
            ),
            (
                "transformer.layers.0.self_attn/current_end",
                TensorView::new(Dtype::F32, vec![2], &end).expect("view"),
            ),
        ],
        None,
    )
    .expect("serialize");
    let states = voice_states(&bundle.flow_lm_state_manifest, &bytes).expect("voice");
    assert_eq!(states[2].data, Data::I64(vec![2]));
}

#[test]
fn a_voice_file_without_a_layer_or_too_long_is_an_error() {
    let bundle = Bundle::parse(BUNDLE).expect("bundle");
    let other = voice_file("transformer.layers.1.self_attn/cache", Some(2));
    assert!(voice_states(&bundle.flow_lm_state_manifest, &other).is_err());
    let mut small = bundle.flow_lm_state_manifest.clone();
    small[0].shape = vec![2, 1, 1, 2, 3];
    let bytes = voice_file("transformer.layers.0.self_attn/cache", Some(2));
    assert!(voice_states(&small, &bytes).is_err());
}

#[test]
fn the_fade_in_ramps_the_first_120_samples() {
    let mut samples = vec![1.0f32; 200];
    fade_in(&mut samples);
    assert_eq!(samples[0], 0.0);
    assert!((samples[60] - 60.0 / 119.0).abs() < 1e-6);
    assert_eq!(samples[119], 1.0);
    assert_eq!(samples[150], 1.0);
    let mut short = vec![1.0f32; 3];
    fade_in(&mut short);
    assert_eq!(short[0], 0.0);
}

#[test]
fn the_seed_depends_only_on_the_text() {
    assert_eq!(seed("Der Zug kommt."), seed("Der Zug kommt."));
    assert_ne!(seed("Der Zug kommt."), seed("Der Zug kam."));
    // The 64-bit FNV-1a of the text: the audio of a chunk stays the same across versions.
    assert_eq!(seed("foobar"), 0x8594_4171_f739_67e8);
}

// The real model: only with `RYN_TTS_PACKS` (see `engine_tests.rs`). The tests are ignored:
// run them with `--include-ignored` and the variable.

fn packs() -> PathBuf {
    std::env::var_os("RYN_TTS_PACKS")
        .map(PathBuf::from)
        .expect("set RYN_TTS_PACKS to the folder of the packs")
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn the_german_tokenizer_gives_the_ids_of_the_specification() {
    let root = packs();
    let tokenizer =
        Tokenizer::load(&root.join("natural-de").join("tokenizer.model")).expect("tokenizer");
    let cases: [(&str, &[u32]); 3] = [
        ("Ja.", &[382, 262]),
        (
            "Der Zug kommt um acht Uhr an.",
            &[532, 3017, 491, 357, 1695, 1551, 312, 262],
        ),
        ("Hallo  Welt", &[3085, 260, 640]),
    ];
    for (text, ids) in cases {
        assert_eq!(tokenizer.ids(text).expect(text), ids, "{text}");
    }
    // A decomposed ü is not normalized: byte tokens.
    assert_eq!(tokenizer.ids("u\u{308}ber").expect("ids").len(), 5);
    assert_eq!(tokenizer.ids("über").expect("ids").len(), 1);
}

/// The level of `samples`: the peak and the RMS.
fn level(samples: &[f32]) -> (f32, f32) {
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
    (peak, rms)
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn a_german_voice_speaks_a_sentence() {
    let root = packs();
    let spec = catalog::voice("natural-juergen-de").expect("voice");
    let mut synth = crate::engine::load(&root.join(spec.pack), spec).expect("load");
    let text = "Der alte Mann ging langsam die Straße hinunter und dachte an seine Kindheit.";
    let samples = synth.speak(text).expect("speak");
    let seconds = samples.len() as f32 / RATE as f32;
    // About 13 characters a second, with room on both sides.
    assert!((3.0..9.0).contains(&seconds), "{seconds}");
    let (peak, rms) = level(&samples);
    assert!(peak < 1.0, "clipped: {peak}");
    assert!(rms > 0.01, "silent: {rms}");
    // The same sentence gives the same audio.
    assert_eq!(synth.speak(text).expect("speak"), samples);

    let rtf = crate::audiobook::real_time_factor(synth.as_mut()).expect("rtf");
    eprintln!("Pocket TTS German, real-time factor {rtf:.1}");
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn every_pocket_voice_loads_and_speaks() {
    let root = packs();
    let texts: HashMap<&str, &str> = [
        ("de", "Am Abend gingen wir am Fluss entlang nach Hause."),
        ("it", "La sera tornammo a casa lungo il fiume."),
    ]
    .into_iter()
    .collect();
    for spec in catalog::voices() {
        let pack = catalog::pack(spec.pack).expect("pack");
        if pack.engine != catalog::Engine::Pocket {
            continue;
        }
        let folder = root.join(spec.pack);
        if !folder.is_dir() {
            continue;
        }
        let mut synth = crate::engine::load(&folder, spec).expect(spec.id);
        let text = texts[catalog::primary(spec.tag).as_str()];
        let samples = synth.speak(text).expect(spec.id);
        let seconds = samples.len() as f32 / RATE as f32;
        let (peak, rms) = level(&samples);
        eprintln!("{}: {seconds:.2} s, peak {peak:.2}, rms {rms:.3}", spec.id);
        assert!((1.5..6.0).contains(&seconds), "{}: {seconds}", spec.id);
        assert!(peak < 1.0 && rms > 0.01, "{}", spec.id);
    }
}

#[test]
fn a_number_is_read_as_words() {
    assert_eq!(
        spell_numbers("Im Jahr 1984 kam er.", &german()),
        "Im Jahr neunzehnhundertvierundachtzig kam er."
    );
    assert_eq!(
        spell_numbers("Sono 21 libri.", &italian()),
        "Sono ventuno libri."
    );
}

/// The seconds of sound (above -40 dB, in 40 ms windows) of `pcm` at 24 kHz.
fn voiced_seconds(pcm: &[f32]) -> f32 {
    let window = 960;
    let loud = pcm
        .chunks(window)
        .filter(|w| {
            let rms = (w.iter().map(|s| s * s).sum::<f32>() / w.len() as f32).sqrt();
            rms > 0.01
        })
        .count();
    loud as f32 * window as f32 / 24_000.0
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn a_unit_of_joined_short_sentences_is_heard() {
    let root = packs();
    for (voice, words) in [
        // What `text::join_short` makes of "„Ja.“", "„Komm schnell!“", and the next sentence.
        (
            "natural-juergen-de",
            ["„Ja, „Komm schnell, sie lachte und lief zur Tür."],
        ),
        (
            "natural-anna-de",
            ["„Ja, „Komm schnell, sie lachte und lief zur Tür."],
        ),
    ] {
        let spec = crate::catalog::voice(voice).expect("voice");
        let mut synth = crate::engine::load(&root.join(spec.pack), spec).expect("load");
        for word in words {
            let pcm = synth.speak(word).expect("speak");
            let voiced = voiced_seconds(&pcm);
            eprintln!(
                "{voice} {word}: {:.2} s, voiced {voiced:.2} s",
                pcm.len() as f32 / 24_000.0
            );
            assert!(voiced >= 1.2, "{voice} {word}: {voiced:.2} s of sound");
        }
    }
}

#[test]
fn single_quotes_and_a_colon_before_a_quotation_are_not_read() {
    // Effi Briest, Theodor Fontane, Project Gutenberg #5323.
    assert_eq!(
        spell_numbers(
            "»Freilich ist das die Hauptsache, 'Weiber weiblich, Männer männlich' - das ist es.",
            &german()
        ),
        "»Freilich ist das die Hauptsache, Weiber weiblich, Männer männlich - das ist es."
    );
    assert_eq!(
        spell_numbers("sagte: »Nun fassen wir alle vier an", &german()),
        "sagte, »Nun fassen wir alle vier an"
    );
    // Der Schulmeister und sein Sohn, Karl Heinrich Caspari, Project Gutenberg #60703.
    assert_eq!(
        spell_numbers(
            "das Gebot erfunden: ‚Im Schweiße deines Angesichts sollst du dein Brot essen!‘ — Nehmt",
            &german()
        ),
        "das Gebot erfunden, Im Schweiße deines Angesichts sollst du dein Brot essen! — Nehmt"
    );
    // Effi Briest: the closing "'" after "…" goes too.
    assert_eq!(
        spell_numbers(
            "ah, bah; 'Bächlein, laß dein Rauschen sein …' und dann",
            &german()
        ),
        "ah, bah; Bächlein, lass dein Rauschen sein … und dann"
    );
    // An apostrophe in a word or at its end stays.
    assert_eq!(
        spell_numbers("Wie geht's? Ich hab' es.", &german()),
        "Wie geht's? Ich hab' es."
    );
}

#[test]
fn every_colon_is_a_comma() {
    // Effi Briest, Theodor Fontane, Project Gutenberg #5323.
    assert_eq!(
        spell_numbers("Ich will dir was bestellen: Die Mama", &german()),
        "Ich will dir was bestellen, Die Mama"
    );
    assert_eq!(
        spell_numbers("Mit acht Bildern ::", &german()),
        "Mit acht Bildern ,"
    );
}
