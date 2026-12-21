+++
title = "Replace small covers from Clean up · Readwyn Help"
description = "Find the books whose cover is less than 870 pixels high, and let Readwyn look for a taller cover on Open Library and Google Books."
weight = 40
[extra]
heading = "Replace small covers from Clean up"
area = "health"
+++

Clean up lists each book whose cover is less than 870 pixels high, the height of the cover on the page of a book. Readwyn can look for a taller cover for one book or for all of them.

1. In the sidebar, click "Clean up", then "Checks", then "Small cover". Each book says the height of its cover, for example "The cover is 500 pixels high".
2. For one book, click "Fetch a cover". If Open Library or Google Books has a taller cover, Edit details opens with it: save to keep it, or click "Cancel".
3. For all the books, click "Find better covers…" at the top of the check. Readwyn asks about one book at a time and shows, for example, "Finding better covers · 1 of 2 books"; "Stop" ends the run.
4. When the run ends, click "Review covers", untick each new cover that you do not want, and click "Replace 2 covers" (the button counts the ticked covers). [Find better covers for many books](@/help/find-better-covers-for-many-books.md) explains the run and the review.

{{<plate screen="health-small-cover-fetch" alt="Clean up with the check Small cover: two books with the height of their cover, the buttons Ignore for this book, Fetch a cover, and Edit details, and Find better covers… at the top." caption="Fetch a cover for one book, or find better covers for all of them." system="help" w={1280} h={800} />}}

## When no source has a taller cover

After "Fetch a cover", Readwyn says "No taller cover on Open Library or Google Books. This book leaves Small cover until its cover changes." If a run of "Find better covers…" finds no taller cover, Readwyn says, for example, "No better covers for these 2 books.", and there is nothing to review. The books that no source beats leave Small cover. The line under the check counts these books, for example "1 book has no taller cover." If the book gets another cover later, Readwyn checks it again.

If a source did not answer, for example because it was busy, the book stays in the list. Try again later.

## If a button is missing

On the libraries of another computer, "Fetch a cover" and "Find better covers…" need the level Admin. With the level Read, the check shows without these buttons.

"Find better covers…" is off while "Find better covers" or "Fetch missing details" runs, in this library or in another library. A run in another library shows no notice in this library: point to the button, and its tooltip names the run and its library, for example "“Kids” is finding better covers. One search runs at a time: wait until it ends."

## A cover that you chose

A cover that you chose yourself does not count as small, and "Find better covers…" never replaces it. To change it, use "Edit details" on the page of the book.
