+++
title = "Where a book's metadata came from"
description = "How Readwyn shows where a book's details came from: the last fetch and its date, the calibre book ID, the converted file, the word count and estimated page counts."
date = 2026-10-31
authors = ["Siddharth Venu"]
updated = 2026-12-02
draft = false

[extra]
tags = ["metadata", "calibre"]
topic = "library"
order = 72
share = "mac-book-details"
share_alt = "The Details tab of a book, with the original MOBI file and its converted EPUB 3"
reviewed = 2026-11-01
review_rounds = 5
+++

Readwyn shows where a book's details came from on its Details tab: the source and date of the last metadata fetch, how the book came into the library, and the date of each file and of the word count. Values it works out for itself, such as an estimated page count or an automatic voice, say so in the edit details sheet.

## The rows of the Details tab

- Each file shows its format, size and date. A converted EPUB 3 carries the date of its conversion, so it's easy to tell apart from the original.
- The word count comes with the date it was counted and “Count again”.
- “Details from” names the source of the last fetch and its date, for example “Open Library” and “fetched 3 Oct 2026”, with “Fetch again”. A book that has never been fetched says “Not fetched yet”, and its button reads “Fetch details” instead.
- “In the library” gives when the book arrived (“Since 12 Mar 2019”) and how: “added”, or “imported from calibre, book 1207” with the ID it had in calibre.

{{<plate screen="book-details" alt="The Details tab of Middlemarch: the progress field, then the original MOBI file, the EPUB 3 converted from it on 3 Oct 2026, and the copy on a Kobo" caption="The original file, the converted EPUB 3, and the copy on the Kobo" />}}

## Values from the file and from calibre

A book you add brings the metadata embedded in its file. A converted EPUB 3 carries the metadata that Readwyn read from the original. A book imported from calibre brings what the calibre library held, including its book ID, identifiers such as ISBN and Goodreads, the cover, the rating and the review. Anything you type in the [edit details sheet](/blog/edit-ebook-metadata-on-mac/) replaces the value that came from the file or from calibre.

## Fetched values

While the edit details sheet is open, each fetched value carries the name of its source ([how a fetch works](/blog/fetch-covers-and-descriptions/)). Those labels don't outlive the sheet. When you save, the book records the sources whose values you kept and the date, but not which field came from which source. If you undo every fetched value, or the fetch changed nothing, nothing is recorded, so “Details from” keeps the date of the last fetch that actually changed the book.

## Values Readwyn works out

Without a page count, Readwyn divides the word count by 250 and rounds up. The field shows the result as “~880”, with “From the word count”. Typing a number replaces the estimate, and so does a fetched page count.

The Voice field sets how a word you look up in the book is spoken. For an English book, Readwyn tries to pick a variety (UK, US, Australia, Canada or India) when the book is added; if nothing decides, the system's default voice speaks. The field shows “Automatic” and says how it decided: “from the place of the story”, “from the spelling”, “from the ISBN”, “from the publisher”, or “from the language tag”. The place of the story is picked up from dense local words such as “arvo” or “lakh”. Pick a voice yourself and the field reads “Chosen by you”.

The section in the 3D library is worked out too. The Details tab shows it as “Fiction › Literary fiction · automatic”, and the sheet as “Automatic (Literary fiction)”, until you choose a genre yourself. That automatic genre follows from the book's genres and tags, so a new genre or tag can move the book to another section.
