+++
title = "How long will this book take to read?"
description = "The time left in a book and in a chapter comes from the words you haven't read and a reading speed measured as you turn pages."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reading-stats", "reading"]
topic = "formats"
order = 23
share = "mac-reader"
share_alt = "Middlemarch in the Readwyn reader, with 18 minutes left in the chapter in the footer"
reviewed = 2026-11-01
review_rounds = 5
+++

The reading well on the book screen shows how long the rest of the book will take you: “about 27 h” left, for example. Readwyn works this out from the words you haven't read yet and your own reading speed, which it measures in words per minute as you read in its reader. Inside the reader, the footer also shows the time left in the chapter, such as “18 min left in chapter”.

{{<plate screen="reader" alt="Middlemarch in the reader: two pages side by side, with page numbers at the bottom and 18 minutes left in the chapter at the right of the footer" caption="The footer counts down to the end of the chapter" />}}

Next to the time left, the reading well shows the time you've already read (“7 h 40 min”). A finished book shows no time left. A book with no word count shows your Kobo's own estimate instead, if it has one. The chapter countdown disappears on the last spread of a book. Your speed itself is on the “Reading speed” card in Stats, for example “284” for the range you pick.

## The arithmetic

A 100,000-word book that you're 40% of the way through has 60,000 words left. At 300 words a minute, that's 200 minutes, which the book screen rounds to “about 3 h”. Under an hour, it gives minutes instead.

For the chapter, Readwyn counts the words from your place to the end of the chapter, which is the next entry of the table of contents at any depth. In a book without a table of contents, a chapter ends where its chapter file ends. (Where the word count comes from is explained in [how to find an ebook's word count](/blog/count-words-in-ebook/).)

## Measuring your speed

Each time you turn to a new spread, Readwyn notes the words and the time since the last one. An interval of more than 5 minutes counts for nothing, since you were away from the book. Paging back adds no words.

An interval only counts towards your speed if you moved forward through some text, at between 50 and 1,000 words a minute. Anything faster is a skim, a jump through the contents or a find; anything slower is a pause on one page. The intervals that pass are the samples your speed is worked out from.

## Reading that doesn't count

“Read privately” (⌥⌘R) in the “…” menu stores no position, so it records no time and no samples. Comics count pages rather than words, at a speed of their own, and their samples stay out of your speed in words.

Reading this Mac's copy of a book while the Mac that holds the library is out of reach records no time either. All other time in the reader, comics included, adds to the book's time read. Readwyn saves it when you close the book and every 10 minutes while you read, so a crash loses 10 minutes at most. A sync from a Kobo to the Mac sets the time read to the device's value.

## A new library starts at 250 words per minute

With no samples yet, Readwyn starts from 250 words per minute and counts that start as 10 minutes of reading. The speed is then `(W + 250 × 10) / (T + 10)`, where `W` is the words and `T` the minutes of every sample in the library.

| Your reading | Speed that Readwyn uses |
|---|---|
| No samples | 250 words per minute |
| 10 minutes at 350 words per minute | 300 words per minute |
| 10 hours at 350 words per minute | 348 words per minute |

A short history nudges the estimate and a long one decides it, so one quick page at the start won't throw it off.
