+++
title = "What are AZW, AZW3 and KFX files, and how do you open them?"
description = "Three generations of Kindle book: how to tell an AZW, AZW3 or KFX file apart, which apps and e-readers open each one, and what a file with DRM still allows."
date = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "mobi-azw3", "file-formats", "drm"]
topic = "format-guides"
order = 13
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 5
+++

They're Amazon's three generations of Kindle book. AZW came with the first Kindle in 2007 and is a Mobipocket (MOBI) book inside. AZW3 is Kindle Format 8 (KF8), which Amazon announced in October 2011. KFX arrived in 2015 with Amazon's newer layout engine, and it's what a current Kindle gets from the store for a book that supports that engine. An AZW or AZW3 without DRM opens outside Amazon's apps: in calibre's free viewer on Windows, Mac or Linux, in ReadEra on a phone, and on a Kindle or a PocketBook e-reader if you copy it across. A file with Amazon's DRM, and any KFX book, is for Amazon's own Kindle apps and devices, signed in to the account that bought it.

## Which one you have

The extension is the first clue, and the place where you found the file is the second.

| What you see | What it usually is |
|---|---|
| `Book.azw3` | A KF8 book. Free sources such as Standard Ebooks hand these out without DRM. A copy from the Kindle Store usually has DRM. |
| `Book.kfx` on a Kindle, in the `documents` folder | A KFX book from the store, with DRM. |
| A folder named after the book's ASIN with `_EBOK` on the end, holding `.azw`, `.azw.res`, `.azw.md` and `.voucher` files | A KFX book downloaded by Kindle for PC 1.19 or later (the legacy app, which Amazon [stopped supporting](https://www.amazon.com/gp/help/customer/display.html?nodeId=TwEWfaDrZ32MjUbm9t) on 30 June 2026). The `.voucher` file is its DRM voucher. |
| A single `.azw` file | An old MOBI book, often with DRM, or part of a KFX book (see below). |
| `.mobi` or `.prc` | A MOBI book, or sometimes a KF8 book under an older name. |

A `.kfx` file that came from a scanner, not a Kindle, is a Kofax image, an unrelated format that [FileInfo](https://fileinfo.com/extension/kfx) lists under the same extension.

The extensions aren't reliable on their own. The [MobileRead wiki's page on AZW](https://wiki.mobileread.com/wiki/AZW) says “AZW” now serves as a general label for any Kindle book, and its [page on KFX](https://wiki.mobileread.com/wiki/KFX) shows the main file of a KFX book ending in `.azw` in Kindle for PC. It goes the other way too: the Project Gutenberg download labelled “Kindles (kf8)” for [A Tale of Two Cities](https://www.gutenberg.org/ebooks/98) is a KF8 book, and Project Gutenberg serves it under the name `pg98-images-kf8.mobi`.

On a Mac or Linux, the `file` command in a terminal settles it without opening the book. Type `file`, a space, drag the book onto the window, and press Return. For that Gutenberg file the answer reads (the byte count can differ for a newer download):

```
Mobipocket E-book "A Tale of Two Cities", 1110577 bytes uncompressed, version 8, codepage 65001
```

“Version 8” means KF8, whatever the extension says. A MOBI book says “version 6”, and so does a combo file that holds both kinds (below), because the MOBI part comes first. If the header marks the book as encrypted, the line ends with “encrypted (type 2)”, or “(type 1)” for the older Mobipocket scheme ([MobileRead's MOBI page](https://wiki.mobileread.com/wiki/MOBI) lists the values). A book without encryption has no such words. If the answer doesn't mention Mobipocket at all, the file isn't a MOBI-based AZW or an AZW3, and a `.azw` file that sits beside a `.voucher` is KFX.

## AZW, a MOBI book with Amazon's lock

The name probably stands for “Amazon Word”, says the [MobileRead wiki](https://wiki.mobileread.com/wiki/AZW), and [Wikipedia](https://en.wikipedia.org/wiki/Kindle_File_Format) dates the format to the first Kindle in 2007. Inside, an AZW is a MOBI file: renamed to `.mobi` or `.prc`, an AZW without DRM opened in Mobipocket Reader, the PC app of its day, and opens today in apps that read MOBI. A protected one doesn't, because Kindle DRM is tied to a device registered to the buyer's Amazon account.

## AZW3, or Kindle Format 8

[TechCrunch reported](https://techcrunch.com/2011/10/20/amazon-throws-a-minor-curveball-with-html5-kindle-8-format) the announcement of Kindle Format 8 on 20 October 2011. It added many HTML5 tags and CSS properties to the old MOBI markup, and the writer expected the Kindle Fire tablet to gain most from it. A standalone KF8 file has the extension `.azw3`. MobileRead's [KF8 page](https://wiki.mobileread.com/wiki/KF8) calls it “basically a compiled ePub”; the Kindles that read it are under “On an e-reader” below. The same page notes that the Kindle app for iOS used AZK instead, and Standard Ebooks still says that its AZW3 files aren't for that app.

A KF8 book can also travel with a MOBI copy of itself in the same file, so that an older Kindle still opens it. That pairing is called a combo file, and the post on [opening MOBI files on a Mac](/blog/open-mobi-file-on-mac/) covers it with the rest of the MOBI family.

## KFX, the least known of the three

KFX came with Amazon's layout engine of 2015 and was released with the third Kindle Paperwhite. A Kindle gets a KFX book only if it can use that engine; [the post on that engine](/blog/kindle-enhanced-typesetting/) has the dates and the list of devices. Amazon picks the file for each reader. Its [MOBI FAQ](https://kdp.amazon.com/en_US/help/topic/GULSQMHU5MNH4EZM) puts the rule in one line: “the customer receives a file based on the capabilities of the device they are reading on.” Publishers upload an EPUB, a Word file or a KPF ([which file to upload](/blog/kindle-direct-publishing-file-formats/)), and Amazon builds the file that each reader gets.

The MobileRead wiki's [KFX page](https://wiki.mobileread.com/wiki/KFX) says in its second sentence that “Very little is known about this format at this time”, and what it does record comes from people who took the files apart:

- The data looks like a binary form of JSON.
- A KFX book is several files, not one: a DRM voucher, an encrypted main container (`.azw` or `.kfx`), a container of resources, and a container of metadata. On a Paperwhite 2 the extra files sit in an `assets` folder inside the book's `.sdr` folder (the [post on `.sdr` folders](/blog/kindle-sdr-folders-and-mbp-files/) covers the rest of that folder).
- Kindle for PC began to download KFX books with version 1.19.
- KPF, the file that Kindle Create saves for publishing, holds KFX data in an SQLite database.

A numbered family surrounds these three ([AZW page](https://wiki.mobileread.com/wiki/AZW)). AZW1 is Topaz (`.tpz`), AZW2 was for games, AZW4 is a textbook format similar to PDF, and AZK is the variant for the Kindle app on iOS. Finished KFX books reportedly use the extension `.azw8`.

## Opening one on a computer or a phone

Apple Books won't take any of them. Apple's guide to [importing into Books](https://support.apple.com/guide/books/import-books-audiobooks-or-pdfs-ibkseed72068/mac) says that some content, AZW among it, “can only be opened in the associated third-party app.”

Amazon's Kindle app in the Mac App Store shows the books on your Amazon account ([reading Kindle books on a Mac](/blog/read-kindle-books-on-mac/) covers it), so a store book that you find as a file is one you can read there without the file. On Linux or a Chromebook, which have no Kindle app, [Kindle for Web](https://read.amazon.com/landing) (formerly Kindle Cloud Reader) shows the same library in a browser. Amazon's help page on [importing your own documents](https://www.amazon.com/gp/help/customer/display.html?nodeId=TwEWfaDrZ32MjUbm9t) describes the Windows app only, and its list of file types (PDF, Word, plain text, RTF, HTML, images and EPUB) has no AZW or AZW3.

For a file without DRM, calibre is the free route. The [calibre FAQ](https://manual.calibre-ebook.com/faq.html) lists AZW, AZW3 and AZW4 among the formats it reads, and notes that “MOBI files often have .azw or .azw3 file extensions”. Its [E-book viewer](https://manual.calibre-ebook.com/viewer.html) runs on its own, without adding the book to a calibre library, and on a Mac you can keep it in the Dock. The viewer runs on Windows and Linux too: the manual names the Start menu and the `ebook-viewer` command. To turn a DRM-free AZW3 into an EPUB for another app or a Kobo, calibre's converter takes AZW3 as input, and [opening MOBI files on a Mac](/blog/open-mobi-file-on-mac/) covers the conversion of the whole family.

On an iPhone or iPad, Standard Ebooks sends readers to the EPUB edition, opened in iBooks (now Books). For a free book, the EPUB from the same source is the file to take to a phone. On Android or an iPhone, ReadEra, a free reader with apps on Google Play and the App Store, lists “Kindle (MOBI, AZW3)” among the formats [it reads](https://readera.org/); a file with DRM stays a book for Amazon's apps (below).

Readwyn, the ebook app for Mac and Linux that this blog belongs to, opens a DRM-free `.azw` or `.azw3` file with a double click in Finder, or through Open With if another app is the default (on Linux, Open With in the file manager). It shows an EPUB 3 converted from a copy and leaves your file alone; on the ten real AZW3 files of its test set, the converted text matches the original to the character. On a Mac, Space in Finder shows the book's cover, title, author and first lines in Quick Look. A file with DRM doesn't open (“The file is damaged, or it isn’t a book.”), and KFX isn't read at all.

## On an e-reader

Every Kindle reads an AZW of the MOBI kind (one with DRM only on a Kindle of the buyer's account). AZW3 opens on every model except the first two generations and the Kindle DX, says MobileRead's [KF8 page](https://wiki.mobileread.com/wiki/KF8); a Kindle 3 needs a software update for it, and a fourth-generation Kindle needs firmware 4.1.0 or later (see [which Kindle you have](/blog/which-kindle-do-i-have/)). The [Kindle Colorsoft user guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) names the lot in its list of files that the Kindle's browser downloads: “Kindle content (.AZW, .AZW1, .AZW3, and .KFX)”, unprotected MOBI and PRC books, and text files. To put your own AZW3 on a Kindle, connect it with a USB cable and copy the file into the `documents` folder. [Standard Ebooks' help page](https://standardebooks.org/help/how-to-use-our-ebooks) adds two warnings: Send to Kindle won't deliver its AZW3 files, and a book copied by cable gets a default cover unless you also copy its thumbnail into `system/thumbnails`, after the book.

On a Mac, the Kindle Scribe and the Kindles released in 2024 take one more step (Amazon's page names no later model). Amazon's [page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says they need a separate application, the USB File Manager in Send to Kindle for Mac, which the Colorsoft guide lists for Intel and M1 to M4 Macs with macOS 12 or later. On Windows they need no extra app, and show up in File Explorer as “Kindle” or “Kindle Scribe”. The rest of the steps for a cable copy are in [putting books on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/).

Send to Kindle itself is no use for these files. The same Amazon page lists PDF, Word, plain text, RTF, HTML, the common image formats and EPUB, and nothing from the Kindle family. An EPUB sent that way still turns into AZW3 on arrival: when [The eBook Reader](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/) emailed a DRM-free EPUB to a Paperwhite in 2022, it showed up as one. [Sending an EPUB to a Kindle](/blog/send-epub-to-kindle/) covers that route.

Other e-readers vary. Kobo's [list of file formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) has EPUB, PDF and MOBI, and no AZW, AZW3 or KFX. PocketBook goes further: the [user manual of the Era Color](https://support.pocketbook-int.com/fw/700K3/u/6.8.3283/manual/User_Manual_Era_Color_EN.pdf) lists AZW and AZW3 among its book formats, and marks DRM support only for EPUB and PDF.

## If the file is locked

Books from the Kindle Store usually come with DRM, and a KFX book comes with its DRM voucher. The [MobileRead wiki](https://wiki.mobileread.com/wiki/AZW) says Kindle DRM is tied to a device ID registered to the buyer's account, so a locked file belongs to the Kindles and apps of that account, not to any other app.

Whether you may break that lock is a question of law. In the United States, [section 1201](https://www.law.cornell.edu/uscode/text/17/1201) of the Copyright Act says that “No person shall circumvent a technological measure that effectively controls access to a work protected under this title”, and it counts decrypting an encrypted work, without the authority of the copyright owner, as circumventing. The section has no exemption for a buyer who wants to read a book on another device. A federal regulation, [37 CFR 201.40](https://www.law.cornell.edu/cfr/text/37/201.40), adds a narrow one for readers with print disabilities, which the Librarian of Congress reviews every three years: it covers DRM that blocks a screen reader or read-aloud, on a copy that an eligible reader obtained lawfully. Amazon.com's [Kindle Store Terms of Use](https://www.amazon.com/gp/help/customer/display.html?nodeId=201014950) add a contract on top, and [Amazon.co.uk's](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=201014950) say the same: Kindle content “is licensed, not sold”, and you “may not attempt to bypass” its DRM. The rules in the UK and the EU, including their own routes for readers with print disabilities, are in [whether removing DRM is legal](/blog/is-removing-drm-legal/). None of this is legal advice.

What you can do without breaking anything:

- Read the book where it was meant to be read. Sign in to a Kindle app, Kindle for Web or a Kindle with the account that bought it, and download it again from your library.
- Look for a DRM-free copy from Amazon. Since 20 January 2026, verified buyers of a self-published book whose author has confirmed it as DRM-free can download it as EPUB or PDF from Manage Your Content and Devices, according to [Amazon's KDP help](https://kdp.amazon.com/en_US/help/topic/GDDXGH9VR22ACM8U). For a book published before 9 December 2025, the author has to switch this on. Borrowers can't download any of these books.
- Get the book from a shop that sells it without DRM. [Where to buy DRM-free ebooks](/blog/where-to-buy-drm-free-ebooks/) lists them, and a book in the public domain is free from Project Gutenberg or Standard Ebooks.
