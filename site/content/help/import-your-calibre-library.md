+++
title = "Import your calibre library · Readwyn Help"
description = "Copy a whole calibre library into Readwyn once, with its covers, series, tags, ratings, reviews, and Kobo and Goodreads data."
weight = 30
[extra]
heading = "Import your calibre library"
area = "adding-books"
+++

Do this once if your books are in calibre. Readwyn copies the library, and calibre stays exactly as it is.

1. Click the small arrow next to "Add books" at the top of the library, and choose "Import from calibre…".
2. Under "calibre library", check the folder and what Readwyn found in it, for example "Found 1,206 books, 3.4 GB". If it is not your calibre library, click "Choose…" and select the folder of your calibre library.
3. Under "Import into", choose "A new library" and type its name, or choose one of your libraries. Each library shows its number of books, or "Empty". A library that Readwyn cannot read now, for example on a disk that is not connected, shows only its name.
4. If the library has books, check the list under "Books": the books that it does not have come first and are ticked, and the books that it already has come last and are not ticked. Click a book to tick or clear it.
5. Read "What comes over" and the time that the import takes, for example "About 15 minutes for this library." Then click the import button: it counts the books that come in, for example "Import 1,206 books".
6. Keep using Readwyn while the import runs. The library that gets the books shows "Importing 412 of 1,206 books" and "Stop import", and the books show up as they arrive.
7. When the import ends, the notice says what came in, for example "Imported 1,204 books into Calibre Library." It names the books that had problems and stays until you close it.

{{<plate screen="import" alt="The sheet Import from calibre: the folder of the calibre library with Choose…, Found 1,206 books, 3.4 GB, the choices under Import into, the list What comes over, and the button Import 1,206 books." caption="The sheet shows what it found before you import." system="help" w={1280} h={800} />}}

## Where to start the import on each system

- On every system: the arrow next to "Add books", the menu of the library name at the top of the sidebar, Settings › Libraries › "Import from calibre…", and the page "Welcome to Readwyn" of an empty library.
- On a Mac, File › Import from calibre… also opens it. Windows and Linux have no menu bar.
- Readwyn looks first for the library that calibre itself uses. In the Mac App Store version, Readwyn can open only a folder that you pick: click "Choose calibre library…" first.

## What comes over

- Titles, authors, series, and tags. An author that calibre shows as "Last, First", for example "Miller, Madeline", comes in as "Madeline Miller". A name such as "Martin Luther King, Jr." keeps its comma.
- Book files and covers. Readwyn adds EPUB, MOBI, AZW3, PDF, and OEB books and CBZ, CB7, and CBT comics.
- Book IDs and identifiers, for example the ISBN and the Goodreads ID. In a library that has books, each book gets a new number, and "What comes over" says "Identifiers". The Details tab of a book says "imported from calibre" with its number in calibre.
- Ratings and reviews, all Kobo reading data, and Goodreads shelves and dates.
- MOBI, AZW3, and the other older formats get an EPUB 3 copy for reading.
- A calibre book with a comic file and a file with text, for example a CBZ and an EPUB, becomes two books, so that you can open both. Each one gets the details, the cover, and the shelves. The ISBN, the Goodreads ID, the rating, the review, and the reading data go to the book with text. The numbers in the sheet and in the notices count it as one book.

## What does not come over

- A format that Readwyn does not read is skipped, and the notice at the end names it.
- Readwyn keeps one file of each format for a book. MOBI, AZW, AZW3, PRC, and PDB count as one format, and ZIP and OEB count as one. The first file stays, and the notice names each other file: it stays in calibre only.
- Changes that you make in calibre after the import. Readwyn reads the calibre library again only when you import it again.

## Which library gets the books

The books go into a new library or into one of your libraries. To go to a new library later, click the name of the library at the top of the sidebar and choose it.

To bring in the books that you added to calibre since an earlier import, import the same calibre library again into the library of that import. Readwyn compares each calibre book with the books of the library: a book of the earlier import, a book with the same ISBN, or a book with the same title and authors counts as a book that the library has. Only the new books are ticked, so only they come in. The books that the library has are at the end of the list, under a heading such as "Already in Home library · 2". To import one of them again as a second copy, tick it.

If you import the same calibre library again into a new library, you get a second copy of each book, and Readwyn proposes a new name, for example "Calibre Library 2".

## While the import runs

{{<plate screen="import-progress" alt="The library during an import: the notice Importing 412 of 1,206 books with the current book and Stop import, and the status card with 34% and About 10 min left." caption="The notice and the status card show the progress." system="help" w={1280} h={800} />}}

- You can read and sync while the import runs. If the Readwyn server runs in the background, you can also close the window or quit, and the import keeps going. If it ends meanwhile, Readwyn shows the notice when you open it again.
- If the import runs in the app, Readwyn asks before it quits or closes its window: "Stop the import from calibre and quit?" Choose "Keep importing" to go on, or "Stop and Quit" to stop the import after the current book. The books that arrived stay in the library. If several imports run, "Stop and Quit" stops them all.
- "Stop import" stops after the current book. The books that arrived stay, and Readwyn says how many, for example "Import stopped. 412 of 1,206 are in Calibre Library."
- If the computer stops in the middle of an import into a new library, for example after a power loss, Readwyn removes the unfinished library at its next start. Then you can import again. An import into one of your libraries keeps the books that arrived.

## After the import

- Readwyn does not ask about each duplicate during an import. Clean up lists the books that look like the same book, and you can combine them there: see [Combine two copies of the same book](@/help/merge-two-copies-of-the-same-book.md).
- If an e-reader is connected, its card at the foot of the sidebar can show changes for the new library, for example "Connected · 278 changes to review". Nothing goes to the e-reader until you review the changes on the Sync screen: see [Sync your reading with your Kobo or Kindle](@/help/sync-your-reading-with-your-kobo-or-kindle.md).
