+++
title = "Add books by dragging them onto the window"
description = "Drag ebook files from Finder onto the Readwyn window: what the overlay tells you before the drop, which files it skips and where the new books show afterwards."
date = 2026-10-31
authors = ["Siddharth Venu"]
updated = 2026-12-02
draft = false

[extra]
tags = ["organizing", "getting-started"]
topic = "library"
order = 74
share = "mac-library"
share_alt = "The library in the grid view, with the Add books button at the top right"
reviewed = 2026-11-01
review_rounds = 5
+++

Any file that “Add books” accepts can also be dragged from Finder onto the Readwyn window. Before you let go, an overlay says how many books it will add and to which library, and marks the files it will skip. After the drop, the new books sit at the front of the library, each with a ring.

{{<plate screen="library" alt="The library in the grid view: the status tabs, the Filter and Sort controls, the Add books button, and two rows of covers" caption="The library, with “Add books” at the top right" />}}

## What Readwyn accepts

You can drop EPUB, MOBI (AZW3, combo files and PalmDOC included), PDF, OEB 1.x packages (a ZIP file with a package file), and the comic archives CBZ, CB7 and CBT. CBR archives aren't read.

Readwyn reads the metadata embedded in each file. A book in an older format also gets a converted EPUB 3 next to its original, so it opens in the Readwyn reader ([which formats convert, and how](/features/#formats)). A file with DRM doesn't convert, so it keeps only its original file.

## While you're dragging

The overlay names the count and the current library, for example “Drop to add 3 books to Fiction”, and lists the files. Each file that “Add books” would skip is marked “Skipped”, and past five files a line counts the rest (“and 7 more”).

Sometimes a drop can't do anything, and the overlay tells you so before you let go. If none of the files can be added, it says “Readwyn can't add these files” and lists the formats it takes. With no library open, it says “Open a library to add books”. If the edit details sheet has unsaved changes, it asks you to “Save or cancel your changes first”. In all three cases, dropping changes nothing.

## After the drop

The window switches to the library, and a message with a check says what came in: “Added 2 books to Home library. 1 file skipped.”

As long as that message shows, the library lists every book, newest first. The search and the filters clear, and the line “Sorted by date added, newest first” appears beside the Filter, Sort and view controls, which stay where they are. Each new book has an accent ring. The library scrolls to the first new book and pulses every book you dropped, even one that was already there. Change the tab, the sort, the search or a filter and the library goes back to normal.

A comic archive with no page images isn't added, and the message names it: “Skipped “no-pages.cbz”: it has no page images.”

Files are stored by their content hash and never changed after that, so if the details that came from a file are wrong, you fix them in the library, in the [edit details sheet](/blog/edit-ebook-metadata-on-mac/). On the book's Details tab, “In the library” shows the date it arrived, marked “added”.

## Into an empty library

An empty library shows the “Welcome to Readwyn” page, and you can drop files there as well, or click “Choose files…” under “Add books”. If you're coming from calibre, [import the library](/blog/import-calibre-library/) instead of dragging its files, so your IDs, covers, ratings and Kobo data come with it.
