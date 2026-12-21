+++
title = "Add comics and manga · Readwyn Help"
description = "Add CBZ, CB7, and CBT comic archives to the same library as your ebooks, and see where the title, the authors, and the cover come from."
weight = 50
[extra]
heading = "Add comics and manga"
area = "adding-books"
+++

Readwyn keeps comics, manga, and graphic novels in the same libraries as your ebooks. You add them in the same way as other book files.

1. Click "Add books" at the top of the library, or press ⌘O on a Mac and Ctrl+O on Windows and Linux. You can also drag the files onto the Readwyn window.
2. Select your CBZ, CB7, or CBT files, and click "Add".
3. Open a comic from the library, and click "Read" to open it in the page reader: see [Read a comic or a manga](@/help/read-a-comic-or-manga.md).

## Which comic files Readwyn reads

- CBZ (a ZIP archive of page images), CB7 (a 7-Zip archive), and CBT (a TAR archive).
- A ZIP file of page images counts as a CBZ, also with the name `.zip`.
- Readwyn does not read CBR (a RAR archive).
- A page is a `.jpg`, `.jpeg`, `.png`, `.gif`, or `.webp` image in the archive. An archive without a page image does not come in: "Skipped “no-pages.cbz”: it has no page images."

## The title, the authors, and the cover

If the archive has a `ComicInfo.xml` file, Readwyn takes the details from it:

- The title. Without a title, the series and its number, for example "The Lantern Keeper #1". Without both, the file name.
- The authors: the writer and the penciller. Without both, the cover artist.
- The series, the description, the publisher, the date, the language, and the genres.
- A manga that the file marks as right to left reads from right to left.

The cover is the page that the file marks as the front cover, else the first page.

## What Readwyn does with a comic

- A comic does not get an EPUB 3 copy. The archive is its only file.
- The page of the comic shows its exact number of pages.
- The import from calibre takes CBZ, CB7, and CBT comics too, with the details from calibre.
