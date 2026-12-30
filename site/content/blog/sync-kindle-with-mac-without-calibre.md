+++
title = "How to sync a Kindle with a Mac without calibre"
description = "Amazon syncs a book of your own only if it went through Send to Kindle. For a book copied over USB, progress and highlights stay on the Kindle until a Mac reads its files."
date = 2026-11-11
updated = 2026-12-30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "sync", "calibre"]
topic = "kindle"
order = 2
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-12-05
review_rounds = 8
go_live_at = "2026-11-11T00:00:00Z"
+++

What syncs depends on how the book got onto the Kindle. A book that you send through Amazon's Send to Kindle is kept in your Amazon library, and with sync on, its last page read, highlights and notes follow you to your other Kindles and to the Kindle app for Mac. A book that you copy over USB never reaches Amazon. Its place, highlights and notes stay on that one Kindle, in files beside the book and in `My Clippings.txt`, and the only way to get them onto a Mac is to read those files over the cable. A Kindle released before 2024, other than a Scribe, mounts as a disk for that, and a Scribe or a Kindle from 2024 on needs an app such as Amazon's USB File Manager.

Readwyn, the ebook library app that this blog belongs to, reads those files in one sync, from a Kindle that mounts as a disk and from one that doesn't. Progress, highlights, notes and Vocabulary Builder words come into its library, though most Kindles that don't mount hide the words. Progress goes back only to a classic Kindle, on firmware 1 to 4, and shelves, as an experiment, from firmware 2.5.

## What Amazon's sync covers

[Send to Kindle](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) takes an EPUB, a PDF and a few other types of file, by email to your Kindle's address, from the web page (up to 200 MB), from the Kindle app on a phone, or from Amazon's Send to Kindle app for Mac. On the web page, Amazon says to turn on “Add to your library”, so that every device on your account can download the document. The Kindle gets Amazon's conversion of an EPUB, not your file ([what it accepts](/blog/send-epub-to-kindle/)).

Amazon's [user guide for the 10th-generation Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_all_new_paperwhite_v2/v1/en-US/html/kug.html) draws the line. Syncing of notes, highlights, bookmarks and the last page read is “available only for personal documents” archived in Kindle format. Files moved over the cable are “not stored in the Cloud”, the guide says, so removing one from the Kindle deletes it for good. [Does a Kindle sync sideloaded books?](/blog/does-kindle-sync-sideloaded-books/) gives the archive setting and the sync setting with their menu paths.

On the Mac, a sent document opens in the Kindle app, with Sync switched on under More › Settings ([Amazon's page for the Mac app](https://www.amazon.com/gp/help/customer/display.html?nodeId=TH0qGFTLvWtBGaJa3O)). More › Sync Now brings its library up to date. Amazon's [table of the notes that each app supports in personal documents](https://www.amazon.com/gp/help/customer/display.html?nodeId=TNtSm13k3txFI4EvDV) lists highlights and text notes for Kindle for Mac, and for Kindle for Web, “personal documents aren't supported yet”. Getting those highlights out of the Mac app takes some effort: Michael Tsai [found it](https://mjtsai.com/blog/2024/11/05/exporting-kindle-highlights-for-personal-documents/) “possible to get your data out, if you're aware of the roundabout process”.

## The Mac side of the cable

For a book that came over USB, the first question is how your Kindle connects. [Amazon's help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) splits the models in two.

**A Kindle released before 2024, other than a Scribe,** needs no app. It mounts in Finder as a disk named Kindle, with a folder called `documents`, and while it's mounted it “is not usable as a reading device”. If it doesn't appear, the cause is usually the cable, a macOS alert about a new accessory, or a Finder setting: [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/) takes them in turn.

**A Kindle Scribe or a Kindle released in 2024 or later** needs “a separate application”. These models talk MTP, the Media Transfer Protocol, which a Mac doesn't speak ([why they never mount](/blog/kindle-not-showing-up-on-mac/)). The Scribe [moved to MTP with update 5.16.3](https://blog.the-ebook-reader.com/2023/09/01/kindle-scribe-now-supports-mtp-instead-of-usb-mass-storage-after-update/), and [Readwyn's list of e-readers](/e-readers/) puts the later models with them. Amazon's app for these is Send to Kindle for Mac: Tools › USB File Manager browses the Kindle's files and its “Documents” folder, on an Intel Mac or a Mac with an M1 to M3 chip and macOS 12 or later. [Putting an EPUB on a Kindle](/blog/put-epub-on-kindle-from-mac-usb/) names other MTP apps.

Readwyn speaks MTP too, so it finds these Kindles when you plug them in and syncs them. Most of them hide the `system` folder, which holds the firmware version and the Vocabulary Builder, so Readwyn can't read those two.

## Highlights from My Clippings.txt

Every Kindle keeps a running list of what you mark. “Notes and highlights are added to a file in your library called My Clippings,” the Paperwhite guide says, and on the Kindle it's `documents/My Clippings.txt`. It's plain text. Open a copy and you'll see each highlight, note and bookmark of every book in the order you made it: a line with the title and the author, a line with the kind, the location and the date, the text, and a line of ten equals signs. It mixes all your books together, and it places each highlight by a Kindle location, not by a place in your EPUB, so it's an archive rather than a sync. On a Scribe or a Kindle from 2024 on, USB File Manager is the way into the “Documents” folder.

Apps can do the sorting. [Readwise](https://docs.readwise.io/readwise/docs/importing-highlights/kindle), a highlights service, imports the file from Dashboard › Import or by email. [Transfer for Kindle](https://flaviocopes.com/apps/transfer-for-kindle/) ($19, macOS 14 or later) reads `My Clippings.txt` over USB, groups the highlights by book, and exports them as Markdown, plain text or CSV. It also sends books by cable and turns an EPUB into a MOBI file on the Mac. Its page says that nothing is uploaded and that it works with MTP Kindles too, though “behavior can vary by Kindle firmware”.

## What Readwyn's sync does

Connect the Kindle and Readwyn opens its Sync screen (the default of “When an e-reader connects” in Settings › E-readers). In the Mac App Store build, the first connection of a Kindle that mounts asks “Give Readwyn access to Kindle”: click “Select Kindle…”, then “Allow” in the Finder dialog that opens at the Kindle. The screen has two cards, “Device → Readwyn” and “Readwyn → Device”. Each opens [a review](/blog/kobo-sync-preview/) that lists the changes book by book with a checkbox on each row, and only the ticked rows apply.

A sync covers the books that are both in your library and on the Kindle. It never adds or deletes a book: the books that only the Kindle has are counted in one line, with “Show”, and with “Import…”, which copies them into the library. To put a book on the Kindle, use “Send to device” ([putting an EPUB on a Kindle](/blog/put-epub-on-kindle-from-mac-usb/)). A book that Readwyn sent is matched by its path. Any other book is matched through calibre's `metadata.calibre` file, if calibre ever wrote one to the Kindle, by the calibre book UUID that [the calibre import](/blog/import-calibre-library/) kept, and otherwise by its title, if the authors don't disagree.

What travels depends on the firmware, and the Sync screen lists each missing part under “Not available on this Kindle” with its reason.

**Firmware 5 and later** runs on every Kindle from the Kindle Touch on, apart from the Kindle 4 and 5, which stayed on firmware 4 ([which Kindle you have](/blog/which-kindle-do-i-have/)). The sync runs one way, Device → Readwyn:

- Progress of MOBI and AZW3 books, as a whole percent: the last-read position divided by the length of the book's text.
- [Highlights and notes](/blog/kindle-highlights-in-ebook-library/), placed in the chapter of your library's EPUB that they belong to. Colour highlights came with the [Kindle Colorsoft](https://www.aboutamazon.com/news/devices/kindle-colorsoft-color-comics-manga-novels): from firmware 5.18.1, a yellow, pink, blue or green highlight keeps its colour, and every other one arrives yellow. A colour that you set in Readwyn stays.
- The words of [the Vocabulary Builder](/blog/kindle-vocabulary-builder-on-mac/), from firmware 5.4.2, into My Words, if the Kindle doesn't hide its `system` folder.

A KFX book ([how to tell the files apart](/blog/azw-azw3-and-kfx-files/)) is the exception, because Readwyn can't read KFX. It gives no progress, and its highlights come from `My Clippings.txt`, found by their text in your EPUB. A PDF gives nothing: Readwyn reads no position from its files, and its clippings give a page but no location.

Nothing goes back to these Kindles. Firmware 5 keeps the percent read and the collections in its own database, in a part of the Kindle that USB doesn't show. The form of the last-read position of a MOBI book is not fully known, and no source shows that a Kindle accepts a reading-state file that another program wrote.

**Firmware 1 to 4** is the classic Kindle. [The eBook Reader's list of final software versions](https://blog.the-ebook-reader.com/2023/02/06/list-of-latest-software-version-for-each-kindle/) puts the first Kindle at 1.2.1, the Kindle 2 and DX at 2.5.8, the Kindle Keyboard at 3.4.3, and the 4th and 5th generation Kindle at 4.1.4. Readwyn knows one by the `.mbp` file that the Kindle keeps beside each book that it has opened. It syncs both ways:

- Device → Readwyn brings progress, highlights and notes, and turns collections (firmware 2.5 and later) into shelves.
- Readwyn → Device writes progress into the `.mbp` file of each MOBI book that the Kindle has opened. For a book it hasn't, the review says “Progress stays in Readwyn. The Kindle has not opened this book yet. Open it once on the Kindle.” Where the two differ, the target takes the source's value, so if you read on the Kindle since the last sync, run Device → Readwyn first.
- Readwyn → Device also writes shelves as collections, to `system/collections.json`. This is marked “Experimental”: it was checked on a copy of a Kindle's disk, which can't run, not on a working Kindle. The review tells you what to do next: “After you apply, eject the Kindle and unplug it. On the Kindle, press Home, then Menu, choose Settings, press Menu again, and choose Restart. The power button does not load them.”

Each write first copies the old file to `kobo-backups` on the Mac, then writes the new one and reads it back, and puts the old one back if the check fails. After Readwyn → Device, the message says “The Kindle’s files are backed up.”, and Settings › E-readers has “Show backups in Finder”. On a copy of a real classic Kindle's disk, Device → Readwyn brought in four books at 1%, 0%, 30% and 2%. Readwyn → Device then moved one from 30% to 60%, the Kindle's file gave 60% and kept its length, the old file was in the backup folder, and `fsck_msdos -n` found the volume clean.

Three things never sync, in either direction and on any Kindle: reading status, rating and time read. A Kindle keeps none of them in a file that USB reaches. Highlights and notes made in Readwyn never go to a Kindle, because on a classic Kindle no public description says how to add one to its annotation file, and a damaged file would lose the Kindle's own notes.
