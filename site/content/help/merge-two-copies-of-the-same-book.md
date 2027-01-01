+++
title = "Combine two copies of the same book · Readwyn Help"
description = "Find the books that are in your library twice, and combine them into one book that keeps the files, the highlights, and the reading history of both."
weight = 20
[extra]
heading = "Combine two copies of the same book"
area = "health"
+++

If your library holds one book twice, for example an EPUB that you bought and a MOBI from a calibre import, combine the copies. The book that you keep gets the files, the highlights, and the reads of the other copy, and the other copy goes.

1. In the sidebar, click "Clean up", then click "Duplicates".
2. Find the group of the book. Its label says how sure the match is, for example "Same edition", and what matches, for example "ISBN 9780141439549".
3. Compare the books side by side: the formats, the size, the date added, the status, the highlights, and the shelves. If they are not the same book, click "Not duplicates" and stop here.
4. Click "Combine copies…", then click "Keep this book" on the copy to keep. The other copy is removed when you combine them.
5. If the kept book is at 0% and the other copy is further, the sheet shows "Progress". Choose the progress to keep, for example "Progress: 0%" or "Progress: 59%". The place in the book comes with it. Readwyn selects the one that you most likely want.
6. Under "Files", if both books have a file of one format, choose the file to keep: "From the kept book" or "From the other book".
7. Read "The kept book gets", then click "Combine".

{{<plate screen="health-duplicates" alt="Clean up with the tab Duplicates open: a group labelled Same edition, ISBN 9780141439549, with two copies of Middlemarch side by side and the buttons Not duplicates and Combine copies…." caption="Each group shows the books side by side." system="help" w={1280} h={800} />}}

{{<plate screen="health-merge" alt="The sheet Combine 2 copies: a card with Keep this book for each copy of Middlemarch, the choice of the EPUB file, and the list of what the kept book gets." caption="Choose the book to keep and, for a format that both have, the file." system="help" w={1280} h={800} />}}

## What the kept book gets

- Each format of the other book that it does not have. For a format that both books have, the file that you chose.
- Every shelf of both books.
- The reads, the time read, the highlights and notes, and the bookmarks of the other book. A highlight that Readwyn cannot place in the text of the kept copy shows under "Not found in this copy". A bookmark goes to its text in the kept copy. If its text is not there, or there more than once, the bookmark stays in the list without a page. A bookmark with no text after it, for example in a chapter of pictures, goes to the same chapter if the chapters of the two copies are the same. If you are reading both copies, the kept book gets one read in progress, with the earlier start date. If the status of the kept book is "Read" or "Did not finish", it gets no read in progress.
- The tags, genres, description, series, and identifiers of the other book that it does not have.
- Its own status, progress, rating, review, and cover. Where the kept book has none, it gets the value of the other book. If the kept book is at 0% and the other copy is further, it gets the progress that you chose.
- Its own place in the book. If you did not read the kept book yet, or you chose the progress of the other copy, it takes your place in the other copy when it gets the file of that copy. With its own file, it opens at the same percentage. If you read the kept book and choose the file of the other copy, the kept book opens at its own percentage in that file. A comic that you did not read yet takes your page in the other copy with either file.

The change shows on every computer that shows this library. The removed copy still takes space until you click "Free space" in Settings › Libraries, as the sheet says: see [Free the space of removed books](@/help/compact-a-library-to-free-space.md).

## Your e-reader

If the removed copy is on your Kobo or Kindle, the kept book takes its place there. If both copies are on the e-reader, the copy of the removed book stays on the e-reader, but it is no longer a book of your library.

## How Readwyn finds two copies

- "Same edition": the same ISBN, or the same Open Library edition.
- "Same text": the text of the books matches, also if one of them has a new preface or new notes. A text of fewer than 1,000 words is not compared.
- "Same book, other edition": the same title and the same authors, or the same Open Library work. Case, accents, a subtitle after ":", a leading "The", "A", or "An", and the order of the names do not count: "J.R.R. Tolkien" and "Tolkien, J. R. R." are the same author. A book without an author, with the author "Unknown", or with the title "Untitled" does not match by its title.
- A comic matches only another comic, with the same series, number, and volume. A comic and a book with text stay two books: Readwyn does not combine them.

"Add books" never adds a file that is already in the library. When a new file looks like a book that you have, Readwyn asks first ("1 book looks like a book you have"): see [Add a book that you already have](@/help/add-a-book-that-you-already-have.md). An import from calibre into a library that has books lists the books that the library already has at the end of the sheet, not ticked. It does not ask about two copies inside the calibre library, so check "Duplicates" after an import.

## Two books that are not the same

"Not duplicates" removes the group, and Readwyn remembers that these books are different: they do not match each other again. The message "Marked as not duplicates." has the button Undo while it shows: click it, and the group comes back.

## If "Combine copies…" is missing

On the libraries of another computer, "Combine copies…" and "Not duplicates" need the level Admin. With the level Read, you see the groups without these buttons.

## If Readwyn does not find the second copy

Two copies with different titles or authors match only if they have the same ISBN, the same Open Library edition or work, or the same text. [Correct the title and the authors](@/help/correct-the-details-of-a-book.md) of one copy with "Edit details" on its page, and the group shows in "Duplicates".

You can also remove the copy that you do not want: open its page, click the "…" button next to "Edit details", and choose "Remove from library…". Its highlights, its reads, and its files go with it, so combine the copies instead if you read that copy.
