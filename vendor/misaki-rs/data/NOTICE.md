# The pronunciation data of misaki-rs: the sources and the licences

This notice lies beside the pronunciation data of misaki-rs 0.9.0, in two places:

- `vendor/misaki-rs/data/` of the Readwyn repository, the home of this notice;
- `https://readwyn.com/voices/pronunciation/1/`, where Readwyn publishes the data. A download of the Natural voices of English takes the data from there.

The licence of Readwyn (GPL-3.0) does not cover these files. Each file keeps the licence of its source.

| File | Content | Source | Licence |
|---|---|---|---|
| `us_gold.json`, `us_silver.json`, `gb_gold.json`, `gb_silver.json` | The English lexicons of Misaki: each word with its phonemes, for American and for British English. | The folder `misaki/data/` of https://github.com/hexgrad/misaki. Each file is equal, byte for byte, to the file of the same name at the commit `fba1236595f2d2bf21d414ba6e57d25256afada3` of that repository. | Apache-2.0, the licence of the repository `hexgrad/misaki`. `LICENSE-misaki` is the licence file of that repository. The repository names no other licence for the files of `misaki/data/`. |
| `tagger.bin`, `tagger_labels.txt` | The weights and the labels of the part-of-speech tagger. | The tagger of the spaCy model `en_core_web_sm` of Explosion. The script `tools/extract_tagger.py` of https://github.com/MicheleYin/misaki-rs writes the two files from the model. The script names no version of the model. `tagger.bin` is equal, byte for byte, to `data/tagger.bin` at the commit `d3424a90921b72fd16a3d04703ec4ae64e87e82c` of that repository. | MIT, the licence that the model card of `en_core_web_sm` states (https://huggingface.co/spacy/en_core_web_sm). The model card names the sources of the model: OntoNotes 5, ClearNLP Constituent-to-Dependency Conversion, and WordNet 3.0. |

The comparisons with the two repositories are of 2026-12-21.

`tagger_labels.txt` is only in `vendor/misaki-rs/data/`: the program holds it, and readwyn.com does not publish it.

These files are not part of this data, and each has its own licence file:

- The code of misaki-rs is under the MIT licence: `vendor/misaki-rs/LICENSE`, and `LICENSE-misaki-rs` on readwyn.com.
- The folder on readwyn.com also holds `cmudict_data.json`, the English dictionary of piper-plus-g2p. `LICENSE-piper-plus-g2p` in that folder gives its source (the CMU Pronouncing Dictionary) and its licence.
