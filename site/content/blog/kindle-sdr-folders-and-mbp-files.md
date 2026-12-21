+++
title = "What are the .sdr folders and .mbp files on a Kindle, and can you delete them?"
description = "They hold a Kindle's place, highlights and notes for each book. Deleting one leaves the book intact, but a book copied over USB loses what that file held."
date = 2026-11-11
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "highlights", "safety"]
topic = "using-e-readers"
order = 7
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

They're the Kindle's own notes on each book: where you stopped, what you highlighted, and the notes and bookmarks you left. A Kindle on firmware 1 to 4 (the Kindle 1 and 2, the DX, the Kindle Keyboard and the Kindle 4) writes an `.mbp` file beside the book. Firmware 5 and later (the Touch, the Paperwhite, the Voyage, the Oasis, the basic Kindle from 2014, the Scribe and the Colorsoft) keeps a folder ending in `.sdr` instead. You can delete either one without harming the book, and the Kindle starts a fresh one when you next open it. What goes with it is your place and, for a book you copied over a cable, the highlights and notes that only that file held. Readwyn, the Mac and Linux ebook library app behind this blog, can copy those into a library first, from a Kindle that the computer mounts as a drive. Amazon's [help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says the Kindle Scribe and the Kindles released in 2024 need a separate application on a Mac, and that models released earlier (the Scribe aside) don't. Readwyn works with those earlier ones.

## The `.mbp` file of an older Kindle

On a classic Kindle the file sits in `documents` next to the book and shares its name: `Emma.mobi` gets `Emma.mbp`. The MobileRead wiki's page on [the .mbp extension](https://wiki.mobileread.com/wiki/Mbp) describes it as a side file of Mobipocket books, made when a book is first opened, that holds “bookmarks, annotations, last read position”.

Inside, it's a Palm database, the same container that a MOBI book uses. Your place is a count of bytes into the book's uncompressed text, and a date in the file's header records the last time you read. Each highlight carries a copy of the words you marked. A book that the Kindle has never opened has no `.mbp` file at all.

## The `.sdr` folder of a newer Kindle

From firmware 5 on, the Kindle makes a folder with the name of the book file, minus its extension, plus `.sdr`. The folder for `Emma.azw3` is `Emma.sdr`. Inside are two files, and their extensions follow the format of the book. jhowell, who wrote a parser for them, [listed the pairs on MobileRead](https://www.mobileread.com/forums/showthread.php?p=3878110) in 2019: one file for the things that change at every page turn, such as the last page read and reading timing, and one for “less frequently changed data such as personal annotations”.

| Book format | Your place and reading time | Highlights, notes, bookmarks |
|---|---|---|
| MOBI (`.mobi`, `.azw`) | `.mbs` | `.mbp1` |
| AZW3 (KF8) | `.azw3f` | `.azw3r` |
| KFX | `.yjf` | `.yjr` |

The `.mbp1` file is not a newer `.mbp`: the digit marks a different format. A PDF gets a pair too, `.pdt` and `.pds`. In these files a highlight is a pair of positions in the book, with no copy of the words. The folder can hold more. jhowell [wrote in 2023](https://www.mobileread.com/forums/showthread.php?p=4342040) that it can carry the pop-ups at the start and end of a book, page number data, X-Ray content, and even part of the book itself. The reader who asked had found folders larger than their books.

## What deleting one costs

The book itself doesn't depend on these files. Your place in it does, and so do the highlights, notes and bookmarks you see inside it. How much of that comes back depends on where the book came from.

A book from the Kindle Store, or a document sent through Send to Kindle and archived, has Amazon behind it, as long as Whispersync for Books is on (Settings, Device Options, Whispersync). Whispersync, Amazon's [user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) says, “synchronizes your last page read, notes, highlights, and bookmarks”. jhowell described the files on the Kindle as a cache, and [told a reader who replaced them](https://www.mobileread.com/forums/showthread.php?p=3963475) that “the master copy is still on Amazon's server.”

A book you copied over a cable has no such backup. The same guide says files transferred by USB “are not stored in the Cloud”, and it limits the syncing of notes and highlights to personal documents archived in Kindle format. Delete its `.mbp` file or `.sdr` folder and the Kindle forgets your place and shows the book clean. The words of your highlights survive in one other place: the Kindle adds each note and highlight to a file called My Clippings, which on the drive is `documents/My Clippings.txt`. Deleting a book's sidecar doesn't touch it. One MobileRead user deleted the two files in a `My Clippings.sdr` folder and saw no loss, and was told by shamanNS [in the same thread](https://www.mobileread.com/forums/showthread.php?p=4227716) that such files “will just be recreated” at the next bookmark, highlight or note.

Two cases are safe to clear. A `.sdr` folder whose book is gone is an orphan, and in a [2018 thread on stray folders](https://www.mobileread.com/forums/showthread.php?p=3712674) the advice was to remove only those, never one that still has a book beside it. Empty `.sdr` folders also turn up. A forum member testing a Paperwhite 2 and 3 [found they appeared](https://www.mobileread.com/forums/showthread.php?p=3741092) when the Kindle was connected by USB, or went to sleep, with a book open.

What not to do is rename. The folder belongs to the book by its name, so a book renamed in Finder no longer has a folder of the same name. jhowell [wrote](https://www.mobileread.com/forums/showthread.php?p=4342040) that the firmware is “somewhat tolerant” of changes in the documents folder, but that “renaming or moving those files has the potential to cause problems.” Moving the book and its folder together is another matter: in the thread where jhowell called the files a cache, a user who copied sideloaded AZW3 books with their `.sdr` folders to another Kindle [reported](https://www.mobileread.com/forums/showthread.php?p=3962743) that it “works fine”, with the highlights showing on the new Kindle.

## Getting the contents out first

[Where your Kindle highlights are](/blog/export-kindle-highlights/) covers My Clippings.txt. Readwyn reads the sidecars themselves. With the Kindle connected, “Device → Readwyn” on the Sync screen brings the reading progress, highlights and notes of each MOBI or AZW3 book that is also in the library, from the `.mbp` file of a classic Kindle or the `.sdr` files of a newer one ([more on that sync](/blog/kindle-highlights-in-ebook-library/)). Connecting the Kindle only reads it. When you then take a book off with “Remove from device”, in the row “On the device” of the book's Details tab, Readwyn deletes the book file and everything with its base name and one of the extensions `.mbp`, `.tan`, `.pdr`, `.ea`, `.apnx`, `.phl`, `.mbp1`, `.mbs` or `.han`, and the `.sdr` folder. The `.apnx` file is the one that gives a book [page numbers tied to a print edition](https://wiki.mobileread.com/wiki/APNX). The highlights stay in the library.
