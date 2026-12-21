+++
title = "What are EPUB Media Overlays, and which apps play the read-along audio?"
description = "Media Overlays tie a recorded narration to the text of an EPUB 3 book, phrase by phrase. How they work, which audio they use, and which apps play them."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "listening", "file-formats", "accessibility"]
topic = "format-guides"
order = 19
share = "mac-reader-listening"
share_alt = "A page of Middlemarch in the Readwyn reader, with the player bar of Listen floating under the text and the spoken word marked in the accent colour"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

Media Overlays are the part of EPUB 3 that ties a recorded narration to the text of the book. Each phrase or sentence of a chapter is paired with a start and an end time in an audio file, so a reading app can play the recording and mark the words on the page as the narrator says them. The apps that play them as of November 2026 include Apple Books (which calls the feature Read Aloud and plays it only in fixed-layout books), Kobo's apps for iPhone and iPad (and its Android app, for fixed-layout books only), Google Play Books, and Thorium Reader on Windows, macOS and Linux. A Kobo e-reader doesn't, and neither does the Kobo desktop app.

## Inside the book

The narration doesn't live in the chapter files. It lives in separate files, usually with the extension .smil, written in a cut-down version of SMIL 3.0, the W3C's language for timing multimedia. The building block is a `par` element (“parallel”) with two children: a `text` element that points at a piece of the chapter by its id, and an `audio` element that points at a sound file with a `clipBegin` and a `clipEnd`. The [EPUB 3.0 Media Overlays specification](https://idpf.org/epub/30/spec/epub30-mediaoverlays.html) of 11 October 2011 gives this as its first example: `chapter1.xhtml#sentence1` plays from 23 seconds to 30 seconds of `chapter1_audio.mp3`. A run of these pairs is the whole chapter, in reading order, and `seq` elements group them into sections, asides, headers and footnotes.

The package file joins things up. The manifest entry of each chapter carries a `media-overlay` attribute naming its SMIL file, which must have the media type `application/smil+xml`. The [current specification, EPUB 3.3](https://www.w3.org/TR/epub-33/#sec-media-overlays), also requires the running time of the whole book and of each overlay file (`media:duration`), and lets the publisher name the narrator (`media:narrator`) and give the CSS classes that the app puts on the phrase that is playing (`media:active-class`) and on the whole document while playback runs (`media:playback-active-class`).

How closely the mark follows the voice depends on the markup. If the finest unit the publisher tagged is the paragraph, the app can only mark paragraphs; wrap each sentence or phrase in its own `span` and the timing gets finer, at the cost of bigger SMIL files. [Apple's guide for publishers](https://help.apple.com/itc/booksassetguide/en.lproj/static.html) describes books highlighted word by word, sentence by sentence, or not at all.

Two more details matter to listeners. A `par` can leave out its audio, in which case the app may speak that text with a synthetic voice instead. And the publisher can tag parts of the overlay by type, so an app can let the reader switch off footnotes, endnotes or page-number announcements, or jump out of a table, a list or a figure halfway through. The specification calls these skippability and escapability.

## A narrated book, not an audiobook

EPUB 3.3 says it outright: Media Overlays “are not an equivalent to audiobooks”. An audiobook is audio first, with text sometimes added; a book with overlays is a text that also happens to carry a recording of itself. The idea comes from the talking books of the [DAISY standard](/blog/what-is-daisy-format/): Matt Garrish's [Accessible EPUB 3](https://github.com/IDPF/epub3-samples/tree/master/30/accessible_epub_3) (O'Reilly, 2012) calls overlays “a new evolution of the DAISY standard”, and both editors of the 2011 specification worked at the DAISY Consortium. EPUB 3.3 names other readers too: anyone who has difficulty following the text of a traditional book, and language learners.

Support is [recommended, not required](https://www.w3.org/TR/epub-rs-33/#sec-media-overlays): a reading system without it renders the book as if the overlays weren't there, so you never get a broken book, only a silent one.

## Which audio it can use

An overlay can point only at audio in one of EPUB's [core media types](https://www.w3.org/TR/epub-33/#sec-core-media-types), the formats that every reading system that plays audio has to support: MP3, AAC LC in an MP4 container, and Opus in an Ogg container. Opus came last. The change log of EPUB 3.3 records that it was added on 12 October 2020 “with a warning that it is still subject to review depending on support in Mac/iOS”. Shops can be stricter than the standard: [Kobo's guide for publishers](https://github.com/kobolabs/epub-spec#kobo-supports-smil) wants AAC LC at 256 kbps, encoded with Apple's iTunes encoder.

## The apps

**Apple Books.** Apple calls the feature Read Aloud and, in its [Asset Guide](https://help.apple.com/itc/booksassetguide/en.lproj/static.html), says it works “only in fixed-layout books”, the kind with a set page design ([what fixed layout means](/blog/fixed-layout-vs-reflowable/)). On a Mac, [Apple's Books guide](https://support.apple.com/guide/books/ibks5f526382/mac) says to click the Play button in the toolbar at the top of the book, then use the pop-up menu next to it to choose how the pages turn.

**Kobo.** The [support grid](https://github.com/kobolabs/epub-spec#support-grid) of Kobo's publishing specification marks SMIL “Y” for Android and iOS and “N” for eInk and Desktop. Within that, the type of book matters: fixed-layout read-along works on Android and iOS, while “SMIL for reflowable content is supported on iOS but is not supported on the Android, EPD, Desktop or Windows platforms”. Kobo also lists limits of the Android app, among them no highlighting of SVG text and no custom highlight colours.

**Google Play Books.** Google's [EPUB page for publishers](https://support.google.com/books/partner/answer/3316879) ticks Media overlays among the EPUB 3 features it takes, with the caveat that individual features may not work on every platform where Play Books runs. Its [European Accessibility Act FAQ](https://support.google.com/books/partner/answer/16349906) calls the result “Read & Listen” and says it's most often found in children's titles.

**Thorium Reader.** The free, open-source reader from EDRLab lists [Media Overlays support](https://www.edrlab.org/software/thorium-reader/) and runs on Windows 10 and 11, macOS and Linux.

Readwyn plays overlays too, on the Mac and on Linux. The narration plays from WAVE, MP3, or AAC in MP4 files with the same player bar as its synthetic voices, the page follows along, and the part being read gets the accent colour. A book whose narration is in another format, such as Opus in Ogg, is read with a voice instead.
