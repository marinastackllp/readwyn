+++
title = "How to put an EPUB on a Kindle from a Mac with a USB cable"
description = "No Kindle opens an EPUB copied over USB. Convert it to AZW3 (MOBI for the oldest models), copy it to documents, and check whether your Kindle needs an app on a Mac."
date = 2026-11-11
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "epub", "mobi-azw3", "conversion"]
topic = "kindle"
order = 1
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

Convert the EPUB first, because no Kindle opens an EPUB that arrives over a cable. Make an AZW3 for any Kindle from the Kindle Keyboard of 2010 onwards (the Keyboard, the Kindle 4 and the Kindle Touch only after a software update), or a MOBI for the first Kindle, the Kindle 2 and the Kindle DX. Then copy the file into the `documents` folder of the Kindle and eject it.

On a Mac, how the copy happens depends on the model. [Amazon's help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says that the Kindle Scribe and the Kindles released in 2024 need a separate application there, such as Amazon's Send to Kindle app, and that the other models released before 2024 don't. Those show up in Finder as a disk. Readwyn's “Send to device” does the conversion and the copy in one step, for both kinds.

## What a Kindle opens from its documents folder

Amazon's [user guide for the 10th-generation Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_all_new_paperwhite_v2/v1/en-US/html/kug.html) gives the list of files that the Kindle itself reads, in its section on downloads from the Kindle's web browser: Kindle content (.AZW, .AZW1, .AZW3 and .KFX), “unprotected Mobipocket books” (.MOBI and .PRC), and text files. Elsewhere it adds that the Kindle reads PDF and TXT “natively”. Unprotected means free of DRM, and PRC is MOBI under [the extension that Palm devices needed](https://wiki.mobileread.com/wiki/MOBI). EPUB isn't on the list.

The age of the Kindle decides between AZW3 and MOBI. An AZW3 file holds Kindle Format 8 (KF8), and the [MobileRead wiki](https://wiki.mobileread.com/wiki/KF8) says that every Kindle from the Kindle 3 on can read it, the Kindle 3 only after an update, and the fourth generation only with firmware 4.1.0 or later.

| Kindle | MOBI | AZW3 | EPUB |
|---|---|---|---|
| Kindle (2007), Kindle 2, Kindle DX | Yes | No | No |
| Kindle Keyboard (Kindle 3) | Yes | After software update [3.4](https://blog.the-ebook-reader.com/2012/09/11/software-update-for-kindle-keyboard-v3-4-adds-new-features/) | No |
| Kindle 4 | Yes | With firmware 4.1.0 or later | No |
| Kindle Touch | Yes | After software update [5.1.0](https://blog.the-ebook-reader.com/2012/04/11/major-software-update-for-kindle-touch-available-for-download/) | No |
| Every later e-ink Kindle | Yes | Yes | No |

[Which Kindle do I have?](/blog/which-kindle-do-i-have/) tells the models apart. [What AZW, AZW3 and KFX files are](/blog/azw-azw3-and-kfx-files/) explains the other names on Amazon's list.

## Why the EPUB you copied doesn't open

Finder copies an EPUB to a Kindle that mounts without a word of warning. To the Mac, such a Kindle is just a drive, and a drive doesn't judge what goes on it. Standard Ebooks puts it plainly in [its Kindle FAQ](https://standardebooks.org/help/how-to-use-our-ebooks): Kindles “still do not natively support epub files”, and it's “still not possible to use a USB cable to transfer an epub file” to one. EPUB is on Amazon's lists only for files that you send to the Kindle wirelessly, to “read them in Kindle format”, in the guide's words: Send to Kindle converts them on the way.

If a book you copied over the cable doesn't appear, the format is the first thing to check, and [why a sideloaded book doesn't show up](/blog/sideloaded-book-not-showing-on-kindle/) goes through the others.

## The Mac side of the cable

A Kindle released before 2024 that isn't a Scribe connects as USB mass storage. It mounts in Finder as a disk named Kindle, with a folder called `documents` in it, as the Paperwhite guide describes. If it doesn't appear, the Mac may have refused it as a new accessory, or Finder may be hiding external disks: [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/) goes through each cause.

The Kindle Scribe and the 2024 models don't mount. The Scribe moved from USB mass storage to the Media Transfer Protocol (MTP) with [software update 5.16.3](https://blog.the-ebook-reader.com/2023/09/01/kindle-scribe-now-supports-mtp-instead-of-usb-mass-storage-after-update/) in 2023, and the 2024 Kindle, Paperwhite and Colorsoft use MTP too. “Windows computers work with MTP natively, but Mac computers don't,” [The eBook Reader explained](https://blog.the-ebook-reader.com/2024/11/01/how-to-connect-kindles-to-macs-to-transfer-connect-via-usb/) in November 2024, so these Kindles need a program that speaks MTP:

- **Send to Kindle for Mac**, Amazon's app. Open Tools > USB File Manager (or “Open USB File Manager” once you've signed in) and drag the converted book into its “Documents” folder. Amazon lists Intel Macs and Macs with an M1 to M3 chip, with macOS 12 or later. There's nothing to eject: select “Disconnect” on the Kindle's screen, or pull the cable. Renaming, deleting, the limit of 2,000 files in one transfer and what to do if the window can't find the Kindle are in [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/).
- **Another MTP app.** Amazon's page now only says that third-party options exist and that it can't vouch for them. In September 2024 it [named three](https://blog.the-ebook-reader.com/2024/09/16/kindle-scribe-requires-3rd-party-software-to-transfer-files-on-macs/): Android File Transfer, OpenMTP and Macdroid. The eBook Reader noted then that Android File Transfer had been discontinued, which leaves OpenMTP and Macdroid.
- **calibre.** Its [FAQ](https://manual.calibre-ebook.com/faq.html) sends the owner of a 2024 or newer Kindle on macOS to a note in its section on USB cables: on macOS only one program at a time can connect to such a device, so make sure that no other program, such as Android File Transfer, has it open.

Whichever app you use, quit the others first: Amazon's page gives the same advice for its own app.

That page names only the Scribe and “2024-released Kindle devices”. Later models need an MTP app too: [Readwyn's list of e-readers](/e-readers/) puts every Colorsoft (with the [Colorsoft 16 GB and Colorsoft Kids of July 2025](https://www.aboutamazon.com/news/devices/kindle-colorsoft-expansion-first-color-kindle-for-kids)) and every Kindle and Paperwhite from 2024 on with the MTP Kindles.

## AZW3 or MOBI

Choose AZW3 unless your Kindle is one of the three oldest, or a Keyboard, Kindle 4 or Touch that never had the update in the table. KF8 takes HTML5 and CSS3, and with them [embedded fonts, floats, nested tables, merged cells and SVG](https://wiki.mobileread.com/wiki/KF8). MOBI 6, the format inside an older .mobi file, uses what the [MobileRead wiki](https://wiki.mobileread.com/wiki/MOBI) calls an extended HTML 3.2 with no CSS: nested tables aren't supported, and a phrase can't be set in a monospace font. The end of MOBI that some guides report was in Send to Kindle, whose [list of file types](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) has no MOBI; over the cable nothing changed, and the Paperwhite guide still lists .MOBI.

calibre converts in its window with the [Convert books](https://manual.calibre-ebook.com/gui.html) button, and its manual adds that it won't convert a book with DRM. With a Kindle that mounts, its Send to device button then copies the books. Its command-line converter guesses the output format [from the extension of the output file](https://manual.calibre-ebook.com/generated/en/ebook-convert.html). So `ebook-convert book.epub book.azw3` makes an AZW3, and `ebook-convert book.epub book.mobi` makes a MOBI. That .mobi is MOBI 6 by default, which the manual calls “compatible with all devices”; `--mobi-file-type new` puts KF8 in it instead, and `both` puts KF8 beside the MOBI 6, so the extension alone doesn't tell you what a .mobi holds ([more on such files](/blog/open-mobi-file-on-mac/)).

For a public-domain book you can often skip the conversion. Project Gutenberg's book pages, such as the one for [Pride and Prejudice](https://www.gutenberg.org/ebooks/1342), have two Kindle downloads, labelled “Kindles (kf8)” and “Older Kindles”. Its [reading help](https://www.gutenberg.org/help/reading_options.html), under “USB transfer (older Kindles)”, says to take one of them, not the EPUB, and to copy it into the `documents` folder. Standard Ebooks offers an AZW3 for each book, and for a Kindle DX it tells you to convert its EPUB to MOBI.

## Where the file goes

Into `documents`. Amazon's guide calls it the folder where you can add Kindle-compatible files, and a book left beside the folder isn't in it. Then eject the Kindle (for one that mounts, the Eject button beside it in a Finder window, [among other ways](/blog/eject-kindle-or-kobo-from-mac/)). The book shows up once the Kindle has indexed it, which, calibre's FAQ warns, “can take some time”.

A sideloaded book may come up with a plain cover. Standard Ebooks warns that the Kindle “will use a default cover” unless you also copy the thumbnail file that it supplies. That file goes into the `thumbnails` folder inside `system`, after the book itself; if you don't see `system`, its instructions say that you may have to tell the Mac to show hidden files.

calibre's FAQ puts the plain cover down to a bug of Amazon's: for a book that isn't marked as a personal document, the Kindle tries to fetch a cover from Amazon's servers and won't fall back to the one in the file. When calibre sends a MOBI over USB, it works around this by putting a cover thumbnail on the Kindle itself. For the Colorsoft and newer models, the same FAQ says, the covers of such books don't show in the book list, and the only fix it knows is to mark each book as a personal document. That has a price: the book then shows under “Personal documents”, not “Books”, and Whispersync stops working for it. In calibre the switch is “Enable sharing of book content” under Preferences → Conversion → Output options → MOBI output.

## Send to device in Readwyn

Readwyn converts the book and writes it to the Kindle in one step. It reaches a Kindle that the Mac mounts as a disk, and it speaks MTP to the ones that don't mount: a Scribe with software 5.16.3 or later, and the Kindles of 2024 and later. If another program has an MTP Kindle open, Readwyn says so and asks you to quit that program.

1. Connect the Kindle to the Mac with its USB cable. A card for the Kindle appears in Readwyn's sidebar, and with the default setting Readwyn opens the Sync screen of the Kindle. Connecting only reads the Kindle. In the Mac App Store build, the first time a Kindle that mounts connects, the Sync screen asks once: “Give Readwyn access to Kindle”. Click “Select Kindle…”, then “Allow” in the Finder dialog, which opens at the Kindle.
2. Open the book from your library. If the EPUB isn't there yet, [drag the file from Finder onto the Readwyn window](/blog/add-books-by-dragging/) first.
3. On the book screen, click “…” (“More actions”) and then “Send to device”. In the library grid, point at the cover of a book that isn't on the Kindle yet: “Send to Kindle” appears over its foot and does the same in one click.

When the copy is done, a message says “Copied to the device. Eject the device so it adds the book.”, with an “Eject device” button beside it (Return presses it). The Kindle's card in the sidebar has an eject button too. If Readwyn is still writing when you eject, an alert says “Readwyn is still writing to the Kindle”, and its “Stop and eject” waits for the write to end before it ejects.

The book becomes one file: `documents/<title> - <first author>.mobi`, or `documents/<title>.mobi` for a book without an author ([how Readwyn names it](/blog/how-to-name-ebook-files/)).

The file is MOBI 6, not AZW3, because MOBI 6 is the format that every Kindle reads, the first Kindle included. The price is the layout. The text arrives character for character, and paragraphs, headings, lists, tables, block quotes, bold, italics, links between chapters and the cover image all go into the file. Embedded fonts don't, and of the CSS only alignment, weight, italics, underline and strike-through do. An image over 127 KB, or in a format such as WebP, becomes a JPEG of at most 127 KB, and an SVG image is dropped. Readwyn writes no thumbnail to `system/thumbnails`, so the plain cover described above can still show.

Each chapter of the MOBI has the same text as in the EPUB, so a highlight that you make on the Kindle comes back to the exact place in the library's EPUB [when you sync](/blog/kindle-highlights-in-ebook-library/). After “Edit details”, the next send replaces the file at the same path with the new title and authors, and the Kindle keeps its reading state. “Remove from device”, in the “…” menu, deletes the book and the files beside it, such as its [`.sdr` folder](/blog/kindle-sdr-folders-and-mbp-files/), unless another book shares them; the library keeps the book.

A book that came into the library as a MOBI, an AZW3 or a PDF goes the same way, because Readwyn sends the EPUB 3 that it made from the file at import. Two kinds of book stay behind, each with its reason on screen. A comic gets “Not copied: a Kindle does not read comics”. A file that didn't convert at import, such as one with DRM or a scanned PDF without text, gets “Not copied: the book has no EPUB file”.

If you'd sooner skip the cable, Amazon's Send to Kindle takes the EPUB itself by email, web page or app and converts it on the way: [what it accepts and what its limits are](/blog/send-epub-to-kindle/).
