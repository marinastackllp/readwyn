+++
title = "Keep more than one ebook library"
description = "Create, rename and switch between Readwyn libraries on a Mac: what each library keeps to itself, and what spans them all, like My Words and combined stats."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["organizing", "large-libraries"]
topic = "library"
order = 69
share = "mac-library"
share_alt = "The library window with the library switcher at the top of the sidebar"
reviewed = 2026-11-01
review_rounds = 5
+++

You can keep several libraries in Readwyn. “Create library…” in Settings › Libraries adds one, and the new library has its own data folder, with its own books and reading data. The switcher at the top of the sidebar moves you between them.

## Creating and naming a library

Every install starts with one library, “My library”, and no books. While it's empty it shows the “Welcome to Readwyn” page, with “Add books”, “Import from calibre” and “Use the libraries on another computer”.

A name needs at least one character that isn't a space. Names ignore case, so “Fiction” and “fiction” can't both exist: “Create” stays dimmed until the name is new. “Rename…” changes the name later and leaves the data folder where it is. Renaming a library to its own name in different case is fine.

You can also let a [calibre import make the library](/blog/import-calibre-into-new-or-first-library/). In the “Import from calibre” sheet, “Import into” offers “A new library”, named after the calibre folder.

## Switching

Click the switcher. It lists every library with its book count; an empty one says “No books yet”, or “No books” if its books were removed and compacted. Switching clears any selection you had.

{{<plate screen="library" alt="The library window. At the top of the sidebar, the library switcher shows Home library with 412 books" caption="The library switcher names the current library and its books" />}}

Switching to a library of 10, 100 or 1,000 books shows it in 26 to 58 ms (release build, measured in a virtual Mac). The 10,000-book library is slower, at 131 to 149 ms, and misses the 100 ms target, mostly because its store opens for the first time.

## Housekeeping in Settings › Libraries

Each row shows the library's book count, its size on disk, how much compaction would free (“140 MB to free” or “Nothing to free”) and when it was last compacted. If the data folder is on another disk, the row also names that disk. “Show in Finder” opens the data folder of any library on this Mac.

“Compact” deletes a library's removed books for good. It runs in the background with a percentage (“Compacting · 40%”) and a “Stop” button. A library runs one job at a time, so an import and a compaction can't overlap.

The “3D library” row sets how big each library's [3D library](/blog/3d-library/) is: “Automatic”, which grows with the number of books, or a larger room you choose yourself.

## What stays separate, and what doesn't

Books, files, covers, highlights, notes, shelves, statuses, ratings and reviews all belong to one library. A Kobo is recorded in each library that it syncs with. Its name in Settings › E-readers applies to every library, though, and “Forget…” removes it from all of them.

A few things sit above the libraries. My Words belongs to the app, so the Notebook lists your saved words under “All books”, for example “32 words · every library”. Once you have a second library, Stats gets a scope: the current library or “All libraries” ([how combined stats work](/blog/reading-stats-across-libraries/)). The OPDS catalogue for reader apps lists the libraries at its root. And because all your libraries live on the Readwyn server of your Mac, another Mac paired with it sees every one of them in its switcher.

Some settings belong to the Mac, not to any library: the theme, the reader settings, the dictionaries and the voices.

To back up several libraries, back up the data folder of each one, plus My Words and the `owner-id` file once. The paths are in [how to back up your ebook library](/blog/back-up-ebook-library/).
