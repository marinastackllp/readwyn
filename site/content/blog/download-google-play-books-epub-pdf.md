+++
title = "How to download your Google Play Books as EPUB or PDF"
description = "On a computer, open play.google.com, go to Library & devices, then Books, and choose More, Export, Download EPUB or Download PDF. Some books can't be exported."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["drm", "epub", "pdf"]
topic = "moving"
order = 6
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

Export works from a web browser on a computer. Google's [help page on exporting books](https://support.google.com/googleplay/answer/179863?hl=en) gives three steps on play.google.com: click your profile at the top right, click **Library & devices** and then **Books**, and next to the book click **More**, then **Export**, then **Download EPUB** or **Download PDF**.

## What arrives in your downloads

The file you get isn't always the book. Google lists three possibilities: an EPUB, a PDF, or a small file it calls "ASCM" (the usual spelling is ACSM). An EPUB or a PDF without protection opens in any reader you like. An ACSM file is a ticket that tells Adobe Digital Editions where to fetch the real book, and Google's page says you need that program to turn it into an EPUB or PDF. The [ACSM post](/blog/what-is-an-acsm-file/) explains what is inside the ticket and why an old one stops working.

Which of these you get depends on the publisher. In Google's [publisher help on DRM](https://support.google.com/books/partner/answer/3309439?hl=en), each book has a setting "Apply DRM encryption?". If the publisher answers yes, the downloadable file is an EPUB or PDF encrypted with Adobe Content Server 4, and the buyer has to authenticate the books once on each device. If the publisher answers no, Google says buyers "have more flexibility in how they use the content file". Google's export page says that the "Reading Information" section of the book's page in the Play Store shows whether it can be exported, so you can check it before you buy.

## Books you can't export

Google names the cases on the same help page:

- Some publishers don't allow any export.
- Rented books can't be exported.
- Large files can't be exported. The publisher help puts the line for DRM-protected books at 128 MB, and notes that a file under that size can grow past it when Google processes it.

The **Download** button in the Play Books app on a phone or tablet is a different thing. Google's [page on offline reading](https://support.google.com/googleplay/answer/16914689) describes it as a way to read without a connection, inside the app, with an option to store the books on an SD card. For a file that another reader can open, the same page sends you back to export from a computer. Manga chapters can't be downloaded even for offline reading.

## Putting a protected book on an e-reader

For an ACSM or an Adobe-protected file, Adobe Digital Editions does the transfer. Since 1 June 2026 it signs in with a ByteBooks ID rather than an Adobe ID, and Google advises creating that ID with the same email address as your old Adobe ID so that your existing books stay linked. Then connect the e-reader by USB, open Adobe Digital Editions, and drag the book onto the name of the device.

A Kobo also needs both the computer and the reader authorised in Adobe Digital Editions first; [Kobo's help page](https://help.kobo.com/hc/en-us/articles/360017814074) gives the clicks. After the drag, eject the reader before you unplug it.

A Kindle is the exception. Google's page says plainly that most Google Play books can't be opened on Kindle devices. A DRM-free EPUB can still go to a Kindle through [Send to Kindle](/blog/send-epub-to-kindle/).

## Keeping the files in a library

A DRM-free EPUB or PDF from Google Play is an ordinary file. If you keep your books in Readwyn, you can [drag it into the library](/blog/add-books-by-dragging/), and a PDF with a text layer gets an EPUB 3 converted from it next to the original. A protected file is different: Readwyn doesn't convert a file with DRM, and the DRM check under “Library health” lists each EPUB whose `META-INF/encryption.xml` names real encryption rather than font obfuscation. If you'd rather buy books that arrive without any of this, see [where to buy DRM-free ebooks](/blog/where-to-buy-drm-free-ebooks/).
