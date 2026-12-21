# My Words

The user saves a looked-up term to My Words and finds it again later. The app syncs My Words with the My Words list of a Kobo. A Kindle of firmware 5.4.2 and later gives its words to My Words, in the direction Device → Readwyn only (`docs/devices/kindle.md`, "My Words (Kindle firmware 5 and later)"). `docs/features.md` row 17 gives the behavior. This document gives the design decisions.

This document uses "term" for one entry of My Words, as `docs/storage.md` and the field `term` of `ryn_store::StoredWord` do. UI labels and code identifiers keep "word".

## 1. Storage

`docs/storage.md`, "My Words", gives the storage rules: the folders, the records, the key of a term, a second save, and a term whose book or library goes away. `docs/storage.md`, "Backup guidance for end users", names the folder `My Words`.

## 2. Dictionaries

- `docs/reading/dictionaries.md` gives the dictionaries, their order, and Open English WordNet for offline use.
- The entry of each saved term comes from the first ready dictionary in the order that has an entry, as for a lookup.
- The My Words view keeps the entries that it looked up, for the ready dictionaries in their order. If the order changes or a download adds a dictionary, the My Words view looks the terms up again.

## 3. Kobo sync

`docs/devices/kobo.md`, section "My Words: the `WordList` table", gives the facts of the device table and the check on the owner's image.

- Terms follow the directed sync of `docs/features.md` rows 7 and 10.
- Scope: a sync covers only the terms of the books that are on the device and in the library, as for highlights.
  - Device → Readwyn does not import a term if its book is not in the library.
  - Readwyn → Device does not write a term if its book is not on the device.
  - The review sheet names each such term and the reason, under "Left out".
  - A sync never changes a term outside the scope. This is also true when the sync replaces.
- Terms match without regard to case, across books. If `WordList` has the term in another case, the sync does not write a second row.
- If both sides have a term and the term of the target is in the scope, the earlier date wins. If the date of the source is earlier, the target takes the date and the book of the source. The review sheet shows this as "Update · Word" with both dates.
- The option "Merge highlights, notes and words" applies to terms.
  - If the option is on, the terms of a synced book that only the target has stay. The review sheet lists them as kept.
  - If the option is off, the terms of the target for each synced book become exactly the terms of the source. The review sheet lists each deletion.
- The review sheet shows one row for each term, under its book: "Update · Word" with both dates, "Keep · Word", or "Delete · Word", and the term in the reader face. A deleted term is struck through.
- `crates/ryn-kobo/src/words.rs` gives the rule of `DictSuffix` of a term that Readwyn writes. `docs/devices/kobo.md`, section "My Words: the `WordList` table", gives the reason for `-en`.

## 4. UI

The boards of the Quire design define the screens:

- `ReaderLookup`: the lookup.
- `Notebook` and `NotebookWords`: the Notebook and its My Words view (`.bk` and `.wd`).
- `SyncReview`: the row of a term (`.chg`) and the group "Left out".

The lookup:

- The save button has one state for each tab. "In My Words" has the tooltip "Remove from My Words".
- Private reading shows no save button.
- If a dictionary is ready and the tab has no entry, the lookup shows no save button. Exception: if My Words has the term, the lookup keeps "In My Words", so that a click removes it.
- If no dictionary is ready, the user can save the term.

The My Words view:

- While no dictionary is ready, a term without an entry says so (`LinuxNotebookWords`).
- An open group shows the parts of the entry, then the source under a hairline (`LinuxNotebookWordsOpen` for an entry of Open English WordNet).
- The pronunciation shows between slashes. The dictionaries give it without them.
- Each pick of a book and each change of the search loads the terms again. Only the reply of the last load shows: a reply of an earlier load that comes late changes nothing.

The UI follows the design within one or two pixels, with these known differences:

- "Remove" shows in the line of the headword under the pointer. The line keeps its height, so the groups under it do not move.
- The design aligns the review rows by the baseline of their first line. The UI gives the same places with fixed shifts for each kind of content.

## 5. Checks

- VM captures: compare each capture of the lookup, the Notebook, the My Words view, and the review sheet with its board, in each theme.
- The owner's image: the module doc of `crates/ryn-core/tests/checks/kobo_image.rs` (ignored) gives its variables and how to run it in the VM.
- No check uses the physical device.
