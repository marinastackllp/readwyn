# The sample clips of the voices: the voices, the models, and the licences

Each file `<voice>.opus` of this folder is the sample clip of one voice of the catalog (`crates/ryn-tts/src/catalog.rs`). The name of the file is the id of the voice. The app carries the clips, and plays a clip in Settings › Reading › Listen before the user downloads the voice.

Readwyn made each clip with `crates/ryn-tts/examples/make-samples.rs`: the model of the voice spoke the sample text of its language, and the clip has the AI mark. The sample texts are the work of Readwyn (`crates/ryn-tts/src/samples.rs`).

The licence of Readwyn (GPL-3.0) does not cover the clips. A clip is the output of a model of other people. The tables give the model of each clip, the source of the model, and the licence that the source states. `PACKS` of `crates/ryn-tts/src/catalog.rs` gives the address, the size, and the SHA-256 of each file of a model, and the credits that the app shows.

The licences are of 2026-12-21, as the pages of the sources stated them on that day.

## Kokoro

- Model: Kokoro-82M v1.0, the int8 ONNX graph.
- Source: https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX at the revision `1939ad2a8e416c0acfeecc08a694d14ef25f2231`. The base model is https://huggingface.co/hexgrad/Kokoro-82M.
- Licence: Apache-2.0, for the model and for each voice file. The model cards of the two repositories state it.

| File | Voice | Voice file of the model |
|---|---|---|
| `natural-heart.opus` | Heart (en-US) | `af_heart` |
| `natural-bella.opus` | Bella (en-US) | `af_bella` |
| `natural-michael.opus` | Michael (en-US) | `am_michael` |
| `natural-emma.opus` | Emma (en-GB) | `bf_emma` |
| `natural-george.opus` | George (en-GB) | `bm_george` |
| `natural-fable.opus` | Fable (en-GB) | `bm_fable` |
| `natural-dora-es.opus` | Dora (es-ES) | `ef_dora` |
| `natural-alex-es.opus` | Alex (es-ES) | `em_alex` |
| `natural-siwis.opus` | Siwis (fr-FR) | `ff_siwis` |
| `natural-dora-pt.opus` | Dora (pt-BR) | `pf_dora` |
| `natural-alex-pt.opus` | Alex (pt-BR) | `pm_alex` |
| `natural-sara-it.opus` | Sara (it-IT) | `if_sara` |
| `natural-nicola-it.opus` | Nicola (it-IT) | `im_nicola` |

## Pocket TTS

- Model: Pocket TTS of Kyutai, the 6-layer INT8 ONNX bundle of German.
- Source of the model: https://huggingface.co/KevinAHM/pocket-tts-onnx at the revision `58a6d00cf13d239b6748cb0769f35c580a8f606c`.
- Source of the voice files: `languages/german/embeddings/` of https://huggingface.co/kyutai/pocket-tts-without-voice-cloning at the revision `e041936c75475d350b405bc870bcf7c22da4e9e6`.
- Licence: CC BY 4.0, for the two repositories. The model card of each repository states it.
- A voice file is the state of the model after it heard a recording of the voice. The model card of `kyutai/pocket-tts-without-voice-cloning` names the recording of each voice, and https://huggingface.co/kyutai/tts-voices gives the licence of each group of recordings.

| File | Voice | Voice file of the model | Recording of the voice |
|---|---|---|---|
| `natural-anna-de.opus` | Anna (de-DE) | `anna.safetensors` | `vctk/p228_023_enhanced.wav` of `kyutai/tts-voices` (VCTK, CC BY 4.0) |
| `natural-juergen-de.opus` | Jürgen (de-DE) | `juergen.safetensors` | `de-DE-juergen.mp3` of `kyutai/pocket-tts`. The model card gives no licence of its own for this recording. |
| `natural-eponine-de.opus` | Eponine (de-DE) | `eponine.safetensors` | `vctk/p262_023_enhanced.wav` of `kyutai/tts-voices` (VCTK, CC BY 4.0) |
| `natural-michael-de.opus` | Michael (de-DE) | `michael.safetensors` | `vctk/p360_023_enhanced.wav` of `kyutai/tts-voices` (VCTK, CC BY 4.0) |
| `natural-vera-de.opus` | Vera (de-DE) | `vera.safetensors` | `vctk/p229_023_enhanced.wav` of `kyutai/tts-voices` (VCTK, CC BY 4.0) |

## Piper

- Model: one Piper voice model for each clip, of medium quality.
- Source: https://huggingface.co/rhasspy/piper-voices at the revision `6b9cfaacb4fb2e02a9621227e3c1a48bec9710c3`. The repository is under the MIT licence.
- The file `MODEL_CARD` of each voice in that repository gives the data that the voice learned from, the licence of the data, and the base model. The table repeats these three facts.
- The base model `hifi_tts_92` learned from the Hi-Fi Multi-Speaker English TTS Dataset (https://www.openslr.org/109/, CC BY 4.0). The base model `rdh` learned from https://github.com/r-dh/dutch-vl-tts (CC0 1.0).
- The Jenny licence (https://github.com/dioco-group/jenny-tts-dataset) asks for the name "Jenny (Dioco)" where software makes audio with the voice. It permits commercial use, and it asks for no credit with a clip.

| File | Voice | Model | Data of the voice | Licence of the data | Base model |
|---|---|---|---|---|---|
| `standard-joe.opus` | Joe (en-US) | `en_US-joe-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-kathleen.opus` | Kathleen (en-US) | `en_US-kathleen-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-cori.opus` | Cori (en-GB) | `en_GB-cori-medium` | https://www.openslr.org/109/ | CC BY 4.0 | `hifi_tts_92` |
| `standard-jenny.opus` | Jenny (Dioco) (en-GB) | `en_GB-jenny_dioco-medium` | https://github.com/dioco-group/jenny-tts-dataset | The Jenny licence: the page of the data gives its terms | `hifi_tts_92` |
| `standard-davefx.opus` | Davefx (es-ES) | `es_ES-davefx-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-sharvard.opus` | Sharvard (es-ES) | `es_ES-sharvard-medium` | https://datashare.ed.ac.uk/handle/10283/574 | CC BY 3.0 | `hifi_tts_92` |
| `standard-norman.opus` | Norman (en-US) | `en_US-norman-medium` | https://librivox.org | Public domain | – |
| `standard-alba.opus` | Alba (en-GB) | `en_GB-alba-medium` | https://datashare.ed.ac.uk/handle/10283/3270 | CC BY 4.0 | `hifi_tts_92` |
| `standard-siwis.opus` | Siwis (fr-FR) | `fr_FR-siwis-medium` | https://datashare.is.ed.ac.uk/handle/10283/2353 | CC BY 4.0 | `hifi_tts_92` |
| `standard-serena.opus` | Serena (it-IT) | `it_IT-serena-medium` | https://huggingface.co/datasets/committa/serena-synthetic-it-27h | CC BY 4.0 | – |
| `standard-paola.opus` | Paola (it-IT) | `it_IT-paola-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-pim.opus` | Pim (nl-NL) | `nl_NL-pim-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-nathalie.opus` | Nathalie (nl-BE) | `nl_BE-nathalie-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-ronnie.opus` | Ronnie (nl-NL) | `nl_NL-ronnie-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-rdh.opus` | Rdh (nl-BE) | `nl_BE-rdh-medium` | https://github.com/r-dh/dutch-vl-tts | CC0 1.0 | – |
| `standard-alex-nl.opus` | Alex (nl-NL) | `nl_NL-alex-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-darkman.opus` | Darkman (pl-PL) | `pl_PL-darkman-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `rdh` |
| `standard-jirka.opus` | Jirka (cs-CZ) | `cs_CZ-jirka-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-chaowen.opus` | Chaowen (zh-CN) | `zh_CN-chaowen-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-dmitri.opus` | Dmitri (ru-RU) | `ru_RU-dmitri-medium` | https://github.com/OHF-Voice/voice-datasets | CC0 | `hifi_tts_92` |
| `standard-harri.opus` | Harri (fi-FI) | `fi_FI-harri-medium` | https://www.kaggle.com/bryanpark/finnish-single-speaker-speech-dataset | CC0 | `rdh` |
