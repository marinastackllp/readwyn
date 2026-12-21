+++
title = "How many books fit on an e-reader?"
description = "A 16 GB Kindle or Kobo holds roughly 10,000 plain novels but only hundreds of illustrated books, going by the makers' sums and real file sizes."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["hardware", "kindle", "kobo", "organizing"]
topic = "collections"
order = 3
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-02
review_rounds = 5
+++

Kobo says the 16 GB in its 6-inch Clara BW lets you carry “up to 12,000 eBooks or 75 Kobo Audiobooks”, and a footnote on [the product page](https://ereader.kobo.com/en-ww/products/kobo-clara-bw) shows the working: a gigabyte counted as a billion bytes, and about 1.3 MB per book. That's a fair figure for novels. A 16 GB Kindle or Kobo has room for something like ten thousand plain novels, more if they're short ones, and the count drops to the hundreds once the books are full of pictures.

## The makers' sums

Sixteen billion bytes divided by 1.3 MB comes to about 12,300, which Kobo rounds down. The same rate runs through its range: in November 2026 the 32 GB [Libra Colour](https://ereader.kobo.com/en-ww/products/kobo-libra-colour) is sold for up to 24,000 ebooks or 150 audiobooks. For audiobooks the footnote assumes 6.5 hours a title at 28.8 MB an hour. That's about 187 MB a book, a bitrate of 64 kilobits a second, and as much space as some 144 ebooks.

Amazon doesn't print its arithmetic. When it announced its new Kindle line on 16 October 2024, it gave the basic Kindle and the Paperwhite [16 GB each](https://press.aboutamazon.com/2024/10/amazon-launches-entirely-new-kindle-lineup-including-reimagined-kindle-scribe-and-first-ever-color-kindle) and said only that this held thousands of books. Its early press releases were more precise. The first Kindle of November 2007 [stored more than 200 titles](https://press.aboutamazon.com/2007/11/introducing-amazon-kindle), and the Kindle 2 of February 2009 had [2 GB for more than 1,500 books](https://press.aboutamazon.com/2009/2/introducing-amazon-kindle-2). At the launch, TidBITS put the space for books at [1.4 GB on the Kindle 2](https://tidbits.com/2009/02/09/amazon-announces-kindle-2-ebook-reader/), against about 180 MB on the first model. Both work out to roughly 0.9 MB a book, a little under the size Kobo assumes now.

## What real ebooks weigh

Project Gutenberg prints the size of every download, and as of November 2026 a novel of ordinary length comes in well under Kobo's 1.3 MB. The EPUB 3 of [Frankenstein](https://www.gutenberg.org/ebooks/84) is 430 kB. [War and Peace](https://www.gutenberg.org/ebooks/2600) goes over it, at 1.7 MB. At those sizes a 16 GB reader would take about 37,000 copies of Shelley's novel or 9,400 of Tolstoy's. The Kindle (KF8) files of the same two books are larger, at 535 kB and 2.4 MB.

Text squeezes down well. War and Peace is 3.2 MB as plain text but 1.7 MB as an EPUB, because an EPUB is a ZIP archive and the standard lets the files inside it be [compressed with Deflate](https://www.w3.org/TR/epub-33/#sec-zip-container-zipreqs).

Pictures change the sums. Gutenberg's [Pride and Prejudice](https://www.gutenberg.org/ebooks/1342) is 595 kB without its images and 23.7 MB with them, so the illustrated file would fit on a 16 GB reader only about 675 times. [The Tale of Peter Rabbit](https://www.gutenberg.org/ebooks/14838) is 70 kB as an EPUB without its pictures and 1.4 MB as the picture book, twenty times the size. A comic, with a picture on every page, behaves like the illustrated Austen and not like Tolstoy. [Why some ebook files are so large](/blog/why-ebook-files-are-large/) looks at where those bytes sit inside the file.

## Why 16 GB shows up as less

Connect a new e-reader to a computer and you may see less space than the box promised, before you've added a single book. Makers count a gigabyte as a billion bytes, but some software counts it as 1,073,741,824 bytes. [Apple's page on storage capacity](https://support.apple.com/en-us/102119) names iOS 10 and earlier, and OS X Leopard and earlier, as systems that reported space in binary units. Sixteen billion bytes comes to 14.9 of those. Apple adds that the operating system takes its own share, and both Kobo footnotes end on the same point (some storage is used by software) without saying how much.

For planning, go by the free space the device reports (for a Kobo, Readwyn's Sync screen gives it on one line with the number of books already on the device). Divide that by 1.3 MB for a rough count of the novels still to come, or by about 24 MB if they're illustrated like Gutenberg's Austen.
