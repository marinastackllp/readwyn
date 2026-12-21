+++
title = "How to add your own EPUB files to an iPhone or an iPad"
description = "Open the EPUB on the iPhone or iPad, tap Share, then Books. From a Mac, import it into Books and let iCloud Drive carry it, or sync it with a cable in Finder."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "phones", "reader-apps"]
topic = "moving"
order = 13
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

Get the file onto the device first, as a Mail or Messages attachment or as a download from a website, then open it in Apple's Books app. Tap the attachment, tap the Share button, and tap Books. A downloaded EPUB in the Files app opens in Books with one tap. If the EPUB is on a Mac, there are two more ways. Import it into Books on the Mac and let iCloud Drive carry it across, or connect the iPhone or iPad with a cable and sync it from Finder. Each of these works the same on an iPad.

## From a file that is already on the device

Apple's guides for the [iPhone](https://support.apple.com/guide/iphone/read-pdfs-iphab2193d5/ios) and the [iPad](https://support.apple.com/guide/ipad/read-pdfs-ipadca8ec5ef/ipados) give the steps for a PDF that came in Mail, Messages, or another app: tap the attachment to open it, tap the Share button, then tap Books from the list. Those pages are written for PDFs. For an EPUB, the share sheet is the same route: in an [Apple Community thread](https://discussions.apple.com/thread/254793516) from April 2023, the top reply says the sharing menu "usually offers Books for an ePub file in various contexts".

The same reply covers an EPUB that you downloaded from a website, such as Project Gutenberg: on the iPad, open the Files app, look in the Downloads folder, and tap the EPUB. Apple's [Pages help](https://support.apple.com/en-us/108362) gives the same last step for an iPhone or an iPad: find the EPUB file and tap it, and it opens in Books.

## From a Mac, through iCloud

Books on the Mac takes your own files with File > Import, or with a drag into the library. Apple's page on [importing into Books on Mac](https://support.apple.com/guide/books/ibkseed72068/mac) lists "many EPUB books" among them, along with PDFs and MP3 and Audible audiobooks.

For the import to show up on the iPhone or iPad, Books has to be allowed to use iCloud Drive on both sides. Apple's [iPhone guide](https://support.apple.com/guide/iphone/access-books-on-other-apple-devices-iphb886e1752/ios) gives the settings, with the same Apple Account signed in on each device:

| Where | Setting |
|---|---|
| Mac, macOS 15 or later | System Settings, your name, iCloud, iCloud Drive, Apps Syncing to iCloud Drive: turn on Books |
| Mac, macOS 13 to 14.5 | System Settings, your name, iCloud, iCloud Drive, Apps syncing to iCloud Drive: select Books, then Back and Done |
| iPhone or iPad | Settings > Apps > Books: below Syncing, turn on Home and iCloud Drive |

With that on, Apple's [iCloud page for Books on Mac](https://support.apple.com/guide/books/icloud-read-listen-devices-ibks86dab303/mac) says books, PDFs, collections, highlights, notes, and bookmarks appear automatically on your other devices. It works in reverse too: the Mac import page says iCloud for Books shows on the Mac the books that you imported on your other devices. Where the Mac then keeps those files is less clear, and [the post on Apple Books folders](/blog/where-apple-books-keeps-files-on-mac/) follows them into the hidden iCloud Drive folder.

## From a Mac, with a cable

This route needs no iCloud. Finder syncs “all or a selection of your books on your Mac”, so a file must be in Books on the Mac first: import the EPUB with File > Import as above. Then follow [Sync books to your device](https://support.apple.com/en-gb/guide/mac-help/mchl562e1847/15.0/mac/15.0) in the Mac User Guide for macOS Sequoia:

1. Connect the iPhone or iPad to the Mac with a cable, or over Wi-Fi.
2. Open a Finder window and select the device in the sidebar.
3. Click Books in the row near the top.
4. Select the checkbox “Sync books onto [device name]”. Apple says this sets the sync to transfer all your books. To send only some, select “Selected books” and tick the ones you want.
5. Click Apply.

The same page has two points to read before the first sync. A book that you delete from the Mac is removed from the device the next time you sync. To take a book off the device but keep it on the Mac, clear its checkbox and click Apply instead.

## Files that Books won't open

An EPUB without DRM is the easy case. A library loan or a shop purchase often arrives as something else: the Mac import page notes that some content, "such as ACSM, AZW, and ODM files", opens only in its associated third-party app, not in Books. An ACSM file in particular holds no book at all, only a ticket that Adobe Digital Editions turns into the real EPUB, which [the post on ACSM files](/blog/what-is-an-acsm-file/) explains. A Book Store purchase with DRM is the opposite case: it opens only in Apple's apps, as [the post on Apple Books purchases](/blog/move-apple-books-purchases-to-kindle-or-kobo/) sets out.

If your EPUBs are in a Readwyn library on a Mac, a phone can also get them without Books. In Settings › Other devices, turn on “Readwyn server”, choose your Wi-Fi in “Listen on”, turn on “Share with reader apps (OPDS)”, and click “Add a reader app…” to get a user name and a password for the reader app on the phone. A reader app that reads OPDS catalogues then browses the library and downloads books over the home Wi-Fi. [Browsing your library from a phone](/blog/browse-ebook-library-from-phone/) gives the steps. The book then lives in that reader app, not in Books.
