+++
title = "Fill in the missing details of many books · Readwyn Help"
description = "Let Readwyn look up the missing descriptions, ISBNs, covers, genres, and page counts of many books at once, then choose which details to save."
weight = 30
[extra]
heading = "Fill in the missing details of many books"
area = "health"
+++

Clean up lists the books that have no description, no ISBN, or no other detail that you care about. Readwyn can look up all of them on Open Library and Google Books in one run, and you choose what to save.

1. In the sidebar, click "Clean up", then "Checks", then "Missing details".
2. Under "Fields that count", click a field to turn it on or off. The list shows only the books that miss a field that is on.
3. Click "Fetch missing details…". Readwyn asks about one book at a time and shows, for example, "Fetching missing details · 3 of 6 books"; "Stop" ends the run.
4. When the run ends, the notice says what it found, for example "Found 6 missing details for 4 of 6 books". Click "Review details".
5. Untick each value that you do not want. Each value names its source, for example "Open Library".
6. Click "Save 5 details" (the button counts the ticked details). "Cancel" saves nothing.

If Readwyn cannot save the details, a message says why: "The details were not saved." with the reason. If you quit Readwyn before the details are saved, Readwyn waits for them. If it cannot save them, Readwyn stays open with the message: save the details again, or quit again without them.

{{<plate screen="health-missing-review" alt="The sheet Review the missing details: books with their found description, ISBN, or cover, each with a checkbox and its source, one of them unticked, and the list Left as they are." caption="Untick what you do not want, then save." system="help" w={1280} h={800} />}}

## Only the books that you select

To fill in the details of some books only, select them in the library: Ctrl+click each book on Windows and Linux, ⌘-click on a Mac. In the bar at the foot of the library, click "…", then "Fetch missing details…". The run looks up only the selected books, and only the fields that count and that a book has no value in. The library shows the notice of the run, for example "Fetching missing details · 3 of 6 books", and then "Review details", as Clean up does.

If no selected book misses a field that counts, nothing starts, and Readwyn says "The selected books have every detail that Clean up counts."

## One book at a time

Each book of the list has "Fetch details" and "Edit details". Both open Edit details over Clean up, and "Fetch details" also starts a lookup for that book. After "Save" or "Cancel", Clean up shows the same check again, and a book that has its details leaves the list.

## What the run fills in

- Only the fields that count and that the book has no value in. A run never changes a title, an author, or a value that the book already has.
- The sources give a cover, a description, an ISBN, genres, and a page count. They give no publisher, no published date, and no language: fill these in with "Edit details".
- A cover counts only for a book without a cover. A found cover lower than 870 pixels has the line "Lower than 870 pixels: Clean up lists it under Small cover."
- If a field gets a value between the run and your save, the field keeps that value, and the message after the save says so.
- If the file of a found cover is gone when you save, the message says "1 cover could not be saved. Fetch it again."

At first, the fields that count are the fields that a run can fill: cover, description, ISBN, genre, and page count. If you also turn on "Publisher", "Published", or "Language", a book that misses only these stays in the list after a run: fill them in with "Edit details".

## Why it takes a while

"Open Library asks for one request a second, so this takes a while. Nothing changes until you review the details." A stopped run keeps what it found, and you can review it. If the network fails, the run ends at once with the message of the fault, and you can still review what it found.

## If you do not review at once

Each library keeps what its last run found until you save it or close its notice, also while you use another library or start a run there. If you start a second run in the same library before that, Readwyn asks "Replace the details that you did not review?" Click "Search again" to start the new run, or "Cancel" to keep what the last run found.

## Books that stay as they are

The review lists them under "Left as they are", with the reason: "No source knows this book.", "No source has the missing fields.", or the reason of a source that failed, for example "Google Books is busy. Try again in a few minutes."

If the run found nothing, the notice says so, for example "No source has the missing details of these 6 books.", and ends with "Nothing in the library changed."

## If "Fetch missing details…" is off

The button, and the item in the "…" menu of the selection bar, are off while "Find better covers" or "Fetch missing details" runs, in this library or in another library. Wait until that run ends, or switch to its library and click "Stop". A run in another library shows no notice in this library: point to the button, and its tooltip names the run and its library, for example "“Kids” is fetching missing details. One search runs at a time: wait until it ends." In the "…" menu of the selection bar, the item says the same under its name.

The button shows only while "Missing details" has books. On the libraries of another computer, the button and "Fields that count" need the level Admin: see [Check your library with Clean up](@/help/check-your-library-with-library-health.md).
