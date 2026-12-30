+++
title = "Choose what a sync keeps on each side · Readwyn Help"
description = "Learn which side wins in a sync with a Kobo or Kindle, and keep your highlights, your place, and your finished books as you want them."
weight = 60
[extra]
heading = "Choose what a sync keeps on each side"
area = "e-readers"
+++

Read this before you sync if you read the same books in Readwyn and on your e-reader. In a sync, one side is the source and the other is the target. Where the two differ, the target takes the source's value.

1. Run "Device → Readwyn" first, then "Readwyn → Device". Then the newest place and highlights from the e-reader are in Readwyn before Readwyn sends anything back.
2. To set the rules for one e-reader, open the Sync screen and use the switches under "Options for this device". Until the first sync or send of the e-reader, these switches change the defaults of Settings › E-readers instead, for every e-reader without options of its own, and a line under the heading says so.
3. To change them for one sync only, use the switches at the top of the sheet "Review the sync": "Merge highlights, notes and words", and "Keep finished books" in the review of Device → Readwyn only.
4. In the review of Readwyn → Device, a row that moves the e-reader back says so and starts unticked. Tick it only if you want the e-reader to go back.

{{<plate screen="review-to" alt="The review of Readwyn → Device with a progress row that moves the Kobo back from 22% to 18%, unticked, and a word that merging keeps." caption="A row that moves the e-reader back says so and starts unticked." system="help" w={1280} h={880} />}}

## What the target takes

The target takes the source's highlights, notes, reading status, progress with its last-read date, rating, and shelves.

- If the source's progress is behind the target's, the target moves back. In Readwyn → Device, the review says so, for example "The Kobo is ahead. This moves it back to 18%. Run Device → Readwyn first to keep 22%.", and leaves the row unticked.
- Time read goes in one direction only. Device → Readwyn brings the time of the e-reader, and Readwyn adds it to the time that you read in Readwyn.
- A value that the source does not have changes nothing on the target.
- A book that was never opened on the e-reader has no reading values to give. As a target, it counts as unread at 0%, so it takes the values of the source.

## "Merge highlights, notes and words"

This switch is on unless you turn it off. The review and Settings › E-readers call it "Merge highlights, notes and words" too. Under the switch, the Sync screen and Settings › E-readers say "Off replaces them, so each book on the target ends up exactly like the source."

- On: highlights, notes, and My Words that only the target has stay. The sync deletes nothing. The review shows them as kept, for example "“perfunctory” stays on the device; merging deletes nothing."
- Off: each book on the target ends up exactly like the source. The review lists each deletion.
- A shelf that only the target has follows the same switch: merging keeps the book in it, replacing takes the book out of it.

## "Keep finished books"

"Device → Readwyn does not change the status, progress or time read of a book that is 100% read in Readwyn." Turn it on if you open finished books again on the e-reader and want them to stay finished in Readwyn. It does not keep or remove any book on the device.

## Status, rating, and shelves

- Status: "Reading" is reading on the e-reader, and "Read" is finished. "To read", "Next up", and "Did not finish" are unread on the e-reader. A book that is unread on the e-reader becomes "To read" in Readwyn.
- Rating: a part of a star in Readwyn rounds up to a whole star on the e-reader.
- Shelves: a shelf in Readwyn is a collection of the same name on a Kobo or on a classic Kindle. A shelf named "Wishlist" or "ReadingList" stays in Readwyn, because the Kobo keeps these names for its own lists.

## What a sync never changes

- A sync never adds books to the e-reader and never removes books from it.
- If you remove a book from the e-reader, its highlights stay in Readwyn.
