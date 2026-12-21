+++
title = "Does a Kindle sync sideloaded books?"
description = "Not a book copied over USB. A file sent with Send to Kindle and kept in your library syncs its last page read, highlights and notes to your other Kindles and the apps."
date = 2026-11-11
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "sync"]
topic = "using-e-readers"
order = 2
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-12-05
review_rounds = 8
go_live_at = "2026-11-11T00:00:00Z"
+++

Not if you copied the book over a USB cable. Amazon's [user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) says files transferred by cable "are not stored in the Cloud", and it promises syncing of notes, highlights, bookmarks and the last page read only for personal documents "archived in Kindle format". Send the same file through Send to Kindle with archiving switched on, and your place follows you to your other Kindles and to the Kindle apps.

## Why a book copied by cable stays on one Kindle

As Nathan Groezinger [put it at The eBook Reader](https://blog.the-ebook-reader.com/2024/06/20/nook-ereaders-and-apps-can-sync-sideloaded-ebooks-now/), Kindles have synced non-Amazon books for a long time, but "they won't sync books sideloaded over USB." Amazon's cloud never receives a file that you drag into the Kindle's documents folder, so its sync has nothing to tie your place to. The Kindle still records where you are, in a [folder ending in .sdr beside the book](/blog/kindle-sdr-folders-and-mbp-files/), but that record stays on the device. Copy the same file to a second Kindle and each one keeps its own place, unaware of the other.

The Colorsoft guide gives two more consequences. A cable transfer that you remove from the Kindle is "permanently deleted", and on a new Kindle, content "transferred directly to your previous Kindle" has to be [copied across by hand](/blog/move-books-from-old-kindle-to-new-kindle/).

The name of Amazon's Mac app can mislead here. A Kindle Scribe or a Kindle released in 2024 or later needs a separate app for any cable transfer on a Mac, such as Amazon's Send to Kindle, according to [Amazon's help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu). The USB File Manager of Amazon's app copies the file over the cable, and a file copied that way is a sideloaded file like any other. Only a send puts it in your library.

## How to make a personal document sync

1. **Turn on archiving.** In your Amazon account, open Manage Your Content and Devices, then Preferences, Personal Document Settings, Edit Archive Settings, and tick "Enable personal document archiving to my Kindle library". Amazon gives that path on its [page about turning archiving off](https://www.amazon.com/gp/help/customer/display.html?nodeId=G6N7P2TFA2YTH5YW). If you upload from the Send to Kindle web page, [Amazon's overview](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) also asks you to turn on "Add to your library" there.
2. **Send the file.** The routes are the web page (files up to 200 MB), email to your Send to Kindle address, the Share button in the Kindle app on a phone or tablet, and the Send to Kindle apps for Mac and Windows. An email must come from one of up to 15 addresses on your Approved Personal Document Email List, and it can carry 25 attachments and 50 MB in total, or more in a ZIP file, which Amazon unpacks ([Amazon's email page](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV)). [The same overview](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) lists EPUB, PDF, TXT, RTF, HTML and images, but not MOBI or AZW3. Amazon's USB page and the Colorsoft guide also name Word files. So if you converted a book to AZW3 for the cable, send the EPUB instead. [Sending an EPUB to a Kindle](/blog/send-epub-to-kindle/) covers each route and its error messages.
3. **Leave Sync on.** [Amazon's page on the Sync setting](https://www.amazon.com/gp/help/customer/display.html?nodeId=GGFEXXS8Z7DPJSTN) says it's on by default and needs an internet connection. On a Kindle e-reader it's under More, Settings, Device Options; the Colorsoft guide calls it Whispersync for Books, under All Settings, Device Options, Whispersync. In the apps for iPhone, Android phones, Mac and Windows it's under More, Settings, Sync; on an iPad or an Android tablet, More is in the sidebar. Manage Your Content and Devices, Preferences, Sync Settings switches it for every device at once, except a Kindle Scribe, which you change on the Scribe.

## What syncs, and where

Between Kindle e-readers and the Kindle apps, a sent document carries your last page read, bookmarks, highlights and notes. [Amazon's table of note support in sent documents](https://www.amazon.com/gp/help/customer/display.html?nodeId=TNtSm13k3txFI4EvDV) lists highlights and text notes on the e-readers and in the Kindle apps for iOS, Android, Fire tablets, Mac and Windows. A few things fall outside it:

- **Kindle for Web.** The same table says of read.amazon.com that "personal documents aren't supported yet".
- **Amazon's online Notebook.** [Readwise](https://docs.readwise.io/readwise/docs/importing-highlights/kindle), which imports Kindle highlights, says Amazon doesn't sync highlights of personal documents to the cloud page at read.amazon.com/notebook. They travel between devices but don't appear there. [Getting your Kindle highlights out](/blog/export-kindle-highlights/) gives the other ways.
- **A PDF kept as a PDF.** The Colorsoft guide's promise covers documents in Kindle format, and it lists PDF and TXT separately as files that a Kindle reads "natively", so Amazon makes no promise of a synced place for one. Amazon's table of note support has a PDF column only for “PDF (adjustable layout)”, which is a PDF converted to Kindle format, so it says nothing about a PDF kept as a PDF either. Test your own PDF before you rely on it, or have it converted: [sending a PDF to a Kindle](/blog/send-pdf-to-kindle/) explains how.
- **Handwriting.** Amazon's [page on syncing a Kindle](https://www.amazon.com/gp/help/customer/display.html?nodeId=GDCAMDFMC2LZP6BR) says handwritten annotations sync only between Kindle Scribes. Its table for sent documents shows handwritten sticky notes, read only, in the apps for iOS, Android and Fire tablets, and none in the apps for Mac and Windows. Other Kindle e-readers show only highlights and text notes.

## When the place doesn't follow

Check that both devices are online, signed in to the same Amazon account, and have Sync on. [Amazon's page on the Sync setting](https://www.amazon.com/gp/help/customer/display.html?nodeId=GGFEXXS8Z7DPJSTN) warns that notes, highlights and bookmarks made while Sync was off may be lost when you turn it back on.

Then force a sync on the device you read last. On a Kindle, open Quick Actions (swipe down from the top) and tap Sync, or choose Menu, Sync and Check for Items; Amazon says this backs up your furthest page read. In the Kindle app on a phone, choose More, then Sync now ([Amazon's app page](https://www.amazon.com/gp/help/customer/display.html?nodeId=TZz5BKDqXpOWfEhJBg)). Sync the second device after it and open the book again. If the old page still shows, tap the top of the page to bring up the toolbar and choose Sync to Furthest Page Read from its overflow menu, which the [Colorsoft guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) lists there. If one sent document still lags, choose Remove download for it on that device, not a permanent delete, and download it again. The guide says removed content stays "securely stored in the Cloud", which holds for a document that you archived but not for a cable copy.

If the Kindle lists the book twice, one copy probably came by cable and one by Send to Kindle. Read the sent one; the cable copy keeps its own place and never syncs. And if you sent the document while archiving was off, it never reached your library: switch archiving on and send it again.

## If the book has to stay on the cable

A file you keep sideloaded, for whatever reason, has no sync from Amazon. Note the location or the percentage when you switch devices, or move to sending. Moving loses the place in the cable copy, since the sent copy starts fresh. To set up a second Kindle once, copy the same book file together with its .sdr folder: a MobileRead user who did this with AZW3 books [saw the highlights on the new Kindle](https://www.mobileread.com/forums/showthread.php?p=3962743). That is a copy, not a sync, so the two Kindles drift apart again as you read. A Kobo is stricter still: [its sync carries no book that you add yourself](/blog/does-kobo-sync-sideloaded-books/), not even one that you import into Kobo's own app.

Readwyn, the ebook library app for Mac and Linux that this blog belongs to, can read the place that a Kindle keeps for a cable copy, from a Kindle that the computer mounts as a drive (not the 2024 and later models, and not a Scribe on current software). It brings the progress, highlights and notes of MOBI and AZW3 books that are also in your library onto the computer, with progress as a whole percent. On a Kindle with firmware 5 or later it writes no progress back, so it's a record on your computer rather than a sync between Kindles. [Syncing a Kindle with a Mac without calibre](/blog/sync-kindle-with-mac-without-calibre/) gives the steps.
