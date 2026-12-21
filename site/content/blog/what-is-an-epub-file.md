+++
title = "What is an EPUB file, and how do you open one?"
description = "An EPUB is an ebook in the W3C's open format, a ZIP of web pages. What is inside it, when EPUB 2 or 3 matters, and how to open one on each device, Kindle included."
date = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "file-formats", "reader-apps"]
topic = "format-guides"
order = 15
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-12-05
review_rounds = 5
+++

A file that ends in `.epub` is an ebook in EPUB (short for ["electronic publication"](https://gutenberg.org/help/bibliographic_record.html)), the open format that the W3C publishes as a standard: a ZIP archive of web pages (the chapters), their style sheets, images and fonts, plus a few files that tell a reading app what is what. Most reading apps and e-readers open it as it is. On a Mac, double-click the file; on an iPhone or an iPad, tap it. It opens in Books, the app that comes with the system ([Apple says so](https://support.apple.com/en-us/108362) in its guide to Pages). On Windows or Linux you install a reader first. On Android, Google Play Books takes the file. A Kobo or a Nook takes it over a USB cable. A Kindle is the exception: it doesn't open EPUB files, and Amazon converts the ones you send it.

## Opening it, device by device

**Mac.** Double-click the file, drag it into your Books library, or choose File › Import in Books. Apple's [Books guide](https://support.apple.com/guide/books/ibkseed72068/mac) says Books imports "many EPUB books", not all of them. To read EPUBs in Readwyn on a Mac instead, see [reading EPUB books on a Mac](/blog/read-epub-on-mac/).

**iPhone and iPad.** Tap the file and it opens in Books. [Adding your own EPUB files to an iPhone or an iPad](/blog/add-epub-to-iphone-or-ipad/) covers the other routes, from a Mac too.

**Windows.** Install a reader: [Microsoft Edge no longer opens EPUB files](https://support.microsoft.com/en-US/edge/download-an-epub-app-to-keep-reading-e-books), a change [reported in August 2019](https://blog.the-ebook-reader.com/2019/08/26/microsoft-dropping-epub-support-on-edge-web-browser/), and Microsoft points to EPUB apps in the Microsoft Store instead. [Thorium Reader](https://www.edrlab.org/software/thorium-reader/), from the Paris non-profit EDRLab, is free, has no ads, runs on Windows 10 and 11 (from the Microsoft Store too), macOS and Linux, and also opens books protected with LCP. Adobe's [Digital Editions](https://www.adobe.com/solutions/ebook/digital-editions.html) is free as well, and it is the app that Kobo's [format page](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) names for books with Adobe DRM, which a shop or a library sends as an `.acsm` file ([what an ACSM file is](/blog/what-is-an-acsm-file/)). calibre's [E-book viewer](https://manual.calibre-ebook.com/viewer.html) runs on Windows, macOS and Linux.

**Linux.** [Foliate](https://johnfactotum.github.io/foliate/) reads EPUB, MOBI, Kindle books, FB2, CBZ and PDF and comes from Flathub, the Snap Store and the packages of Arch, Debian, Fedora and openSUSE; KDE's [Okular](https://okular.kde.org/formats/) opens EPUB too. [Opening an EPUB on Linux](/blog/open-epub-on-linux/) shows how to make one of them the default.

**Android, a Chromebook, or any browser.** Google Play Books, with a Google account, takes EPUB and PDF uploads. On a computer, open your Play Books library, choose "Your books", then "Upload files" ([Google's steps](https://support.google.com/googleplay/answer/11012086?hl=en&co=GENIE.Platform%3DDesktop)). On an Android phone, find the file in your Downloads or Files app, tap "More", then "Open With", and pick "Play Books" or "Upload to Play Books" (unlike a PDF, an EPUB needs no setting turned on first); the book shows up under Library › Uploads ([Google's Android steps](https://support.google.com/googleplay/answer/11012086?hl=en&co=GENIE.Platform%3DAndroid)). The book then appears on your other devices too ([the full walkthrough](/blog/upload-epub-to-google-play-books/)). Kobo's Books app for Android and iOS lists EPUB, EPUB2 and EPUB3 among its formats too ([Kobo's list](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support)).

**Kobo.** [Connect the Kobo by USB](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer), tap "Connect", move the file onto the drive called KOBOeReader, eject it, and unplug: the Kobo shows "Importing content". A Kobo also reads KEPUB, Kobo's own variant of EPUB ([KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/)). If the book doesn't show up, [the causes are in order here](/blog/epub-not-showing-on-kobo/).

**Nook.** Barnes & Noble's [steps for a NOOK GlowLight](https://help.barnesandnoble.com/hc/en-us/articles/5599565083547-NOOK-GlowLight-Devices-Transferring-Files-from-Your-Computer) are the same idea: connect, tap "Connect", copy the EPUB to the drive named NOOK, into the My Files folder, and eject.

**reMarkable.** The tablets read EPUB without DRM; [the details are here](/blog/can-remarkable-read-epub/).

**Kindle.** A Kindle doesn't open an EPUB that you copy to it over a cable. Since 2022, Send to Kindle accepts EPUB files by email, in its apps and on its web page ([Amazon's list of file types](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA)), but Amazon converts each one into a Kindle format on the way ([an AZW3 in The eBook Reader's first test](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/)), so what arrives is a Kindle book, not your EPUB, and the file must be free of DRM.

Over a cable, a Kindle needs the book converted first: an AZW3 for any Kindle from the Kindle Keyboard of 2010 onwards (the Kindle Keyboard and the fourth-generation Kindle after a software update), a MOBI for the first Kindle, the Kindle 2 and the Kindle DX, which [can't read AZW3](https://wiki.mobileread.com/wiki/KF8). The size limits and the reasons a file fails are in [how to send an EPUB to a Kindle](/blog/send-epub-to-kindle/), and the cable route is in [putting an EPUB on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/).

## What is inside the ZIP

The chapters are web pages, so the text normally reflows: you choose the font and the size, and the app breaks the text into pages that fit your screen. The standard also has fixed layouts, where each page is placed exactly, for picture books and comics ([fixed layout or reflowable](/blog/fixed-layout-vs-reflowable/)).

Copy the book, change the extension of the copy from `.epub` to `.zip` and open it, or run `unzip -l book.epub` in a terminal. Project Gutenberg's EPUB 2 of [Meditations](https://www.gutenberg.org/ebooks/2680) by Marcus Aurelius, downloaded in October 2026, holds 27 files. Its EPUB 3 of [Leaves of Grass](https://www.gutenberg.org/ebooks/1322) holds 388. A valid EPUB holds these parts, of which only the CSS, the images, the fonts and `encryption.xml` are optional:

- **`mimetype`.** A 20-byte file that holds `application/epub+zip` and nothing else, not even a line break. The [standard](https://www.w3.org/TR/epub-33/#sec-zip-container-mime) says it must come first in the archive, uncompressed, with no extra field in its ZIP header. So every valid EPUB has the same bytes in the same places: the `PK` that opens any ZIP, the name `mimetype` at byte 30, and `application/epub+zip` at byte 38. A program can tell an EPUB from any other ZIP without unpacking it.
- **`META-INF/container.xml`.** The one file that the `META-INF` folder [must hold](https://www.w3.org/TR/epub-33/#sec-container-metainf-files). It has a single job: its `rootfile` element gives the path of the package file. In both Gutenberg books that path is `OEBPS/content.opf`, but the folder and the name are up to whoever made the book. `META-INF` can also hold `encryption.xml`, which lists encrypted files and any embedded fonts that are [obfuscated](https://www.w3.org/TR/epub-33/#sec-font-obfuscation): the first 1040 bytes of the font are scrambled so that it can't be lifted out and reused as it is, and the standard says plainly that this isn't encryption.
- **The package file (`.opf`).** It has three main parts. The [metadata](https://www.w3.org/TR/epub-33/#sec-pkg-metadata) must give an identifier, a title, a language and, in EPUB 3, one `dcterms:modified` timestamp; the author is optional ([the fields, from Dublin Core](/blog/epub-metadata-dublin-core/)). The [manifest](https://www.w3.org/TR/epub-33/#sec-manifest-elem) lists every file of the book's content with its media type (not `mimetype`, `META-INF` or [the package file itself](https://www.w3.org/publishing/epubcheck/docs/messages/)), and can flag the cover picture with `cover-image`. The [spine](https://www.w3.org/TR/epub-33/#sec-spine-elem) puts chapters in reading order. A spine entry marked `linear="no"`, such as notes or the answers to exercises, belongs to the book but sits outside the main run of text.
- **The chapters.** In EPUB 3 they are [XHTML](https://www.w3.org/TR/epub-33/#sec-xhtml): HTML written in the stricter XML syntax, where every tag must be closed. Gutenberg's EPUB 3 names them `.xhtml`, its EPUB 2 names them `.html`.
- **CSS, images and fonts**, in whatever folders the maker chose. EPUB 3.3's [core media types](https://www.w3.org/TR/epub-33/#sec-core-media-types) are GIF, JPEG, PNG, SVG and WebP for images, and TrueType, OpenType, WOFF and WOFF2 for fonts.
- **The table of contents.** An EPUB 3 has a navigation document, one more XHTML page, which must contain [exactly one](https://www.w3.org/TR/epub-33/#sec-nav-toc) `nav` element of type `toc`. An EPUB 2 has an NCX file (`toc.ncx`) instead. Gutenberg's Leaves of Grass carries both, `toc.xhtml` and `toc.ncx`, so that an older reader still finds the contents.

To put an edited book back together, keep the same rules: `mimetype` first and stored, and every other file either stored or compressed with Deflate, the only [two methods allowed](https://www.w3.org/TR/epub-33/#sec-zip-container-zipreqs). In a terminal, inside the unpacked folder, `zip -X0 ../book-edited.epub mimetype` adds `mimetype` first, stored and with no extra field, and `zip -rX9 ../book-edited.epub META-INF OEBPS` adds the rest with Deflate (name your book's folders, and on a Mac add `-x "*.DS_Store"`). Use a new file name: given an existing archive, `zip` changes it instead of starting afresh. Then [run EPUBCheck](/blog/check-epub-with-epubcheck/) on it, the checker that retailers use.

## Who looks after the format

The current standard is [EPUB 3.3](https://www.w3.org/TR/epub-33/), which calls EPUB "a distribution and interchange format for digital publications and documents". It became a W3C Recommendation on 25 May 2023 and was last republished on 13 January 2026 ([publication history](https://www.w3.org/standards/history/epub-33/)). The next version, [EPUB 3.4](https://www.w3.org/standards/history/epub-34/), was still a Candidate Recommendation Draft on 3 December 2026. The International Digital Publishing Forum (IDPF) wrote EPUB 2 (2007) and EPUB 3 (2011) before it [joined the W3C](https://idpf.org/node/3449) on 30 January 2017; [the history of EPUB](/blog/history-of-epub/) goes back to the Open eBook standard of 1999.

## EPUB 2 or EPUB 3

To see which one you have, open the `.opf` file and read the `version` attribute of its first element, `<package>`. An EPUB 2 says `2.0`, also for the 2.0.1 revision ([OPF 2.0.1](https://idpf.org/epub/20/spec/OPF_2.0.1_draft.htm), section 1.4.1.2). An EPUB 3 says `3.0`, and [EPUB 3.3 requires](https://www.w3.org/TR/epub-33/#attrdef-package-version) that value, so a book made to 3.3 says `3.0` too.

For a reader, the difference shows in what a book can contain. The IDPF's [list of changes](https://idpf.org/epub/30/spec/epub30-changes.html) in EPUB 3.0 moved the chapters from XHTML 1.1 to the HTML5 of the day, made reading apps support embedded OpenType and WOFF fonts, and added MathML for equations, HTML audio and video, optional scripting, and Media Overlays, which sync the text with a recorded narration. Fixed layouts got an [IDPF document](https://idpf.org/epub/fxl/) of their own in March 2012 and joined the main standard in EPUB 3.0.1 in 2014 ([EPUB 3.3 overview](https://www.w3.org/TR/epub-overview-33/#epub301)).

What an older reader does with an EPUB 3 depends on the reader, and on how the book was made:

- **A current app or e-reader** reads both versions. Kobo's [list of formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) names EPUB, EPUB2 and EPUB3 for its e-readers and its apps, and EDRLab lists EPUB 2, EPUB 3 and EPUB 3 fixed layouts for [Thorium Reader](https://www.edrlab.org/software/thorium-reader/).
- **A reader that knows only EPUB 2** can still open an EPUB 3 that kept the old parts. EPUB 3.3 keeps the NCX, the `guide` element and the old cover `meta` as [legacy features](https://www.w3.org/TR/epub-33/#sec-pkg-legacy-intro), "to allow EPUB creators to author content that can function, to some degree" on such a reader. A book without an NCX may open with no table of contents there. The same standard also says that such readers "are now rare".
- **Audio and video** fall back. An EPUB 2 reader doesn't know the HTML `audio` and `video` elements, so it shows the text that the maker put inside them [instead](https://www.w3.org/TR/epub-33/#sec-fallbacks-audio).
- **Some old devices can't take EPUB 3 at all.** Kobo's page makes one exception to its list: the Kobo Original and the Kobo Wi Fi don't support EPUB3. Project Gutenberg offers an "EPUB (older e-readers)" download, which is EPUB 2, ["for older eBook readers or software that cannot use EPUB3"](https://gutenberg.org/help/bibliographic_record.html), next to the EPUB 3 that it marks as recommended for most devices ([Meditations](https://www.gutenberg.org/ebooks/2680) shows both).

So if a site offers both, take the EPUB 3, unless your device is one of those old ones. If you only have the EPUB 2, it reads in any current app. Readwyn, the ebook app this site is about, reads one through an EPUB 3 copy that it makes when you add the file: it keeps your file unchanged in its library and reads the copy, with the same text and the same file paths, so a highlight in one points to the same words in the other. A file with DRM isn't converted.

## When it won't open

Check for DRM first. An EPUB from a shop or a library can be locked, and then only an app that the lock allows will open it. If what you downloaded is a small `.acsm` file, that isn't the book: it's [a licence ticket for Adobe's software](/blog/what-is-an-acsm-file/), and the book it fetches has DRM. A locked EPUB still unzips, so look in `META-INF` for `encryption.xml` and read what it encrypts: [telling whether an EPUB has DRM](/blog/tell-if-epub-has-drm/) shows how.

If a double-click opens the file in the wrong app, right-click it and pick a reading app under "Open With". On a Mac, to change it for every EPUB, select the file, choose File › Get Info, pick the app under "Open with", and click "Change All" ([Apple's steps](https://support.apple.com/guide/mac-help/mh35597/mac)). On Windows, go to Settings › Apps › Default apps, type `.epub` under "Set a default for a file type or link type", and pick the reader ([Microsoft's steps](https://support.microsoft.com/en-us/windows/change-default-apps-in-windows-e5d82cad-17d1-c53b-3505-f10a32e1894d)). If the book isn't locked and still won't open anywhere, it may be damaged, for example by a download that stopped early. [Repairing a corrupt EPUB](/blog/repair-corrupt-epub/) shows how to find the fault, and EPUBCheck names it.
