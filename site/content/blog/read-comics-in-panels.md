+++
title = "Download your comics to Panels from your home library"
description = "Get the comics in your Readwyn library into Panels over OPDS: each one downloads as the CBZ, CB7, or CBT archive you added, with its cover, series, and number."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["opds", "reader-apps", "comics", "phones"]
topic = "opds"
order = 62
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps, with the OPDS address and a reader app named for Panels"
reviewed = 2026-11-01
review_rounds = 5
+++

Panels reads OPDS catalogues, and Readwyn serves one from the Mac that keeps your library. Your comics sit in it alongside your ebooks, and each one downloads to Panels as the CBZ, CB7, or CBT archive you added, byte for byte.

## Add Panels as a reader app

Switch the catalogue on as the [KOReader post](/blog/opds-catalogue-for-koreader/) describes, then click “Add a reader app…” and pick a name that says both the device and the app, for example “Sid’s iPad · Panels”. If you read comics on more than one device, add each one separately: every reader app gets its own row, user name, and password.

{{<plate screen="reader-apps" alt="Settings › Other devices › Reader apps: the address http://192.168.1.20:7314/opds, and three reader apps, the second named Sid’s iPad · Panels and last connected yesterday" caption="One reader app for each device and app" class="whole" w={880} h={1143} />}}

## The archive you added, unchanged

Readwyn never converts a comic, so the archive you added is its only file, and that’s what Panels downloads. A Readwyn library takes three kinds of archive: CBZ (a ZIP of page images), CB7 (a 7-Zip archive), and CBT (a TAR archive). Each has its own file type in the catalogue:

| Archive | File type in the catalogue |
|---|---|
| CBZ | `application/vnd.comicbook+zip` |
| CB7 | `application/x-cb7` |
| CBT | `application/x-cbt` |

Those are the types Readwyn sends. Nobody has checked how Panels handles each one yet: so far the catalogue has only been tried with KOReader. The suggested file name is the title and first author, as for any book.

## Covers, series, and numbers

When you add a comic whose archive has a `ComicInfo.xml` inside, Readwyn takes the title, authors, series and number, summary, publisher, date, language, and genres from that file. The catalogue serves them as they stand in your library, so a series you correct with “Edit details” is the series Panels gets. [What ComicInfo.xml does for your comic library](/blog/comicinfo-xml/) goes through each field.

The cover is the page that `ComicInfo.xml` marks as the front cover, or the first page if none is marked. The catalogue serves it in two sizes: the full cover, and a small copy for lists.

Each entry’s text opens with the series and number, for example “The Lantern Keeper, book 1”, and By series lists the issues of a series in number order.

## Progress stays on the Mac

Readwyn’s page reader on the Mac keeps the progress and time read of each comic, shows double-page spreads, and reads manga right to left ([more on comics in Readwyn](/blog/comics-and-ebooks-in-one-library/)). The catalogue is read only, so the pages you read in Panels never count towards that progress.
