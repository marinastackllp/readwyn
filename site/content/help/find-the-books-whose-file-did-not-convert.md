+++
title = "Find the books whose file did not convert · Readwyn Help"
description = "Find the books whose file did not convert to EPUB 3, the broken EPUB files, and the files with DRM, and learn what you can do about each."
weight = 80
[extra]
heading = "Find the books whose file did not convert"
area = "health"
+++

Readwyn reads a book in an older format, such as MOBI, AZW3, EPUB 2, or PDF, from an EPUB 3 copy that it makes when the book comes in. The checks under "Files" list the books whose file did not convert, converted in part, is a broken EPUB, or has DRM. "Broken EPUB" and "DRM" look only at EPUB files: a MOBI or an AZW3 with DRM shows under "Did not convert". These checks have no fix button: you replace the file.

1. In the sidebar, click "Clean up", then "Checks".
2. Under "Files", click "Did not convert", "Converted in part", "Broken EPUB", or "DRM".
3. Read the line under each book. "Did not convert" gives the reason, "Converted in part" names the part that the copy leaves out, "Broken EPUB" gives the first problem, for example "The EPUB does not open: …", and "DRM" says "The EPUB has an encrypted file that is not a font".
4. If the bad file is not an EPUB (for example a MOBI that did not convert) and your good copy is an EPUB, add it and choose "Add to that book" when Readwyn asks. The book then opens the new EPUB, but the old file and its finding stay.
5. If the bad file is an EPUB, or your good copy has the same format, add the good copy (choose "Add as a new book" if Readwyn asks). Then combine the two copies, click "Keep this book" on the good copy, and choose the good file if the sheet asks: see [Combine two copies of the same book](@/help/merge-two-copies-of-the-same-book.md).
6. If Readwyn does not ask in step 4 or 5, the copy came in as its own book. Give both books the same title and authors with "Edit details", then combine them from "Duplicates".
7. To take a finding out of the list, click "Ignore for this book".

## When Readwyn converts a book

- When the book comes in: with "Add books", a drop on the window, or the import from calibre.
- A book that came in before Readwyn could convert gets its EPUB 3 copy when its library opens.
- A version of Readwyn with a newer converter tries each file that did not convert or converted in part again. After such an update, a book can leave "Did not convert" or "Converted in part".

## What the conversion keeps

Your file stays unchanged, and the book keeps both files: on the tab "Details" of the book, "Original" is your file and "For reading" is the EPUB 3 copy. For every format except PDF, the copy has the same text, links, images, and table of contents as the original. A PDF becomes paragraphs, headings, and images, without the running headers, the running footers, and the page numbers. "Send to device" sends the EPUB 3 copy.

## What converts in part

A document of an EPUB 2 file that is very long (more than 32 MB, or more than 200,000 elements and texts) keeps its first part in the EPUB 3 copy. The rest of the text of that document is left out. A chapter of an EPUB 2 file that Readwyn cannot read, for example because the file is damaged, is left out as a whole. Clean up lists the book under "Converted in part", and the line under the book names the document. Your original file stays whole.

## What does not convert

- A file with DRM.
- A PDF without a text layer, for example a scan.
- A PDF that needs a password to open, or that has the copy protection of a shop. "Add books" does not add such a PDF, but the import from calibre keeps it.
- Comics do not convert: Readwyn reads the comic archive itself.

## A book without an EPUB

A book whose file did not convert keeps its original only. If that file is not an EPUB, the page of the book has "Open" in place of "Read", and "Open" opens the file in the default app of your computer. You cannot join such a book with other books or split it into books.

## While Readwyn reads the files

The counts of "Broken EPUB" and "DRM" come from a read of each EPUB of the library. While Clean up shows the line "Reading the files of the library: 1,204 left.", these counts can still change. On the libraries of another computer, this line does not show: the counts come from the reads of that computer.
