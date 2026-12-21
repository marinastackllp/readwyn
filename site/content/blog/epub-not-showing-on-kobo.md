+++
title = "Why an EPUB does not show up on your Kobo"
description = "A Kobo adds a copied EPUB only after you eject it and it shows “Importing content”. If the book is still missing, check the My Books filter, DRM, and which device you look on."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "epub", "drm"]
topic = "fixes"
order = 5
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

The Kobo may not have looked for it yet. A Kobo adds the books you copied only after it leaves the computer: you eject it, unplug the cable, and the screen shows “Importing content”. Until then the file sits on the drive and My Books doesn't know about it. If it's still missing after the import, check these in turn: whether the file reached the Kobo at all, a filter in My Books, DRM on the file, an EPUB 3 on a very old Kobo, and the device you're looking on.

## Eject, unplug, and wait for the import

On Kobo's help page on [adding PDF and ePub files with a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer), ejecting is one of the steps, not a tidy-up for afterwards. You tap Connect on the Kobo, open the drive called KOBOeReader on the computer, and drag the files into it. Then you right-click KOBOeReader, click Eject, and unplug. Only then does the page say you'll see an “Importing content” message, and only after that does it send you to My Books.

So a book that's on the drive but not in My Books may only be waiting. Kobo's [eject article](https://help.kobo.com/hc/en-us/articles/360017765933-Eject-your-Kobo-eReader-when-connected-to-a-computer) gives the reason for the eject as “to avoid losing data”, and [ejecting a Kobo from a Mac](/blog/eject-kindle-or-kobo-from-mac/) has the three ways to do it in Finder.

Readwyn depends on the same import. Its “Send to device” copies the book into the Kobo's `Books` folder, for example as `Books/<first author> - <title>.kepub.epub`, and leaves the Kobo to add it when it leaves USB mode. So a book sent from Readwyn also shows up only after you eject, and the message after a send says so: “Copied to the device. Eject the device so it adds the book.”

## The file never reached the Kobo

If there was no KOBOeReader drive to drag the file into, the problem is the connection, not the book, and [why a Kobo doesn't show up on a Mac](/blog/kobo-not-showing-up-on-mac/) goes through it in order. On the Kobo, the “Computer detected” window has to appear and you have to tap Connect. Kobo's [USB troubleshooting page](https://help.kobo.com/hc/en-us/articles/1500005659942) suggests another cable, because “some USB cables can only charge”, and a direct connection without a hub. The add page has a note for Macs: on macOS Sonoma 14.4, plugging straight into the computer's port without a hub “may solve connection issues”.

## A filter in My Books

My Books can hide books on purpose. Kobo's article on the [search filter](https://help.kobo.com/hc/en-us/articles/360017676993) lists what it can narrow the list to: purchased books, previews, downloaded books, eBooks or audiobooks, and read or unread books. Tap Filter near the top of My Books, clear the filter, and look again. Kobo's page on [seeing the books on your eReader](https://help.kobo.com/hc/en-us/articles/360017990073-See-the-books-that-are-on-your-Kobo-eReader) also suggests a search when a book seems to be missing.

## DRM on the file

An EPUB from a shop or a library may be locked. The add page is plain about it: if your file has DRM “or your file is from a third party, you won't be able to read it on your eReader with this method.” Dragging it across isn't enough.

Kobo's route for those books is Adobe Digital Editions. Its article on [adding eBooks with Adobe Digital Editions](https://help.kobo.com/hc/en-us/articles/360017814074) says that for a book with DRM “you'll usually download a file that ends in .acsm”. That file isn't the book. You open it in Adobe Digital Editions, authorise both the computer and the Kobo, and drag the book to the Kobo under Devices in that app. [What an ACSM file is](/blog/what-is-an-acsm-file/) explains why it won't open as a book on its own. If you only ever copied the `.acsm` file to the Kobo, there's no book on it.

For a library loan, [reading library ebooks on a Kobo](/blog/library-ebooks-on-kobo-and-kindle/) gives the other routes.

## An EPUB 3 on a very old Kobo

Kobo's list of [file formats its eReaders support](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) has EPUB, EPUB2 and EPUB3, with one exception: the Kobo Original (N416) and the [Kobo Wi Fi](https://help.kobo.com/hc/en-us/articles/360035135394) (N647, which [Kobo's model list](https://help.kobo.com/hc/en-us/articles/360019676973-Identify-your-Kobo-eReader-or-Kobo-tablet) calls the Kobo Wireless) don't support EPUB3. If you're not sure which Kobo you have, [its model number tells you](/blog/which-kobo-do-i-have/).

A `.zip` download isn't a book to the Kobo either: the format list doesn't name ZIP. Unpack it on the computer and copy the `.epub` that was inside.

If a plain EPUB with no DRM still won't show, the file itself may be faulty. [EPUBCheck](/blog/check-epub-with-epubcheck/) reads an EPUB and lists what's wrong with it, so you can tell a broken file from a problem with the Kobo.

## You're looking on another device

A book copied by cable lives on that one Kobo. Kobo's add page says your content “will only appear on the device that you used to import the content”, and adds that even after you sync, “you won't see the item on your other eReaders or apps.” It won't come up in the Kobo Books app on your phone, or on a second Kobo, however many times you sync. To have it on a second Kobo too, copy it to that Kobo as well. The app has its own import, which takes an EPUB without DRM: Kobo explains it for [Android](https://help.kobo.com/hc/en-us/articles/360017864893-Import-items-from-your-Android-device-to-your-Kobo-Books-library) and for [iPhone and iPad](https://help.kobo.com/hc/en-us/articles/360060463753).
