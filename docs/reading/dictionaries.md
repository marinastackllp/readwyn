# Dictionaries

The reader looks words up in the dictionaries of the Mac that shows the window. The user sets their order in Settings › Reading › Look up. Open English WordNet is a dictionary that Readwyn downloads for offline use. `docs/features.md` row 16 describes what the user sees. This file gives the rules, the data source and its licence, and the index.

## 1. The dictionaries and their order

| Name | Source | On this Mac |
|---|---|---|
| macOS Dictionary | Dictionary Services, with the dictionaries that are on in Dictionary › Settings. | Always, on macOS only. |
| Open English WordNet | The 2026 edition of Open English WordNet, as its WN-LMF XML file (section 2). | After the download. |

- The name of a dictionary is its identity. The readings, the entries, and the order use it.
- `ryn_dict::with_downloads` and `Dictionaries::in_order` (`crates/ryn-dict/src/order.rs`) give the order of the lookup. The next order that the user sets leaves a name that no dictionary of this Mac has out of `settings.json`. A folder in `Dictionaries/` that no dictionary owns stays as it is (`crates/ryn-core/tests/checks/dictionary_order_of_an_unknown_name.rs`).
- The order is a setting of this Mac: `settings.json`, field `dictionary_order` (`docs/storage.md`, "Dictionaries").
- The module doc of `crates/ryn-dict/src/order.rs` gives the dictionary that a lookup opens on, and the picker of the popover. A dictionary that is not ready (Open English WordNet before its download) is not in the lookup and not in the picker. If no dictionary has an entry, the popover says that there is no entry.
- My Words gets the entry of each term with the same order (`docs/reading/my-words.md`).
- Every dictionary looks up the paragraph as the page shows it: without the invisible characters inside its words (`ryn_parse::chars::is_invisible_in_word`: a soft hyphen, `&shy;`, of a hyphenated book; a word joiner). The range of each reading is in the characters of the paragraph, from its first character to the end of its last one. So a click anywhere on "won&shy;der&shy;ful" looks up "wonderful", the page marks the whole word, and "Save to My Words" saves "wonderful". A position on an invisible character is on the character after it. The entry of a term (My Words) and the key of a saved term leave the invisible characters out too.

### No dictionary ready

- Linux has no system dictionary. Open English WordNet is the only dictionary there. Settings › Reading › Look up lists Open English WordNet alone (`LinuxSettingsReading.dc.html`).
- Before the download of Open English WordNet, no dictionary is ready on Linux. The doc comment of `no_dictionary` (`crates/ryn-dict/src/order.rs`) gives the one reading of a lookup then.
- The popover then shows the word, says that no dictionary is ready, and offers the download of Open English WordNet with its size (`LinuxReaderLookup.dc.html`). The size is the size of the download, not the size of the index on this computer. The popover has no tabs, no speak button, and no credit.
- The foot shows the path "Settings › Reading › Look up", "Listen from here", and "Save to My Words". `LinuxLookupDownload.dc.html` gives its layout, also for a path that is wider than the room beside the two buttons ("A long path"). A term saved without an entry gets its entry in My Words when a dictionary is ready.
- The button starts the same download as Settings. While the download goes on, the popover shows the bar, the line of Settings (for example "7.9 of 11 MB · about 1 min left"), and the button "Stop".
- While the core builds the index, the popover shows the bar and the progress of the build, without a button.
- After a failure, the popover shows the reason in `negative` and "Try again".
- When the dictionary is ready, the popover looks the word up again and shows its entry.
- A word that no ready dictionary has shows that no dictionary on this computer has an entry (`LinuxLookupNoEntry.dc.html`). Only macOS adds the line that tells the user to turn on more dictionaries in Dictionary › Settings: Linux and Windows have no dictionary of their own to turn on.
- A term that My Words has keeps its button "In My Words" without an entry, so that a click removes it.

## 2. Open English WordNet: data source and licence

- Data: Open English WordNet, the 2026 edition, core (tag `2026-edition` of https://github.com/globalwordnet/english-wordnet). It is not the edition "2026+", which adds proper nouns. Format: WN-LMF 1.5 XML, gzip (the schema of the Global WordNet Association, https://globalwordnet.github.io/schemas/). Readwyn reads the published data only.
- The doc comments of `ryn_dict::wordnet::NAME` and `ryn_dict::wordnet::URLS` give the name of the dictionary and the two addresses of the file.
- Licence: Open English WordNet is under the Creative Commons Attribution 4.0 licence (CC BY 4.0), on top of the WordNet License of Princeton University (`LICENSE.md` and `WNDB_License.txt` of the tag). Readwyn uses it under CC BY 4.0.
- The WordNet License asks that its copyright notice and disclaimer appear on all copies of the database. The doc comment of `ryn_dict::wordnet::NOTICE` gives the kept text `WordNet/WNDB_License.txt` beside the index.
- Attribution: Readwyn shows the credit of Open English WordNet (`dict-wordnet-credit`) with the dictionary in Settings and with an entry of Open English WordNet in the lookup popover. The credit names Open English WordNet and its team, Princeton WordNet, and the licence CC BY 4.0 with a link to https://creativecommons.org/licenses/by/4.0/. The source is https://en-word.net/. The credit says that Readwyn changes the form of the entries (section 4). Under the credit in Settings, the link "CC BY 4.0" opens the licence on the web, and the link "WordNet License" opens the kept text with the system (`SettingsWordNet.dc.html`).
- No test downloads the file. The test fixture (`crates/ryn-dict/tests/fixtures/wordnet.xml`) holds entries in the format of the file, with definitions written for the test.

## 3. Open English WordNet: the download

- The download writes `WordNet/download.part`, and the address in `download.part.url`. After a stop, an error, or a quit, the bytes stay. The next download goes on from the same address and asks for the rest with `Range: bytes=<kept>-`.
- The comment of the range answer in `crates/ryn-words/src/dictionaries.rs` and `resume` in `crates/ryn-host/src/downloads.rs` give the answers to a range request.
- A body that ends before the length that the server gave fails. The bytes stay.
- If no address has the file, the download fails and says that the server no longer has the dictionary. Any other status fails with the status.
- The module doc of `crates/ryn-words/src/dictionaries.rs` and the comment of the end of a build there give the file after a build. If the user stops the build, the file stays.
- `remove_download_files` (`crates/ryn-words/src/dictionaries.rs`) and the comment of a kill or a power loss in `start_dictionary_download` there give the delete of the file and of `download.part.url`.
- A file that starts with a web page fails the build (`read` in `crates/ryn-dict/src/wordnet/lmf.rs`), and the core deletes the file.
- `build_error` and the comment of the end of a build (`crates/ryn-words/src/dictionaries.rs`) give the build that a fault of the computer stops (`docs/storage.md`, "The probe of a fault").
- A stop ends the download at once. The download writes nothing more. The state is `NotDownloaded` with the kept bytes.
- A removal stops a download and deletes the folder `WordNet`: the index and the kept bytes. The doc comment of `WordNet::remove` (`crates/ryn-dict/src/wordnet/mod.rs`) gives the durable removal and an app folder that is gone. A renamed folder that a stop left goes with the next removal and the next start.

### Two copies of the app

Two copies of the app (two processes on one home) can download Open English WordNet at the same time.

- One download of a dictionary runs at a time on this computer: it holds the lock `Dictionaries/WordNet.download.lock` of the downloads of pinned files (`crates/ryn-host/src/downloads.rs`, "Faults of the computer"), beside the folder that a removal renames.
- When a download gets the lock, it first asks whether the dictionary is ready. If the other copy installed it, the download ends with `Ready`. It sends no request, and it reads no file of the other copy.
- The doc comment of `WordNet::slot` (`crates/ryn-dict/src/wordnet/mod.rs`) gives an index that another copy installed. The doc comment of `part_path` (`crates/ryn-dict/src/wordnet/index.rs`) gives two builds at once.
- The client of a download has no limit on the size or on the total time of the body. Only a stall ends a read (`ryn_http::DOWNLOAD_STALL`).
- The doc comments of `BODY_FACTOR` and `BODY_MARGIN`, and the comment of a file over the limit (`crates/ryn-words/src/dictionaries.rs`), give the limit of a body and the kept bytes. `docs/security.md`, "The offline dictionary", gives the rule.

## 4. Open English WordNet: the index

The download builds the index once: `WordNet/wordnet.db`, an SQLite file. The file of the download is WN-LMF XML, plain or gzip.

- The build reads the XML with the reader of `crates/ryn-dict/src/wordnet/lmf.rs`, whose module doc gives the rules: a stream, no DTD, no entity other than the five XML entities and character references.
- The doc comments of `crates/ryn-dict/src/wordnet/index.rs` give the index: the lexicons that the build reads (`build`), the record of an entry (`Record`), the tables, the format version (`FORMAT`), the temporary file of a build and its rename (`build`, `part_path`), and the bounds (`RECORD_BYTES`, `ENTRIES`, `SYNSETS`, `ROWS`, `DERIVED`). An index of another format version is not ready: Open English WordNet is `NotDownloaded`, and the user downloads it again.

The module doc of `crates/ryn-dict/src/wordnet/entry.rs` gives the entry of a word. The module doc of `crates/ryn-dict/src/wordnet/mod.rs` gives the readings that the lookup finds, as for the macOS Dictionary. The module doc of `crates/ryn-dict/src/wordnet/morphy.rs` gives the base form of a regular form by the rules of detachment of `morphy(7WN)` (https://wordnet.princeton.edu/documentation/morphy7wn). The rules come from the documentation only. Readwyn has no code of a morphological library (`docs/clean-room/README.md`).
