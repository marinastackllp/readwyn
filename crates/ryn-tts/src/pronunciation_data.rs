//! The pronunciation data that a download of voices takes (`docs/reading/listening.md`, "Downloads").
//! `cargo run -p espeak-build -- site` writes this file: do not edit it.

use crate::catalog::PackFile;

/// A file of the data: its name in the folder of a pack, and its address.
macro_rules! pronunciation_file {
    ($path:literal, $size:literal, $sha:literal) => {
        PackFile {
            name: concat!("pronunciation/", $path),
            url: concat!("https://readwyn.com/voices/pronunciation/1/", $path),
            size: $size,
            sha256: $sha,
        }
    };
}

/// Every file of the data on readwyn.com.
pub(crate) const FILES: &[PackFile] = &[
    pronunciation_file!(
        "us_gold.json",
        3000469,
        "dc414872a49a28ae6c141463d502fd945f3b2fde040484fdc47d00cc4612686f"
    ),
    pronunciation_file!(
        "us_silver.json",
        3099517,
        "de8f67be911bb6c659187b4a65fd966b6a30e56350e0f790d763210b053ac475"
    ),
    pronunciation_file!(
        "gb_gold.json",
        2838552,
        "29e62f4b60261c88f7f3c2c7811ca3825978948090b72d2b27d565b729282f71"
    ),
    pronunciation_file!(
        "gb_silver.json",
        3663898,
        "48131e2d92ccc41655f4543e87e0f938e71463eb5a54be7f0693bb712ebb6bce"
    ),
    pronunciation_file!(
        "tagger.bin",
        6282056,
        "0f884fe5841b110c7457a3dd46c78236ad91dc6d028d4ebc37bb9f4c93c22bf3"
    ),
    pronunciation_file!(
        "LICENSE-misaki-rs",
        1068,
        "1bea4b79e660b7477ea5919bed5944d970c86531b508bd1d538309c0d12e8858"
    ),
    pronunciation_file!(
        "cmudict_data.json",
        3748042,
        "f78ed3bfa40146b70b9de78a7c67ef3be6b6c11671bb2a050442f232252a3f01"
    ),
    pronunciation_file!(
        "LICENSE-piper-plus-g2p",
        6314,
        "ede2e6ac95564526112bfed1c2646a9c5d73d5a23af2d128bb9e315e3ad1037f"
    ),
];
