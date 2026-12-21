+++
title = "How to read AO3 fanfiction on a Kindle or a Kobo"
description = "Download the work from AO3 as an EPUB. A Kobo takes it over USB as it is; a Kindle gets it through Send to Kindle, or as a MOBI or AZW3 file over USB."
date = 2026-11-17
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "kindle", "epub"]
topic = "free-books"
order = 26
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-17T13:00:00Z"
+++

Each work on the Archive of Our Own has a Download button with five formats: [AZW3, EPUB, MOBI, PDF, and HTML](https://archiveofourown.org/faq/downloading-fanworks). For a Kobo, take the EPUB and copy it over a USB cable. For a Kindle, either send the EPUB through Amazon's Send to Kindle, which converts it, or take the MOBI or AZW3 and copy that over USB.

## On a Kobo

Kobo's [list of supported file formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) gives EPUB, PDF, and MOBI among its book formats, and HTML among its text formats. AZW3 isn't on that list, so leave it for the Kindle. Of the formats AO3 offers, take the EPUB: it's the format that Kobo's own steps for sideloading are written for, and it's the one that the KEPUB conversion below starts from.

Kobo's [steps for a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) are the same on a Mac and on Windows:

1. Connect the Kobo with its USB cable, and tap Connect when the Kobo shows “Computer detected”.
2. Open the drive named KOBOeReader on the computer and drag the EPUB onto it.
3. Eject the drive, then unplug the cable. The Kobo shows that it's importing content.
4. Open My Books from the Home screen and tap the work's title.

The same page warns that a book added this way “will only appear on the device that you used to import the content”, so it won't turn up in the Kobo app on your phone. Kobo recommends plugging the reader straight into the computer rather than into a hub. If you'd rather skip the cable, a Kobo can also [pull books from Dropbox or Google Drive](/blog/send-books-to-kobo-with-dropbox-or-google-drive/), and if the EPUB doesn't appear in My Books, [the causes and their order](/blog/epub-not-showing-on-kobo/) are in a post of their own.

A plain EPUB opens, but a Kobo also reads KEPUB, Kobo's own flavour of EPUB ([KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/) has the difference). Readwyn, the library app that this blog belongs to, converts an EPUB to a KEPUB when its “Send to device” writes the book to a Kobo. Its option “Convert EPUB to KEPUB when sending” is on by default, and the hint under it reads “Kobo’s own format: better page numbers and reading statistics. The text stays the same.” That's useful if you keep your fanfiction next to the rest of your books; Readwyn doesn't fetch anything from AO3 itself.

## On a Kindle

A Kindle doesn't open an EPUB that you copy to it by cable. Vellum's note on Send to Kindle says it plainly: [“Kindles can't read EPUB files”](https://blog.vellum.pub/2022/05/send-to-kindle-now-accepts-epub-files/), so a file that you copy over USB has to be in a Kindle format. That leaves two routes.

**Send the EPUB to Amazon.** Send to Kindle has taken EPUB files by email since 2022. [The eBook Reader reported](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/) that Amazon converts each one to AZW3 on the way, and that the file has to be free of DRM. The Send to Kindle apps for Mac and Windows took EPUB from [December 2022](https://blog.the-ebook-reader.com/2022/12/20/send-to-kindle-apps-for-pc-and-mac-now-support-epub/), and the Send to Kindle web page accepts files of up to 200 MB. Amazon's page on [sending documents](https://www.amazon.com/gp/help/customer/display.html?nodeId=TrpJES2mSHEg7bKinx) says they go to your Kindle library, on your Kindles and in the Kindle app. The limits of each route, and why a file can fail, are in [how to send an EPUB to a Kindle](/blog/send-epub-to-kindle/).

Don't send AO3's MOBI download this way. Amazon told users in 2023 that Send to Kindle would stop accepting MOBI, AZW, and PRC files [by 20 December 2023](https://blog.the-ebook-reader.com/2023/09/25/send-to-kindle-losing-mobi-support-probably-for-real-this-time), by email, in the phone apps, and in the desktop apps.

**Copy a MOBI or an AZW3 over USB.** The same September 2023 report says that Kindles still read MOBI files copied by cable. The AZW3 download is KF8, the newer Kindle format, which the [MobileRead wiki](https://wiki.mobileread.com/wiki/AZW3) says every Kindle reads except the first and second generations and the Kindle DX; the Kindle 3 needs a software update, and a Kindle 4 needs firmware 4.1.0 or later. If you own one of those older models, take the MOBI.

Drag the file into the Kindle's `documents` folder. On a Mac, a Kindle Scribe or a Kindle released in 2024 doesn't show up as a drive: [Amazon's page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) has you install Send to Kindle for Mac and use its USB File Manager (Tools > USB File Manager). These models [use MTP](https://blog.the-ebook-reader.com/2024/11/01/how-to-connect-kindles-to-macs-to-transfer-connect-via-usb/), which a Mac doesn't support natively. [Which format to put on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi) compares the two in more detail, and [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/) covers an older Kindle that should mount and doesn't.

## A work that isn't finished

A download is a copy of the work as it stood when you saved it. When the author posts a new chapter, the file on your e-reader stays as it was: download the work again and replace the old copy.
