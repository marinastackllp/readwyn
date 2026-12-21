+++
title = "EPUB or PDF: which should you download when a store offers both?"
description = "Take the EPUB to read on an e-reader or a phone, because its text reflows to the screen. Take the PDF when the printed page matters: layout, print page numbers, or paper."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "pdf", "file-formats"]
topic = "format-guides"
order = 16
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

For reading, download the EPUB. Its text is re-set to fit whatever screen, font and size you choose, so it reads as well on a 6-inch e-reader as on a laptop. Download the PDF when the look of the printed page is part of the book: a textbook with dense diagrams, a layout you want to cite by page, or something you plan to print. If the store lets you have both for one price, take both, because you can't rebuild one from the other without losing something.

## What each specification promises

The current EPUB standard, [EPUB 3.3](https://www.w3.org/TR/epub-33/) (a W3C Recommendation, in its edition of 13 January 2026), says that EPUB publications "by default are intended to reflow to fit the available screen space." The book is marked-up text, and the reading app breaks it into pages for your screen. A publisher can choose a fixed layout instead (`rendition:layout` set to `pre-paginated`), but reflowable is the default value.

PDF starts from the opposite end. The Library of Congress, in its [format description of PDF 2.0](https://www.loc.gov/preservation/digital/formats/fdd/fdd000474.shtml), puts "preservation of document fidelity independent of the device, platform, and software" first in its list of the requirements that the format fulfils. A PDF page looks the same everywhere because every line, picture and page number has a fixed place. PDF 2.0 is the ISO standard ISO 32000-2, first published in 2017 and revised in 2020.

## Where the EPUB wins

On a small screen, a fixed page can only shrink. Kobo's own help page on [PDFs on a Kobo eReader](https://help.kobo.com/hc/en-us/articles/360017513414-Turn-pages-magnify-and-rotate-PDFs-using-your-Kobo-eReader) lists what you can't do with one: select text, add highlights, look up words in the dictionary, or change the text size or style. You zoom and pan instead. The same Kobo reads both formats (its [list of supported formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) names EPUB, EPUB3 and PDF), so the choice is about how the book behaves, not whether it opens.

The EPUB also keeps your own settings. In the reflowable default, the font and the size are yours to pick, which is why novels, essays and most nonfiction read better in EPUB. A fixed page keeps the publisher's type instead: [fixed layout books ignore your font settings](/blog/fixed-layout-vs-reflowable/), and a PDF is fixed layout throughout.

## Where the PDF earns its place

The printed page is the PDF's strength. Use it when:

- the book is built on its layout: maths set across the page, wide tables, code listings, diagrams with labels placed around them;
- you need to cite a page number that matches the print edition;
- you want to print a chapter, or read on a large tablet or a monitor where a whole page fits.

Page numbers are not lost in EPUB, but they depend on the publisher. EPUB 3.3 has a page list, which "provides navigation to static page boundaries in the content", so a publisher can mark where the pages of the print edition broke. If the publisher left it out, the EPUB has no print page numbers to show. [How ebook page numbers and locations work](/blog/ebook-page-numbers-and-locations/) explains what your reader shows when the list is missing, and [citing an ebook without page numbers](/blog/cite-ebook-without-page-numbers/) covers the citation side.

## Why you can't just convert later

[Turning an EPUB into a PDF](/blog/convert-epub-to-pdf/) means setting its text once at one page size. Going the other way is guesswork. A PDF draws lines of text at positions on the page. A tagged PDF adds a structure tree that tools can use to reflow it ([Library of Congress](https://www.loc.gov/preservation/digital/formats/fdd/fdd000474.shtml)), but without tags a converter has only the positions, so it has to work out where each paragraph ends, which line is a running header, and which hyphen splits a word. A scanned PDF with no text layer has no text to recover at all without OCR.

Readwyn does this conversion when you add a PDF: it keeps the PDF and makes a reflowable EPUB 3 copy to read at any font size, with the running headers and page numbers removed. Tested on 50 Project Gutenberg PDFs against the Gutenberg EPUB 3 edition of each book, the converted text had a word error rate of 9.15% across the 50 books: about 9 words wrong, missing, or extra for every 100 words ([every measure](/blog/convert-pdf-to-epub-without-calibre/)). It is still not a file a publisher made by hand. A scanned or encrypted PDF doesn't convert.

## When the store gives you both

Some publishers sell one licence for every format. Manning's [FAQ](https://www.manning.com/faq) says, "Your purchase includes all electronic formats available", and its ebooks are DRM-free. Its PDF carries a licence stamp in the footer, with no print or copy restrictions. Where that's the deal, download the EPUB for reading and keep the PDF for reference and printing.

When you have to pick one, check the DRM as well as the format. The Library of Congress notes that [commercially published EPUBs can be expected to carry DRM](https://www.loc.gov/preservation/digital/formats/fdd/fdd000308.shtml), and DRM limits where you can read the book: a locked file opens only in the apps that its seller allows. [How to tell if an EPUB has DRM](/blog/tell-if-epub-has-drm/) shows how to check a file you already have.
