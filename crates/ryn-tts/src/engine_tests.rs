use std::path::PathBuf;

use super::*;
use crate::catalog;

fn vocab() -> HashMap<char, i64> {
    [('$', 0), (' ', 16), ('a', 43), ('b', 44), ('ˈ', 156)]
        .into_iter()
        .collect()
}

#[test]
fn kokoro_tokens_leave_out_unknown_symbols() {
    assert_eq!(
        kokoro_tokens("ab❓ a", &vocab()),
        vec![vec![43, 44, 16, 43]]
    );
    assert!(kokoro_tokens("❓", &vocab()).is_empty());
}

#[test]
fn kokoro_tokens_split_at_a_space_under_the_limit() {
    let word = "ab".repeat(50);
    let long = [word.as_str(); 8].join(" ");
    let parts = kokoro_tokens(&long, &vocab());
    assert!(parts.len() >= 2);
    for part in &parts {
        assert!(part.len() <= KOKORO_MAX_TOKENS);
    }
    let total: usize = parts.iter().map(Vec::len).sum();
    // Every symbol is in a part; at most the spaces at the cuts are gone.
    assert!(total + parts.len() >= long.chars().count());
}

#[test]
fn the_style_row_follows_the_number_of_tokens() {
    let voice: Vec<f32> = (0..510 * 256).map(|i| (i / 256) as f32).collect();
    assert_eq!(kokoro_style(&voice, 3).map(|r| r[0]), Some(3.0));
    assert_eq!(kokoro_style(&voice, 9999).map(|r| r[0]), Some(509.0));
    assert_eq!(kokoro_style(&[], 3), None);
}

#[test]
fn piper_ids_take_the_longest_key_and_a_pad_after_each() {
    let map: HashMap<String, Vec<i64>> = [
        ("_", 0),
        ("^", 1),
        ("$", 2),
        (" ", 3),
        ("a", 14),
        ("ɪ", 74),
        ("aɪ", 160),
        ("t", 32),
        ("ʃ", 96),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), vec![v]))
    .collect();
    assert_eq!(
        piper_ids("taɪ ʃ?", &map, true),
        vec![1, 0, 32, 0, 160, 0, 3, 0, 96, 0, 2]
    );
}

#[test]
fn piper_ids_of_a_pinyin_voice_keep_the_pads_of_the_front_end() {
    let map: HashMap<String, Vec<i64>> = [
        ("_", 0),
        ("^", 1),
        ("$", 2),
        ("n", 10),
        ("i", 39),
        ("2", 65),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), vec![v]))
    .collect();
    // The front end puts a pad after each syllable and each mark ([`crate::pinyin`]).
    assert_eq!(piper_ids("ni2_", &map, false), vec![1, 0, 10, 39, 65, 0, 2]);
}

/// The folder of the packs of the real voices for these tests: `RYN_TTS_PACKS`, with
/// one folder for each pack (`natural`, `standard-joe`). The tests are ignored: run them
/// with `--include-ignored` and the variable.
fn packs() -> PathBuf {
    std::env::var_os("RYN_TTS_PACKS")
        .map(PathBuf::from)
        .expect("set RYN_TTS_PACKS to the folder of the packs")
}

fn speak(voice: &str, text: &str) -> Vec<f32> {
    let root = packs();
    let spec = catalog::voice(voice).expect("voice");
    let mut synth = load(&root.join(spec.pack), spec).expect("load");
    synth.speak(text).expect("speak")
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn a_kokoro_voice_speaks_a_sentence() {
    let samples = speak("natural-heart", "It was the best of times.");
    let seconds = samples.len() as f32 / RATE as f32;
    assert!((1.0..4.0).contains(&seconds), "{seconds}");
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn a_piper_voice_speaks_a_sentence() {
    let samples = speak("standard-joe", "It was the best of times.");
    let seconds = samples.len() as f32 / RATE as f32;
    assert!((1.0..4.0).contains(&seconds), "{seconds}");
}

#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn a_piper_model_of_two_speakers_speaks_with_one_of_them() {
    let samples = speak("standard-sharvard", "Era el mejor de los tiempos.");
    let seconds = samples.len() as f32 / RATE as f32;
    assert!((1.0..4.0).contains(&seconds), "{seconds}");
}

/// The Chinese voice reads pinyin from espeak-ng, with no fallback: it speaks only if the
/// program is found and reads the `espeak-ng-data` of the pack (the Linux packages and the
/// macOS app carry no data).
#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn the_chinese_voice_speaks_through_espeak_ng_with_the_data_of_its_pack() {
    let samples = speak("standard-chaowen", "你好，世界。");
    let seconds = samples.len() as f32 / RATE as f32;
    assert!((0.5..4.0).contains(&seconds), "{seconds}");
}

/// Every pack of the catalog that `RYN_TTS_PACKS` holds loads and speaks its sample: with
/// the ONNX Runtime of `tools/ort-build` (`ORT_LIB_LOCATION`), this shows that the build has
/// every operator of the voices (`docs/build-and-test.md`, "ONNX Runtime").
#[test]
#[ignore = "on request, the speech checks: needs the packs of the real voices in RYN_TTS_PACKS"]
fn every_downloaded_pack_speaks_its_sample() {
    let root = packs();
    let mut spoken = 0;
    for pack in catalog::packs() {
        if !root.join(pack.id).is_dir() {
            continue;
        }
        let voice = catalog::voices()
            .iter()
            .find(|v| v.pack == pack.id)
            .expect("a pack has a voice");
        let text = crate::samples::text(&catalog::primary(voice.tag));
        let mut synth = load(&root.join(pack.id), voice).expect(pack.id);
        let samples = synth
            .speak(text)
            .unwrap_or_else(|e| panic!("{}: {e}", pack.id));
        assert!(samples.len() > RATE as usize / 2, "{}", pack.id);
        spoken += 1;
    }
    assert!(spoken > 0, "no pack in {}", root.display());
}
