+++
title = "All your highlights in one notebook"
description = "Readwyn’s Notebook gathers the highlights and notes of every book in your library by chapter, with colour filters, search and export to Markdown or plain text."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["highlights", "kobo"]
reviewed = 2026-11-01
review_rounds = 5
topic = "reading"
order = 41
share = "mac-notebook"
share_alt = "The Notebook, with the highlights of Middlemarch by chapter"
+++

Click “Notebook” in the sidebar and every highlight and note in the library is there, book by book. The books with highlights are listed on the left. Click one, and its highlights fill the right side in reading order, grouped by chapter. [Highlights you made in the reader](/blog/highlight-and-take-notes-in-epub-on-mac/) and highlights that came in from [a Kobo sync](/blog/export-kobo-highlights-on-mac/) sit in the same list.

## Finding your way around

The Notebook’s toolbar switches between two views, “Highlights” and “My Words”, each with a count. The number beside “Highlights” covers the whole library, and a highlight with a note counts once.

{{<plate screen="notebook" alt="The Notebook: the books with highlights at the left, and the highlights of Middlemarch at the right, by chapter, with colour chips and a note" caption="The highlights of one book, by chapter, each with its page" w={1280} h={1000} />}}

Each book on the left shows its cover and counts such as “14 highlights · 3 notes”. Above its highlights on the right you get the title, the authors, the same counts and three buttons: “Copy all” copies every highlight in the book, “Export” saves them to a file, and “Open book” opens the reader at your saved place.

Below the title is a row of colour chips, “All 14”, “Yellow 6” and so on. Click a chip to see only that colour.

Every highlight has a dot in its colour, its text marked in that colour, its note underneath and its page on the right. That’s the printed page if the book has a page list. If it doesn’t, you get an estimate written as “~p. 196”, and a book with no page count at all shows a percentage instead.

The Highlights tab on each book screen shows the same list for one book, with the same colour chips, “Copy all”, and an “Open in Notebook” button.

## One highlight at a time

Hover over a highlight to get its buttons:

- “Copy” copies it together with its page,
- “Add note”, or “Edit note” if it already has one,
- “Show context” shows the paragraphs around it,
- “Show in book” opens the reader at the highlight, and your saved place doesn’t move until you turn a page,
- Delete.

Delete one by mistake and the “Highlight deleted.” message has an “Undo” that brings it back.

Notes are edited in place, either from “Add note” or by clicking an existing note. Return saves, Shift+Return starts a new line, and “Cancel” leaves the note as it was. Saving an empty note removes it.

## A highlight in its context

“Show context” swaps the highlight and its note for a single “In context” card: the paragraph before, the highlight’s own paragraph with the passage marked, your note right under it, and the paragraph after. Any footnotes in the passage follow below a hairline. “Hide context” puts the highlight back.

The context is stored with the highlight, so a Kobo highlight keeps it after the Kobo is unplugged.

## Searching highlights and notes

Type in “Search highlights and notes” to find every highlight or note in the library that contains your text. Case doesn’t matter, and it matches inside words, so “heart” also finds “Sweetheart”. The left side narrows to the books with matches (“2 matches”), and each of those shows only its matching highlights.

## Exporting

“Export” saves a book’s highlights and notes as a Markdown or plain-text file through the usual macOS save panel. The file starts with the title and authors, then gives each chapter title and, under it, each highlight with its page and note.

## Highlights from another edition

Sometimes a Kobo highlight can’t be found in the copy of the book on your Mac. Those highlights come last, under “Not found in this copy”, with a count and a note such as “These highlights came from a Kobo. The copy on this Mac is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device.” They have no “Show context” or “Show in book”.
