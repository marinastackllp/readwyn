+++
title = "What size should an ebook cover be?"
description = "The cover sizes that Amazon KDP, Apple Books, Kobo Writing Life and Google Play Books ask for, and one master size that suits all four with a crop for Kobo."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["publishing", "metadata"]
topic = "making"
order = 4
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-02
review_rounds = 5
+++

Make it 1,600 pixels wide and 2,560 pixels tall. That's the size Amazon's [cover image guidelines for Kindle Direct Publishing](https://kdp.amazon.com/en_US/help/topic/G6GTK3T3NUHKLEFX) recommend, a height 1.6 times the width, and the same file clears the minimums of Apple Books and Google Play Books as well. Kobo is the one store that asks for a different shape, so a cover made for all four needs a little thought about cropping.

## What each store asks for

The four stores state their rules in different terms: Amazon counts the longest side, Apple the shortest, and Kobo gives a ratio and leaves the pixel count to a partner store. This is how their help pages read on 1 November 2026 (Kobo's was last changed in July 2026):

| Store | Smallest accepted | Recommended | Shape | Files |
|---|---|---|---|---|
| Amazon KDP | 500 px on the longest side | 1,600 × 2,560 px | Not fixed; aspect ratio up to 500:1 | JPEG (preferred), PNG, GIF, TIFF; up to 50 MB and 10,000 px a side |
| Apple Books | 1,400 px on the shorter side | No size given | Not stated | JPEG or PNG, RGB |
| Kobo Writing Life | Not given for Kobo's own store; 500 × 500 px for its partner Bol | Width three quarters of the height | 3:4, portrait | JPG or PNG; up to 5 MB |
| Google Play Books | 640 px | No size given | Not stated | JPEG, PNG, TIFF or PDF; up to 7,200 px a side |

Amazon's limits are loose: KDP takes anything from 500 pixels up, but it shows a warning at upload for a cover smaller than 2,560 × 1,600 and asks you not to stretch a small image to reach that size. Apple's [asset guide](https://help.apple.com/itc/booksassetguide/en.lproj/itc1bda991ba.html) says the same about enlarging, and adds that it rejects images that are excessively blurry or pixelated. Google's figures come from its [book file guidelines](https://support.google.com/books/partner/answer/3424254?hl=en-GB); the same page gives audiobook covers a different rule (at least 1,024 pixels and preferably square), which is easy to mix up with the ebook one.

Kobo's [cover image tips](https://kobowritinglife.zendesk.com/hc/en-us/articles/360059385711) explain its ratio by the hardware: the screens of its devices are 3:4, so the cover should be too. At 1,600 pixels wide, that's 2,133 tall, which is 427 pixels shorter than the Amazon size. The practical answer is one master at 1,600 × 2,560 for Amazon, Apple and Google, and a copy for Kobo with about 213 pixels trimmed from the top and from the bottom. If the title and the author's name stay clear of those two bands, the Kobo copy loses only background. Both sizes also meet the only pixel limits on Kobo's page, which are for its partner store Bol: 500 to 6,000 pixels a side.

## DPI and colour

Three of the stores also give a figure in dots per inch, a measure that matters for print far more than for a screen. It's 300 in each case: the [KDP recommendation](https://kdp.amazon.com/en_US/help/topic/G6GTK3T3NUHKLEFX), Apple's rule of thumb, and Kobo's best, though Kobo takes files as low as 72 DPI too. (Google sets a 72 DPI minimum only for audiobook covers.) The DPI figure is a note stored in the file; how sharp the cover looks on a screen depends on its pixel count. On colour, Apple requires RGB, and Amazon accepts CMYK but converts it to RGB itself.

## The cover inside the book

The image you upload to the store is the marketing cover, the one on the product page. The book file carries its own copy. In an EPUB 3 file, the cover is the one image in the package that has the [`cover-image` property](https://www.w3.org/TR/epub-33/#sec-cover-image); the standard recommends setting it and allows only one. Google won't take an EPUB [without the front cover image inside it](https://support.google.com/books/partner/answer/3424254?hl=en-GB). [Apple's limits](https://help.apple.com/itc/booksassetguide/en.lproj/itc1bda991ba.html) for the inner copy are tighter than for the marketing one: interior images, the in-book cover included, may have at most 5.6 million pixels. A 1,600 × 2,560 cover has about 4.1 million and fits; a 2,000 × 3,200 cover has 6.4 million and doesn't. A book whose internal cover is too small fails [Amazon's quality checks](https://kdp.amazon.com/en_US/help/topic/G6GTK3T3NUHKLEFX); the image should fill at least half of the space it gets. (For more on where the cover sits in the file, see [what is inside an EPUB file](/blog/what-is-an-epub-file/#what-is-inside-the-zip), and for Amazon's other upload rules, [Kindle Direct Publishing file formats](/blog/kindle-direct-publishing-file-formats/).)

## Covers as thumbnails

Stores also show every cover as a small thumbnail beside the title in a list, and that's where a cover made for a full page can go wrong. Pictures of 3D box sets suffer on Kobo's site: the blank space around the boxes makes the cover look smaller, so its [tips](https://kobowritinglife.zendesk.com/hc/en-us/articles/360059385711) ask for a flat 2D image instead. Google lets you upload the cover as a separate file even when the EPUB already contains one, and it [draws the thumbnail](https://support.google.com/books/partner/answer/3424254?hl=en-GB) from that file, so the two can differ. A white or very pale cover seems to vanish against the white page around it. KDP's guidelines suggest [a grey border of 3 or 4 pixels](https://kdp.amazon.com/en_US/help/topic/G6GTK3T3NUHKLEFX) for one, so the cover keeps an edge.
