+++
title = "Import your reviews and shelves from Goodreads · Readwyn Help"
description = "Bring your whole reviews, ratings, shelves, and dates read from a Goodreads library export into the books that your library already has."
weight = 35
[extra]
heading = "Import your reviews and shelves from Goodreads"
area = "services"
+++

Import a Goodreads export when you want your Goodreads reviews in Readwyn, also the long ones. The sync with Goodreads gets only the first 300 characters of a review. The import needs no developer key and no connection to Goodreads.

1. On goodreads.com, open "My Books", then "Import and export".
2. Click "Export Library". When the export is ready, download it. Its name is goodreads_library_export.csv.
3. In Readwyn, open the library. Click the arrow next to "Add books", then "Import from Goodreads…".
4. Click "Choose file…", and choose goodreads_library_export.csv.
5. Look at the changes of each book, and untick each change that you do not want.
6. Click "Import" with the count of the ticked changes, for example "Import 7 changes". Then read the summary, and click "Done".

Nothing changes in your library before you click "Import".

## Which books change

The import adds no book. It changes only the books that your library already has. It finds each book of the export by its Goodreads ID, by its ISBN, or by its title and an author. The review says how it found each book, for example "found by ISBN".

Under "Not imported", the review lists each book of the export that it did not import, with the reason:

- "Not in Home library": your library does not have the book. Add the book, then import the export again.
- "Matches 2 books in Home library": the export cannot tell which book it is.
- "Another edition in the export has this book": two editions in the export found the same book. The edition with the Goodreads ID of the book comes in, else the edition with its ISBN, else the first one in the export.

## What the import takes

- The status, the shelves, the rating, the whole review with its spoiler flag, and the date read.
- A value that your library does not have starts ticked. A value that your library has with another value starts unticked: tick it to take the value of Goodreads.
- A review of which your library has only the first 300 characters starts ticked, because the export has the whole review.
- If your library has another date read than the export, the date starts unticked. If you tick it, the last read of the book gets the date of Goodreads.
- Goodreads leaves the date read out for many books: such a book gets a finished read without a date.
- The import never removes a shelf, a rating, or a review.

The import does not take the private notes, the date added, the read count, or the details of a book.

## If the file does not import

The sheet says why under the steps, for example "This file is not a Goodreads library export: it has no column “Book Id”." Choose the file that "Export Library" gives. The data export of your Goodreads account (the file Goodreads.zip) does not work: it names the books only by their titles.

## If you do not see the item

The arrow next to "Add books" needs the Admin level on a library that another computer shares with you.
