# Listening: voices, text to sounds, audiobooks, speech checks

Read this file if you change Listen, the audiobooks, a voice, the text that a voice speaks, or `tools/tts-check`.

A neural voice reads a book aloud on the computer of the user, with no network. `crates/ryn-tts` is the engine; start in `src/lib.rs`, which lists its modules: the voice catalog (`catalog.rs`), the sentences (`text.rs`), text to sounds (`phonemes.rs`, `numbers.rs`, `espeak.rs`), the models (`engine.rs`, `pocket.rs`), and `audiobook.rs`. `crates/ryn-listening` holds the downloads, the reading aloud, the audiobooks, and the read-along audio of a book with media overlays (`narration.rs`). `crates/ryn-core/src/hosts/listening.rs` connects it to `Core`. The interface is in `crates/ryn-api/src/listen.rs`, `crates/ryn-view/src/listen/`, and `crates/ryn-ui/src/listen/`. `crates/ryn-speech` is separate: it speaks a looked-up term with the voice of the system. `tools/tts-check` checks the voices, `tools/espeak-build` builds espeak-ng, and `tools/ort-build` builds ONNX Runtime.

## Downloads, licences, and the clean room

- Never start the download of a voice or a speech model without a request of the user. Each download starts only when the user clicks "Download", also if the language of the open book has no voice yet.
- The owner permits espeak-ng (GPL-3.0) for the voices of every language, as a separate program that `crates/ryn-tts/src/espeak.rs` starts. Do not link it. Reason: the Piper voices and the non-English Kokoro voices learned its IPA. With the IPA of the MIT crate `piper-plus-g2p`, the French, Portuguese, and Swedish voices make too many word errors to pass `tts-check pronounce`. Do not make `piper-plus-g2p` the main phonemizer in `crates/ryn-tts/src/phonemes.rs` to avoid the GPL program.
- Each app package must contain the espeak-ng program itself. Never move the program into a download of voices: the rules of the Mac App Store and the App Sandbox forbid an app to fetch a program and start it. Only `espeak-ng-data` can come with a download, because it is not executable.
- Before you add a voice or a speech model to `crates/ryn-tts/src/catalog.rs`, check its licence. Reject a licence that is non-commercial, for research only, or free only below a revenue limit. Readwyn also ships no voice cloning.
- The clean-room rule of `docs/clean-room/README.md` also covers listening. An implementer does not open the source of the Read Aloud feature of calibre, or of audiobook apps such as audiblez, abogen, ebook2audiobook, and Storyteller. `tools/agent-guard` does not know these audiobook apps.

## The limit that a voice must pass

- A voice ships only if its word error rate in `tts-check pronounce` is at most 7 % and it leaves out no class of words, such as numbers or nasal vowels. The owner set the limit: 5 % plus 2 points for the variation between runs. At 5 %, a listener mishears about one word in every second sentence.
- Before you compare a rate with the 7 % limit, subtract the errors that Whisper or the comparison makes for every voice of the language. The tool still counts them. Examples:
  - another spelling of the same word ("Klara" as "Clara", "Taler" as "Thaler"), or a lost accent ("Óscar")
  - an added "Uhr" after a time such as "3:15"
  - digits for a Chinese number in words ("三百" as "300")
  - another word with the same sound in Chinese or Czech ("她" as "他", "odbily" as "odbyly")
- One run does not decide a Piper voice near the limit, or a change of a Piper voice. Piper adds random noise, so the rate moves by up to about 3 points between runs on the same sentences. Compare means of at least three runs. Kokoro and Whisper add no such variation.
- `standard-dmitri` (Russian) ships although its raw rate is 7.8 % (the mean of 58 runs): without the errors of the check, the rate is 6.7 %. Do not remove the voice, and do not search again for better values in `piper_scales` (`crates/ryn-tts/src/catalog.rs`). A search over a grid of all three scales found the current values best, and none brought the raw rate below 7 %. `standard-harri` (7.3 %) and `standard-alex-nl` (7.1 %) also pass only without the errors of the check.

## Add or change a voice

- To check that a Piper voice is a retrained version, read the `Training` line of its `MODEL_CARD` in `rhasspy/piper-voices`. If the line does not say that the voice was retrained, do not add the voice.
- If you add a language to `tts-check pronounce`, write 16 sentences of book prose for `tools/tts-check/data/sentences/`. Write them yourself; do not copy them from a book. As the other languages do, include names, the numbers 1984, 3:15, 42, and 17, a question, quoted dialogue, and long words. The odd last two lines of `de.txt` and `it.txt` are intentional: they imitate the output of `join_short`.
- If a voice of a new language ships, add three books of that language to `corpus/listening-books.json` of the private repository. Take them from Project Gutenberg. If it has fewer than three, take the rest from Wikisource.
- If you change the ONNX graph of a voice pack, speak a sentence with it on Linux aarch64 before it ships. The samples must hold no NaN, and their peak must be above 0.1. A good result on macOS or x86_64 does not prove the graph.
- The `natural` pack (`KOKORO_FILES` in `crates/ryn-tts/src/catalog.rs`) uses the int8 graph `onnx/model_quantized.onnx` on purpose. With ONNX Runtime 1.31.0 on Linux aarch64, the graph `onnx/model_q8f16.onnx` gives only NaN: the speech is silent and about 10 times too long. The q8f16 graph works on macOS and Linux x86_64, and no session option repairs it on aarch64.

## The libraries: espeak-ng and ONNX Runtime

- Keep the extra list `ru_listx` in the Russian dictionary of espeak-ng (`ru_dict`), which each download of a Russian voice brings. Without the list, espeak-ng puts the stress of Russian words in the wrong place, and the word error rate of `standard-dmitri` rises to about 23 %. If you replace the source or the build of espeak-ng (`dictionary_files` in `tools/espeak-build/src/lib.rs`), check that the list is still in.
- Do not link the ONNX Runtime library that pyke supplies to `ort-sys` into a Mac build that ships. It needs macOS 13.4 or later and includes CoreML, and Readwyn supports macOS 11. Keep the build of `tools/ort-build`, which `tools/make-app` links.

## Run the speech checks

- Install the program espeak-ng before you run `tools/tts-check`: `tts-check fetch` does not bring it. If the program is missing, `pronounce` gives no warning. Voices of the languages that `piper-plus-g2p` has then speak with that fallback, and their word error rates come out much too high. Do not judge a voice from such a run.
- `tts-check book` also runs in a work container of the build server, although `crates/ryn-core/tests/checks/linux_dependencies.rs` calls `tts-check` a tool of the Mac. Whisper runs on the CPU there. Expect about 90 minutes for one voice with the default number of words.
- A person or an agent must review the edits in `report.md` of `tts-check book`: one voice for each reviewer. The tool names no cause. Give each error one cause:
  - a step of the text before the voice: a number, a date, an abbreviation, a heading, or a sentence split
  - the voice itself
  - an error of the check, which is not a finding: other spellings, digits in place of number words, homophones, and words lost at the edge of a Whisper window
- Do not judge a voice by comparing its `tts-check book` rate with its `tts-check pronounce` rate. The book rate is normally higher: books have names, foreign words, old spellings, and long sentences, and Whisper makes errors on them too.

## Repair a word that a voice misreads

- If a voice misreads a form of book text, add the rewrite to the shared text steps of `ryn-tts` (`phonemes::book_text`, `numbers.rs`, or `text.rs`), not to one engine. In the doc comment of the function, state the rule and what the phonemizer says without it. Add a test with the example.

No text rule repairs the errors below.

- **Rare and foreign names.** The voices pronounce them by the rules of their own language, for example "Phileas" as "filius" in a French book. Only a dictionary of names would repair it.
- **Passages in another language.** Most books do not mark them with `lang`, and Readwyn cannot tell the language from the text alone, so the voice of the book mispronounces them. This is a known limit, not a fault of `Sentence::lang`, which works only for marked passages.
- **Short words** that are dropped, added, or swapped ("in" for "and"). The voice model itself can be the cause. Pocket TTS voices also often drop the first word of a unit ("Und", "Aber").
- **Old spellings.** `german` and `portuguese` in `crates/ryn-tts/src/phonemes.rs` respell only the frequent old forms. The others need a dictionary, not one more rule: Portuguese words without the accents of today ("cantaro"), its Greek "ch" ("parocho"), and German compounds. In "Nußeis", a vowel follows "ß" as in "Muße", so the letters alone do not show the end of the first word.
- **Some numbers** in `crates/ryn-tts/src/numbers.rs` and `crates/ryn-tts/src/phonemes.rs`:
  - Dutch "30,000" is thirty thousand in an old book and thirty in a new one.
  - German "37." before a capital is an ordinal or the end of a sentence.
  - A Russian ordinal ("II Интернационал") takes the case and gender of its noun.
  - Russian "1 руб." or "1 коп." without "по" takes a case that only the grammar of the sentence gives.

## Known faults of the voices that ship

Do not count these as new faults in a speech check.

- Sounds that text rules cannot repair:
  - `standard-darkman`: initial "g", "trz", "prz", "krz"
  - `natural-dora-pt` and `natural-alex-pt`: "lhe"
  - `standard-harri`: "d" as "r"
  - Flemish voices: lost "r" in clusters
  - `standard-ronnie`: "ng" between vowels
  - `standard-jirka`: speaks the silent "j" of "jsem"
  - `standard-chaowen`: "l" as "n", and "-n" mixed with "-ng"
- `standard-harri` (Finnish) also cuts some long vowels short and changes the length of some consonants ("keskiyötä" sounds like "keskyötä").
- For `standard-chaowen`, espeak-ng chooses the reading of a Chinese character that has two readings, and it sometimes chooses the wrong one ("似的", "著").
- The Chinese voice cannot say a Latin letter ("N市"): the espeak-ng voice `cmn` has no Latin letters, and the model learned only pinyin. `chinese` in `crates/ryn-tts/src/phonemes.rs` makes wide letters narrow, but the letter is still lost or becomes a wrong syllable.

## Voices and languages that are not in the catalog

These voices and languages are missing from `crates/ryn-tts/src/catalog.rs` on purpose. Do not add a failed voice again without a new check. The rates are word error rates of `tts-check pronounce`.

- **German** has no Standard voice. The Piper voices Thorsten (13.7 %) and Kerstin (10.2 %) failed: they drop sounds, so "dreihundert" becomes "hundert".
- **Portuguese** has no Piper voice. Cadu (8.5 %), Faber (7.3 %), and Tugão (22.6 %) failed, also with espeak-ng: they misread times and amounts and drop short words such as "a" and "por". Jeff (Portuguese of Brazil) failed with 17.3 %.
- **Russian**: the Piper voice Denis failed with 10.6 %, and still about 9.6 % without the errors of the check.
- **Swedish** has no voice. The Piper voice NST failed (8.7 % with espeak-ng): it says long words wrongly.
- **Ukrainian** has no voice. The three speakers of the Piper model `ukrainian_tts` failed (14.5 % to 16.6 %). The model takes letters without stress marks, and it has no symbols for digits, so it leaves out numbers.
- **Hindi** has no voice. All four Hindi voices of Kokoro failed: they lose the retroflex and the double consonants. Their rates, 17 % to 21 %, are the rates with the Hindi spelling fold of `tools/tts-check/src/words.rs`.
- **Chinese** has no Natural voice. The Chinese voices of Kokoro learned the Chinese symbols of misaki, and `misaki-rs` supports only English. With the IPA of espeak-ng (`cmn`), the Kokoro voice Xiaobei had a character error rate of 59 %. Do not add these voices without a Chinese front end of misaki.
- **Japanese** has no voice. Piper has none, and the Japanese voices of Kokoro need the Japanese front end of misaki, which had no Rust version at the time of the check. With the IPA of espeak-ng (`ja`), nobody can understand the Kokoro voice Alpha.
- **Norwegian, Romanian, Catalan, Hungarian, Bulgarian, Slovak, Greek, Kazakh, and Nepali** have no voice. Each candidate failed, with 10.6 % to more than 100 %. The voices make wrong sounds and lose or add syllables; the check is not the cause.
- **Arabic, Bengali, Urdu, Indonesian, Turkish, Korean, and Vietnamese** have no voice: the search found none with a licence for commercial use.
