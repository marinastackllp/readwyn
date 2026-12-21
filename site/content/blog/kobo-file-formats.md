+++
title = "Which file formats can a Kobo read?"
description = "A Kobo e-reader reads EPUB, PDF, and MOBI books, CBZ and CBR comics, TXT, HTML, and RTF text, and five image formats. AZW3 isn't on the list, and a book with Kindle DRM won't open."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "file-formats", "mobi-azw3", "pdf"]
topic = "using-e-readers"
order = 14
share = "mac-book-details"
share_alt = "The Details tab of a book, with the original MOBI file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

A Kobo e-reader reads EPUB, PDF, and MOBI books, CBZ and CBR comics, TXT, HTML, and RTF text, and five image formats. Kobo's [list of supported file formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) sorts them like this:

| Kind | Formats |
|---|---|
| Books | EPUB, EPUB2, EPUB3, PDF, MOBI, and one that the page spells "FlePub" and doesn't explain |
| Documents | PDF |
| Comics | CBZ and CBR |
| Text | TXT, HTML, and RTF |
| Images | JPEG, GIF, PNG, BMP, and TIFF |

There's one exception in the list: the Kobo Original and the Kobo Wi Fi don't support EPUB3. Kobo's [identification page](https://help.kobo.com/hc/en-us/articles/360019676973-Identify-your-Kobo-eReader-or-Kobo-tablet) gives the Original the model number N416, and its [page for the Wi Fi](https://help.kobo.com/hc/en-us/articles/360035135394) gives N647 or N647B, the model that [which Kobo do I have](/blog/which-kobo-do-i-have/) calls the Kobo Wireless. Both numbers are on the bottom of the device. What the list leaves out matters as much. AZW3, the Kindle format, isn't on it, and neither is ZIP.

## MOBI, as long as it has no Kindle DRM

A MOBI that you made yourself, or downloaded without DRM, goes onto a Kobo as it is. A book bought in the Kindle Store is another matter. Amazon tells authors on its [publishing help page](https://kdp.amazon.com/en_US/help/topic/GDDXGH9VR22ACM8U) that "applying DRM limits reader access to Kindle apps and devices only". The same page says that since 20 January 2026, a buyer of a book that its author has confirmed as DRM-free can download it as an EPUB and a PDF. That EPUB is an ordinary file, and the Kobo reads it. [Switching from a Kindle to a Kobo](/blog/moving-from-kindle-to-kobo/) goes through the rest of a Kindle library, from store books to library loans.

The DRM that a Kobo does handle is of two kinds, in the words of Kobo's [format page](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support): "Your eReader supports Adobe DRM and Social DRM." A book with [social DRM](/blog/social-drm-watermarks/) opens without extra software. Kobo also says that an EPUB or PDF book with an `.acsm` file extension is protected by DRM. That file isn't the book itself ([what an ACSM file is](/blog/what-is-an-acsm-file/)): a book with Adobe DRM has to go through Adobe Digital Editions first. The format page adds that Adobe Digital Editions works with Kobo e-readers only, not with the Kobo app.

## PDF works, with limits

A PDF opens, but Kobo's page on [reading PDFs](https://help.kobo.com/hc/en-us/articles/360017513414-Turn-pages-magnify-and-rotate-PDFs-using-your-Kobo-eReader) lists four things you can't do in one: select text, add highlights, look up words in the dictionary, and change the text size or style. What you get instead is zoom (a slider under the Navigation icon, or a pinch) and a Rotate icon in the same menu that turns the page 90°, which Kobo says regular ebooks can't do: they read in portrait only.

If you'd rather read the text at your own size, the book has to become reflowable first. Readwyn, the library app that this blog belongs to, converts a PDF to an EPUB 3 when you add it, and keeps the PDF unchanged next to it. A scanned PDF without a text layer, or an encrypted one, doesn't convert. The [post on PDF to EPUB](/blog/convert-pdf-to-epub-without-calibre/) shows what the conversion keeps.

## KEPUB, the format that isn't on the list

Kobo's list doesn't name KEPUB, Kobo's own flavour of EPUB, but Kobos open it. [Standard Ebooks](https://standardebooks.org/help/how-to-use-our-ebooks) offers a kepub download that it calls "specially prepared for the best reading experience on Kobos". Its instructions have one detail that's easy to miss: when you drag the file to the Kobo, the name must end in `.kepub.epub`.

Readwyn sends EPUBs that way by default. Its “Send to device” converts the EPUB to `Books/<first author> - <title>.kepub.epub` on the Kobo, and with the option “Convert EPUB to KEPUB when sending” turned off, it copies the plain EPUB. A MOBI or AZW3 in your library goes as the EPUB 3 that Readwyn converted from it. [KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/) explains the difference for highlights.

## Comics

Both comic archives are on the list, but the list says nothing about the images inside one. WebP isn't among the image formats Kobo names, so a comic with WebP pages is the one to test before you count on it, and [putting CBZ comics on a Kobo](/blog/put-cbz-comics-on-kobo/) has the details.

## The Kobo Books app reads less

In the app for phones and tablets, the list is shorter. Kobo gives the iOS app EPUB, EPUB2, EPUB3, PDF, FlePub, and MOBI. The Android app gets the same minus PDF. Neither list has comics, text files, or images. Both add ePub3AV, which Kobo describes as books with audio or video content.

A book that you copied to a Kobo by cable doesn't reach the app either. Kobo's [page on adding files from a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) says it will "only appear on the device that you used to import the content". If a file of a supported format still doesn't turn up in My Books, [why an EPUB doesn't show up on a Kobo](/blog/epub-not-showing-on-kobo/) goes through the causes in order.
