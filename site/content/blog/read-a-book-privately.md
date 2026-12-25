+++
title = "Read a book privately without saving progress or stats"
description = "Private reading in Readwyn opens a book and records nothing: no progress, dates, time read, status change, or reading-service sync. Lookup, find and Copy still work."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["privacy", "reading", "reading-stats"]
reviewed = 2026-11-01
review_rounds = 5
topic = "reading"
order = 48
share = "mac-reader-private"
share_alt = "The reader in private reading, with the pill Private reading · nothing is saved"
+++

Private reading opens a book without Readwyn recording anything about it. Start it from the book screen: open the “…” menu and choose “Read privately”, or press ⌥⌘R.

## What isn’t saved

While you read privately, Readwyn doesn’t record:

- your place in the book or your progress,
- a start date or a last-read date,
- the time read, so your reading stats and your reading speed stay as they were,
- a change of status (a book on “To read” or “Next up” normally moves to “Reading” once the reader records progress, but here it stays where it was),
- a sync to a reading service such as Goodreads.

Close the book and Readwyn forgets where you got to. Open it next time with “Read” or “Continue reading” and it goes to your saved place, as if the private session never happened.

## How you can tell

A pill in the top bar, beside the chapter path, reads “Private reading · nothing is saved”, with an eye-off icon.

{{<plate screen="reader-private" alt="The reader in private reading: the pill Private reading · nothing is saved in the top bar, and a selection with the popover No highlights in private reading, Copy, and Find" caption="In private reading, the selection popover offers no highlight colours" />}}

The footer changes too. Where it normally shows the time left in the chapter, it says “Your saved place stays at p. 196”, with the page you’ll return to. Until Readwyn knows that page, it says “Your saved place stays where it was”. A book with no saved place yet says “Nothing is saved”, as in the capture.

## What still works

Everything that leaves no trace still works. [Lookup](/blog/look-up-words-in-ebooks-on-mac/) opens when you hold a word, and its speaker button reads the word aloud. Copy and ⌘C copy a selection, and ⌘F [searches the open book](/blog/find-text-in-ebook-on-mac/).

The menus lose whatever would save something:

- The selection popover shows “No highlights in private reading” instead of the colour dots and “Add note”.
- Right-clicking a word gives no highlight items and no My Words items.
- The lookup popover has no “Save to My Words”.

## On a Guest Mac

A Mac that you pair at the [Guest level](/blog/guest-access-to-ebook-library/) reads every book this way. Its book screen offers “Read privately” as the main button and has no status menu, no “Edit details”, and no “…” menu, so nothing it reads touches your progress or your time read.
