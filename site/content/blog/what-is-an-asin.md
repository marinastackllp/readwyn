+++
title = "What is an ASIN, and how does it differ from an ISBN?"
description = "An ASIN is Amazon's 10-character code for one product. A printed book's ASIN is often its ISBN-10; a Kindle edition gets its own B0 code. Where to find it, and what it does."
date = 2026-11-11
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["metadata", "kindle", "publishing"]
topic = "collections"
order = 5
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
go_live_at = "2026-11-11T00:00:00Z"
+++

An ASIN (Amazon Standard Identification Number) is Amazon's own catalogue number: a [10-character code of letters and digits](https://sell.amazon.com/blog/what-is-an-asin) that Amazon gives every product in its store. An ISBN belongs to the whole book trade. A publisher gets it from its national agency, and it names [the specific title, edition and format](https://www.isbn-international.org/content/what-isbn/10), so a paperback and an EPUB of one text have different ISBNs. The two meet in printed books: a book with a 10-digit ISBN usually has that ISBN as its ASIN. A Kindle edition gets an ASIN of Amazon's own, which typically starts with “B0”, whether or not the ebook has an ISBN.

## Finding a book's ASIN

On Amazon's site, the ASIN is the part of the address [after “/dp/”](https://sell.amazon.com/blog/what-is-an-asin), and the “Product details” list further down the page gives it again. Audible's pages carry an ASIN too, at the end of the address, as in `audible.com/pd/Atomic-Habits-Audiobook/B07J1PK5Q7`. When we looked on 5 December 2026, the Kindle edition of Orwell's *1984* from Orwell Classics showed “ASIN: B0C7PQ26QB”, and the Signet paperback sat at `amazon.com/dp/0451524934`, its ISBN-10. Copy the number from the ASIN line or the address, not from the ISBN fields: the same paperback page, on amazon.com and on amazon.co.uk, gave the 13-digit 9780451524935 in the field labelled ISBN-10.

If you only have the 13-digit ISBN, search Amazon for it. Amazon's FAQ for its Associates on the switch to 13-digit ISBNs ([the Internet Archive's copy from 2016](http://web.archive.org/web/20160413195026/https://affiliate-program.amazon.com/gp/associates/help/t5/a16)) says to look the ASIN up that way rather than with a converter.

On an e-ink Kindle connected by USB, look in the `documents` folder: a book bought from the store can carry its ASIN at the end of its file name. MobileRead's [page on the KFX format](https://wiki.mobileread.com/wiki/KFX) shows one from a Paperwhite 2, `Perfect State (Kindle Single)_B00UZSTXL4.kfx`, with a `.sdr` folder of the same name beside it ([what those folders hold](/blog/kindle-sdr-folders-and-mbp-files/)). On a Mac, a Kindle Scribe or a Kindle released in 2024 or later needs a separate app to open its files, such as Amazon's [Send to Kindle app](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) with its USB File Manager.

A Kindle ASIN often works in every store: the Orwell Classics *1984* is B0C7PQ26QB on amazon.com and on amazon.co.uk. But a book with a different publisher in each territory has a separate Kindle edition, and a separate ASIN, in each store. Brad Stone's *Amazon Unbound* is published by Simon & Schuster in the United States and by Simon & Schuster UK in Britain. The US Kindle edition is B08TB1TP7H, and the British one, sold on amazon.co.uk, is B08TB4H4W6. The US code gave “Page Not Found” on the British store. The hardcover kept one ASIN, 1982132612, in both. If a code from another store fails, search by title.

## Why a printed book's ASIN is often its ISBN

When Amazon sold only books, its catalogue was keyed on the ISBN, then 10 digits long. Rebecca Allen, an Amazon engineer from 1996 to 1998, has told [the story behind ASINs](https://inventlikeanowner.com/blog/the-story-behind-asins-amazon-standard-identification-numbers/): when other products arrived, she proposed a key of the same length and the same characters, so that an ISBN stayed a legal ASIN. That kept the risk down, though a lot of code still had to change at once. A book with an ISBN kept it as its ASIN. Everything else got a number in base 36 (the digits and the 26 capital letters), counting from B000000000.

The 13-digit ISBN broke that link. [Since 1 January 2007](https://www.isbn-international.org/content/what-isbn/10) every ISBN has 13 digits and starts with 978 or 979. The Associates FAQ gave *The Great Gatsby*, ISBN 0743273567, at `amazon.com/dp/0743273567`, said that Amazon would keep its ASINs at 10 characters, and warned that a 979 ISBN has no 10-digit equivalent, so a future book's ASIN would differ from its ISBN. A 978 number does have a 10-digit form, but its last digit is worked out again, so the ending usually changes ([how the two check digits work](/blog/check-isbn-is-valid/)). The International ISBN Agency [announced in November 2019](https://www.isbn-international.org/node/331) that the US agency would start giving out 979 numbers in early 2020, and that converting one to 10 digits leads to duplicated ISBNs and orders for the wrong book.

## Does a Kindle edition have an ISBN?

Sometimes. Kindle Direct Publishing makes it optional: [eBooks and low-content books are the only formats](https://kdp.amazon.com/en_US/help/topic/G201834170) where an ISBN isn't required. A publisher that does give its ebook an ISBN may see it on the Kindle page. The US Kindle edition of *Amazon Unbound* lists ISBN-13 978-1982132637, which NetGalley's catalogue gives as [the ebook's own ISBN](https://www.netgalley.com/catalog/book/226337), and the British one lists 978-1398500983. The Orwell Classics *1984* lists 978-1916700147. In each case the ASIN is a B0 code, not the ISBN. [Does an ebook need its own ISBN?](/blog/isbn-for-ebooks/) covers who requires one and what it costs.

| | ASIN | ISBN |
|---|---|---|
| Who gives it | Amazon | The publisher, through its national ISBN agency |
| What it names | One product in Amazon's stores; a Kindle edition can have another code in another country | One title, in one edition and one format |
| Form | 10 characters: capital letters and digits | 13 digits since 2007, starting 978 or 979 |
| Kindle edition | Always has one | Optional |

## The ASIN inside a Kindle file

A MOBI or AZW3 file can carry both numbers in its header. The [MobileRead wiki's MOBI page](https://wiki.mobileread.com/wiki/MOBI) lists EXTH record 104 for the ISBN, 113 for the ASIN, and 501 for the content type: `EBOK` for an ebook, `PDOC` for a personal document, `EBSP` for a sample. The same page notes that a Kindle Paperwhite labels a book “Personal” if record 113 is missing.

The ASIN and the content type together are why sideloaded books lose their covers. calibre's [FAQ](https://manual.calibre-ebook.com/faq.html) explains that unless a file is marked as a personal document, Amazon's software takes it for a store book and tries to download its cover from Amazon's servers. On an e-ink Kindle the cover shows for a moment, then a generic one replaces it. On MobileRead's forum, a user explained in December 2013 that the thumbnail is [a file named after the ASIN](https://www.mobileread.com/forums/showthread.php?p=2720533), `thumbnail_` plus the ASIN plus `_EBOK_portrait.jpg`, in `system/thumbnails`, and another noted in 2015 that a Kindle [shows whatever cover matches the ASIN](https://www.mobileread.com/forums/showthread.php?p=3094308), even one from another book.

The ASIN of a home-made file need not be Amazon's at all: the four calibre-made books on the Kindle that Readwyn is tested against hold calibre's own ID for each book, a UUID, in the ASIN field, marked `EBOK`. One fix is to copy a thumbnail file into `system/thumbnails` yourself, after the book, as [Standard Ebooks tells its readers to](https://standardebooks.org/help/how-to-use-our-ebooks#kindle-method-1) (the `system` folder can be hidden on a computer). [Putting an EPUB on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/) gives the steps, calibre's workaround, and what changes on the Colorsoft.

A book sent with Send to Kindle avoids the problem, because it [arrives as a personal document](/blog/send-epub-to-kindle/), not a store book: calibre's FAQ notes that Amazon marks a file sent by email that way.

Readwyn reads the ASIN in the header on a Kindle that the Mac mounts as a drive ([not every Kindle does](/blog/kindle-not-showing-up-on-mac/)). A book that Readwyn sends to a Kindle carries no ASIN at all, only its content type `EBOK`. Readwyn matches each [Vocabulary Builder](/blog/kindle-vocabulary-builder-on-mac/) word to its book by the unique ID in the header, else the ASIN, else the title.

## For authors on KDP

You don't apply for an ASIN: Amazon gives one when a new product page is made, and a seller of an item that is already in the store uses its existing ASIN ([Amazon's guide for sellers](https://sell.amazon.com/blog/what-is-an-asin)). The [KDP Bookshelf](https://kdp.amazon.com/en_US/help/topic/G200672810) shows the ASIN and the ISBN of each title you publish. Hover over “View on Amazon” beside the title for a link to each store that you published in. A new book can take [up to 72 hours](https://kdp.amazon.com/en_US/help/topic/GPYDJ3SECAVVPNVG) to appear in Amazon's search, so that link is the quicker way to your ASIN.

An ASIN means nothing outside Amazon: bookshops, libraries and other stores order and list a book by its [ISBN](https://www.isbn-international.org/content/what-isbn/10). A Kindle-only ebook can do without one; a paperback or a hardcover can't, and KDP [offers a free one](https://kdp.amazon.com/en_US/help/topic/GTJ8LBXL6Z4WV5QX) for print only. Its imprint shows as “Independently published”, and it [can't be used outside KDP](https://kdp.amazon.com/en_US/help/topic/G201834170).

The formats of one book join on one product page by themselves, about a week after each goes live, when details such as the title, subtitle, author, series, language and edition match. If they don't join, KDP Support asks for [the eBook ASIN and the 10-digit ISBN](https://kdp.amazon.com/en_US/help/topic/GTQGN866DSS6XBD2) of the paperback or hardcover: the ebook is known by Amazon's number, the print book by its ISBN.
