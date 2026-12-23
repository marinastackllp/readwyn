# Find in the book

The user searches for text in the open book, in the reader. A query matches anywhere in the text, also inside words, without regard to case. This file gives the matching rules, the behavior, and how a search runs. `docs/features.md` row 19 describes the feature. The design is the board `design/quire/ReaderFind.dc.html`. The fill of a match is the token `find` (the class `.mk-find` of `design/quire/quire.css`).

Readwyn does not search the text of every book of a library. The owner decided this for the cost of the index that such a search needs: a match can start at any character, so the index keeps a position for each character, about 26 bytes for each word.

## 1. Goals

- G2. Every search takes 100 ms or less, from the call to the end of the first frame that shows its result, in each of the four test libraries of `docs/engine/performance-targets.md`.
- G3. A search keeps no copy of the book: at most a copy of one chapter with hidden text (rule 6). The memory of a search grows with its number of matches and the size of one chapter, not with the size of the book.

## 2. Matching rules

`ryn-search` implements the rules. The module doc of `crates/ryn-search/src/lib.rs` gives rules 1 to 5 and rule 7 in full, with the items that hold them (`ryn_search::fold`, `ryn_search::query_chars`, `ryn_search::find`). The search of the Notebook and of My Words (`ryn_api::notebook::matches_query`) uses every rule but rule 5 and rule 6. `ReaderModel::begin_find` (`crates/ryn-view/src/reader/find.rs`) treats a query of spaces only as empty.

1. The fold of a character: lowercase, the final sigma as "σ".
2. A query is the text that the user typed, folded. An empty query finds nothing.
3. A query matches at each offset, also inside words. Accents, spaces, and punctuation match as typed. Find in the book stays exact, while the searches of the library ignore accents (the owner).
4. Matches do not overlap.
5. A match does not cross a chapter (a spine document).
6. The text of a chapter is its shown text: its canonical text (`ryn_formats::ChapterText`, `docs/storage.md` "Highlight anchors") without the text that the markup hides (`ryn_formats::hidden_by_markup`: the readings of ruby, the `hidden` attribute), as `ChapterText::shown_chars` gives it. A space on each side of a hidden element becomes one space. A footnote `aside` is shown text: the reader prints it, and Find finds its text (`docs/reading/reader.md`, "Links and footnotes").
   - A query of the text that the page shows matches also where hidden text is between its characters: "東京へ" matches `<ruby>東京<rt>とうきょう</rt></ruby>へ`. A query of hidden text has no match.
7. An invisible character inside a word (a soft hyphen) is no character for a match.

## 3. Behavior

- ⌘F, or the search button in the top bar of the reader, opens the find bar in the top bar. The bar holds the find field, the position "12 of 37", the buttons "Previous match" and "Next match", and "Done". The field has the keyboard focus as the bar opens, so a typed letter goes into the field and Space does not turn the page. The buttons at the right of the top bar (Contents, Text, Listen, the bookmark, and on Linux the window controls) keep their width: in a narrow window the find bar moves left, and the field gets narrower, down to 120 px (`bar::bar_right`). The chapter path of a closed bar ends with "…" in the same way. If the window is 1216 px or wider (`FIND_CENTERED_WIDTH` in `crates/ryn-ui/src/reader/bars.rs`) and the top bar has no caption buttons of Windows, the find bar takes the middle of the window (`ReaderFind.dc.html`). On Windows, the find bar keeps the rule of the narrow window at each width.
- The search runs while the user types.
- The result list opens under the field when the query changes and has matches. If the find bar opens on a query that has matches, the list opens too. The list closes on a move to a match, on Escape, and on a press on the pages.
- The result list shows one row for each match, in reading order. A row shows the chapter title, the page in the book, and the match with about 40 characters of context on each side. The context stays in the block of the match (a paragraph, a heading, or a list item). The match is marked.
- The page of a row is the page of the match in the book, as a row of Contents and "Back to" give it (`ReaderModel::place_text`).
- The rows, their heights, and the height of the list: `find::row_height`, `find::rows_height`, and `LIST_MAX` in `crates/ryn-ui/src/reader/find.rs`. The list keeps its height while it scrolls.
- The list opens with the row of the current match in the middle of its rows (`find::top_row`). A move to a match (`ReaderView::show_match`) does the same at the next opening of the list.
- While the result list is open, the page of the spread without the current match draws at 55 % opacity (`Find::dims_page`), so the eye finds the page of the match. If the current match is on neither page of the spread, no page dims. If the list is closed, no page dims.
- A click on a row goes to that match. The list closes, and the page shows the match.
- Return in the field, ⌘G, and the "Next match" button move to the next match. ⇧⌘G and the "Previous match" button move to the previous match. After the last match, the next match is the first one.
- The first such step after a search shows the current match and does not move. The current match is the first match at or after the reading position. If no match is at or after the reading position, it is the first match of the book.
- On the page, every match has the fill of the token `find`. The current match also has a 2 px line under it in `accent-line`.
- If the result list is open, Escape closes the list. If the result list is closed, Escape closes the find bar and removes the marks. "Done" closes the find bar and removes the marks. The page stays where it is.
- A search never loses the place of the user.
  - The first move to a match (a row, Return, ⌘G, ⇧⌘G, or the bar opened at a match) keeps the reading position before it. Later moves keep that first place.
  - While the page is away from that place, the footer of the reader starts with "Back to p. 196" (⌘[) and "Stay here", and a tick on the progress track marks the place. These stay after the find bar closes. The page of the place is its page in the book, as a row of Contents gives it (`ReaderModel::page_of`): also after a jump drops the pages of its chapter. Only a place that no page count reaches shows its percent ("Back to 42%").
  - "Back to p. 196" or ⌘[ shows the place again. "Stay here" makes the current page the reading position. Turning pages or scrolling can show it too. Listening on from it, also with "Back to voice", reads it. Each ends the offer: "Back to p. 196", "Stay here", and the tick go.
  - ⌘[ (Alt+← on Linux) is also the key of Go › Back. While "Back to p. 196" shows, the key goes back to the place, also with the find bar open, and closes nothing (`ReaderView::back`). Only without a kept place does the key close the find bar, then the book.
  - Until then the stored reading position stays at the place. So a book closed after a search opens where the user was reading.
- If the query has no match, the position shows "No matches".

## 4. How a search runs

- `search_doc` and `ShownText::of` (`crates/ryn-reading/src/search.rs`), and `ryn_search::find`, give the scan of the shown text of each chapter (rule 6) and the copies that it makes.
- The answer holds only the place of each match (`BookMatch`). The context of the rows comes in chunks of 32 (`ryn_view::reader::find::CHUNK`, `MatchContext`). The find bar drops the answer for an older query (`ReaderModel::apply_find`).
- The context is shown text (rule 6). The comment of the entry of a match in `crates/ryn-reading/src/search.rs` and `ryn_api::toc::current_entry` give the chapter title, as the top bar of the reader gives it.
