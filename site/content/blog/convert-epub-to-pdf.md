+++
title = "How to convert an EPUB to a PDF"
description = "Convert it with calibre, in the app or with ebook-convert, or with pandoc and a LaTeX engine. Pick the page size first: a reflowable EPUB has no pages, and calibre defaults to US Letter."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "pdf", "conversion", "calibre"]
topic = "format-guides"
order = 18
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

Two free tools convert one: calibre, through its conversion dialog or its `ebook-convert` command, and pandoc, which typesets the book with LaTeX. The one decision that matters is the page. Most EPUBs are [reflowable](/blog/fixed-layout-vs-reflowable/): they have no page size of their own, so the converter has to be told how big the paper is, how wide the margins are and which font to set the text in. If you don't tell it, calibre makes US Letter pages with margins of 72 points (one inch) on every side.

## With calibre

In the calibre window, select the book, click “Convert books” and set the output format to PDF. The conversion dialog then has a PDF Output section. The [calibre manual](https://manual.calibre-ebook.com/conversion.html) says the page size there starts at U.S. Letter and can be changed to another standard size or a custom one. It can also take the size from the output profile: turn on that option, choose a Kindle profile, and the pages are sized for the small Kindle screen.

The same converter runs from Terminal. On a Mac the command-line tools [sit inside the calibre bundle](https://manual.calibre-ebook.com/generated/en/cli-index.html), in `/Applications/calibre.app/Contents/MacOS/`:

```
/Applications/calibre.app/Contents/MacOS/ebook-convert book.epub book.pdf --paper-size a5 --pdf-page-numbers --pdf-serif-family "Georgia"
```

The [list of PDF output options](https://manual.calibre-ebook.com/generated/en/ebook-convert.html) is long. These are the ones worth knowing:

| Option | What it does |
|---|---|
| `--paper-size` | a0 to a6, b0 to b6, legal, or letter (the default) |
| `--custom-size` | width x height, for example `5x8`, in inches unless `--unit` says otherwise |
| `--pdf-page-margin-top` and the other three sides | margins in points; each defaults to 72 pt |
| `--pdf-page-numbers` | a number at the foot of each page |
| `--pdf-footer-template` | an HTML footer; `_PAGENUM_`, `_TITLE_`, `_AUTHOR_` and `_SECTION_` are filled in |
| `--pdf-serif-family` | the serif font; it must be installed on the system |
| `--pdf-add-toc` | a table of contents with page numbers, at the end of the PDF |

The printed contents page is for paper. On a screen you don't need it, because calibre builds the PDF outline (the clickable contents in a PDF reader's sidebar) by default.

## With pandoc

[Pandoc](https://pandoc.org/MANUAL.html) reads EPUB and writes PDF, but not on its own: by default it hands the text to a LaTeX engine, which has to be installed. Its [installation page](https://pandoc.org/installing.html) gives `brew install pandoc` for a Mac, and for LaTeX it suggests BasicTeX or TinyTeX rather than the full MacTeX, which takes four gigabytes. If LaTeX complains about missing fonts, the same page gives the fix: `tlmgr install collection-fontsrecommended`.

```
pandoc book.epub -o book.pdf --pdf-engine=xelatex -V mainfont="Georgia" -V papersize=a5 -V geometry:margin=2cm --toc
```

`mainfont` takes the name of any font on the system, but only with `xelatex` or `lualatex`, so use one of those two engines. They also matter for text outside the Latin alphabet: the manual says only `xelatex` fully supports a book that mixes left-to-right and right-to-left scripts. `--toc` adds a table of contents.

The result looks like a LaTeX book, not like the EPUB. Pandoc converts through its own model of a document, which keeps the structure of the text and, in the manual's words, not “formatting details such as margin size”. The EPUB's stylesheet is left behind. That suits a plain novel. If the look of the EPUB matters, use calibre, whose manual says it tries to make output “as close as possible to the input”.

## When it won't convert, and the other way round

[calibre's FAQ](https://manual.calibre-ebook.com/faq.html) says that DRM on purchased EPUB books “prevents calibre from opening them”, and a book that can't be opened can't be converted. [How to tell if an EPUB has DRM](/blog/tell-if-epub-has-drm/) shows how to check the file before you try.

The opposite direction is harder, because a PDF has to be taken apart line by line before it can reflow. [Turning a PDF into a reflowable EPUB](/blog/convert-pdf-to-epub-without-calibre/) covers that, and [EPUB or PDF](/blog/epub-or-pdf/) helps when a store offers you both.
