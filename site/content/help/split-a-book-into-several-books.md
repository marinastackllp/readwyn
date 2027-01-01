+++
title = "Split a book into several books · Readwyn Help"
description = "Cut a collection or an omnibus into one new book for each part: choose the contents entries where each new book starts, and give each one a title."
weight = 100
[extra]
heading = "Split a book into several books"
area = "health"
+++

Split a book that holds several books, for example a collection or an omnibus, into one new book for each part.

1. Right-click the book in the library (on a Mac, also Control-click) and choose "Split into books…". On the [page of the book](@/help/open-the-page-of-a-book.md), the "…" button next to "Edit details" has the same item.
2. The sheet shows the contents of the book. An entry with entries under it has a button that shows them.
3. When the sheet opens, Readwyn checks each top-level entry that has entries under it, for example each book of an omnibus with its chapters under it, if there are two or more. It never checks the cover, the title page, or the dedication. If the entries have no entries under them, for example in a collection that lists only its stories, no entry is checked, and the button stays off until you check one.
4. Check each entry that starts a new book, and uncheck each entry that does not. A book runs to the next checked entry.
5. In the row of each checked entry, change the title of its new book if you want: it starts as the name of the entry. The end of the row gives its number and its length, for example "Book 2 · ~110 pages".
6. Leave "Remove the source book" off to keep the book, or turn it on to remove it.
7. Click "Split into 8 books" (the button counts the new books). "Cancel" or Esc changes nothing.

{{<plate screen="split-menu" alt="The page of Middlemarch with the … menu open, and in it Split into books…, A new book for each part." caption="Split into books… is in the … menu of the page of a book." system="help" w={1280} h={800} />}}

{{<plate screen="split" alt="The sheet Split into books: the contents of Middlemarch with a checkbox before each entry, a title field and a length in the row of each checked entry, and the button Split into 8 books." caption="Each checked entry starts a new book." system="help" w={1280} h={800} />}}

## What the new books get

Each new book gets the authors of the source book, and no cover. It starts without highlights, notes, progress, and reads, and its page does not say which book it came from.

With "Remove the source book" off, the source book stays, with its highlights, progress, and reads. With it on, the source book goes with them, and the library shows after the split.

## If the split fails

If Readwyn cannot save the new books, a message says why: "The book was not split." with the reason. If you quit Readwyn during the split, Readwyn waits for its end. If the split fails, Readwyn stays open with the message: split the book again, or quit again without the new books.

## The text before the first checked entry

The text before the first checked entry is in no new book. The sheet says so, for example "Prelude comes before the first checked entry: it is in no new book." To keep the text of such an entry, check that entry too.

## Links between the parts

A link of the text that points into another new book, for example to a note that is now in another book, no longer goes anywhere.

## If you cannot check an entry

The checkbox of an entry is off if the entry points to no page of the book, or if it starts at the same place as an entry before it.

## If "Split into books…" is missing

The menu shows it only for a book with an EPUB that is not a comic. A book whose file did not convert has no EPUB, and comics do not split. On the libraries of another computer, the menu shows it only with the level Admin.
