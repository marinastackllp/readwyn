# Clean-room specification: Pocket TTS inference with the ONNX bundles

This file describes how the reference implementation of Kyutai's Pocket TTS turns one sentence into speech, and how the same steps run on the ONNX export `KevinAHM/pocket-tts-onnx`. A reader wrote this file under the clean-room rule of `docs/clean-room/README.md`. This file describes behavior only. This file contains no code of the projects that the reader studied.

The target is the 6-layer language bundles of the ONNX export (`german`, `italian`, `spanish`, `portuguese`) at revision `58a6d00cf13d239b6748cb0769f35c580a8f606c`, run with ONNX Runtime. Each statement gives its source: the reference, the bundle files, or a black-box run of the bundle files. If the sources disagree or say nothing, this file says so.

## Record

### Project: Pocket TTS (the reference)

- Project: Pocket TTS by Kyutai, https://github.com/kyutai-labs/pocket-tts.
- Version: commit `9e8413ebc128dcbef682cce1906c7135f5b1e281` (committed 2026-11-13). The reader also read parts of commit `c90fc8ced65ce71b99b610969704b01e322df05f` (committed 2026-04-17). That commit added the 6-layer German, Italian, Spanish, and Portuguese models whose weights the ONNX bundles hold (see "Model versions").
- Licence: MIT License, an OSI-approved licence. The licence text is the file `LICENSE` at the root of the repository, at both commits. `rust/Cargo.toml` states `license = "MIT"`. The GitHub API reports MIT for the repository. No file that the reader opened has a licence header of its own. One file states that it was taken from the repository `LTH14/mar`. The GitHub API reports the MIT License for that repository.
- Files that the reader read, at commit `9e8413e`:
  - `LICENSE`, `README.md`, `docs/CLI Commands/export_voice.md`
  - `pyproject.toml`, `rust/Cargo.toml` (a search for licence lines only)
  - `pocket_tts/default_parameters.py`
  - `pocket_tts/config/german.yaml`, `italian.yaml`, `spanish.yaml`, `portuguese.yaml`, the first lines of `english_2026-04.yaml`, and a search of all files in `pocket_tts/config/` for the options of text preparation and end of speech
  - `pocket_tts/models/tts_model.py`, `flow_lm.py`, `mimi.py`, `model_state.py`, `text_chunking.py`
  - `pocket_tts/modules/text_conditioner.py`, `attention.py`, `transformer.py`, `stateful_module.py`, `conv.py`, `mlp.py`
  - `pocket_tts/utils/utils.py`, `pocket_tts/utils/config.py`
  - `pocket_tts/data/audio_utils.py` (the resampling and the trim of a voice prompt), `pocket_tts/data/audio.py` (the WAV writer)
  - `pocket_tts/main.py` (the options of the command `generate`)
- Files that the reader read, at commit `c90fc8c`: the first lines of `LICENSE`, the first lines of `pocket_tts/default_parameters.py`, and the text preparation and the generation loop of `pocket_tts/models/tts_model.py`.
- The commit log of the repository, and the commit messages of these commits: `d51cfd8` (end of speech ignored on the first frames), `d41a7d2` (temperature 0.3), `523e8a6` (fade-in), `6df7569` (final punctuation), `a30f928` (dashes), `ef69ab8` (split at commas), `1df6b3d` (voice pins), `4cc5753` (decimal numbers), `2dae420` (continuation of chunks), `41cbc84` (retrained languages).

### Model files and data (no code)

- `KevinAHM/pocket-tts-onnx` at revision `58a6d00cf13d239b6748cb0769f35c580a8f606c` (2026-04-21, "Add v2 bundles"). The models are under CC BY 4.0. The reader read no code of this repository.
  - `README.md` (a copy is in `.tools/tts/pocket/README.md`), as documentation.
  - The first lines of `onnx/LICENSE` (a copy is in `.tools/tts/pocket/LICENSE`): the text of CC BY 4.0.
  - `onnx/german/bundle.json`, and `bundle.json` of `italian`, `spanish`, `portuguese`, and `english_2026-04`, as data.
  - The German bundle, downloaded into `.tools/tts/pocket/german/` (a folder that git ignores): `flow_lm_main.onnx`, `flow_lm_main_int8.onnx`, `flow_lm_flow.onnx`, `flow_lm_flow_int8.onnx`, `mimi_decoder.onnx`, `mimi_decoder_int8.onnx`, `mimi_encoder.onnx`, `text_conditioner.onnx`, `tokenizer.model`, `bos_before_voice.npy`. The reader read the input and output names, types, and shapes of each graph, and the names and shapes of some initializers. To learn which state outputs the graphs change, the reader also looked at the operators that produce the state outputs of `flow_lm_main.onnx` and `mimi_decoder.onnx`. Black-box runs confirmed each fact that this file states about the graphs. Nothing of the graph structure is copied here.
  - `tokenizer.model` of `italian`, `spanish`, `portuguese`, and `english_2026-04`, as data.
  - By mistake, the first five lines of `.tools/tts/pocket/generate.py` (a comment that names the file). Nothing from that file is in this specification.
- `kyutai/pocket-tts-without-voice-cloning` (CC BY 4.0): the file listings of revisions `a7056f505a4a8ca72d8b5fb1440071d6f1a35739`, `e041936c75475d350b405bc870bcf7c22da4e9e6`, `d29db7978e464fb90cb3359ee0c69a273b9142cc`, `e81d79e8194ad4c7ce879c87a4258ef20cbf2487`, `e7205b6ee50e654a5ea19f0e9df2b0813b05e921`, `069025daa1d6a8a9640bd52581e2a2252f8bede4`, and `1e08e6a23401048648a9fdcfde2f89348215c2a7`; the safetensors headers of `languages/german/embeddings/alba.safetensors` at three revisions; the files `alba.safetensors` and `juergen.safetensors` of `languages/german/embeddings/` at `a7056f5` and at `e041936`; the header and the tensor `flow_lm.bos_before_voice` of `languages/german/model.safetensors` at `d29db79` and at `1e08e6a`.
- The Hugging Face commit lists of both model repositories.

### Black-box runs

The reader wrote a throwaway program (outside the repository) that runs the German bundle with ONNX Runtime 1.32.0 on macOS, by the rules of this file. The sections below give the results as "measured". The program is not part of this specification.

## Behavior

### Overview

Pocket TTS makes speech one frame at a time. A frame is a vector of 32 numbers (a latent). One frame is 80 ms of audio: 1920 samples at 24 000 Hz (`frame_rate` 12.5, `samples_per_frame` 1920, `sample_rate` 24000 in `bundle.json`).

The pipeline for one sentence has these parts:

1. Text preparation: clean the text by fixed rules.
2. Tokenization: the SentencePiece model `tokenizer.model` gives token IDs.
3. Text embedding: `text_conditioner.onnx` turns the token IDs into vectors of 1024 numbers.
4. Voice conditioning: a voice state puts the voice into the context of the flow LM.
5. Text prefill: `flow_lm_main.onnx` reads the text vectors after the voice.
6. Generation: for each frame, `flow_lm_main.onnx` gives a conditioning vector and an end-of-speech logit, and `flow_lm_flow.onnx` turns noise into the next frame.
7. Decoding: `mimi_decoder.onnx` turns the frames into audio.

The flow LM is a causal transformer with 6 layers, 16 heads of 64 dimensions, and a context of 1000 positions. Each voice frame, text token, and generated frame takes one position.

### Terms

- **Position**: one slot of the context of the flow LM.
- **Position counter**: the number of positions in use. The state entries with the key `step` hold it.
- **Voice state**: the states of the flow LM after it read the voice prompt.
- **Generation step**: one call of `flow_lm_main.onnx` with one input frame.
- **End-of-speech logit**: the output `eos_logit`.
- **Frames after the end**: the number of generation steps that continue after the end-of-speech logit first crosses the threshold.
- **Chunk**: a part of a long text that the reference generates in one pass.

### Model versions: which voice files fit the bundles

This is the most important compatibility fact.

- A voice state is the key-value cache of the flow LM. It is valid only for the exact weights that made it.
- The 6-layer bundles of `KevinAHM/pocket-tts-onnx` at `58a6d00` hold the first release of the German, Italian, Spanish, and Portuguese models (April 2026). Evidence:
  - The SHA-256 of the German `tokenizer.model` of the bundle is `389079b9c67cd17ff1c565d53bc695df390b4ca8abf2300947e659585edd9d2a`. This is the tokenizer of `kyutai/pocket-tts-without-voice-cloning` at `d29db79` (2026-04-17). At `a7056f5` the German tokenizer is a different file (60 347 bytes, not 59 837).
  - `bos_before_voice.npy` of the German bundle is equal, value for value, to the tensor `flow_lm.bos_before_voice` of `languages/german/model.safetensors` at `d29db79`. It differs from the same tensor at `1e08e6a` (2026-10-01) by up to 0.15.
  - The sizes of the Italian, Spanish, and Portuguese tokenizers of the bundles are equal to the sizes at `d29db79` and differ from the sizes at `a7056f5`.
- The reference retrained these four languages on 2026-09-24 and on 2026-10-01. The voice files at `a7056f505a4a8ca72d8b5fb1440071d6f1a35739` (the revision that the current reference uses) belong to the retrained weights. They do not fit the bundles.
- The voice files at `e041936c75475d350b405bc870bcf7c22da4e9e6` (2026-05-04) fit the bundles. At that revision, `model.safetensors` and `tokenizer.model` of `german`, `italian`, `spanish`, and `portuguese` are the April files. The reference pinned its voices to this revision from 2026-05-04 until 2026-08-25. The German voice files are the same at `e041936`, `e81d79e`, and `e7205b6`.
- Measured, German bundle, text `Der Zug kommt um acht Uhr an. Wir warten am Bahnhof.` (15 tokens, at most 88 frames), 2 seeds:

  | Voice file | End-of-speech logit while speaking | Result |
  |---|---|---|
  | `alba` at `e041936` | between −13.4 and −7.0, then a sharp rise | end of speech at step 37 or 34 (3.0 s or 2.7 s) |
  | `juergen` at `e041936` | between −14.6 and −7.6, then a sharp rise | end of speech at step 37 or 34 |
  | `alba` at `a7056f5` | between −4.9 and −4.0 at every step before the end step | the logit crosses −4.0 by chance, at step 42 or 60 |
  | `juergen` at `a7056f5` | between −5.0 and −3.8 | stops at step 8 in both seeds, after less than one word |

  With another two-sentence text, `alba` at `a7056f5` ran to the maximum number of frames in one of two seeds.

- Check of a voice file: run `flow_lm_main.onnx` from fresh states with `sequence` of shape `[1, 0, 32]` and `text_embeddings` equal to `bos_before_voice.npy` (`[1, 1, 1024]`). Compare position 0 of each output cache with position 0 of the cache in the voice file. Measured: the voices at `e041936` match within 3 × 10⁻⁶. The voices at `a7056f5` differ by about 2 to 3. A difference above about 10⁻⁴ means that the voice file does not fit the bundle.

### The files of a bundle

| File | Inputs | Outputs |
|---|---|---|
| `text_conditioner.onnx` | `token_ids` int64 `[1, T]` | `embeddings` float32 `[1, T, 1024]` |
| `flow_lm_main.onnx`, `flow_lm_main_int8.onnx` | `sequence` float32 `[1, S, 32]`, `text_embeddings` float32 `[1, U, 1024]`, `state_0` to `state_17` | `conditioning` float32 `[1, 1024]`, `eos_logit` float32 `[1, 1]`, `out_state_0` to `out_state_17` |
| `flow_lm_flow.onnx`, `flow_lm_flow_int8.onnx` | `c` float32 `[B, 1024]`, `s` float32 `[B, 1]`, `t` float32 `[B, 1]`, `x` float32 `[B, 32]` | `flow_dir` float32 `[B, 32]` |
| `mimi_decoder.onnx`, `mimi_decoder_int8.onnx` | `latent` float32 `[1, N, 32]`, `state_0` to `state_55` | `audio_frame` float32 `[1, 1, 1920 × N]`, `out_state_0` to `out_state_55` |
| `mimi_encoder.onnx` | `audio` float32 `[1, 1, L]` | `latents` float32 `[1, ⌈L / 1920⌉, 1024]` |
| `bos_before_voice.npy` | – | float32 `[1, 1, 1024]` |
| `tokenizer.model` | SentencePiece model, 4000 pieces | – |

- `text_conditioner.onnx` is one table lookup with 4001 rows. Token IDs must be in the range 0 to 3999.
- `conditioning` is the output of the transformer at the last input position, after the final layer normalization. It is the input `c` of the flow network.
- `mimi_decoder.onnx` de-normalizes its input inside the graph (a multiply and an add with fixed vectors). Give it the frames exactly as the flow integration produced them.
- `mimi_encoder.onnx` includes the projection to 1024 dimensions. Its output goes directly into `text_embeddings` (see "Voice from audio").
- The README of the export says that the int8 files make `flow_lm_main`, `flow_lm_flow`, and `mimi_decoder` smaller and faster on a CPU, and that `mimi_encoder` and `text_conditioner` stay float32. The README sets ONNX Runtime to 4 intra-op threads at most and 1 inter-op thread, and reports a speedup of about 2 from this setting.
- Measured on the host Mac, sentence of 23 tokens, int8: 0.35 s of generation and 0.17 s of decoding for 4.4 s of audio. Float32: 0.45 s and 0.18 s. Both gave a clean end of speech.

### `bundle.json`

| Key | German value | Meaning |
|---|---|---|
| `schema_version` | 2 | Version of this file. |
| `bundle_name`, `language` | `german` | Name of the bundle. |
| `tokenizer_file` | `tokenizer.model` | The SentencePiece model. |
| `bos_before_voice_file` | `bos_before_voice.npy` | The vector that goes before a voice prompt from audio. |
| `insert_bos_before_voice` | `true` | Put that vector before the voice frames (see "Voice from audio"). |
| `conditioning_dim` | 1024 | Width of the text vectors, voice vectors, and `conditioning`. |
| `latent_dim` | 32 | Width of one frame. |
| `sample_rate` | 24000 | Audio rate in Hz. |
| `frame_rate` | 12.5 | Frames per second. |
| `samples_per_frame` | 1920 | Audio samples per frame. |
| `max_token_per_chunk` | 50 | The largest number of tokens in one chunk. |
| `model_recommended_frames_after_eos` | `null` | If a number, use it as the frames after the end. If `null`, use the rule of "Frames after the end". |
| `pad_with_spaces_for_short_inputs` | `false` | If `true`, put 8 spaces before a text of fewer than 5 words. |
| `remove_semicolons` | `true` for German; `false` for Italian, Spanish, Portuguese | If `true`, replace each `;` with `,`. |
| `predefined_voices` | 8 names | Voice names. The voice repository has 26 voice files for each language (see "Voice states"). |
| `flow_lm_state_manifest` | 18 entries | The state inputs of `flow_lm_main`. |
| `mimi_state_manifest` | 56 entries | The state inputs of `mimi_decoder`. |

Each manifest entry has `index`, `input_name` (`state_<index>`), `output_name` (`out_state_<index>`), `module`, `key`, `path` (`<module>/<key>`), `dtype` (`float32`, `int64`, or `bool`), `shape`, and `fill`.

### Graph states

- Make the first value of each state from its manifest entry:
  - `fill` `nan`: a tensor of `shape` and `dtype`, every element NaN.
  - `fill` `zeros`: every element 0 (for `bool`, false).
  - `fill` `ones`: every element 1 (for `bool`, true).
  - `fill` `empty`: a tensor of `shape` that has a dimension of size 0, so it has no elements.
- After each call, replace each `state_<k>` with the output `out_state_<k>` of that call. Do not change the values. The graphs advance their own position counters. Do not add to a counter yourself.
- The flow LM states, for each layer `transformer.layers.<n>.self_attn` (n = 0 to 5), are three entries:
  - `cache`: float32 `[2, 1, 1000, 16, 64]`, fill NaN. Index 0 of the first dimension holds the keys, index 1 holds the values. The third dimension is the position.
  - `current_end`: float32 `[0]`, fill empty. The graph passes it through unchanged.
  - `step`: int64 `[1]`, fill 0. This is the position counter. A call adds the length of `sequence` plus the length of `text_embeddings` to it, and writes the new keys and values at the positions from the old counter on.
- The graph reads only the cache positions below the new counter. Measured: the fill value of the positions above the counter does not change the outputs (NaN and 0 give equal results).
- The Mimi decoder states: 56 entries. The `module` of entries 25 to 54 is a part of the encoder. The decoder graph requires them as inputs anyway. Feed them back like the other entries. The transformer entries of the decoder (19 to 24) hold a cache `[2, 1, 8, 1000, 64]` and two int64 counters. Measured: the counters advance by 16 for each frame. The decoder ran without error to a counter of 8640 (540 frames, 43 s, one frame for each call). The input was one block of 45 frames, repeated 12 times. Each repetition gave the same audio as the second one within 2 × 10⁻⁴. So the decoder has no practical length limit.

### Text preparation

The reference applies these rules to the text of each chunk, in this order. For one sentence, the sentence is the chunk.

1. Remove whitespace at the start and at the end.
2. If the language has a character map (see below), apply it to each character. Then reduce each run of whitespace to one space. Then, if a sentence mark (period, question mark, exclamation mark, or the ellipsis character `…`) is followed by optional whitespace and a comma, semicolon, or colon, remove the whitespace and the comma, semicolon, or colon. The sentence mark stays.
3. If the text is now empty, the reference stops with an error.
4. Replace each line feed and each carriage return with a space. Replace each pair of spaces with one space, in one pass from left to right (three spaces become two).
5. If `remove_semicolons` is `true`, replace each `;` with `,`.
6. Count the words: the parts between runs of whitespace. Keep the count for "Frames after the end".
7. If the first character is not an uppercase letter, replace it with its uppercase form. The reference uses full Unicode case mapping, so the German `ß` becomes `SS`. A digit or a quotation mark stays as it is.
8. Make sure that the text ends with sentence-final punctuation:
   - The closing characters are: the straight double quote, the straight apostrophe, the right double quotation mark (U+201D), the right single quotation mark (U+2019), the closing parenthesis, the closing square bracket, and the right guillemet `»`.
   - Find the core: the text without the closing characters and spaces at its end.
   - If the core is empty, or the core ends with a period, question mark, exclamation mark, or `…`, do not change the text.
   - If the core ends with a comma, semicolon, colon, hyphen-minus, en dash, or em dash, remove those marks and spaces from the end of the core, add a period, and add the closing characters again (without spaces).
   - Otherwise add a period at the very end, after any closing characters.
9. If `pad_with_spaces_for_short_inputs` is `true` and the text has fewer than 5 words, put 8 spaces before it. This option is `false` in all four 6-layer bundles.

The character map of the current reference, for the German, Italian, Spanish, and Portuguese models (not in `bundle.json`):

- It deletes every double quotation mark: straight, curly left and right, low-9 (`„`), and both guillemets.
- It deletes parentheses and square brackets.
- It changes the left and right curly single quotation marks to the straight apostrophe.
- It changes the en dash to a comma. For German, it also changes the em dash to a comma.
- For Spanish, it also deletes the inverted question mark and the inverted exclamation mark.

The reference added this map in September and October 2026, for the retrained models. Its stated reason: the tokenizers have no piece for these characters, so each one becomes byte tokens that the model rarely saw in training. The model then speaks a filler syllable, or stops before the character. A commit message reports, for one German sentence with a dash and without the map, that the model stopped before the dash in 4 of 4 seeds. The April tokenizers of the bundles also have no piece for these characters (see "Tokenization"), so the same reason applies to the bundles. The reference at `c90fc8c` (April) had no map, and its rule 8 only added a period when the last character was a letter or a digit.

Examples (German rules, own examples):

| Input | Prepared text | Words |
|---|---|---|
| `der Zug kommt` | `Der Zug kommt.` | 3 |
| `Er sagte: „Komm her“` | `Er sagte: Komm her.` | 4 |
| `Wir brauchen drei Dinge – Brot, Käse, Wein` | `Wir brauchen drei Dinge , Brot, Käse, Wein.` | 8 |
| `Ist das wahr?“ – „Ja` | `Ist das wahr? Ja.` | 4 |
| `eins; zwei:` | `Eins, zwei.` | 2 |
| `Das kostet 50%` | `Das kostet 50%.` | 3 |

The third example keeps a space before the comma, because the reference does not remove it. The tokenizer then gives a separate word-boundary piece before the comma.

### Tokenization

- Use the SentencePiece model of the bundle (`tokenizer_file`). Encode the prepared text to piece IDs. Do not add a BOS or an EOS ID. The reference uses the plain encode with the default options. (The current reference loads a converted `tokenizer.json` that gives the same IDs.)
- The settings in the German `tokenizer.model` (the same in the four language bundles): normalizer `identity` (no Unicode normalization), a word-boundary piece `▁` added before the text, extra whitespace kept, byte fallback on.
- Consequences:
  - Each extra space becomes its own `▁` piece. Step 4 of the text preparation removes only part of the double spaces.
  - A decomposed character (a base letter followed by a combining mark) becomes byte tokens. The reference does not normalize the text. Measured: `über` with a precomposed `ü` is one piece; with `u` and a combining diaeresis it is five tokens, two of them bytes.
- Measured: in the German tokenizer of the bundle, these characters have no piece and become byte tokens: `!`, `:`, `;`, `…`, all double quotation marks and guillemets, the curly single quotation marks, the en dash and em dash, parentheses, square brackets, `%`, `&`, the digit `7`, and the uppercase `Ü`. The Italian, Spanish, and Portuguese tokenizers are similar; the Spanish one also has no piece for the straight apostrophe, the hyphen-minus, and `¡`. The reference does not spell out numbers.
- Examples with the German tokenizer of the bundle:
  - `Ja.` gives `[382, 262]`.
  - `Der Zug kommt um acht Uhr an.` gives `[532, 3017, 491, 357, 1695, 1551, 312, 262]`.
  - `Der Zug kommt um acht Uhr an. Wir warten am Bahnhof.` gives 15 IDs: `[532, 3017, 491, 357, 1695, 1551, 312, 262, 417, 260, 2097, 401, 3019, 2141, 262]`. The ID 260 is a lone `▁`: `warten` has no piece with the word boundary.
  - `Hallo  Welt` (two spaces) gives `[3085, 260, 640]`; 260 is the lone `▁`.

### Long text: chunks

The reference trains and generates on single sentences. For a long text it makes chunks of at most `max_token_per_chunk` (50) tokens, and it generates each chunk separately from the voice state. A single sentence of more than 50 tokens also needs these rules:

- The reference prepares the whole text once (rules 1 to 9), tokenizes it, and then finds sentence boundaries in the token sequence.
- The boundary tokens are the IDs that the tokenizer gives for the period, the exclamation mark, the three-dot sequence, and the question mark, without the leading word-boundary piece. (The reference encodes a short string of these marks and drops its first ID.) In the German bundle, the exclamation mark is a byte token, so the byte token takes part.
- A segment starts at the first token that is not a boundary token after one or more boundary tokens. The reference skips such a start in two cases:
  - The mark is followed directly by a letter or digit, without a space. The reference decodes the boundary token together with the next token and looks at the second character. This keeps decimals, times, web addresses, and e-mail addresses together.
  - The last word before the mark (the reference decodes at most 6 tokens before the start) is in a small fixed list of English titles and Latin abbreviations that always come before a name or an example.
- The segment start moves forward past closing quotation marks and brackets that directly follow the mark, so that they stay with their sentence. The reference looks at most 8 tokens ahead, and moves only past complete characters (a multi-byte closer that is only partly covered does not count). A closer after a space stays with the next segment.
- If a segment has more than the token limit, the reference tokenizes it again and splits it in the same way at the tokens of the comma, the semicolon, and the colon. If this gives more than one part, the parts replace the segment.
- If a segment ends with a decimal number (a digit, a period or a comma, one or more digits, then only non-word characters to the end), the reference joins it with the next segment. The stated reason: the model reads the decimal point as the end of the sentence and does not speak the decimals.
- The reference then packs the segments, in order, into chunks. It adds a segment to the current chunk if the sum of tokens stays at or below the limit. Otherwise it starts a new chunk. A single segment above the limit becomes a chunk of its own, and the reference only logs a warning that words can be skipped.
- The reference prepares each chunk again (rules 1 to 9) before generation.
- An option of the reference (off by default) continues each chunk from the previous one. It feeds the text of the previous chunk and of this chunk, and feeds the frames of the previous chunk as forced inputs. It ignores the end-of-speech logit on the forced frames, and runs the decoder over the last 12 forced frames first (the audio of that run is dropped). With the option, the token limit is 25.

### Voice states

- A voice file `languages/<language>/embeddings/<voice>.safetensors` holds the voice state: the cache of each of the 6 layers after the flow LM read the voice prompt. It is not a vector or a list of audio frames.
- Tensors of a voice file at `e041936`, for n = 0 to 5:
  - `transformer.layers.<n>.self_attn/cache`: float32 `[2, 1, L, 16, 64]`. L is the number of voice positions: 1 for the vector `bos_before_voice` and then one for each 80 ms frame of the voice prompt. Measured: L is 126 for `alba` and 127 for `juergen` (about 10 s of prompt).
  - `transformer.layers.<n>.self_attn/offset`: int64 `[1]`, equal to L.
- Newer voice files also hold `transformer.layers.<n>.self_attn/pad`, int64 `[1]`, value 0. Ignore it. Older files can hold `transformer.layers.<n>.self_attn/current_end` instead of `offset`. The reference then uses the length of the first dimension of that tensor as the offset.
- The cache in a voice file has no NaN. Position 0 holds the keys and values of `bos_before_voice` (see the check in "Model versions").
- Load a voice state into the `flow_lm_main` states:
  - Match each tensor to the manifest entry with the same `module`.
  - `cache`: make the `[2, 1, 1000, 16, 64]` tensor of the manifest (fill NaN), and copy the voice cache into positions 0 to L − 1.
  - `step`: set it to the `offset` of the voice file.
  - `current_end`: the empty tensor of the manifest.
- Do not add `bos_before_voice` when you use a voice file. The voice state already holds it.
- Each sentence starts from an unchanged copy of the voice state. The reference copies the voice state for each chunk, so the text and frames of one chunk never reach the next.
- At `e041936`, each of `german`, `italian`, `spanish`, and `portuguese` has 26 voice files: `alba`, `anna`, `azelma`, `bill_boerst`, `caro_davy`, `charles`, `cosette`, `eponine`, `estelle`, `eve`, `fantine`, `george`, `giovanni`, `jane`, `javert`, `jean`, `juergen`, `lola`, `marius`, `mary`, `michael`, `paul`, `peter_yearsley`, `rafael`, `stuart_bell`, `vera`. The README of the reference gives the language of the source recording of each voice: `juergen` German, `giovanni` Italian, `lola` Spanish, `rafael` Portuguese, `estelle` French, and English for the others. The reference uses the voice of the language as the default voice, and `alba` if the language has none. The README points to the voice repository `kyutai/tts-voices` for the licence of each voice.

### Voice from audio

The bundles can also make a voice state from a recording (voice cloning). The reference does these steps:

1. Read the audio, mix it to one channel, and resample it to 24 000 Hz (polyphase resampling).
2. Optionally keep only the first 30 seconds.
3. End the prompt on a short pause: cut the audio into 20 ms blocks, find the last block whose RMS level is within 35 dB of the loudest block, cut the audio after that block, fade out the last 20 ms linearly, and add 80 ms of zeros. The stated reason: a prompt that ends in speech makes the model continue that speech at the start of each chunk, and a long final silence delays the start.
4. Pad the audio with zeros at the end to a multiple of 1920 samples, and run `mimi_encoder.onnx`. The result has one 1024-wide vector for each 1920 samples.
5. If `insert_bos_before_voice` is `true`, put `bos_before_voice.npy` before these vectors.
6. Make fresh `flow_lm_main` states from the manifest. Run `flow_lm_main.onnx` once with `sequence` `[1, 0, 32]` and `text_embeddings` set to the vectors of step 5. Ignore `conditioning` and `eos_logit`. The output states are the voice state, with the position counter equal to the number of vectors.

The commit message of `41cbc84` (2026-10-01) states that the 6-layer models before that retrain were trained on 5 s voice prompts, and that they ended speech early if the voice prompt was longer than about 12 s (21 % to 31 % word errors on such prompts, mostly from early ends). The message does not say whether this includes the April models of the bundles. The voice files at `e041936` were made before step 3 existed in the reference.

### Text prefill

1. Run `text_conditioner.onnx` with the token IDs as `token_ids` `[1, T]`.
2. Run `flow_lm_main.onnx` with `sequence` of shape `[1, 0, 32]` (no elements) and `text_embeddings` `[1, T, 1024]`, on the states of the voice state.
3. Ignore `conditioning` and `eos_logit` of this call. Keep the output states. The position counter is now L + T.

Measured: after the voice `alba` (L = 126) and 15 tokens, the counter is 141.

### Generation

- Before the first generation step, the input frame is a `[1, 1, 32]` tensor of NaN. The graph replaces a NaN frame with a learned start vector.
- Each generation step:
  1. Run `flow_lm_main.onnx` with `sequence` set to the input frame (`[1, 1, 32]`) and `text_embeddings` of shape `[1, 0, 1024]` (no elements). The counter advances by 1.
  2. Read `eos_logit`. Apply the end-of-speech rule (below). If the rule says stop, stop now. This step makes no frame.
  3. Make noise: 32 independent samples of a normal distribution with mean 0 and standard deviation √temperature. If a noise clamp is set, the reference draws from the normal distribution truncated to the range −clamp to +clamp. By default no clamp is set.
  4. Integrate the flow (below) with `c` set to `conditioning`. The result is the new frame.
  5. Emit the frame to the decoder, and use it as the input frame of the next step.
- Flow integration with n steps (the reference calls this Lagrangian Self Distillation): start with x equal to the noise. For i = 0 to n − 1, run `flow_lm_flow.onnx` with `s` = i / n, `t` = (i + 1) / n (each as a `[1, 1]` tensor), and `x`, and add `flow_dir` / n to x. With n = 1 (the default), the frame is the noise plus `flow_dir` for `s` = 0 and `t` = 1.
- A temperature of 0 gives zero noise, and the generation is then deterministic.

#### End of speech

- The end-of-speech logit crosses the threshold if it is greater than the threshold. The default threshold is −4.0.
- The reference ignores the logit on the generation steps 0 to 5 (the first 6 steps, 0.48 s). The stated reason: during a leading pause, the logit of some voices is near −3, and a short text then ends before the word is spoken. A commit message reports that this improved single words from about 91 % to 92 % correct, and that waiting 10 steps made English single words worse (the extra frames filled with a second word). The reference at `c90fc8c` (April) did not ignore any step.
- The end step is the first generation step, at step 6 or later, whose logit crosses the threshold. The reference does not reset it if the logit falls again.
- After the end step, generation continues. The reference stops at the first step whose index is the end step plus the frames after the end. So the number of frames is the end step plus the frames after the end.

#### Frames after the end

- If a number is given (by the caller, or by `model_recommended_frames_after_eos`), use it.
- Otherwise: if the prepared text of the chunk has 4 words or fewer, use 3 + 2 = 5. If it has 5 words or more, use 1 + 2 = 3.

#### Maximum number of frames

- The reference limits each chunk to ⌈(T / 3 + 2) × 12.5⌉ generation steps, where T is the number of token IDs fed in the text prefill. This assumes 3 tokens per second and adds 2 seconds.
- If no end step comes before the limit, the reference stops at the limit and logs a warning that this usually means an error. All frames made so far are kept.
- Examples: T = 2 gives 34 steps. T = 17 gives 96. T = 50 gives 234.

#### The limit of 1000 positions

- In the reference (PyTorch) the cache grows as needed. In the ONNX graph it has a fixed size of 1000 positions.
- Measured: a call fails if the old counter plus the input length is more than 1000. The failure is a shape error inside the graph, not a clean message. A call that ends at exactly 1000 works.
- Before a sentence, check that L + T + ⌈(T / 3 + 2) × 12.5⌉ ≤ 1000. With L = 127, this holds for T up to about 164 tokens, far above the chunk limit of 50.

### Decoding

- Make fresh Mimi decoder states from `mimi_state_manifest` for each chunk. The reference starts a new decoder state for every chunk.
- Run `mimi_decoder.onnx` with `latent` `[1, N, 32]`: N frames in time order. Feed the output states back after each call.
- Each call gives `audio_frame` `[1, 1, 1920 × N]`. Measured: decoding one frame per call, five frames per call, or all frames in one call gives the same audio within 10⁻⁶. The reference decodes, in each call, all frames that wait in its queue. The README of the export describes blocks of 12 frames for the whole sentence, and a first block of 2 frames that grows for streaming.
- The decoder is causal. It adds no delay and needs no flush: the audio of a chunk is exactly 1920 samples for each frame, and the reference trims nothing.
- Fade-in: the reference multiplies the first 120 samples (5 ms) of the first decoded output of each fresh decoder state by a linear ramp from 0 to 1 (sample k of 0 to 119 by k / 119). The stated reason: a fresh decoder state puts a small step (about −41 dBFS) into its first samples. It sounds like a click at the start of each chunk. Without the fade-in, the reference measured a peak of about 0.008 to 0.009 in the first 0.5 ms; with it, 0.0003 to 0.0005. The reference at `c90fc8c` had no fade-in.
- Output: mono float samples. To write 16-bit PCM, the reference clamps each sample to −1 to +1, multiplies by 32767, and truncates toward zero. It does not normalize the level.
- Length of the output of a chunk, in samples: 1920 × (end step + frames after the end), or 1920 × the maximum number of frames if no end step came.

### Numbers to use by default

| Setting | Value | Source |
|---|---|---|
| Temperature | 0.3 | Current reference, for every shipped model. A commit message reports lower word errors than 0.7 on every model that it measured, and better predicted quality on all but one. The reference at `c90fc8c` and the README of the export use 0.7. |
| Flow steps | 1 | Reference default. The README of the export offers 4 as "potentially smoother". |
| Noise clamp | none | Reference default. |
| End-of-speech threshold | −4.0 | Reference default for these models. |
| Ignored first steps | 6 | Current reference. |
| Frames after the end | 5 for 4 words or fewer, 3 otherwise | Reference rule; `model_recommended_frames_after_eos` is `null`. |
| Tokens per chunk | 50 at most | `max_token_per_chunk`. |
| Maximum frames | ⌈(T / 3 + 2) × 12.5⌉ | Reference. |
| Fade-in | 120 samples | Current reference. |
| Voice | the language default, from revision `e041936` | See "Model versions". |
| Threads | 4 intra-op at most, 1 inter-op | README of the export. |

Measured with these numbers, German bundle, 3 seeds each (end step / frames):

| Text (tokens) | `alba` | `juergen` |
|---|---|---|
| `Der alte Mann ging langsam die Straße hinunter und dachte an seine Kindheit in den Bergen.` (23) | 49–50 / 52–53 | 41–46 / 44–49 |
| A sentence of 50 tokens with four commas | 91–96 / 94–99 | 85–89 / 88–92 |

At temperature 0.7 and with 4 flow steps the end steps were within a few steps of these values.

### Failure modes and what the reference does

| Failure | Cause, as the reference states it | What the reference does |
|---|---|---|
| Wrong voice file: early stops or no end of speech | The voice state was made with other weights. The end-of-speech logit stays near the threshold. | The reference refuses a predefined voice for weights that are not the released ones. For the bundles: use the voices of `e041936`, and check position 0 (see "Model versions"). |
| Runaway generation | No end step. | The maximum number of frames. |
| Skipped words in a long sentence | The chunk has too many tokens. | Chunks of at most 50 tokens; split at commas, semicolons, and colons. |
| Last word mispronounced or repeated | No sentence-final punctuation. A commit message reports that this raised word errors from 0.84 % to 1.01 % on an English test set. | Rule 8 of the text preparation. |
| Filler syllable, or a stop before a character | The character has no piece in the tokenizer. | The character map; `remove_semicolons`. |
| Decimals not spoken | The model reads the decimal point as the end of a sentence. | A segment that ends in a decimal number joins the next one. |
| A short text ends before the word | The logit crosses the threshold during the leading pause. | Ignore the first 6 steps. |
| Click at the start of each chunk | Fresh decoder state. | Fade-in of 5 ms. |
| Burst or wrong first word at the start of each chunk | The voice prompt ends in speech. | Trim the voice prompt to end on an 80 ms pause (voice from audio only). |
| Early end with a long voice prompt | The 6-layer models before 2026-10-01 were trained on 5 s prompts. | The retrained models. For the bundles, keep voice prompts under about 12 s. |

Measured failures with the bundles that the reference does not handle:

- Single words are not reliable. "Ja." with `juergen`: in 4 of 4 seeds the end step was 12 and the audio had no speech. In one longer run, the speech started only at frame 16. "Ja." and "Nein." with `alba`: 2 to 3 loud frames, or none. "Danke schön." with `juergen`: no speech in 1 of 4 seeds. Eight leading spaces did not help.
- Pauses at an inner period: with `alba`, a text of two short sentences had 0.5 s to 1 s of silence after the first period (measured on two texts). The reference does not trim silence.
- The reference does not check the audio. It does not detect silence, repeated words, or speech that continues after the text.

### Worked example

German bundle, int8 or float32, voice `alba` from revision `e041936`, temperature 0.3, 1 flow step, threshold −4.0.

1. Text: `Der Zug kommt um acht Uhr an. Wir warten am Bahnhof.` The text preparation changes nothing. Words: 10.
2. Token IDs: the 15 IDs of "Tokenization". Maximum frames: ⌈(15 / 3 + 2) × 12.5⌉ = 88. Frames after the end: 3.
3. Voice state: L = 126, so `step` is 126 in all six layers.
4. Text prefill: `sequence` `[1, 0, 32]`, `text_embeddings` `[1, 15, 1024]`. The counter becomes 141.
5. Generation: step 0 takes the NaN frame. In one measured run, the logit stayed between −13.3 and −7.0 up to step 35, was −6.6 at step 36, and first crossed −4.0 at step 37 (−3.9). Steps 37, 38, and 39 made frames. Step 40 stopped. Frames: 40. The counter after the last call is 182.
6. Decoding: 40 frames give 76 800 samples (3.2 s). Apply the fade-in to the first 120 samples. In the measured run, frames 18 to 23 (0.5 s) were silent: the pause after `an.`.

### Open questions

The sources leave these questions open. Settle them by listening to output of the bundles, not with the reference:

- Whether temperature 0.3 or 0.7 sounds better with the April weights. The measurements of the reference for 0.3 used later weights.
- How to make single words and very short sentences reliable with the bundles (for example, join them with a neighbouring sentence).
- Whether the voices of `e041936`, made before the reference trimmed voice prompts to a pause, give an audible burst at the start of each sentence.
- How to speak numbers, given that the tokenizers of the bundles lack some digits and symbols.

## Check

2026-11-14. Passed by a separate checker subagent that read only this specification.

The checker read this file, the other files of `docs/clean-room/`, and the clean-room rule (then in `AGENTS.md`, now in `docs/clean-room/README.md`). The checker checked these points:

- "Record" gives the project, the two commits, the licence (MIT, OSI-approved) with the path `LICENSE`, and the files that the reader read. The files of the ONNX export and of the model repository are under CC BY 4.0. The reader read them only as documentation, data, and model files (graph inputs, outputs, shapes, and tensors). The computation in the graphs is the computation of the MIT reference. The reader read no code of the export, except five comment lines of `.tools/tts/pocket/generate.py` by mistake. Nothing from that file is in this specification.
- "Behavior" gives rules, thresholds, edge cases, measured black-box results, and examples of input with the expected output.
- The file has no code and no pseudocode that follows the code. The names in "Behavior" are facts of an interface: graph inputs and outputs, keys of `bundle.json`, file names of the model repositories, and tensor names of the weights and voice files. File names of the reference occur only in "Record".
- The file copies no word list, regular expression, lookup table, or message string. The character map and the character sets of the text preparation are given as rules with their reason. The list of titles and abbreviations is not copied: Readwyn makes its own list. The numbers are parameters of the model or the algorithm, or measured values.
- The arithmetic of the examples agrees: the maximum number of frames, the position counters of the worked example, the sample counts, the limit of 1000 positions, and the six examples of the text preparation.

Points that this file leaves open for the implementer:

- If the end step plus the frames after the end is more than the maximum number of frames, this file does not say which limit stops the generation.
- Rule 2 of "Text preparation" does not say clearly if the whitespace reduction and the removal of a comma, semicolon, or colon after a sentence mark apply when a language has no character map. The reference at `c90fc8c` had no map. Readwyn decides if it applies the map to the April bundles.
- "Long text: chunks" says that a long segment splits "in the same way" at commas, semicolons, and colons. It does not say clearly if the two skip cases (a letter or digit after the mark, and a title or abbreviation before it) also apply to these marks.
- The implementer does not open `.tools/tts/pocket/generate.py`. The implementer reads `.tools/tts/pocket/README.md` only as documentation, and does not read code examples in it.
