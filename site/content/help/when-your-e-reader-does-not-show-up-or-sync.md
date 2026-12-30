+++
title = "When your e-reader does not show up or sync · Readwyn Help"
description = "What to do when Readwyn does not find your Kobo or Kindle, when a direction of the sync stays off, or when the review leaves books out."
weight = 120
[extra]
heading = "When your e-reader does not show up or sync"
area = "e-readers"
+++

Use this page when the Sync screen says "No device connected" while your e-reader is plugged in, or when a sync does not do what you expect.

1. On a Kobo, tap "Connect" on its screen after you plug it in. Check that the e-reader shows up as a drive on your computer, unless it connects over MTP (see below).
2. Find your e-reader and its firmware in [the list of e-readers](@/e-readers.md).
3. If the e-reader shows up but a sync does not do what you expect, open the Sync screen and read the list "Not available on this Kobo" (or "on this Kindle", or "on this Tolino"). It gives each part that Readwyn leaves out for this device, with the reason.

## The Sync screen says "No device connected"

- The newest Kindles and the Tolinos with Android 8.1 connect over MTP and never show up as a drive. Readwyn finds them over USB. If another program uses the e-reader, the Sync screen says so and tells you how to free it.
- On Linux, Readwyn finds a drive that your desktop mounts in `/media/<your user name>` or `/run/media/<your user name>`.
- On Windows, Readwyn finds a drive that Windows shows with a drive letter.

## The Sync screen says "Give Readwyn access to KOBOeReader"

In the Mac App Store build, the first time an e-reader shows up as a drive, Readwyn needs your permission to read it. The Sync screen shows "Give Readwyn access to KOBOeReader" (with the name of your e-reader), and the device card says "Connected · needs access". Click "Select KOBOeReader…" (or "Give access…" on the device card), then click "Allow" in the Finder window that opens at the device. Readwyn remembers each e-reader.

## An older Tolino syncs only highlights and notes

An older Tolino (firmware 1 to 16) keeps your reading inside the device, where a computer cannot reach it. Readwyn sends and removes books, and brings in the highlights and notes that the Tolino copies into its file notes.txt. Progress, reading status, ratings, colours, and collections stay on the Tolino.

- A highlight whose text is in the book more than once, or not in the book on your computer, comes in without a place. The review of the sync says so.
- The review counts each entry of notes.txt that Readwyn cannot read, for example an entry that a program on your computer changed. Such an entry stays out.
- The review counts the highlights of a book that Readwyn does not find on the Tolino, for example a book that you removed, or a book from the tolino shop. They stay out.
- A change of a highlight on the Tolino, for example a new note, does not change the highlight that Readwyn has already brought in. Change it in Readwyn.
- A highlight that you delete on the Tolino stays in notes.txt, so it stays in Readwyn too. Delete it in Readwyn.
- A book of a shelf goes into a folder of the shelf, and the Tolino makes a collection of the folder. This needs firmware 1.8.2 or later. A Tolino that does not tell its firmware gets every book in the folder Books.

## "Nothing goes from the library to this Kobo"

Readwyn writes only to a Kobo with firmware 3.19 to 6.0, after a check of its database. The list below the cards gives the reason:

- "The firmware of this Kobo is older than 3.19 …": update the Kobo.
- "Readwyn does not know the database of this Kobo …": the firmware is newer than the firmware that Readwyn knows. Device → Readwyn still works.

## "Apply" is off in Readwyn → Device after you sent books

The card and the review show a yellow notice, for example "Eject to add 1 book". A Kobo adds the books that you sent only after the eject, and until then Readwyn writes nothing to its database. Click "Eject device" in the notice of the card, wait until the Kobo has added the books, and connect it again. See [Eject your Kobo or Kindle](@/help/eject-your-kobo-or-kindle.md).

## The review leaves books out

- "Not in this library.": the book is on the e-reader but not in the open library. See [Bring the books on your e-reader into Readwyn](@/help/bring-the-books-on-your-e-reader-into-readwyn.md).
- "Not on the device. Send it from its book page first.": Readwyn recorded the book on the e-reader, but it is not there now.
- "Has no place in the copy on the device": the highlight has no place in the copy of the book on the e-reader, for example because that copy is another edition, or because the highlight is in another copy of the book on the e-reader.

## "Another device is connected now. Open the sync again."

Another e-reader took the place of the one that you reviewed. Open the Sync screen again and review the changes of the e-reader that is connected now.
