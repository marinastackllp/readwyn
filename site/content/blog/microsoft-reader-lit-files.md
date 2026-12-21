+++
title = "What was Microsoft Reader, and can you still open a .lit file?"
description = "Microsoft Reader was Microsoft's free ebook app from 2000 to 2012. Its .lit files can still be converted, unless the shop sold them copy-protected."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["file-formats", "history", "drm"]
topic = "format-guides"
order = 3
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-02
review_rounds = 5
+++

You can still turn a .lit book into an EPUB, though Microsoft Reader, the free Windows and Pocket PC program the format was made for, has been gone since 2012. calibre's [FAQ](https://manual.calibre-ebook.com/faq.html), as it stands in November 2026, lists LIT among the input formats of its converter and EPUB among the outputs. That holds for an unprotected file. A copy-protected (Owner Exclusive) book opens only in a copy of Reader activated with its buyer's account, and Microsoft said it would give no way to move such books to another app.

Reader was shown at CES in January 2000, and Microsoft's [press release](https://news.microsoft.com/2000/01/06/microsoft-announces-reader-with-cleartype-for-new-pocket-pcs/) called it the first product to include ClearType, a way of drawing text on LCD screens that came out of Microsoft Research. Later, Microsoft's own [FAQ](https://web.archive.org/web/20120106070110/http://www.microsoft.com/reader/info/support/faq/general.aspx) claimed ClearType improved resolution on LCD screens by up to 300 percent. After a few months preinstalled on Pocket PCs, Reader reached Windows as a free download that August, together with an add-in for Word 2000, “Read in Microsoft Reader”, that saved a document as a Reader file ([Microsoft, August 2000](https://news.microsoft.com/2000/08/08/microsoft-brings-ebooks-to-windows-users-with-the-free-availability-of-microsoft-reader/)). The same release names Barnes & Noble.com as the first online bookshop to sell commercial titles for it. When Amazon opened its own ebook store that November with more than a thousand titles, its [announcement](https://press.aboutamazon.com/2000/11/amazon-com-launches-e-books-store-offering-unique-and-exclusive-content-to-customers) named only one format: Microsoft Reader.

The file itself is a container from Microsoft's HTML Help family, a close relative of the .chm format of old Windows help files. The National Archives' PRONOM registry [identifies a .lit file](https://pronom.nationalarchives.gov.uk/fmt/867) by its first eight bytes, which spell `ITOLITLS`. According to the [MobileRead wiki](https://wiki.mobileread.com/wiki/LIT), the text inside is OEBPS 1.0 markup (the Open eBook format that later grew into EPUB, see [the history of EPUB](/blog/history-of-epub/)) compressed with LZX, and the pictures are GIF, JPEG or PNG. The books were tiny by today's standards. Microsoft's general FAQ put a 300-page novel at about 250 KB.

That FAQ also describes three levels of protection. Every .lit file was at least Sealed, which meant it was encrypted during conversion so that nobody could alter the text, while any copy of Reader could still open it. An Inscribed book was further encrypted by Microsoft's Digital Asset Server and showed details of the buyer, such as a name, on its cover page. Owner Exclusive was the copy-protected level: the server added an encrypted licence, and only a copy of Reader that the buyer had activated could open the book. Activation linked a Microsoft Passport account to the device, and the [activation FAQ](https://web.archive.org/web/20111228120708/http://www.microsoft.com/reader/info/support/faq/activation.aspx) allowed up to six activations per account, although a “What's new” note in the general FAQ still spoke of reading on four devices. Reformatting a hard drive or fully resetting a Pocket PC meant activating again, and that could count against the six.

In October 2011 the Reader home page still advertised a [marketplace of over 60,000 titles](https://web.archive.org/web/20111013110123/http://www.microsoft.com/reader/default.aspx), a few lines above a notice headed “Closing the Book”. Retailers would stop selling .lit books on 8 November 2011, and Reader would be discontinued on 30 August 2012, its download included. [Digital Trends](https://www.digitaltrends.com/computing/remember-microsoft-reader-now-you-can-forget-about-it/) reported the news on 16 August 2011. Microsoft's [closing FAQ](https://web.archive.org/web/20110927022927/http://www.microsoft.com/reader/info/support/faq/closing.aspx) promised that the licence on purchased books would not expire. It also said Microsoft would not supply a replacement copy of Reader to anyone who lost theirs after the cut-off, and that it would provide no way to move books to another reading app.
