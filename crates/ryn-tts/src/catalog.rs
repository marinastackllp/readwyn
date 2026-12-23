//! The curated voices: the downloads (packs) and the voices in them.
//!
//! The list ships with the app and changes only with a release. Each file is pinned to
//! one revision of its repository, with its size and its SHA-256. A voice is in the list
//! only if its licence permits commercial use (`docs/information/listening.md`,
//! "Downloads, licences, and the clean room").
//!
//! - Natural voices come from Kokoro-82M (one download for English, Spanish, French,
//!   Portuguese, and Italian) and from Pocket TTS (one download for German). The export
//!   of Pocket TTS has no 6-layer bundle for Dutch.
//! - Standard voices come from Piper: one download for each voice. Only the voices of
//!   `OHF-Voice/piper1-gpl/docs/COMMERCIAL_USE.md`, in their retrained versions.

use ryn_text::text;
use serde::{Deserialize, Serialize};

/// The engine that runs a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    Kokoro,
    Piper,
    Pocket,
}

impl Engine {
    /// The fewest words of one call of the engine: a shorter sentence joins the next
    /// ones ([`crate::text::join_short`]). Pocket TTS says nothing or a wrong word for a
    /// text of a few words.
    pub fn min_words(self) -> usize {
        match self {
            Engine::Pocket => 5,
            Engine::Kokoro | Engine::Piper => 0,
        }
    }

    pub fn name(self) -> &'static str {
        // Not UI text: the names of the engines: names of products.
        match self {
            Engine::Kokoro => "Kokoro",
            Engine::Piper => "Piper",
            Engine::Pocket => "Pocket TTS",
        }
    }
}

/// The one quality label of a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    Natural,
    Standard,
}

impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Quality::Natural => text!("tts-quality-natural"),
            Quality::Standard => text!("tts-quality-standard"),
        }
    }
}

/// One file of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackFile {
    /// The name of the file in the folder of the pack.
    pub name: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// A credit that the licence of a voice asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    /// The key of the source and its authors, for example "hifi": [`Credit::source_words`]
    /// gives "Hi-Fi TTS by Cori Samuel and others".
    pub source: &'static str,
    /// The name of the licence, for example "CC BY 4.0", or the key of a licence without
    /// a name: [`Credit::licence_words`].
    pub licence: &'static str,
    pub licence_url: &'static str,
}

impl Credit {
    /// The words of the source of the recordings.
    pub fn source_words(&self) -> &'static str {
        match self.source {
            "hifi" => text!("tts-credit-hifi"),
            "serena" => text!("tts-credit-serena"),
            "pocket" => text!("tts-credit-pocket"),
            "jenny" => text!("tts-credit-jenny"),
            "sharvard" => text!("tts-credit-sharvard"),
            "alba" => text!("tts-credit-alba"),
            "siwis" => text!("tts-credit-siwis"),
            "vctk" => text!("tts-credit-vctk"),
            other => other,
        }
    }

    /// The words of the licence: its name, or the words of a licence without a name.
    pub fn licence_words(&self) -> &'static str {
        match self.licence {
            "jenny" => text!("tts-licence-jenny"),
            other => other,
        }
    }
}

/// One download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    /// The identity of the pack, also the name of its folder: `natural`,
    /// `standard-joe`.
    pub id: &'static str,
    pub engine: Engine,
    /// The model and its revision, as the AI mark of an audio file names it.
    pub model: &'static str,
    /// The revision of the repository that every file comes from.
    pub revision: &'static str,
    /// The languages that the pack adds, as BCP 47 primary tags, in the order of the UI.
    pub languages: &'static [&'static str],
    pub files: &'static [PackFile],
    pub credits: &'static [Credit],
}

impl Pack {
    /// The size of the download: the sum of its files.
    pub fn size(&self) -> u64 {
        self.all_files().iter().map(|f| f.size).sum()
    }

    /// Every file of the download: the files of the voices, then, for an engine that
    /// reads the IPA of espeak-ng (Kokoro, Piper), the `espeak-ng-data` of its languages
    /// from readwyn.com. Pocket TTS reads text.
    pub fn all_files(&self) -> Vec<PackFile> {
        let mut out = self.files.to_vec();
        if self.engine != Engine::Pocket {
            out.extend(espeak_files(self.languages));
            out.extend(pronunciation_files(self.engine, self.languages));
        }
        out
    }

    /// The identity of the files of the pack: the revision, a space, and 16 hex digits of
    /// the SHA-256 of the names and hashes of its files. The marker of a downloaded pack
    /// and the key of the audio cache hold it, so another file (another graph of the same
    /// revision) makes the pack download again and its audio new.
    pub fn stamp(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        for file in self.all_files() {
            hash.update(file.name.as_bytes());
            hash.update([0]);
            hash.update(file.sha256.as_bytes());
        }
        let digest = hex::encode(hash.finalize());
        format!("{} {}", self.revision, &digest[..16])
    }

    /// The identity of the audio of the pack, for the keys of the audio cache and of an
    /// audiobook: the [`Pack::stamp`] and the front end of the engine (how the text
    /// becomes the input of the model). A change of the front end gives new audio, and
    /// the pack does not download again.
    pub fn audio_stamp(&self) -> String {
        let front_end = match self.engine {
            // espeak-ng as a separate program (2026-11-14), misaki-rs for English Kokoro.
            // 2: the rules of the text of a book, the Russian rules of the IPA, and the
            // marks before a closing quote (2026-12-17). 3, 4: more rules of the text (2026-12-23).
            Engine::Piper => "phonemes-espeak-4",
            // 3: the apostrophe of a word before a mark (2026-12-22). 4, 5: more rules of the text.
            Engine::Kokoro => "phonemes-espeak-5",
            Engine::Pocket => "text-4",
        };
        match piper_scales(self.id) {
            Some([noise, length, noise_w]) => {
                // Not UI text: the key of the audio of a voice with scales of its own.
                format!(
                    "{} {front_end} scales {noise} {length} {noise_w}",
                    self.stamp()
                )
            }
            None => format!("{} {front_end}", self.stamp()),
        }
    }
}

/// The scales of a Piper voice that Readwyn sets in place of the `inference` scales of
/// its `model.onnx.json`: `[noise_scale, length_scale, noise_w]`, by the identity of the
/// pack. The pronunciation check gave these voices more than 7 % WER with the scales of
/// the model (`docs/information/listening.md`, "The limit that a voice must pass"):
/// less noise, and for Dutch a slower speech, make the words clearer. The audio stamp of the pack
/// holds the scales, so a change gives new audio.
pub fn piper_scales(pack: &str) -> Option<[f32; 3]> {
    match pack {
        "standard-rdh" | "standard-alex-nl" => Some([0.333, 1.15, 0.333]),
        "standard-dmitri" => Some([0.0, 1.0, 0.8]),
        _ => None,
    }
}

/// One voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceSpec {
    /// The identity of the voice: `natural-heart`. The setting of a book and of a
    /// language holds it.
    pub id: &'static str,
    /// The name that the UI shows: "Heart".
    pub name: &'static str,
    /// The language and the region as a BCP 47 tag: "en-US".
    pub tag: &'static str,
    /// The accent that the UI shows: "American".
    pub accent: &'static str,
    pub quality: Quality,
    pub pack: &'static str,
    /// The voice inside the pack: the file stem of a Kokoro voice, the model of a Piper
    /// voice ("model", or "model:F" for one speaker of a model of several), the
    /// embedding of a Pocket TTS voice.
    pub engine_voice: &'static str,
    /// The credits that this voice needs beside the credits of its pack: the recordings of
    /// one voice of a pack can have a source of their own.
    pub credits: &'static [Credit],
}

const KOKORO_REVISION: &str = "1939ad2a8e416c0acfeecc08a694d14ef25f2231";
const PIPER_REVISION: &str = "6b9cfaacb4fb2e02a9621227e3c1a48bec9710c3";

const HIFI_TTS: Credit = Credit {
    source: "hifi",
    // Not UI text: the name of a licence.
    licence: "CC BY 4.0",
    licence_url: "https://creativecommons.org/licenses/by/4.0/",
};

const SERENA: Credit = Credit {
    source: "serena",
    // Not UI text: the name of a licence.
    licence: "CC BY 4.0",
    licence_url: "https://creativecommons.org/licenses/by/4.0/",
};

/// The revision of the ONNX export `KevinAHM/pocket-tts-onnx`: the 6-layer language
/// bundles of April 2026.
const POCKET_REVISION: &str = "58a6d00cf13d239b6748cb0769f35c580a8f606c";
/// The revision of `kyutai/pocket-tts-without-voice-cloning` whose voice files fit the
/// weights of these bundles (`docs/clean-room/pocket-tts.md`, "Model versions"). A voice
/// file of a later revision belongs to retrained weights: the model ends speech at the
/// wrong place.
pub const POCKET_VOICES_REVISION: &str = "e041936c75475d350b405bc870bcf7c22da4e9e6";

const POCKET_TTS: Credit = Credit {
    source: "pocket",
    // Not UI text: the name of a licence.
    licence: "CC BY 4.0",
    licence_url: "https://creativecommons.org/licenses/by/4.0/",
};

/// The recordings behind four German voices of Pocket TTS (`crates/ryn-tts/samples/NOTICE.md`).
const VCTK: Credit = Credit {
    source: "vctk",
    // Not UI text: the name of a licence.
    licence: "CC BY 4.0",
    licence_url: "https://creativecommons.org/licenses/by/4.0/",
};

/// A file of a bundle of the export, in the folder of `$lang`.
macro_rules! pocket_file {
    ($lang:literal, $name:expr, $size:literal, $sha:literal) => {
        PackFile {
            name: $name,
            url: concat!(
                "https://huggingface.co/KevinAHM/pocket-tts-onnx/resolve/",
                "58a6d00cf13d239b6748cb0769f35c580a8f606c/onnx/",
                $lang,
                "/",
                $name
            ),
            size: $size,
            sha256: $sha,
        }
    };
}

/// The voice file `$stem.safetensors` of `$lang`.
macro_rules! pocket_voice {
    ($lang:literal, $stem:literal, $size:literal, $sha:literal) => {
        PackFile {
            name: concat!($stem, ".safetensors"),
            url: concat!(
                "https://huggingface.co/kyutai/pocket-tts-without-voice-cloning/resolve/",
                "e041936c75475d350b405bc870bcf7c22da4e9e6/languages/",
                $lang,
                "/embeddings/",
                $stem,
                ".safetensors"
            ),
            size: $size,
            sha256: $sha,
        }
    };
}

const POCKET_GERMAN_FILES: &[PackFile] = &[
    pocket_file!(
        "german",
        "bundle.json",
        24362,
        "7f032e4df0db3a02e24871dfa496e2b7ffa095dd98640bfcf12c04b8671ac60e"
    ),
    pocket_file!(
        "german",
        "tokenizer.model",
        59837,
        "389079b9c67cd17ff1c565d53bc695df390b4ca8abf2300947e659585edd9d2a"
    ),
    pocket_file!(
        "german",
        "text_conditioner.onnx",
        16388344,
        "a004c74047bc1c4208f6ca150c6337fb541ab03e154493f456d43baa0fd469f1"
    ),
    pocket_file!(
        "german",
        "flow_lm_main_int8.onnx",
        76341079,
        "3d5e9cd303ecd26fc75b91e2766bce6de3d274d397d3ee9a392f6299366681ef"
    ),
    pocket_file!(
        "german",
        "flow_lm_flow_int8.onnx",
        9962530,
        "2b0eb8381c49672ac1050c50221db02033b5dc6c346ab45c67bd05344257f06c"
    ),
    pocket_file!(
        "german",
        "mimi_decoder_int8.onnx",
        22684077,
        "3fe868810d66fa0c26bb3ae0d5ee65cae83028c0fe83398bcf3d96478f68083b"
    ),
    pocket_voice!(
        "german",
        "anna",
        7816440,
        "6aa8e46421e4a8a602976918ed407fde55e7603b313acbe2e4432905b8bee7bc"
    ),
    pocket_voice!(
        "german",
        "juergen",
        6243576,
        "826efa0f02676cb34743e329ff3042f406b9aa05e6110e7ce9a342e289e5f29c"
    ),
    pocket_voice!(
        "german",
        "eponine",
        6931704,
        "111350eaf68881da45a08239541b445481756365ac03308234a863f070334f33"
    ),
    pocket_voice!(
        "german",
        "michael",
        7275768,
        "6a491e111f277fab05bc05696691d621fd0847ae3b3be9271beb64453970d0f2"
    ),
    pocket_voice!(
        "german",
        "vera",
        6735096,
        "53727005ebf05cac548aa372e26f93ca89b883210b904b58449c247a4f5444d1"
    ),
];

macro_rules! kokoro_file {
    ($name:expr, $path:expr, $size:literal, $sha:literal) => {
        PackFile {
            name: $name,
            url: concat!(
                "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/",
                "1939ad2a8e416c0acfeecc08a694d14ef25f2231/",
                $path
            ),
            size: $size,
            sha256: $sha,
        }
    };
}

macro_rules! kokoro_voice {
    ($stem:literal, $sha:literal) => {
        kokoro_file!(
            concat!($stem, ".bin"),
            concat!("voices/", $stem, ".bin"),
            522240,
            $sha
        )
    };
}

const KOKORO_FILES: &[PackFile] = &[
    kokoro_file!(
        "model.onnx",
        "onnx/model_quantized.onnx",
        92361116,
        "fbae9257e1e05ffc727e951ef9b9c98418e6d79f1c9b6b13bd59f5c9028a1478"
    ),
    kokoro_file!(
        "tokenizer.json",
        "tokenizer.json",
        3497,
        "77a02c8e164413299b4b4c403b14f8e0e1c1b727db4d46a09d6327b861060a34"
    ),
    kokoro_voice!(
        "af_heart",
        "d583ccff3cdca2f7fae535cb998ac07e9fcb90f09737b9a41fa2734ec44a8f0b"
    ),
    kokoro_voice!(
        "af_bella",
        "f69d836209b78eb8c66e75e3cda491e26ea838a3674257e9d4e5703cbaf55c8b"
    ),
    kokoro_voice!(
        "am_michael",
        "1d1f21dd8da39c30705cd4c75d039d265e9bc4a2a93ed09bc9e1b1225eb95ba1"
    ),
    kokoro_voice!(
        "bf_emma",
        "669fe0647f9dd04fcab92f1439a40eeb4c8b4ab1f82e4996fe3d918ce4a63b73"
    ),
    kokoro_voice!(
        "bm_george",
        "c4b235a4c1f2cd3b939fed08b899ce9385638b763f7b73a59616c4fc9bd6c9bc"
    ),
    kokoro_voice!(
        "bm_fable",
        "f889083196807b4adb15e9204252165f503b8d33d3982e681c52443c49d798f1"
    ),
    kokoro_voice!(
        "ef_dora",
        "f66ec66bd295acb18372e37008533a9a3228483ccd294e7538d5d9294ac9a532"
    ),
    kokoro_voice!(
        "em_alex",
        "27809e9eafdcbcfff90a3016c697568676531de2a2c39cee29c96c7bd6b83e95"
    ),
    kokoro_voice!(
        "ff_siwis",
        "a35f5675ad08948e326ae75fd0ea16ba5d0042e4f76b5f3d1df77d0a48c54861"
    ),
    kokoro_voice!(
        "pf_dora",
        "3da7b5b2d91847ebf5646f57631af6ececae3c29a89cd300f06edf9aa6cfe9ee"
    ),
    kokoro_voice!(
        "pm_alex",
        "0175c753f59c54e7fd5a995bedef0c5ff2fb67e0043dd3dcb2ae74ec2acbeb2a"
    ),
    kokoro_voice!(
        "if_sara",
        "409b69248798fcdc2542330c76953d230710f19b057e59cb82fdc3c4cf71265c"
    ),
    kokoro_voice!(
        "im_nicola",
        "bc578e510d52a96d6940d46f12e96d7b3df00905dbea075113226d100e6e1ab0"
    ),
];

macro_rules! piper_pack {
    (
        $id:literal, $stem:literal, $dir:literal, $lang:literal,
        $size:literal, $sha:literal,
        $json_size:literal, $json_sha:literal,
        $card_size:literal, $card_sha:literal,
        $credits:expr
    ) => {
        Pack {
            id: $id,
            engine: Engine::Piper,
            model: concat!("piper ", $stem, " 6b9cfaac"),
            revision: PIPER_REVISION,
            languages: &[$lang],
            files: &[
                PackFile {
                    name: "model.onnx",
                    url: concat!(
                        "https://huggingface.co/rhasspy/piper-voices/resolve/",
                        "6b9cfaacb4fb2e02a9621227e3c1a48bec9710c3/",
                        $dir,
                        "/",
                        $stem,
                        ".onnx"
                    ),
                    size: $size,
                    sha256: $sha,
                },
                PackFile {
                    name: "model.onnx.json",
                    url: concat!(
                        "https://huggingface.co/rhasspy/piper-voices/resolve/",
                        "6b9cfaacb4fb2e02a9621227e3c1a48bec9710c3/",
                        $dir,
                        "/",
                        $stem,
                        ".onnx.json"
                    ),
                    size: $json_size,
                    sha256: $json_sha,
                },
                PackFile {
                    name: "MODEL_CARD",
                    url: concat!(
                        "https://huggingface.co/rhasspy/piper-voices/resolve/",
                        "6b9cfaacb4fb2e02a9621227e3c1a48bec9710c3/",
                        $dir,
                        "/MODEL_CARD"
                    ),
                    size: $card_size,
                    sha256: $card_sha,
                },
            ],
            credits: $credits,
        }
    };
}

const PACKS: &[Pack] = &[
    Pack {
        id: "natural",
        engine: Engine::Kokoro,
        model: "kokoro-82m-v1.0 int8 1939ad2a",
        revision: KOKORO_REVISION,
        languages: &["en", "es", "fr", "pt", "it"],
        files: KOKORO_FILES,
        credits: &[],
    },
    Pack {
        id: "natural-de",
        engine: Engine::Pocket,
        // Not UI text: the stamp of a version of a model.
        model: "pocket-tts-onnx german int8 58a6d00, voices e041936",
        revision: POCKET_REVISION,
        languages: &["de"],
        files: POCKET_GERMAN_FILES,
        credits: &[POCKET_TTS],
    },
    piper_pack!(
        "standard-joe",
        "en_US-joe-medium",
        "en/en_US/joe/medium",
        "en",
        63221984,
        "abf4b998e34045cbd00eaf050de2de620f81ded6eb8b85a24b022a1c2b3f08d2",
        5465,
        "7b5f0293c0bf5bda8e377be1696da84af798befeef31038e43beefc01fe858da",
        423,
        "4b319248135916e8f5433ce7a9fe5271026b05cb598bab05807b22cb17fd129b",
        &[]
    ),
    piper_pack!(
        "standard-kathleen",
        "en_US-kathleen-medium",
        "en/en_US/kathleen/medium",
        "en",
        63221984,
        "173115e17ff8efb7aa895a4957fb0bccf7c6d9048d82f8c5821902a68f959cc3",
        5470,
        "912b873d778a72bdc09cc11352093d262d596a09fe91467fd818ff4c1c836231",
        463,
        "d3b55579642e55fede59e8ba0c5c6463d0ce09841fbffad4f657b77db8f11320",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-cori",
        "en_GB-cori-medium",
        "en/en_GB/cori/medium",
        "en",
        63221984,
        "2e0a55e140de672aa19b182602b407607bd2e6c35fc6020c0b1516053c02e995",
        5471,
        "f89b01c5e483c75ce9085ff89c79446c1a95a1cb4a362f629dac3b5a4b5dde75",
        1171,
        "b1cdf93d1b0586941518677eb69c4ebd2db65573c57daeb7e45d3a658aae6cb8",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-jenny",
        "en_GB-jenny_dioco-medium",
        "en/en_GB/jenny_dioco/medium",
        "en",
        63221984,
        "62ba183a504cfcd8816ec1b50ee856ed318ccc9dd22fd0bedd7d839c95dfa20e",
        5478,
        "e489b3990e455d6378f12dbb4afa11e8e692a0168f1ed8e5c285dd2f08547567",
        475,
        "851f5b7ffe4b50ff3235192baef96a1943cda6b4bfa1c9badcf6cf78b6ffc292",
        &[
            HIFI_TTS,
            Credit {
                source: "jenny",
                licence: "jenny",
                licence_url: "https://github.com/dioco-group/jenny-tts-dataset",
            }
        ]
    ),
    piper_pack!(
        "standard-davefx",
        "es_ES-davefx-medium",
        "es/es_ES/davefx/medium",
        "es",
        63221984,
        "d2c9224e122321aac3c33343957fff4d0f465226cb74c66b0f520ca3f8c0dd07",
        5458,
        "531c4051502e1acbc10b42437f11679bfce9e3919e1796e51fabd73e01e7fd2e",
        418,
        "2d55d0d84100cde9d9ed88866c2625c89d333a45507d88aa8bae40f6de94c134",
        &[]
    ),
    piper_pack!(
        "standard-sharvard",
        "es_ES-sharvard-medium",
        "es/es_ES/sharvard/medium",
        "es",
        76753841,
        "234dc4cf0fdb53ccb76b9b2c4d7ef1330364762674c1b78c1b62d8608c528a54",
        5486,
        "1910940c6b480e0f7cbce5e0da45c8cbe2557ccbfd86a5d22cda141a3b65f521",
        882,
        "05d80690fb21967f301e69a86c61b3c2320002f941a0d7f9423c805ae653b59f",
        &[
            HIFI_TTS,
            Credit {
                source: "sharvard",
                // Not UI text: the name of a licence.
                licence: "CC BY 3.0",
                licence_url: "https://creativecommons.org/licenses/by/3.0/",
            }
        ]
    ),
    piper_pack!(
        "standard-norman",
        "en_US-norman-medium",
        "en/en_US/norman/medium",
        "en",
        63531379,
        "b9739443232a80a59c7d18810dd856899bf16a7964725f5ab81ea49b1351cb71",
        4968,
        "6c2db7f558a4a8deb9fe822583c1c5105f6c4e834dd0f9de8ad17a888ee9fe1d",
        528,
        "60eaf4d10009d1bd4a1aa555d337dae00f60421d72fee415b9139a021e7cb5d0",
        &[]
    ),
    piper_pack!(
        "standard-alba",
        "en_GB-alba-medium",
        "en/en_GB/alba/medium",
        "en",
        63221984,
        "1f9da809b6da1ef4190bb5dd6cce4f4af803274539e9cf9e0693085150bac3d7",
        5471,
        "6214603a0dd60e9dcd05502e23ef07fbe3d9af36d3189c8cc3eb129e1a099d6f",
        501,
        "0190e1016a03c46c23f8e920f395a83fc82705ed1b49ba1ded185d7d8357dd6a",
        &[
            HIFI_TTS,
            Credit {
                source: "alba",
                // Not UI text: the name of a licence.
                licence: "CC BY 4.0",
                licence_url: "https://creativecommons.org/licenses/by/4.0/",
            }
        ]
    ),
    piper_pack!(
        "standard-siwis",
        "fr_FR-siwis-medium",
        "fr/fr_FR/siwis/medium",
        "fr",
        63221984,
        "b1d946fd68d0347155fa59bce0a018924abbef3c1561181db45ca463d83963ef",
        5458,
        "df814aa3dfedd00510a07144442cc0a220ff21e43d03c3b078444fc0be68fc37",
        502,
        "f75d76ec577b5e7a49a7462883d31ef65383022387818a9a0b75bdaf90b9010c",
        &[
            HIFI_TTS,
            Credit {
                source: "siwis",
                // Not UI text: the name of a licence.
                licence: "CC BY 4.0",
                licence_url: "https://creativecommons.org/licenses/by/4.0/",
            }
        ]
    ),
    piper_pack!(
        "standard-serena",
        "it_IT-serena-medium",
        "it/it_IT/serena/medium",
        "it",
        63516051,
        "fe4e26b2c1236e2a44d2e295cad564d94a0d8b0a9fca1ccdfd70dd4af3116eb5",
        5254,
        "14cb4995874138b2792ae07753b5540942124761af9ae6609f9b520f28837881",
        266,
        "1d0dbdc0182d19f6510fd3dcd2893587912a65f8cafe6da57754863f168bbe7e",
        &[SERENA]
    ),
    piper_pack!(
        "standard-pim",
        "nl_NL-pim-medium",
        "nl/nl_NL/pim/medium",
        "nl",
        63221984,
        "1e1ed370c3b60ca734e525bdcd1f05f71b42bfb0a15693f1e89c012d72052d2a",
        5461,
        "30e5689c492f27d9c6cb8e23de78087162d3205fa8e169c33fd80bd80cbb133b",
        420,
        "3f7439321a995ecd70fdf480d4702147abb06fc9deca6d195fe5b339fb2b6d15",
        &[]
    ),
    piper_pack!(
        "standard-darkman",
        "pl_PL-darkman-medium",
        "pl/pl_PL/darkman/medium",
        "pl",
        63221984,
        "cf757ee307e3a7c23d5d8f69934deab51683d01c1c6be376d3e13146020f1530",
        5457,
        "0d98a67829a1b7ffbce7faacf4ea7bb7a7ce2ebc1598ad0289c0f6c1f352dbd0",
        419,
        "a2c89d3059a830d47fb0159973088c02ae3a4c7e56235a3abe63b9507340bdab",
        &[]
    ),
    piper_pack!(
        "standard-jirka",
        "cs_CZ-jirka-medium",
        "cs/cs_CZ/jirka/medium",
        "cs",
        63221984,
        "9bc0b76bb8f26e1d542bf7ed2ce8a6c764605a5f6edcc7663bd637d0b684c5d9",
        5465,
        "4486971d79354d2f6d376fdd74f90acc6beb4308ba64083cfb03765e2c25cec1",
        459,
        "c78a2da422eef121685d066d7c3b0ad1ce28394ba279dbd7b8c2e02b6e6ac74d",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-chaowen",
        "zh_CN-chaowen-medium",
        "zh/zh_CN/chaowen/medium",
        "zh",
        63221984,
        "83a5268616ad0aa2d3e2b67158824b5e23b24e0973473ce28859c059457b824e",
        3157,
        "57cf9bf947aa74a4e2ba41e5653b80564061c2f2d47525e8aa28c24817c19f75",
        472,
        "4f9386b738601ccfdcca09ba34deef9b976e60930a010c7d5444716d3cfdb0ef",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-paola",
        "it_IT-paola-medium",
        "it/it_IT/paola/medium",
        "it",
        63221984,
        "f9b8658aa8c01f8280aa88488f6e7643a639b6225a81514c40440a01f6364a20",
        5457,
        "41c062de55b3410bcc01e456ba6d037d56669ecbb68849ab8b330e30fc475c6e",
        452,
        "5213acedfdf04bacd511b8635697741a753aac40b769e64d9c52a58b56f78950",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-nathalie",
        "nl_BE-nathalie-medium",
        "nl/nl_BE/nathalie/medium",
        "nl",
        63221984,
        "2f12aea027806c24a0e9fb00080d2ee4cb0954604cc74e2fcdfe40b5d1015a09",
        5462,
        "862b19c3386b929624169146c3811e643f22e942e15beb2895110af219d9c6fa",
        455,
        "f3a3d03509b055f587999b26a78813859c926a0a7da67dcc42bf02552ee7b9b4",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-ronnie",
        "nl_NL-ronnie-medium",
        "nl/nl_NL/ronnie/medium",
        "nl",
        63221984,
        "c6b69203247c9ff9aaadf59ec51147fffb16bb2c2892eb92d5b75d2f9d096622",
        5464,
        "65561cb497fde442608abad1f4eb6d7193e53edbc9ad374a5ae9ee4914fe2586",
        423,
        "2077f51d464729bea701f602b84dbf364f9ca0b27041b434edd44fddc4e4798e",
        &[]
    ),
    piper_pack!(
        "standard-rdh",
        "nl_BE-rdh-medium",
        "nl/nl_BE/rdh/medium",
        "nl",
        63221984,
        "59fcf2d6037e1c12386e3d2cf6721c727f286cfeec9db5617407d3bfb4c32559",
        5457,
        "83a5719c3cf138cc5fd4a9ad7d6752982a7fb5ccf94b6b6d4a9637bcee1b5d46",
        462,
        "f1d4eccf1292d42057550d5261e4d39959c02a7c509d8516da9f2ffd661ab8d6",
        &[]
    ),
    piper_pack!(
        "standard-alex-nl",
        "nl_NL-alex-medium",
        "nl/nl_NL/alex/medium",
        "nl",
        63221984,
        "758fa64ec461545972fc3e509511b48849c6f3f5c821ad55c71d9741d4352bdc",
        5462,
        "886f7c17c6bf4e81818c76d349cbaa447f5f87e06e7c60f714bd37612c11bc3c",
        420,
        "07138cae7ed81849738f51254f648438f2f3e00bf3133d3b3024de2d04140bdb",
        &[]
    ),
    piper_pack!(
        "standard-dmitri",
        "ru_RU-dmitri-medium",
        "ru/ru_RU/dmitri/medium",
        "ru",
        63221984,
        "9ed9941bac7373f2ec1be36627e0e71a349a59ca5522d4363fd50701db05193a",
        5465,
        "b7ed744f65ec73deb57fc8e419a5db5c0c5532026cf1cd21247f75937b6fbee2",
        454,
        "4da875aca6642bd96f0327705e874cbbcc44bc1790ee1d08b3fc0eb266523e5d",
        &[HIFI_TTS]
    ),
    piper_pack!(
        "standard-harri",
        "fi_FI-harri-medium",
        "fi/fi_FI/harri/medium",
        "fi",
        63221984,
        "315cd970fc5e3dbae98998cbe9926527196c0a3ebdc7e02e21bd9e7325fd085b",
        5456,
        "b1ed2261d1778ed9aa036cee0ef2811dfe01e8bd44cc2a9804063c7930097d04",
        446,
        "49561a63fbbe0bf678a84102617615e2aa7b0b2396417e21773ba795dedd74f5",
        &[]
    ),
];

macro_rules! voice {
    ($id:literal, $name:literal, $tag:literal, $accent:literal, $q:ident, $pack:literal, $ev:literal) => {
        voice!($id, $name, $tag, $accent, $q, $pack, $ev, &[])
    };
    ($id:literal, $name:literal, $tag:literal, $accent:literal, $q:ident, $pack:literal, $ev:literal, $credits:expr) => {
        VoiceSpec {
            id: $id,
            name: $name,
            tag: $tag,
            accent: $accent,
            quality: Quality::$q,
            pack: $pack,
            engine_voice: $ev,
            credits: $credits,
        }
    };
}

// Not UI text: the voices of the catalog: the names of the voices are names; the accent is a key, and ryn-core gives its words (listening::accent_words).
const VOICES: &[VoiceSpec] = &[
    voice!(
        "natural-heart",
        "Heart",
        "en-US",
        "American",
        Natural,
        "natural",
        "af_heart"
    ),
    voice!(
        "natural-bella",
        "Bella",
        "en-US",
        "American",
        Natural,
        "natural",
        "af_bella"
    ),
    voice!(
        "natural-michael",
        "Michael",
        "en-US",
        "American",
        Natural,
        "natural",
        "am_michael"
    ),
    voice!(
        "natural-emma",
        "Emma",
        "en-GB",
        "British",
        Natural,
        "natural",
        "bf_emma"
    ),
    voice!(
        "natural-george",
        "George",
        "en-GB",
        "British",
        Natural,
        "natural",
        "bm_george"
    ),
    voice!(
        "natural-fable",
        "Fable",
        "en-GB",
        "British",
        Natural,
        "natural",
        "bm_fable"
    ),
    voice!(
        "natural-dora-es",
        "Dora",
        "es-ES",
        "Spanish",
        Natural,
        "natural",
        "ef_dora"
    ),
    voice!(
        "natural-alex-es",
        "Alex",
        "es-ES",
        "Spanish",
        Natural,
        "natural",
        "em_alex"
    ),
    // Pocket TTS (German): each language has the same 26 voice files. These are the voice
    // that was recorded in the language (Jürgen) and the voices whose speech rate was the
    // steadiest over eight test sentences, with no run past the end and no clipping. A
    // voice ships only if it passed the pronunciation check
    // (docs/information/listening.md, "The limit that a voice must pass").
    voice!(
        "natural-anna-de",
        "Anna",
        "de-DE",
        "German",
        Natural,
        "natural-de",
        "anna",
        &[VCTK]
    ),
    voice!(
        "natural-juergen-de",
        "Jürgen",
        "de-DE",
        "German",
        Natural,
        "natural-de",
        "juergen"
    ),
    voice!(
        "natural-eponine-de",
        "Eponine",
        "de-DE",
        "German",
        Natural,
        "natural-de",
        "eponine",
        &[VCTK]
    ),
    voice!(
        "natural-michael-de",
        "Michael",
        "de-DE",
        "German",
        Natural,
        "natural-de",
        "michael",
        &[VCTK]
    ),
    voice!(
        "natural-vera-de",
        "Vera",
        "de-DE",
        "German",
        Natural,
        "natural-de",
        "vera",
        &[VCTK]
    ),
    voice!(
        "standard-joe",
        "Joe",
        "en-US",
        "American",
        Standard,
        "standard-joe",
        "model"
    ),
    voice!(
        "standard-kathleen",
        "Kathleen",
        "en-US",
        "American",
        Standard,
        "standard-kathleen",
        "model"
    ),
    voice!(
        "standard-cori",
        "Cori",
        "en-GB",
        "British",
        Standard,
        "standard-cori",
        "model"
    ),
    voice!(
        "standard-jenny",
        "Jenny (Dioco)",
        "en-GB",
        "British",
        Standard,
        "standard-jenny",
        "model"
    ),
    voice!(
        "standard-davefx",
        "Davefx",
        "es-ES",
        "Spanish",
        Standard,
        "standard-davefx",
        "model"
    ),
    voice!(
        "standard-sharvard",
        "Sharvard",
        "es-ES",
        "Spanish",
        Standard,
        "standard-sharvard",
        "model"
    ),
    voice!(
        "natural-siwis",
        "Siwis",
        "fr-FR",
        "French",
        Natural,
        "natural",
        "ff_siwis"
    ),
    voice!(
        "natural-dora-pt",
        "Dora",
        "pt-BR",
        "Brazilian",
        Natural,
        "natural",
        "pf_dora"
    ),
    voice!(
        "natural-alex-pt",
        "Alex",
        "pt-BR",
        "Brazilian",
        Natural,
        "natural",
        "pm_alex"
    ),
    voice!(
        "standard-norman",
        "Norman",
        "en-US",
        "American",
        Standard,
        "standard-norman",
        "model"
    ),
    voice!(
        "standard-alba",
        "Alba",
        "en-GB",
        "British · Scottish",
        Standard,
        "standard-alba",
        "model"
    ),
    voice!(
        "standard-siwis",
        "Siwis",
        "fr-FR",
        "French",
        Standard,
        "standard-siwis",
        "model"
    ),
    voice!(
        "standard-serena",
        "Serena",
        "it-IT",
        "Italian",
        Standard,
        "standard-serena",
        "model"
    ),
    voice!(
        "standard-paola",
        "Paola",
        "it-IT",
        "Italian",
        Standard,
        "standard-paola",
        "model"
    ),
    voice!(
        "standard-pim",
        "Pim",
        "nl-NL",
        "Dutch",
        Standard,
        "standard-pim",
        "model"
    ),
    voice!(
        "standard-nathalie",
        "Nathalie",
        "nl-BE",
        "Flemish",
        Standard,
        "standard-nathalie",
        "model"
    ),
    voice!(
        "standard-ronnie",
        "Ronnie",
        "nl-NL",
        "Dutch",
        Standard,
        "standard-ronnie",
        "model"
    ),
    voice!(
        "standard-rdh",
        "Rdh",
        "nl-BE",
        "Flemish",
        Standard,
        "standard-rdh",
        "model"
    ),
    voice!(
        "standard-alex-nl",
        "Alex",
        "nl-NL",
        "Dutch",
        Standard,
        "standard-alex-nl",
        "model"
    ),
    voice!(
        "standard-darkman",
        "Darkman",
        "pl-PL",
        "Polish",
        Standard,
        "standard-darkman",
        "model"
    ),
    voice!(
        "natural-sara-it",
        "Sara",
        "it-IT",
        "Italian",
        Natural,
        "natural",
        "if_sara"
    ),
    voice!(
        "natural-nicola-it",
        "Nicola",
        "it-IT",
        "Italian",
        Natural,
        "natural",
        "im_nicola"
    ),
    voice!(
        "standard-jirka",
        "Jirka",
        "cs-CZ",
        "Czech",
        Standard,
        "standard-jirka",
        "model"
    ),
    voice!(
        "standard-chaowen",
        "Chaowen",
        "zh-CN",
        "Chinese",
        Standard,
        "standard-chaowen",
        "model"
    ),
    voice!(
        "standard-dmitri",
        "Dmitri",
        "ru-RU",
        "Russian",
        Standard,
        "standard-dmitri",
        "model"
    ),
    voice!(
        "standard-harri",
        "Harri",
        "fi-FI",
        "Finnish",
        Standard,
        "standard-harri",
        "model"
    ),
];

/// The files of `espeak-ng-data` that `languages` need: the shared files, then the files
/// of each language, each file once (`crate::espeak_data`, which `espeak-build site`
/// writes).
pub fn espeak_files(languages: &[&str]) -> Vec<PackFile> {
    let mut names: Vec<&str> = crate::espeak_data::SHARED.to_vec();
    for language in languages {
        let own = crate::espeak_data::LANGUAGES
            .iter()
            .find(|(tag, _)| tag == language)
            .map_or(&[][..], |(_, files)| *files);
        for name in own {
            if !names.contains(name) {
                names.push(name);
            }
        }
    }
    names
        .into_iter()
        .filter_map(|name| {
            crate::espeak_data::FILES
                .iter()
                .find(|f| f.name.strip_prefix("espeak-ng-data/") == Some(name))
                .copied()
        })
        .collect()
}

/// The pronunciation data of a pack that phonemizes English:
/// for Kokoro, the lexicons and the tagger of misaki-rs, and the English dictionary of
/// piper-plus-g2p for a word outside them; for Piper, the English dictionary, which it reads
/// where espeak-ng is not found.
pub fn pronunciation_files(engine: Engine, languages: &[&str]) -> Vec<PackFile> {
    if engine == Engine::Pocket || !languages.contains(&"en") {
        return Vec::new();
    }
    const ENGLISH: &[&str] = &["cmudict_data.json", "LICENSE-piper-plus-g2p"];
    crate::pronunciation_data::FILES
        .iter()
        .filter(|f| {
            engine == Engine::Kokoro
                || f.name
                    .strip_prefix("pronunciation/")
                    .is_some_and(|name| ENGLISH.contains(&name))
        })
        .copied()
        .collect()
}

/// Every pack, in the order of the UI.
pub fn packs() -> &'static [Pack] {
    PACKS
}

/// Every voice, in the order of the UI.
pub fn voices() -> &'static [VoiceSpec] {
    VOICES
}

pub fn pack(id: &str) -> Option<&'static Pack> {
    packs().iter().find(|p| p.id == id)
}

pub fn voice(id: &str) -> Option<&'static VoiceSpec> {
    VOICES.iter().find(|v| v.id == id)
}

/// The primary language of a tag or a code of a book, in lower case and with two letters if
/// it has such a code: "en" for "en-GB", "EN_us", or "eng".
pub fn primary(tag: &str) -> String {
    ryn_api::language_code::two_letter_of(tag).unwrap_or_else(|| {
        tag.trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    })
}

/// The voices of `language` (a BCP 47 tag; only its primary language counts), Natural
/// first, each group in the order of the list.
pub fn voices_for(language: &str) -> Vec<&'static VoiceSpec> {
    let lang = primary(language);
    let mut list: Vec<_> = VOICES.iter().filter(|v| primary(v.tag) == lang).collect();
    list.sort_by_key(|v| v.quality);
    list
}

/// The languages that have a voice, as BCP 47 primary tags, in the order of the list.
pub fn languages() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for pack in PACKS {
        for lang in pack.languages {
            if !out.contains(lang) {
                out.push(lang);
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
