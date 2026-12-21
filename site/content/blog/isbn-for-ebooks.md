+++
title = "Does an ebook need its own ISBN?"
description = "Kindle and Apple Books sell ebooks without an ISBN, but an ebook that has one needs its own number, apart from the paperback and from each other format."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["publishing", "metadata"]
topic = "making"
order = 5
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-02
review_rounds = 5
+++

Not to sell it through Amazon or Apple: both take ebooks without one. If you do give an ebook an ISBN, though, the number is the ebook's alone, never the paperback's. Kindle Direct Publishing's help says that for eBooks [an ISBN is optional](https://kdp.amazon.com/en_US/help/topic/G201834170), and Amazon gives every book an ASIN, its own number, whether or not it has an ISBN. Apple's Pages guide says you [don't need an ISBN-13 to publish to Apple Books](https://support.apple.com/guide/pages/tan229f2ef0c/mac), though if you have one, enter it on the first submission: the same guide says that's the only time you can.

The rule against sharing comes from the International ISBN Agency. An ISBN names one title in one edition and one format, so a paperback, an EPUB and a PDF of the same text [should each be identified separately](https://www.isbn-international.org/content/what-isbn/10).

The agency's [guidelines for e-books](https://www.isbn-international.org/content/guidelines-assignment-e-books/26) use the Kindle as their example of a version that can go without. Only Amazon sells the Kindle format, so with one source of supply the retailer doesn't need an ISBN. A publisher who assigns one anyway must keep it unique to the Kindle version. Even one format can need several numbers. Two EPUBs of one book count as separate products if their DRM gives different usage rights, for instance one that allows printing and one that doesn't. A version with unobtrusive “social” DRM, which enforces no usage constraints, needn't get a number apart from the version with no DRM at all. Editions with colour and with greyscale images are different products, but a colour edition read on a greyscale screen is the same product. A master file sent to a conversion service gets no ISBN unless the public can also get it in exactly that form, same format and no DRM; each version the service makes from it gets its own.

In the UK there's no law that a book must have one, as the [Nielsen UK ISBN Store](https://www.nielsenisbnstore.com/Home/Isbn) points out, but booksellers and libraries order and list books by it. Nor does it protect the text: the International ISBN Agency says the number is only an identifier and [gives no legal or copyright protection](https://www.isbn-international.org/content/what-isbn/10).

Since [1 January 2007](https://www.isbn-international.org/content/what-isbn/10) every ISBN has 13 digits and starts with 978 or 979. Inside an EPUB it goes in `dc:identifier`, next to the title, the author and the rest of the [Dublin Core metadata](/blog/epub-metadata-dublin-core/). [EPUB 3.3](https://www.w3.org/TR/epub-33/) requires that element in every book but names a UUID and a DOI as examples alongside the ISBN, so an EPUB with no ISBN at all is still a valid file.

What a number costs depends on where you live. As of November 2026, [Nielsen](https://www.nielsenisbnstore.com/Home/Isbn), which sells to publishers in the UK, Ireland and the British Overseas Territories, charges £93 for one ISBN, £174 for ten and £387 for a hundred, VAT included. In Canada, [Library and Archives Canada](https://www.canada.ca/en/library-archives/services/publishers/isbn/about.html) gives free ISBNs for ebooks as well as print to eligible publishers: a self-publishing author must be physically in Canada and must declare that a human wrote the book. KDP's own free ISBNs are for [paperbacks and hardcovers only](https://kdp.amazon.com/en_US/help/topic/G201834170), so an ebook on Amazon that should carry one needs a number from the national agency.
