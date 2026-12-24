+++
title = "Fetch the details of a book from the internet · Readwyn Help"
description = "Get the cover, the description, the page count, the genres, and the identifiers of a book from Open Library and Google Books, check them, and save."
weight = 10
[extra]
heading = "Fetch the details of a book from the internet"
area = "services"
+++

Fetch the details when a book has no cover, no description, no page count, or no genres. Readwyn asks Open Library and Google Books, shows you what it found, and changes nothing until you save.

1. Right-click the book in the library (on a Mac, also Control-click). Or [open the page of the book](@/help/open-the-page-of-a-book.md), and click the "…" button next to "Edit details".
2. Choose "Fetch details". In the sheet "Edit details" (⌘E on a Mac, Ctrl+E on Windows and Linux), the button "Fetch details" at the top does the same.
3. Wait while Readwyn says "Fetching details". The sheet "Edit details" then says what it found, for example "Fetched from Open Library. 4 fields changed."
4. Check each changed field: it names its source, and the page count and the description also show "Was" with the old value. Click "Undo" in a field to keep its old value.
5. Click "Save" with the count of your changes, for example "Save 4 changes". "Cancel" asks "Discard 4 changes?": "Discard changes" throws away the fetched values and every other change that is not saved.

{{<plate screen="book-menu" alt="The page of Middlemarch with the More actions menu open, and the item Fetch details with the line From Open Library and Google Books." caption="“Fetch details” is in the menu of the “…” button." system="help" w={1280} h={800} />}}

{{<plate screen="edit-fetched" alt="The Edit details sheet after a fetch: the message Fetched from Open Library. 4 fields changed., a new cover, and the changed page count, genres, and description, each with Undo." caption="Each fetched field names its source and has Undo." system="help" w={1280} h={800} />}}

## What a fetch changes

- The description of the source.
- The genres that the book does not have yet. The field says which, for example "Added Victorian and Romance". A subject of the source that is no genre, for example "Dogs", is left out.
- The page count, if the book has none or has only the estimate from the word count ("~880"). A page count that you typed or imported stays.
- The identifiers that the book does not have, for example the ISBN, the Goodreads ID, and the Open Library IDs.
- The cover, if the book has no cover, or if the new cover is taller and you did not choose the current cover yourself. A cover that you chose from an image file or pasted stays.

A fetch never changes the tags, and it does not change the title or the authors.

## How Readwyn finds the book

Readwyn asks Open Library first, then Google Books. For each field, the first source with a value wins. Open Library looks for the book by its Open Library ID, else by its ISBN, else by its title and its first author. If Open Library no longer has the ID, it goes on with the ISBN or the title. If the book has an ISBN, Open Library does not search by the title. Google Books then searches by the ISBN that Open Library found.

The sources search with the title and the authors in "Edit details", also before you save. An empty title searches with the saved title. The identifiers are always the saved ones: if the book has an ISBN, or an Open Library ID that Open Library still has, the typed title does not change the search.

If the fetch finds the wrong book, correct the title or the authors, and click "Fetch details" again. A second fetch replaces the values of the first one: the description, the genres, the page count, the identifiers, and the cover of the wrong book go, also if the second fetch finds nothing for them. A value that you typed or changed after the first fetch stays.

If the book has an ISBN, the typed title does not change the search. Click "Undo" in each fetched field, correct the ISBN, save, and fetch again: a save keeps every value in the sheet, also the fetched ones.

## After the save

The tab "Details" of the book page shows where the details came from and when, for example "Details from Open Library · fetched 3 Oct 2026", with "Fetch again". A book that was never fetched says "Not fetched yet".

If the fetch found the Goodreads ID, the row "Goodreads" under "Identifiers and sources" has "Open in Goodreads": it opens the page of the book on Goodreads in your browser. Readwyn itself never reads the pages of Goodreads.

## If the fetch fails

The message names the source and says what to do. The book does not change.

- "Google Books is busy. Try again in a few minutes." The source gets too many requests. Wait, then fetch again.
- "Readwyn could not reach Open Library. Check the internet connection." The request did not reach the source. If the connection is lost during a fetch, the whole fetch stops, also if one source already answered.
- "Google Books could not answer now. Try again later." The source had a problem of its own.
- "Open Library does not know this book." No source found the book. Correct the title or the authors and fetch again, or correct the ISBN, save, and fetch again.

If only one source fails for another reason, Readwyn uses the other source.

Google Books gives more requests to an app with a key of its own. If you have a Google Books API key, put it in the file `config.json` of the app folder as `google_books_api_key`. The app folder is `~/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn` in the Mac App Store build (`~/Library/Application Support/readwyn` in a build without the App Sandbox), `%LOCALAPPDATA%\Readwyn` on Windows, and `~/.local/share/readwyn` on Linux. If Readwyn shows the libraries of another computer, that computer fetches the details, so put the key in `config.json` of that computer.

## Many books at once

To fill the missing details of many books, use "Fetch missing details…" in Clean up, in the check "Missing details", or in the "…" menu of the bar of selected books: see [Fill in the missing details of many books](@/help/fill-in-the-missing-details-of-many-books.md). To look for taller covers for many books, see [Find better covers for many books](@/help/find-better-covers-for-many-books.md). To fetch only a new cover for one book, see [Change the cover of a book](@/help/change-the-cover-of-a-book.md).

## If you do not see "Fetch details"

On a library that another computer shares with you, that computer can give you a level that does not change details. Then the book page has no "Fetch details".
