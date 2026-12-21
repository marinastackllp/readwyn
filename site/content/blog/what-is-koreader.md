+++
title = "What is KOReader?"
description = "KOReader is a reading app for e-ink devices, made by volunteers, that runs on Kindle, Kobo, PocketBook, Android and Linux and opens formats such as FB2 and DjVu that a Kobo's own reader does not."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["reader-apps", "e-ink", "hardware"]
topic = "using-e-readers"
order = 13
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps in Readwyn, with the OPDS address and three reader apps"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

KOReader is a reading app for e-readers, separate from the software that the device came with. Its own site calls it [“a document viewer for E Ink devices”](https://koreader.rocks/) and names Kindle, Kobo, PocketBook, Android and desktop Linux as the places it runs. Volunteers write and support it. Compared with the reader that a Kobo ships with, it opens more file formats, FB2 and DjVu among them, and it lets you change much of how a page looks and what a tap does.

The name started as “Kindle/Kobo Open Reader”. The [user guide](https://koreader.rocks/user_guide/) admits that it has outgrown that: it spells out a longer joke version that adds PocketBook, reMarkable, Cervantes, Sony, Android, Linux and macOS.

## The formats it opens

The guide's list is PDF, PDB, XPS, EPUB, MOBI, FB2, DjVu, CBR, CBT, CBZ, DOCX, RTF, HTML, HTMLZ, TXT, Markdown and CHM, plus ZIP archives and plain image files. Neither [FB2](/blog/what-is-fb2/) nor [DjVu](/blog/what-is-djvu/) is on [Kobo's list of the formats its eReaders support](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support), and KOReader on the same Kobo opens both.

PDFs get their own chapter in the guide. KOReader can crop the margins automatically or by hand, reflow the text of a page, run OCR on a scanned one, and zoom column by column. Comics and manga have a panel zoom.

## Getting books onto it

You can copy books the same way as for the device's own reader, for example over USB. The guide then lists other ways, some only on certain devices:

- a USB mass storage mode inside KOReader, on a Kobo and some Cervantes devices
- cloud storage: Dropbox, FTP and WebDAV
- SSH and SFTP, on a Kobo, a Kindle or a Cervantes
- calibre, which can send books from its library to KOReader over Wi-Fi
- OPDS catalogues, public ones or your own server
- a news downloader for RSS and Atom feeds, and Wallabag for saved web articles

Books then turn up in a file browser, as a list or as a mosaic of covers, with Favorites, History and Collections on top of it.

## What reading in it is like

Long-press a word and KOReader looks it up in an installed dictionary, on Wikipedia, or in a translation. Highlights come in four styles (lighten, underline, strikeout and invert), with bookmarks and notes beside them, and a plugin exports them as text, Markdown, HTML, JSON or the Kindle clippings format, or sends them to services such as Joplin and Readwise. The guide also notes that calibre's KOReader Sync plugin can pull highlights into a calibre database.

The typography settings take in your own fonts, font weight, kerning, word spacing, line spacing, margins, and CSS style tweaks. To get around a long book there's the Book Map, an overview of the whole book, and the Page Browser, which shows the pages “like in a photo album” as a grid of thumbnails.

Taps, swipes and keys can be bound to more than 200 actions, and profiles bundle actions that can run automatically. Much of this is done by plugins, which the guide compares to browser add-ons. A reading statistics plugin records your sessions and your reading speed and uses them to estimate how long a chapter or a book has left.

## Syncing between devices

A progress sync plugin keeps your place across KOReader devices. You make an account from inside the plugin while the device is online. The guide says the server keeps only an MD5 hash of your password, that the server software is open source, and that you can host your own.

## Where it comes from

The guide names three official sources: koreader.rocks, the project's GitHub page, and its release on F-Droid for Android. It is blunt that other sites with the name aren't the project, koreader.com among them, and that “There is no Play Store version of KOReader!” The guide doesn't cover installing it on a Kindle or a Kobo; it starts once KOReader is running and points to the releases on GitHub. After that, KOReader can update itself over Wi-Fi (Update › Check for update in the top menu). Besides the stable releases, which usually come once a month, there are nightly builds, which the guide says are for testers and developers.

One thing it won't do. On Kindles that show ads on the lock screen, the guide says that removing the ads is technically possible, but the project doesn't change the default sleep screen there: Amazon might react by locking down the Kindle, or the whole project could end.

## KOReader and a library on a Mac

With OPDS, KOReader browses a library kept on a computer and downloads from it itself. Readwyn tested its own OPDS catalogue with KOReader in October 2026: KOReader browsed the library by author, series and shelf, searched it, and downloaded and opened an EPUB 3 ([the setup and the test](/blog/opds-catalogue-for-koreader/)). [What is OPDS?](/blog/what-is-opds/) explains the format itself.
