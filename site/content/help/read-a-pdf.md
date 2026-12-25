+++
title = "Read a PDF · Readwyn Help"
description = "Read a PDF in the Readwyn reader: what the EPUB 3 copy of a PDF keeps and changes, and what to do if a PDF has Open in place of Read."
weight = 140
[extra]
heading = "Read a PDF"
area = "reading"
+++

Readwyn reads a PDF as a book. When you add a PDF, Readwyn makes an EPUB 3 copy of it, whose text flows to the size of the page.

1. Add the PDF to your library as you add any book.
2. [Open the page of the book](@/help/open-the-page-of-a-book.md). The line under the title names the file, for example "PDF, 1.6 MB · read as EPUB 3".
3. Click "Read". The text flows like the text of any book, at your text size, font, and page colour.
4. "Contents", "Find", "Text", and bookmarks work as in any book.

## What the EPUB 3 copy keeps and changes

- The copy removes the running headers, the running footers, and the page numbers of the PDF.
- It joins the words that a hyphen split at the end of a line.
- It keeps italic, bold, superscripts, subscripts, and the images.
- It makes "Contents" from the outline of the PDF. A PDF without an outline gets a list from its headings.
- The links of the PDF become links of the book.
- The notes at the bottom of a page go after the paragraph where that page ended.
- Text that the PDF sets in a fixed-width font stays in a fixed-width font. The font that you choose in "Text" does not change it.
- Images in the formats JPEG 2000 and JBIG2 are not in the copy.

The PDF file stays as it was. The pages of the reader are not the pages of the PDF: page 100 of the PDF is another page in the reader.

## A PDF with "Open" in place of "Read"

Readwyn cannot make a copy of a PDF without text, such as a scan, or of a PDF that needs a password and came in with the [import from calibre](@/help/import-your-calibre-library.md). Such a book has "Open" in place of "Read". "Open" opens the PDF in the default app of your computer.

## A PDF that is protected

A PDF that opens without a password but forbids printing or copying comes in and converts like any other PDF. "Add books" does not add a PDF that needs a password to open, or a PDF with the copy protection of a shop: its message names the file and the reason.

## A PDF in your file manager

A double-click on a PDF in your file manager opens your usual PDF app, not Readwyn. To read the PDF in Readwyn, add it to your library, or choose Readwyn under "Open With" in your file manager.
