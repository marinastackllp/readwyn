+++
title = "Edit the metadata of many books at once"
description = "Select books in Readwyn and change their authors, series, language, genres or tags in one save, with Add and Remove modes and series numbers in library order."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["metadata", "organizing"]
topic = "library"
order = 70
share = "mac-library-list"
share_alt = "The library in the list view, with the status, progress, and rating of each book"
reviewed = 2026-11-01
review_rounds = 5
+++

One sheet changes the authors, series, publisher, published date, language, genres and tags of a whole selection of books, and saves them together. Select the books in the library grid or list, then press ⌘E or click “Edit details…” in the selection bar. Any field you leave alone stays as it was in each book.

## Selecting

A plain click opens a book and clears the selection. ⌘-click adds a book or takes it out again, and Shift-click selects everything from the last selected book to the one you clicked, in list order. ⌘A selects every book that the current filters and search show. Escape closes a menu that's open in the selection bar or, if none is, clears the selection.

A selected cover sits on the selection colour with a check at its corner. In the list, a selected row gets the same fill and a check at the end of the title.

{{<plate screen="library-list" alt="The library in the list view: each row has a cover, the title and author, the status, the progress, the rating, the last read date, and the date added" caption="The list view: ⌘-click or Shift-click rows here as in the grid" />}}

Once two or more books are selected, a bar appears near the bottom of the library: “12 books selected”, “Edit details…”, “Add to shelf”, “Status”, “Remove…” and “Clear”.

## The sheet

It's titled “Edit details of 12 books”, with a line such as “12 books · George Eliot, Gabrielle Zevin and 9 other authors” under it. On the side are the first three covers as a stack and the first three titles.

The sheet also has “Number in series” and the section in the 3D library. A field with the same value in every book shows it; otherwise it shows “Mixed values”. Change one and it's marked just as in the [sheet for a single book](/blog/edit-ebook-metadata-on-mac/): the old value (or “Mixed values”) struck through, with “Undo”. The save button counts the books: “Save 12 books”.

Authors, genres and tags each have three modes. “Replace with” starts from the names every book shares, and each book ends up with exactly what's in the field. “Add” starts empty and leaves the rest alone (“Each book keeps its other tags.”). “Remove” also starts empty: “Each book that has it loses it.” Names match regardless of case.

To number a series, choose “Number in order” with “from 1”. It numbers the books 1, 2, 3 and so on, in whatever order the library is sorted, and the sheet tells you which order that is: “1 to 12, in the order of the library: Title, A to Z”. So sort first, then number. A book without a series gets no number.

## When you save

The save is all or nothing: if one book fails, none of them change, and a toast shows the error. The selection stays afterwards, minus any books the list no longer shows.

On a debug build with small books, saving a tag and the authors for 1,000 books took about 0.15 s. A new language for the same 1,000 took about 0.5 s, because Readwyn reads each book's text again to pick the voice for words you look up in it.

Books already on your Kobo don't change there. The footer warns you, for example “3 of these books are on your Kobo. They keep the old details until you send them again.”

## Status, shelves and removing

“Status” and “Add to shelf” in the bar set a [status or a shelf](/blog/reading-status-and-shelves/) for every selected book. “Remove…” asks first: it names the books, counts the highlights that go with them, says the copies on your Kobo stay, and warns that it can't be undone.

The sheet for many books has no fetch, no cover change and no “Send to device”. Those work on one book at a time, from that book's own screen.
