# misaki-rs 0.9.0 with the Readwyn patch

This folder is misaki-rs 0.9.0 from crates.io (MIT, see `LICENSE`) with two changes. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`.

## The change: the data is files of a folder

misaki-rs 0.9.0 embeds its data in the binary: the lexicons `us_gold.json`, `us_silver.json`, `gb_gold.json`, and `gb_silver.json` (12.6 MB), and the weights of the tagger `tagger.bin` (6.3 MB). The app ships with no voice, so the binary carried 19 MB that only a download of the Natural voices uses.

The patch reads these files from a folder that the caller gives:

- `G2P::new_in(lang, folder)` and `G2P::with_fallback(lang, folder, fallback)` return an error if a file is missing or broken. They replace `G2P::new(lang)` and the old `G2P::with_fallback(lang, fallback)`. `G2P::new(lang)` stays for the tests of the crate, with the folder `data/`.
- `Lexicon::new(lang, folder)` reads `<folder>/<us|gb>_<gold|silver>.json` (`data::load_lexicon`).
- `spacy_tagger::Tagger::load(folder)` reads `<folder>/tagger.bin`, and checks its length before it reads the layers. `tagger_labels.txt` (180 bytes) stays in the binary.

The folder `data/` keeps the files of 0.9.0. Readwyn added `data/NOTICE.md`, the sources and the licences of these files, and `data/LICENSE-misaki`, the licence file of Misaki. `cargo run -p espeak-build -- site` publishes them on readwyn.com, and Readwyn downloads them with a pack of Kokoro English.

The changed files are `src/data.rs`, `src/lexicon.rs`, `src/spacy_tagger.rs`, and `src/g2p.rs`. Each change carries a comment that starts with "Readwyn:".

## The change: the tests of the crate run

Three tests of `src/g2p.rs` called `G2P::with_fallback` without the folder, so the tests of the crate did not build. They now give the folder `data/`. The patch also removes `[dev-dependencies.env_logger]` of `Cargo.toml` and its one call: `cargo nextest run -p misaki-rs` refuses a crate that has dev-dependencies and is not a member of the workspace. The step `nextest` of `GATE` (`tools/land-tool/src/land.rs`) runs the tests with `--package=misaki-rs`.
