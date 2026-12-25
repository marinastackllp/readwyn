+++
title = "Which book files Readwyn can add · Readwyn Help"
description = "The ebook and comic formats that Readwyn adds, which ones get an EPUB 3 copy for reading, and how to see the file that a book reads."
weight = 40
[extra]
heading = "Which book files Readwyn can add"
area = "adding-books"
+++

Read this before you add books in an older format, or when a file did not come in. Readwyn keeps your file as it is and reads older formats from an EPUB 3 copy.

To see the files of a book:

1. [Open the page of the book](@/help/open-the-page-of-a-book.md).
2. Read the line under the title. It names the format and the size of your file, and "read as EPUB 3" if Readwyn made a copy for reading, for example "MOBI, 2.1 MB · read as EPUB 3".
3. Click the tab "Details". Under "Files", "Original" is your file and "For reading" is the EPUB 3 copy, for example "Converted from the MOBI".

A book that Readwyn did not convert has one row under "Files": "File".

## The formats

| Format | File names | What Readwyn does |
|---|---|---|
| EPUB 3 | `.epub` | Reads it as it is. |
| EPUB 2 | `.epub` | Makes an EPUB 3 copy for reading. |
| MOBI, AZW3, and older Kindle files (also PalmDOC and files with both MOBI and AZW3 inside) | `.mobi`, `.azw`, `.azw3`, `.prc`, `.pdb` | Makes an EPUB 3 copy for reading. An AZW3 file keeps the name "AZW3". |
| PDF | `.pdf` | Makes an EPUB 3 copy with the text of the pages as paragraphs, headings, and images. |
| OEB 1.x package (a ZIP file with a package file) | `.oeb`, `.zip` | Makes an EPUB 3 copy for reading. |
| Comics: CBZ, CB7, and CBT | `.cbz`, `.cb7`, `.cbt`, and a `.zip` of page images (a CBZ) | Reads the archive as it is ([Add comics and manga](@/help/add-comics-and-manga.md)). |

Readwyn does not add other files, for example CBR comics or word processor documents. "Add books" and a drop skip them.

## What the EPUB 3 copy changes

Nothing in your file. The original stays unchanged, and the book keeps both files. For every format except PDF, the copy has the same text, links, images, and table of contents as the original. "Send to device" sends the EPUB 3 copy.

## A file that does not convert

- A file with DRM does not convert.
- A PDF without a text layer, for example a scan, does not convert.
- "Add books" does not add a PDF that needs a password to open, or a PDF with the copy protection of a shop.
- A book whose file did not convert keeps only its original. Clean up lists it under "Did not convert" ([Find the books whose file did not convert](@/help/find-the-books-whose-file-did-not-convert.md)), and a later version of Readwyn tries the file again.

## Details from the file

Readwyn reads the title, the authors, and the other details from the file. If a file has no title, Readwyn makes one from the file name: "the-first-six-books-of-euclid-pg21076" becomes "The first six books of euclid". If the title of a PDF has code in it that a tool left there, Readwyn removes the code.

Readwyn never writes details into your file. A change in "Edit details" stays in the library.
