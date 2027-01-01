+++
title = "Find better covers for many books · Readwyn Help"
description = "Let Readwyn look for a larger cover for each selected book, then choose which new covers to keep. No cover changes before you review them."
weight = 110
[extra]
heading = "Find better covers for many books"
area = "finding"
+++

If some covers are small or blurry, Readwyn can look for a taller cover for each selected book. You then choose which new covers to keep.

1. Select the books (see [Select many books and change them at once](@/help/select-many-books-and-change-them-at-once.md)), and click "Find better covers…" in the selection bar.
2. Keep using the library while it runs. The notice "Finding better covers · 3 of 6 books" shows the progress, and "Stop" ends the run.
3. When the run ends, the notice says what it found, for example "Found 4 better covers for 6 books". Click "Review covers".
4. In "Review the new covers", each row shows the current cover, the found cover, and their sizes. Untick each new cover that you do not want.
5. Click "Replace 3 covers" (it names the number of ticked covers). If the file of a found cover is gone, the message after that says "1 cover could not be saved. Fetch it again."

If Readwyn cannot save the covers, a message says why: "The covers were not replaced." with the reason. If you quit Readwyn before the covers are saved, Readwyn waits for them. If it cannot save them, Readwyn stays open with the message: replace the covers again, or quit again without them.

"Find better covers…" is off while "Find better covers" or "Fetch missing details" runs, in this library or in another library. Wait until that run ends, or switch to its library and click "Stop". A run in another library shows no notice in this library: point to the button, and its tooltip names the run and its library, for example "“Kids” is finding better covers. One search runs at a time: wait until it ends."

## Why it takes a while

Open Library asks for one request a second, so Readwyn asks about one book at a time. No cover changes until you review the covers. A stopped run keeps what it found, and you can still review it.

Each library keeps the covers that its last run found until you save them or close the notice, also while you use another library or start a run there. If you start a second run in the same library before that, Readwyn asks "Replace the covers that you did not review?" Click "Search again" to start the new run, or "Cancel" to keep the found covers.

## Books that keep their cover

The review lists them under "Left as they are", with the reason:

- "You chose this cover. Change it in Edit details." Readwyn never replaces a cover that you chose.
- "No source has a taller cover."
- "No source knows this book."
- The reason of a source that failed, for example "Google Books is busy. Try again in a few minutes."

If the run finds no taller cover at all, a message says so, for example "No better covers for these 6 books." If the sources did not answer for some of the books, the message counts them: "The sources did not answer for 3 books."

## Small covers in Clean up

The check "Small cover" of Clean up has the same button for every book that it lists: see [Replace small covers from Clean up](@/help/replace-small-covers-from-library-health.md). When a run ends, a small cover that no source has a taller cover for leaves that check. To change the cover of one book, see [Change the cover of a book](@/help/change-the-cover-of-a-book.md).
