+++
title = "An accessible EPUB reader for the Mac that works with VoiceOver"
description = "What VoiceOver says in Readwyn: every control by role and name, the page by line and word, headings, tables, links, footnotes and formulas, and a whole chapter read from one key."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["accessibility", "listening", "reading"]
topic = "listening"
order = 2
share = "mac-reader-maths"
share_alt = "Two pages of a book in Readwyn with formulas set in the text: fractions, the quadratic formula, a sum, a 2 by 2 matrix, and an integral"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Readwyn is an EPUB reader for the Mac that VoiceOver can read from the library to the last line of a chapter. Every control gives VoiceOver its role, its name and its state, so the button that enters the 3D library is “Enter the library, button” and a book in the grid is “Middlemarch, by George Eliot, Reading, 34 %”. Inside a book, VoiceOver gets the structure of the page as well as its words: headings with their level, lists, tables, images with their descriptions, links, footnotes, and maths read out as words.

The checks in the reader used Readwyn's own sample books, “The Keeper's Almanac” and “The Night Crossing”, which Readwyn makes for its tests. The checks ran with VoiceOver on macOS 26 in a virtual Mac. A string in quotation marks is what VoiceOver said or showed, the words that Readwyn gives VoiceOver for a control, or a label on the screen.

## The library and the controls

Tab reaches every control at all times, so you don't need to switch on a system setting first. Changes that happen away from the focus are spoken too: a toast, the highlighted result of the library search after each letter or arrow key (“Dune, Frank Herbert, book, 2 of 3”), and the place in the book after a page turn (“Page 164 of 324, 58%”). In Settings › Accessibility, each size of Larger text is a radio button (“150 %, selected, radio button, 3 of 5”), and each other choice is a switch with its name and its state. An icon button takes its tooltip as its name, and decorations such as the “Aa” on the reader's Text button are hidden, so VoiceOver doesn't stop on them.

Accessibility Inspector, Apple's audit tool, reported “0 warnings, 0 duplicates” for the library, the book screen, Settings › Accessibility, and spreads of the reader with headings, links, an image, a list, a table and formulas.

## Inside a page

VoiceOver calls the page “Page web content”, and you go into it with VO-Shift-↓. From there it reads by line, word and character, the way it reads a web page. A selection made with Shift and an arrow key is spoken too: the selected words, then “selected”.

The structure of the book comes along with the text. In chapter 1 of “The Keeper's Almanac”, VO-Command-H went through “heading level 1 The Lamp Room”, “heading level 2 The Lens”, “heading level 3 Cleaning the Glass” and “heading level 2 The Night Watch”, then said “Last heading”, and the reader turned to the page of each heading as it got there. “find next image” said “A brass lens with rings of glass prisms around a lamp image”. An image that a book marks as decoration gets no stop at all, and one without a description is announced as “Image without a description”. Lists say their length (“list 3 items”), and a table says its size and the place of each cell: “table 3 columns, 4 rows”, then “In table Day row 1 of 4 column 1 of 3”.

The rotor (VO-U) has menus for the headings, the links and the tables that the chapter has, next to Window Spots. Pick “The Night Watch” under Headings and the reader turns to page 7, with the VoiceOver cursor on the heading.

If you use a braille display, it shows what VoiceOver reads. With the braille panel on (VoiceOver Utility › Visuals › Panels and Menus › Show Braille Panel), the first line of the sample book showed “hd lvl 1 The Lamp Room” and the next “The keeper climbed the iron”.

## Links and footnotes

Each link is a Tab stop, after the six controls of the top bar and before the page number in the footer. Return follows it. A footnote reference opens its note as a dialog with the focus on the note, and VoiceOver reads it at once: “The tide tables came from the harbour office twice a year. group”. Tab moves to “Go to the note”, and Escape puts you back on the reference. A link to a web page is read with its address, and Return opens it in your browser.

## A whole chapter from one key

VO-A reads on past the edge of the page, and the reader turns the pages to keep up. One VO-A from “The Lamp Room” read chapter 1 to its last word, “habit.”, in 7 min 14 s, while the reader turned to pages 3, 5, 7, 9 and 11. The words came in order, each once. While VoiceOver reads, the footer stays quiet so that it doesn't cut the reading off.

Reading stops at the end of the chapter; turn the page to go on into the next one. The place is kept as for any page turn: after a reading of chapter 1, “Continue reading” opened the book at page 11 again.

## Maths in words

A formula in MathML is read as words built from its structure, in its sentence: “Halfway between x and 1 lies the fraction x plus 1, over 2, end fraction, and a small angle has sine of x is approximately equal to x.” If the publisher gave the formula a description, VoiceOver reads that instead. In a display formula you can move inside it with the VoiceOver cursor: “the fraction a plus b, over 2, end fraction”, then “a plus b numerator”, then “2 denominator”.

{{<plate screen="reader-maths" alt="Two pages of a book in the reader with formulas set in the text: a fraction inside a line, the quadratic formula, a sum from i equals 1 to n, a 2 by 2 rotation matrix, and the integral of the bell curve" caption="A page with formulas. VoiceOver reads each one as words, and you can step into the numerator and the denominator of a display formula" />}}

## Listen, Voice Control and Full Keyboard Access

If you'd rather hear a book read by a natural voice than by VoiceOver, or play the recorded narration that some books have, that's [Listen](/features/#listen) ([how Listen reads an EPUB aloud](/blog/read-epub-aloud-on-mac/)). The two work together. With VoiceOver on, Listen played the narration of “The Night Crossing”, and VoiceOver announced the page when the narration turned to chapter 2. Voice Control and Full Keyboard Access use the same accessibility tree as VoiceOver, so Voice Control numbers every control and Full Keyboard Access reaches each one with Tab.

## Where it falls short

The page tells VoiceOver the language of each passage, but in the checks VoiceOver still read the French letter in the sample book with the English voice Samantha. It did the same with a French paragraph in Safari on that Mac, so the voice didn't follow the language in any app there.

## On Linux, with Orca

The [Linux version](/download/) gives Orca the same structure: the headings with their levels, the lists, the image descriptions, the links and the footnote dialog. Orca's Say All read chapter 1 of the sample book from start to end, 171 lines without a gap, and turned the pages as it went. Orca reaches this structure with Tab (the links), its flat review, Say All, and its other commands. The single keys for the next heading (H) and the next link (K) do nothing in Orca 46, because Orca runs its default script for Readwyn and that script has no keys for moving through a document's structure.
