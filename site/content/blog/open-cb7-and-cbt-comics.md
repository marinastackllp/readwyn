+++
title = "How to open CB7 and CBT comic archives"
description = "Readwyn opens CB7 and CBT comics on a Mac: how it spots each format, the reading copy it makes when you add one, and what it sends to a Kobo."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["comics", "reading", "kobo"]
topic = "comics"
order = 52
share = "mac-comic-book"
share_alt = "The book screen of a comic in Readwyn, with its page count, its progress, and Continue reading"
reviewed = 2026-11-01
review_rounds = 5
+++

A CB7 is a comic packed with 7-Zip, and a CBT is one packed with TAR. Add either to Readwyn on a Mac and it opens in the same page reader as a [CBZ](/blog/read-cbz-comics-on-mac/), which keeps your progress and reading time. The archive you added stays untouched as the book's only file.

## How Readwyn tells them apart

It goes by the bytes, not the extension. The 7-Zip signature at the very start marks a CB7, and `ustar` at byte 257 (where a TAR header puts it) marks a CBT. A CB7 opens if its entries use LZMA or LZMA2, or aren't compressed at all. Inside either kind, the pages are JPEG, PNG, GIF, or WebP images.

CBR, the RAR version, isn't supported.

## The reading copy

When you add a CB7 or CBT, Readwyn writes a reading copy into the library's cache. It's a ZIP that holds every page under its own name, in reading order, with the image bytes unchanged. The page reader works from that copy, so opening the comic never means unpacking the archive again. A calibre import brings these comics across with the rest of the library and makes their copies in the same job, so the first open doesn't wait either.

That first pass still has to read the whole archive. An 80 MB solid LZMA2 CB7 took 0.87 s to scan with the decoder's usual number of threads, and 1.9 s on a single thread. For a CB7, the [16 GiB cap](/blog/comic-with-corrupt-page/) on how much an archive may unpack to counts every entry, not only the pages, since each pass has to unpack all of them.

If the cache is cleared, Readwyn makes the copy again the next time it needs it.

## On a Kobo

“Send to device” sends the reading copy. The Kobo gets a CBZ, which it opens natively, and the page images in it are byte for byte the ones in your CB7 or CBT.
