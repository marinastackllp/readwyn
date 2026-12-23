use std::collections::HashSet;

use super::*;

#[test]
fn every_id_is_unique_and_every_voice_has_its_pack() {
    let pack_ids: HashSet<_> = packs().iter().map(|p| p.id).collect();
    assert_eq!(pack_ids.len(), packs().len());
    let voice_ids: HashSet<_> = voices().iter().map(|v| v.id).collect();
    assert_eq!(voice_ids.len(), voices().len());
    for v in voices() {
        let pack = pack(v.pack).expect(v.id);
        assert!(
            pack.languages.contains(&primary(v.tag).as_str()),
            "{}",
            v.id
        );
        let file = match pack.engine {
            Engine::Kokoro => Some(format!("{}.bin", v.engine_voice)),
            Engine::Pocket => Some(format!("{}.safetensors", v.engine_voice)),
            Engine::Piper => None,
        };
        if let Some(file) = file {
            assert!(pack.files.iter().any(|f| f.name == file), "{}", v.id);
        }
    }
}

#[test]
fn no_download_is_larger_than_300_mb() {
    for p in packs() {
        assert!(p.size() <= 300_000_000, "{} is {} bytes", p.id, p.size());
    }
}

#[test]
fn every_file_is_pinned_to_its_revision_and_hash() {
    for p in packs() {
        assert_eq!(p.revision.len(), 40);
        assert!(p.files[0].url.contains(p.revision), "{}", p.id);
        for f in p.files {
            assert!(f.url.starts_with("https://huggingface.co/"), "{}", f.url);
            // Each file at a revision of its repository: the revision of the pack, or for
            // the voices of a Pocket TTS pack, the revision of the voice repository.
            let revision = f
                .url
                .split("/resolve/")
                .nth(1)
                .and_then(|rest| rest.split('/').next())
                .unwrap_or_default();
            assert!(
                revision == p.revision
                    || (p.engine == Engine::Pocket && revision == POCKET_VOICES_REVISION),
                "{}",
                f.url
            );
            assert_eq!(f.sha256.len(), 64, "{}", f.url);
            assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(f.size > 0);
            assert!(!f.name.contains('/'));
        }
    }
}

#[test]
fn a_kokoro_or_pocket_pack_is_natural_and_a_piper_pack_is_standard() {
    for v in voices() {
        let engine = pack(v.pack).map(|p| p.engine);
        let expected = match engine {
            Some(Engine::Piper) => Quality::Standard,
            _ => Quality::Natural,
        };
        assert_eq!(v.quality, expected, "{}", v.id);
    }
}

#[test]
fn the_voices_of_a_language_list_natural_first() {
    let english = voices_for("en-AU");
    assert_eq!(english[0].id, "natural-heart");
    let first_standard = english
        .iter()
        .position(|v| v.quality == Quality::Standard)
        .expect("a standard voice");
    assert!(
        english[first_standard..]
            .iter()
            .all(|v| v.quality == Quality::Standard)
    );
    assert!(voices_for("ja").is_empty());
}

#[test]
fn the_primary_language_has_two_letters() {
    for (tag, language) in [
        ("EN_us", "en"),
        ("en-GB", "en"),
        ("eng", "en"),
        ("fra", "fr"),
        ("pt_BR", "pt"),
        ("ger", "de"),
        ("grc", "grc"),
        ("", ""),
    ] {
        assert_eq!(primary(tag), language);
    }
}

#[test]
fn the_natural_download_adds_five_languages() {
    let natural = pack("natural").expect("natural");
    assert_eq!(natural.languages, ["en", "es", "fr", "pt", "it"]);
    // The languages that passed the pronunciation check.
    let mut all = languages();
    all.sort();
    assert_eq!(
        all,
        [
            "cs", "de", "en", "es", "fi", "fr", "it", "nl", "pl", "pt", "ru", "zh"
        ]
    );
    // Portuguese has Brazilian Natural voices only; Dutch, Polish, Czech, Chinese, Finnish,
    // and Russian have Standard voices only; Swedish, Ukrainian, Hindi, and Japanese have
    // none.
    assert!(
        voices_for("pt")
            .iter()
            .all(|v| v.quality == Quality::Natural)
    );
    for language in ["nl", "pl", "cs", "zh", "fi", "ru"] {
        let voices = voices_for(language);
        assert!(!voices.is_empty(), "{language}");
        assert!(voices.iter().all(|v| v.quality == Quality::Standard));
    }
    for language in ["sv", "uk", "hi", "ja"] {
        assert!(voices_for(language).is_empty(), "{language}");
    }
}

#[test]
fn the_pocket_download_adds_german() {
    let german = pack("natural-de").expect("natural-de");
    assert_eq!(german.engine, Engine::Pocket);
    assert_eq!(german.languages, ["de"]);
    for name in [
        "bundle.json",
        "tokenizer.model",
        crate::pocket::TEXT_CONDITIONER,
        crate::pocket::FLOW_LM_MAIN,
        crate::pocket::FLOW_LM_FLOW,
        crate::pocket::MIMI_DECODER,
    ] {
        assert!(german.files.iter().any(|f| f.name == name), "{name}");
    }
    let voices = voices_for("de");
    // The voices that passed the pronunciation check.
    assert!((2..=5).contains(&voices.len()));
    assert!(voices.iter().all(|v| v.pack == "natural-de"));
    assert!(!german.credits.is_empty());
    // Italian is in the Kokoro download, which its check prefers to Pocket TTS.
    assert!(pack("natural-it").is_none());
    assert!(pack("natural-nl").is_none());
}

#[test]
fn each_german_voice_from_the_vctk_corpus_has_its_credit() {
    // The table of the German clips names the source of the recordings of each voice.
    let notice = include_str!("../samples/NOTICE.md");
    let german = voices_for("de");
    for voice in &german {
        let row = notice
            .lines()
            .find(|l| l.contains(&format!("`{}.opus`", voice.id)))
            .expect(voice.id);
        assert_eq!(
            voice.credits.contains(&VCTK),
            row.contains("VCTK"),
            "{}: {row}",
            voice.id
        );
    }
    assert_eq!(german.iter().filter(|v| v.credits == [VCTK]).count(), 4);
}

#[test]
fn the_stamp_of_a_pack_changes_with_each_of_its_files() {
    let natural = pack("natural").expect("natural");
    let stamp = natural.stamp();
    assert!(stamp.starts_with(natural.revision), "{stamp}");
    let mut files = natural.files.to_vec();
    files[0].sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
    let changed = Pack {
        files: Box::leak(files.into_boxed_slice()),
        ..*natural
    };
    assert_ne!(changed.stamp(), stamp);
    assert_eq!(natural.stamp(), stamp, "the same files give the same stamp");
}

#[test]
fn the_audio_stamp_changes_with_the_front_end_and_not_the_download() {
    let cori = pack("standard-cori").expect("cori");
    let audio = cori.audio_stamp();
    assert!(audio.starts_with(&cori.stamp()), "{audio}");
    assert_ne!(audio, cori.stamp());
    // Each engine has its own front end.
    let german = pack("natural-de").expect("de");
    assert_ne!(
        audio.trim_start_matches(&cori.stamp()),
        german.audio_stamp().trim_start_matches(&german.stamp())
    );
}

#[test]
fn a_voice_with_scales_of_its_own_has_them_in_its_audio_stamp() {
    // Readwyn sets the scales of a Piper voice that reads above the 7 % line with the
    // scales of its model.
    for id in ["standard-rdh", "standard-alex-nl", "standard-dmitri"] {
        let pack = pack(id).expect(id);
        assert_eq!(pack.engine, Engine::Piper, "{id}");
        let [noise, length, noise_w] = piper_scales(id).expect(id);
        // `standard-dmitri` speaks with no noise of the sounds (`noise_scale` 0).
        assert!(noise >= 0.0 && length > 0.0 && noise_w > 0.0, "{id}");
        assert!(
            pack.audio_stamp()
                .ends_with(&format!(" scales {noise} {length} {noise_w}")),
            "{}",
            pack.audio_stamp()
        );
    }
    // A voice without scales of its own keeps the scales of its model.
    assert_eq!(piper_scales("standard-cori"), None);
    assert!(
        !pack("standard-cori")
            .expect("cori")
            .audio_stamp()
            .contains("scales")
    );
}

#[test]
fn a_download_that_reads_espeak_ng_takes_the_data_of_its_languages() {
    let names = |id: &str| -> Vec<&'static str> {
        pack(id)
            .expect(id)
            .all_files()
            .iter()
            .map(|f| f.name)
            .collect()
    };
    let czech = names("standard-jirka");
    for name in [
        "model.onnx",
        "espeak-ng-data/phondata",
        "espeak-ng-data/en_dict",
        "espeak-ng-data/cs_dict",
        "espeak-ng-data/lang/zlw/cs",
        "espeak-ng-data/COPYING",
    ] {
        assert!(czech.contains(&name), "{name}");
    }
    assert!(!czech.contains(&"espeak-ng-data/cmn_dict"));
    let natural = names("natural");
    for name in ["es_dict", "fr_dict", "pt_dict", "it_dict"] {
        assert!(
            natural.contains(&format!("espeak-ng-data/{name}").as_str()),
            "{name}"
        );
    }
    // Pocket TTS reads text: no espeak-ng.
    assert!(
        !names("natural-de")
            .iter()
            .any(|n| n.starts_with("espeak-ng-data/"))
    );
    for p in packs() {
        for f in p
            .all_files()
            .iter()
            .filter(|f| f.name.starts_with("espeak-ng-data/"))
        {
            assert!(
                f.url
                    .starts_with("https://readwyn.com/voices/espeak-ng/1.52.0/espeak-ng-data/"),
                "{}",
                f.url
            );
            assert_eq!(f.sha256.len(), 64, "{}", f.url);
        }
        // The size and the stamp count the data too.
        let all: u64 = p.all_files().iter().map(|f| f.size).sum();
        assert_eq!(p.size(), all, "{}", p.id);
    }
}

#[test]
fn the_site_serves_each_file_of_the_espeak_data_as_the_catalog_pins_it() {
    let site = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/static");
    for file in crate::espeak_data::FILES {
        let path = file
            .url
            .strip_prefix("https://readwyn.com/")
            .expect(file.url);
        let bytes = std::fs::read(site.join(path)).expect(path);
        assert_eq!(bytes.len() as u64, file.size, "{path}");
        assert_eq!(ryn_hash::sha256_hex(&bytes), file.sha256, "{path}");
    }
}

/// The app binary embeds no pronunciation data: a pack that phonemizes English downloads
/// it. Kokoro English reads the lexicons and the tagger of misaki-rs, and the English
/// dictionary of piper-plus-g2p for a word outside them. A Piper voice reads the English
/// dictionary where espeak-ng is not found.
#[test]
fn a_download_that_phonemizes_english_takes_the_pronunciation_data() {
    let names = |id: &str| -> Vec<&'static str> {
        pack(id)
            .expect(id)
            .all_files()
            .iter()
            .map(|f| f.name)
            .collect()
    };
    let natural = names("natural");
    for name in [
        "pronunciation/us_gold.json",
        "pronunciation/us_silver.json",
        "pronunciation/gb_gold.json",
        "pronunciation/gb_silver.json",
        "pronunciation/tagger.bin",
        "pronunciation/cmudict_data.json",
        "pronunciation/LICENSE-misaki-rs",
        "pronunciation/LICENSE-piper-plus-g2p",
    ] {
        assert!(natural.contains(&name), "{name}");
    }
    let joe = names("standard-joe");
    assert!(joe.contains(&"pronunciation/cmudict_data.json"));
    assert!(joe.contains(&"pronunciation/LICENSE-piper-plus-g2p"));
    assert!(!joe.contains(&"pronunciation/us_gold.json"));
    // Czech and Pocket TTS German phonemize no English with these files.
    for id in ["standard-jirka", "natural-de"] {
        assert!(
            !names(id).iter().any(|n| n.starts_with("pronunciation/")),
            "{id}"
        );
    }
    for p in packs() {
        for f in p
            .all_files()
            .iter()
            .filter(|f| f.name.starts_with("pronunciation/"))
        {
            assert!(
                f.url
                    .starts_with("https://readwyn.com/voices/pronunciation/"),
                "{}",
                f.url
            );
            assert_eq!(f.sha256.len(), 64, "{}", f.url);
        }
    }
}

#[test]
fn the_site_serves_each_file_of_the_pronunciation_data_as_the_catalog_pins_it() {
    let site = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/static");
    for file in crate::pronunciation_data::FILES {
        let path = file
            .url
            .strip_prefix("https://readwyn.com/")
            .expect(file.url);
        let bytes = std::fs::read(site.join(path)).expect(path);
        assert_eq!(bytes.len() as u64, file.size, "{path}");
        assert_eq!(ryn_hash::sha256_hex(&bytes), file.sha256, "{path}");
    }
}
