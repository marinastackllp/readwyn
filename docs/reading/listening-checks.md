# Listening checks

This document holds the method of three checks of the voices of `crates/ryn-tts` and the results that decide which voices ship:

- The pronunciation check: each voice speaks test sentences, Whisper transcribes the audio, and the tool compares the words.
- The phonemizer comparison: `piper-plus-g2p` (MIT) and espeak-ng (GPL-3.0, run as a separate program) phonemize the frequent words of each language, and the tool counts the differences.
- The check of a book: each voice reads about 10,000 words of three real books through the path of the app, and Whisper writes the audio back as text.

The Piper voices and the Kokoro voices of Spanish, French, and Portuguese have the results of the run with espeak-ng ("espeak-ng"). `docs/reading/listening.md`, "Languages", gives the rule of a voice that ships.

## How to run the checks

`tools/tts-check` gives its commands and options. It needs espeak-ng (`brew install espeak-ng`). `tts-check fetch` downloads the packs of the catalog and Whisper. The voices use espeak-ng of `PATH` as their phonemizer, as the app does (`docs/reading/listening.md`, "Text to sounds").

The check is complete when `pronounce.md` has a row for each voice of the catalog and `compare.md` has a row for each language.

## Method

### The pronunciation check

- English, Spanish, French, Portuguese, Swedish, German, Italian, Dutch, Polish, Russian, Ukrainian, Hindi, Chinese, and Japanese each have 16 test sentences of book prose in `tools/tts-check/data/sentences/<language>.txt` (German and Italian also have two joined units of short sentences, `docs/reading/listening.md`, "7. Listening in the reader"): names, the numbers "1984", "3:15", "42", and "17", a question, dialogue in quotes, and long words. The text is Readwyn's own.
- The module doc of `tools/tts-check/src/pronounce.rs` gives the steps after the voice speaks each sentence: the rate of Whisper, the decoding, and the words that both sides compare (`words::normalize`, `words::join_split`). `VoiceResult::wer` gives the word error rate (WER).

### The phonemizer comparison

- `piper-plus-g2p` and `espeak-ng -q --ipa -v <voice>` phonemize each word. `piper-plus-g2p` gives the IPA that the Piper voices and the non-English Kokoro voices receive where Readwyn finds no espeak-ng. English Kokoro voices use `misaki-rs` instead, so the English row is for the English Piper voices.
- `tools/tts-check/src/compare.rs` gives the word lists (`LANGUAGES`, `word_counts`) and the figures of the report (`report`). `tools/tts-check/src/ipa.rs` gives the form of the IPA (`normalize`, `units`).

### The check of a book

The pronunciation check sends its sentences straight to the voice. The check of a book sends the text of real books through the path of the app, so it also measures the steps before the voice: the sentences of a chapter, the joined units, and the rules of the text of a book (`docs/reading/listening.md`, "The text of a book").

- The books: `corpus/listening-books.json` lists three books of Project Gutenberg for each language of a voice that ships, with the URL, the SHA-256, the licence, and the language of each book. Wikisource gives the texts of a language with fewer than three books in Project Gutenberg. `tts-check books` downloads the books. The books do not go into git.
- Reviewer agents read the rows with edits, one voice for each agent, and give each error one cause: a number, a year, a date, an amount of money, an ordinal, a Roman numeral, an abbreviation, a name, a word of another language, a mark of a note, a heading that runs into the text, a wrong split of a sentence, a symbol, a word in capitals, or the voice itself. An error of Whisper or of the comparison is a check error, not a finding: another spelling of the same word ("Klara" for "Clara", British and American spellings, old spellings), digits for number words, a homophone, or words lost at the edge of a window of Whisper.
- To check a change of the text steps, use `tts-check book --reuse` and `tts-check rescore` (the module docs of `tools/tts-check/src/main.rs` and `tools/tts-check/src/book.rs`).
- The check runs in a Linux work container of the build server. One voice reads its 10,000 words in about 90 minutes there.

The WER of a book is higher than the WER of the 16 test sentences: a book has names, words of other languages, old spellings, and long sentences, and the check counts the errors of Whisper too ("Reading of the results").

## Variation between runs

A Piper voice speaks with random noise (`noise_scale` and `noise_w` of its `model.onnx.json`), so the same sentences give another rate on each run. Whisper itself decodes the same audio the same way, and a Kokoro voice speaks without noise.

The rate of one run is therefore uncertain by about 3 points. The owner set the line at 7 %: 5 % with a grace of 2 points.

## Scales of their own

A Piper voice speaks with three scales: `noise_scale` (the noise of the sounds), `length_scale` (the length of the sounds), and `noise_w` (the noise of the lengths). `catalog::piper_scales` names the voices that speak with scales of their own.

With the scales of their models, three voices give more than 7 %: `standard-dmitri` 11.2 % (9 runs), `standard-rdh` 7.8 %, and `standard-alex-nl` 8.3 % (3 runs each). The audio stamp of a pack with scales of its own holds its scales.

- `standard-rdh` and `standard-alex-nl` speak with `noise_scale` 0.333, `length_scale` 1.15, and `noise_w` 0.333: less noise and a slower speech bring them below the line of 7 %. With these scales, `standard-rdh` gives 6.9 % and `standard-alex-nl` 7.1 % (mean of 18 runs each), and 6.5 % and 6.4 % without the errors of the check ("Klara" written as "Clara", "dennennaalden" as "dennenaalden").
- `standard-dmitri` speaks with `noise_scale` 0, `length_scale` 1.0, and `noise_w` 0.8. Without noise of the sounds (`noise_scale` 0), the voice is clearer: 0.1 and 0.333 give more errors. `noise_w` 0.8 and `length_scale` 1.0 are the best of the grid. With these scales and the Russian rules of the IPA (`docs/reading/listening.md`, "3. Text to sounds"), it gives 7.8 % (mean of 58 runs) instead of 11.2 %, and 6.7 % without the errors of the check ("вилась" and "велась", "деревне" and "деревни", "Ясеневка" written as "Есеневка").
- `standard-dmitri` stays above the line: no setting of the scales brings it below 7 %. The settings around 0.333 / 0.8 / 1.0 give 8.1 % to 9.3 %, all within the variation between runs.

`standard-dmitri` needs the full Russian dictionary of espeak-ng: use espeak-ng with `ru_listx`. The small Russian dictionary of espeak-ng (without `ru_listx`) puts the stress wrongly and gives 23.2 %.

## Reading of the results

### The threshold

A voice ships if its WER is 7 % or less and it drops no class of words (numbers, nasal vowels). The owner set the line: 5 %, with a grace of 2 points for the variation between runs ("Variation between runs"). The reasons for 5 %:

- The six Kokoro English voices score 0.0 %. Whisper `large-v3-turbo` thus adds almost no error of its own on English text, and an error is a fault of the voice.
- At 5 %, a listener mishears about one word in every second sentence. The Standard voices that sound clear (`standard-cori`, `standard-kathleen`) score 1.6 % to 2.8 %.

Errors that come from the check itself do not count, because every voice of the language has them:

- German: "Klara" heard as "Clara", "Kiefernnadeln" as "Kiefernadeln", "Taler" as "Thaler", and "Uhr" added after "3:15" (3 to 4 errors of each voice).
- Italian: "Valdimora" heard as "Val di Mora" (3 errors of Giovanni, Azelma, and Eve).
- Spanish: "cuarenta y dos" written as "40 y 2", and "Óscar" without its accent (3 to 4 errors of each voice).

### Voices that ship

- English Natural: `natural-heart`, `natural-bella`, `natural-michael`, `natural-emma`, `natural-george`, `natural-fable` (0.0 %, misaki-rs).
- English Standard: `standard-kathleen`, `standard-cori`, `standard-jenny` (0.4 %), `standard-joe`, `standard-alba` (0.8 %), `standard-norman` (2.8 %).
- Spanish: `natural-alex-es` (0.4 %), `natural-dora-es` (0.8 %), `standard-sharvard` (2.0 %), `standard-davefx` (2.4 %).
- French: `natural-siwis` (2.8 %), `standard-siwis` (4.4 %).
- Portuguese (Brazil): `natural-dora-pt` (0.4 %), `natural-alex-pt` (1.2 %).
- German: `natural-juergen-de` (3.8 %), `natural-anna-de` (4.2 %), `natural-vera-de` (4.6 %), `natural-michael-de` (5.0 %), `natural-eponine-de` (5.4 %); each is below 4 % without the errors of the check.
- Italian: `natural-sara-it` (0.0 %) and `natural-nicola-it` (0.8 %, 0.4 % without the errors of the check) of Kokoro, in the `natural` download; `standard-serena` (3.1 %, 2.4 % without them).
- Dutch: `standard-pim` (2.3 %, 1.6 % without the errors of the check); `standard-nathalie` (5.5 %) and `standard-ronnie` (6.2 %), without the errors of the check; `standard-rdh` (6.9 %, 6.5 % without them) and `standard-alex-nl` (7.1 %, 6.4 % without them), with their own scales ("Scales of their own").
- Italian Standard: `standard-paola` (6.7 % without the errors of the check).
- Finnish: `standard-harri` (7.3 %, 6.7 % without the errors of the check). It shortens some long vowels and double consonants ("keskiyötä" as "keskyötä", "halki" as "halkki").
- Russian: `standard-dmitri` (7.8 % with its own scales, the mean of 58 runs; 6.7 % without the errors of the check). It stays above the line: no setting of the scales brings it below 7 % ("Scales of their own").
- Polish: `standard-darkman` (5.0 %, 3.5 % without them).
- Czech: `standard-jirka`: 1.5 %, 3.4 %, and 4.4 % in three runs without the errors of the check (mean 3.1 %).
- Chinese with pinyin: `standard-chaowen`, with the pinyin front end: 4.4 %, 5.4 %, and 5.7 % CER in three runs without the errors of the check (mean 5.2 %). The Piper voice `zh_CN-chaowen-medium` (CC0 data, fine-tuned from Hi-Fi TTS reader 92) learned pinyin syllables.

### Voices that do not ship

- Portuguese Standard: `standard-cadu` (8.5 %), `standard-faber` (7.3 %), `standard-tugao` (22.6 %). They misread "3:15" and "1700 réis" and leave out short words ("a", "por").
- Swedish: `standard-nst` (8.7 %) mispronounces long words ("utomordentligt", "outhärdligt", "kassaskåpet").
- The Italian voices of Pocket TTS: `natural-giovanni-it` and `natural-jean-it` (4.2 %), `natural-anna-it` (5.5 %, mispronounced vowels: "arance", "fiume"), and `natural-eve-it` (6.7 % with the joined units) pass the line, but the Kokoro Italian voices are better and need no download of their own (136 MB). Pocket TTS serves German only. `natural-azelma-it` (7.1 % with the joined units) does not pass.
- The other voices of the second round: German Standard (Thorsten, Kerstin), Portuguese (Jeff), Russian (Denis, 10.6 %), Ukrainian, and Hindi (`docs/reading/listening.md`, "2. Languages").
- The voices of the third round other than Jirka, Chaowen, and Harri: Bulgarian, Greek, Hungarian, Norwegian, Romanian, Slovak, Catalan, Nepali, and Kazakh (`docs/reading/listening.md`, "2. Languages").
- Japanese: no voice. The Kokoro Japanese voices need misaki's Japanese front end, which has no Rust version, and no Piper voice speaks Japanese.

### espeak-ng

The voices learned espeak-ng output. With the IPA of `piper-plus-g2p` (MIT), French, Portuguese, and Swedish fail. So the owner allowed espeak-ng for every language. Readwyn runs it as a separate program (`docs/reading/listening.md`, "Text to sounds"). The WER with `piper-plus-g2p` and with espeak-ng:

| Voice | `piper-plus-g2p` | espeak-ng |
|---|---:|---:|
| `natural-siwis` | 22.3 % | 2.8 % |
| `standard-siwis` | 19.1 % | 4.4 % |
| `natural-dora-pt` | 9.3 % | 0.4 % |
| `natural-alex-pt` | 8.5 % | 1.2 % |
| `standard-cadu` | 27.8 % | 8.5 % |
| `standard-faber` | 39.5 % | 7.3 % |
| `standard-tugao` | 104.4 % | 22.6 % |
| `standard-nst` | 47.2 % | 8.7 % |
| `standard-norman` | 17.9 % | 2.8 % |
| `standard-alba` | 5.3 % | 0.8 % |
| `standard-joe` | 3.7 % | 0.8 % |
| `standard-kathleen` | 2.8 % | 0.4 % |
| `standard-cori` | 1.6 % | 0.4 % |
| `standard-jenny` | 2.8 % | 0.4 % |
| `natural-dora-es` | 0.8 % | 0.8 % |
| `natural-alex-es` | 2.0 % | 0.4 % |
| `standard-davefx` | 5.6 % | 2.4 % |
| `standard-sharvard` | 4.8 % | 2.0 % |

The phonemizer comparison above still measures `piper-plus-g2p`: Readwyn uses it only where it finds no espeak-ng.
