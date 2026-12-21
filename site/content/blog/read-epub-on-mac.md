+++
title = "How to read EPUB books on a Mac with Readwyn"
description = "Open an EPUB in the Readwyn reader on a Mac: how pages turn, what the Text panel sets, how the contents and footnotes work, and where the book opens again."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "reading", "reader-settings", "getting-started"]
reviewed = 2026-11-01
review_rounds = 5
topic = "reading"
order = 39
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
+++

Any EPUB in your Readwyn library opens in the app’s own reader: click “Read” on the book’s screen. If the window is wide enough, you get two pages side by side. Next time the book opens where you stopped, and once you’ve started it the button says “Continue reading”.

## Which books open in the reader

The reader only shows EPUB, but that covers more books than it sounds. When a MOBI, AZW3, PDF or other older file comes into the library, Readwyn makes an EPUB 3 copy of it, and the reader opens that copy. The original stays as it was, next to it ([more on the conversion](/blog/open-mobi-file-on-mac/#converting-a-mobi-to-epub)).

A book with no EPUB at all has “Open” instead of “Read”. That hands the file to its default app, and the “…” menu names the app, for example “Open in Books”. Comics are the exception: they get “Read” too, and it opens them in a page reader of their own.

## The page

This isn’t a web view. Readwyn lays the book out itself: paragraphs, headings, lists, block quotes, images, rules and simple tables, with italic, bold, small caps, superscripts and subscripts. Most of the publisher’s CSS is ignored, but the simple rules for alignment, indents, margins and font style are kept.

{{<plate screen="reader" alt="A two-page spread of Middlemarch in the Readwyn reader, with two highlights and the popover of a note" caption="Two pages side by side, with the running head and the time left in the chapter" />}}

You get two pages once the window is at least 1000 px wide, and one page below that. In an English book, a word that doesn’t fit at the end of a line is broken between syllables with a hyphen.

At the top of each page is a running head: the book title on the left page, the chapter path (“Book II · Chapter XX”) on the right. A page where a chapter, or any other entry in the contents, begins has no running head. The page number sits at the bottom.

## Turning pages

You can turn a page with:

- the arrow keys, Space, Page Up or Page Down,
- the two round buttons beside the sheet,
- a swipe on the trackpad,
- a click on the left or right part of the page, if “Turn the page with a click on its left or right side” is on in Settings › Reading.

The turn itself can slide, cover, fade, curl, flip, or not animate at all. Curl rolls the sheet over from its right edge; flip swings it on the spine like a stiff card.

## The Text panel

Click “Text” in the top bar for the type settings:

- the font: Literata, Georgia, Palatino, Charter, Avenir or Helvetica,
- the size, in 1 pt steps (19 pt to start with),
- the line spacing: Tight, Normal or Loose,
- the margins: Narrow, Normal or Wide,
- the page turn,
- the page theme: App, Light or Dark ([how the dark page works](/blog/dark-mode-for-ebooks-on-mac/)).

They apply to every book on this Mac. Settings › Reading has the same type settings with a preview, along with the click-to-turn checkbox and “Always one page”, for when you don’t want a spread even in a wide window.

## Getting around a book

“Contents” docks the table of contents on the left, with a page number beside each entry. The entry you’re in reads “· you are here”. Type in “Find a chapter” to narrow the list to the entries whose title contains your text.

Footnotes open in place. Click the reference and the note appears in a popover just under it, with a “Go to the note” button.

Along the footer runs the progress track, with a tick for each top-level entry in the contents. Press or drag on it to jump. Below it you’ll see the page (“p. 196 of 880”), the percentage, and something like “18 min left in chapter”. The time left comes from your own reading speed ([how Readwyn measures it](/blog/how-long-to-read-a-book/)).

To search the open book, use “Find” in the top bar ([finding text in an ebook](/blog/find-text-in-ebook-on-mac/)).

## What gets saved

While you read, Readwyn saves your place, your progress (in whole percent), the date you last read and how long you’ve spent. A book with no status, or with “To read” or “Next up”, moves to “Reading” as soon as progress is recorded. If you’d rather none of this were saved, open the book in [private reading](/blog/read-a-book-privately/).
