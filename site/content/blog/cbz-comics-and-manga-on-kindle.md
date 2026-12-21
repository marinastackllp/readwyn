+++
title = "Can you read CBZ comics and manga on a Kindle?"
description = "Not as CBZ: no Kindle format list includes comic archives. Kindle Store manga needs no CBZ, and your own files need converting first, for example with Kindle Comic Converter."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["comics", "kindle", "file-formats"]
topic = "using-e-readers"
order = 20
share = "mac-comic-spread"
share_alt = "A double-page spread of a comic shown alone across the page reader of Readwyn"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Not as a CBZ. CBZ and CBR are missing from both lists of formats that Amazon gives for a Kindle: the files that Send to Kindle takes, and the files that a Kindle downloads from a website. Manga and comics bought in the Kindle Store are a different case: they arrive as Kindle books, so there's no CBZ to deal with at all. For comics you already have as CBZ files, the way onto a Kindle is to convert them first.

## What a Kindle opens

Amazon's [page on sending documents](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) lists HTML, RTF, TXT, JPEG, GIF, PNG, BMP, PDF, and EPUB, and the [user guide of the 12th-generation Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_paperwhite_12th/v1/en-US/html/kug.html) adds Word documents. That list is for the Send to Kindle service as a whole: email, the web page, the desktop apps, and the Kindle app for iOS and Android. The same guide gives the files that a Kindle will download from a website: AZW, AZW1, AZW3, and KFX, unprotected MOBI and PRC, and TXT. It also says a Kindle reads PDF and TXT natively. None of these lists has CBZ, CBR, or any other comic archive. Which of the Kindle formats to copy over a cable is a question of its own, answered in [putting a book on a Kindle with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi).

## Manga from the Kindle Store

A comic or a manga volume from the store is a Kindle book from the start, and the Paperwhite's guide gives it features of its own. The library has a Comics filter beside Books, Samples, Periodicals, and Docs, and the Kindle groups comics by series, with a count of the volumes you own on the cover of each series. Double-tap a comic to enter Kindle Panel View. For manga you first turn on the Virtual Panel setting from the Menu, and then the same double-tap works. On thousands of manga titles, Amazon adds faster page turns: press and hold to flip continuously, and drag left or right to change the speed and the direction. The guide also suggests Wi-Fi for downloading comics, because of their size. [Guided View and Panel View](/blog/guided-view-and-panel-view/) explains what a store comic carries for the panel views to work.

## Converting your own files

One program made for this job is Kindle Comic Converter, or KCC. Its [README](https://github.com/ciromattia/kcc#readme) describes a program for Windows, macOS, and Linux, under the ISC licence, that prepares black and white or colour comics and manga for e-ink readers: Kindles, Kobos, and reMarkables. It is not Amazon's Kindle Comic Creator, and Amazon doesn't endorse it.

According to the README, KCC takes CBZ or ZIP, CBR or RAR, and CB7 or 7Z archives (KCC asks for the 7z program when a file needs it), folders of PNG, JPEG, GIF, or WebP images, and PDFs, from which it pulls only the JPEG images. It writes MOBI and AZW3, EPUB, Kobo's KEPUB, CBZ, PDF, or a folder of images, and its .mobi file is MOBI and AZW3 in one. You pick a profile for your model, and KCC scales each page down to that screen's resolution. The README's own example is a 600 MB volume that came out at 100 MB.

The README recommends MOBI for modern Kindles. Its manga style is described as right-to-left reading and splitting. If you make CBZ for another reader instead, the README says the style changes only the order in which a split double page comes out, and the CBZ reader decides the direction of the page turns. Since version 7.4, KCC leaves virtual panel view to a setting on the Kindle.

The README's advice for the finished file is to drag it into the documents folder of the Kindle over USB. On a Mac, Amazon's guide adds a catch: the Kindle Scribe and the Kindles released in 2024 need a separate program for transfers over USB, such as Send to Kindle for Mac, which handles them on macOS 12 and later. The README also lists a known problem with the Kindle Scribe of 2025, which can show blank pages in a converted MOBI, and suggests PDF output for it instead.

## Where a CBZ goes as it is

Readwyn doesn't send comics to a Kindle at all. With a Kindle connected, “Send to device” on a comic ends with the message “Not copied: a Kindle does not read comics”. A Kobo is different. Kobo's [list of supported formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) includes CBZ and CBR, and Readwyn [copies a CBZ to a Kobo unchanged](/blog/put-cbz-comics-on-kobo/).
