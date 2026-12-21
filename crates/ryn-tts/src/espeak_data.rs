//! The data of espeak-ng 1.52.0 that a download of voices takes (`docs/reading/listening.md`, "Downloads").
//! `cargo run -p espeak-build -- site` writes this file: do not edit it.

use crate::catalog::PackFile;

/// A file of the data: its name in the folder of a pack, and its address.
macro_rules! espeak_file {
    ($path:literal, $size:literal, $sha:literal) => {
        PackFile {
            name: concat!("espeak-ng-data/", $path),
            url: concat!(
                "https://readwyn.com/voices/espeak-ng/1.52.0/espeak-ng-data/",
                $path
            ),
            size: $size,
            sha256: $sha,
        }
    };
}

/// Every file of the data on readwyn.com.
pub(crate) const FILES: &[PackFile] = &[
    espeak_file!(
        "phondata",
        554740,
        "a0b643b155cb6b12628d9e7865b57d9fca0d35844614f2594a5e009c80c80bb4"
    ),
    espeak_file!(
        "phonindex",
        43316,
        "384e5fa6f714ba5356c58008249b78699c31c1ad044b243068d263fb806b7d73"
    ),
    espeak_file!(
        "phontab",
        58652,
        "1b40690667e1e9aa1ba5e5234773c799e7e72ea751426e5150423d53c3f24fa2"
    ),
    espeak_file!(
        "intonations",
        2312,
        "031a105bf6bb2ebcd73a2c579ccfb42469b27266db0078af65ae298fd3588b21"
    ),
    espeak_file!(
        "lang/gmw/en",
        140,
        "4605d5330801de3641c6e366d15f129ea1f5ffbce8722642aba01ace07ab9c83"
    ),
    espeak_file!(
        "lang/gmw/en-US",
        257,
        "41534c2a22df5dd4f1052ff9e1a33a3ea7bff5a26b5c02bdad5ba8ddb7524704"
    ),
    espeak_file!(
        "lang/gmw/en-GB-x-rp",
        249,
        "d0625af7f58561b1b8cf96fd7f93eee6553bcb3eadb9020ae0757bf96e5115e5"
    ),
    espeak_file!(
        "en_dict",
        168204,
        "1053f74a34af38abb6fbd64b7838dacbc655a687c48ce1bb663d364a127b05de"
    ),
    espeak_file!(
        "COPYING",
        35147,
        "8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903"
    ),
    espeak_file!(
        "SOURCE.txt",
        414,
        "274b584bf97f212c7d30c92bebe03816431704cfe345dba5852664bf99355e25"
    ),
    espeak_file!(
        "lang/roa/es",
        63,
        "966aa015ea5646d79f0ca4807cf5da7339aabd3782b55cfa5eb0d8c3fc8fc588"
    ),
    espeak_file!(
        "es_dict",
        49285,
        "e7c6347e407d5c14f283eeada18b86c6d560b03b62f53659473109bbff096757"
    ),
    espeak_file!(
        "lang/roa/fr",
        79,
        "95f44834b48c075dad13eace54d2c98ff79b81aa0074dd67eebaf66c2909eef8"
    ),
    espeak_file!(
        "fr_dict",
        63727,
        "e399ab924c4d10beef1fc310b30ea56e4ddfd8b4b64b8ed978e9c65394d49b2d"
    ),
    espeak_file!(
        "lang/roa/pt-BR",
        109,
        "84dd4e34c970fadbe32211eadecfdfaab52432479c0911e43300da88a33398ba"
    ),
    espeak_file!(
        "pt_dict",
        76389,
        "94c689153e12e9c5e0ecbf60518a93ebb2ea0fbe805c63d97fa84c43331424e9"
    ),
    espeak_file!(
        "lang/roa/it",
        109,
        "0d9069eb9a96db1c55c131b2bb7d1f5255c68fbddc2199ffd3295b52519a3256"
    ),
    espeak_file!(
        "it_dict",
        154408,
        "7ce5b6b4e2ee251516708584267a413a3c02b2fa07cb527a2eb421fbbb3b12cf"
    ),
    espeak_file!(
        "lang/gmw/nl",
        23,
        "56ae04fae28ae9371ed6db28193189e4ee962ba8236f0bcdeef6a06ea4dee374"
    ),
    espeak_file!(
        "nl_dict",
        65396,
        "f9f270a7b6204f322d9b7943460fe310fe7bc918dd5d4bc1acac8db28fa902d1"
    ),
    espeak_file!(
        "lang/zlw/pl",
        38,
        "83c586a2b724b24b9f98d21ade5022112c465ac446ca09930286980ceae1c781"
    ),
    espeak_file!(
        "pl_dict",
        76620,
        "4daed8b7fce7bad6c690a8f040f254b6de5d238eb87cf0188a46f6b8a7030933"
    ),
    espeak_file!(
        "lang/zlw/cs",
        23,
        "1477cdba5ba3bce85db559accbbd8a24b86b3f6d9d9988bc587e89357c1c4431"
    ),
    espeak_file!(
        "cs_dict",
        50455,
        "61e649cdf0339e9e8248bdcdfa88b19c2cd129ef21e530adfe1860115420681d"
    ),
    espeak_file!(
        "lang/sit/cmn",
        686,
        "a130a38e3b622735c2401cb37f6719f46995e84a133729185cef9a543ec0b072"
    ),
    espeak_file!(
        "cmn_dict",
        1566347,
        "2a41ddab7213d0284a984def6b40c72cbc40b346d3220db08c6ae324f46d59aa"
    ),
    espeak_file!(
        "lang/urj/fi",
        237,
        "61f58ec3bba5b55a392aff7ecf8a84d024200aeaa404b5553fcfb47770936928"
    ),
    espeak_file!(
        "fi_dict",
        43928,
        "dda999437bd4b37a7f7400a2230aace1200a52906ab0b1ff3507d44ab19d64b1"
    ),
    espeak_file!(
        "lang/zle/ru",
        57,
        "9f52d00a279aaeaa45a786b4fd3a98b34e95fedbf823f8cdb9fecc1339751d3a"
    ),
    espeak_file!(
        "ru_dict",
        8538195,
        "5fe35e079e1fc44feed6429acd8c12e4cd974ad43e96f1968018c4d92a6dddd6"
    ),
];

/// The files of every download.
pub(crate) const SHARED: &[&str] = &[
    "phondata",
    "phonindex",
    "phontab",
    "intonations",
    "lang/gmw/en",
    "lang/gmw/en-US",
    "lang/gmw/en-GB-x-rp",
    "en_dict",
    "COPYING",
    "SOURCE.txt",
];

/// The files of each language, besides [`SHARED`].
pub(crate) const LANGUAGES: &[(&str, &[&str])] = &[
    ("en", &[]),
    ("es", &["lang/roa/es", "es_dict"]),
    ("fr", &["lang/roa/fr", "fr_dict"]),
    ("pt", &["lang/roa/pt-BR", "pt_dict"]),
    ("it", &["lang/roa/it", "it_dict"]),
    ("nl", &["lang/gmw/nl", "nl_dict"]),
    ("pl", &["lang/zlw/pl", "pl_dict"]),
    ("cs", &["lang/zlw/cs", "cs_dict"]),
    ("zh", &["lang/sit/cmn", "cmn_dict"]),
    ("fi", &["lang/urj/fi", "fi_dict"]),
    ("ru", &["lang/zle/ru", "ru_dict"]),
];
