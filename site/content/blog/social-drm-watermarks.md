+++
title = "What is social DRM?"
description = "Social DRM marks an ebook with the buyer's name or an order number instead of locking it: what the mark holds, who uses it, and why it doesn't stop copying."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["drm", "epub", "history"]
topic = "ownership"
order = 5
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps in Readwyn, with the OPDS address and three reader apps"
reviewed = 2026-11-02
review_rounds = 5
+++

Open some DRM-free ebooks and you'll find your own name inside: on a bookplate near the front, in a line at the end of each chapter, or on a notice at the back. That is social DRM. Instead of encrypting the file, the shop marks every copy with details of the person who bought it, in plain sight, hidden in the file, or both, so that a copy found on a file-sharing site leads back to one order. Nothing stops you copying the book or reading it in any app on any device. The mark relies on people not wanting to pass round a file with their name in it, which is the reasoning [BooXtream](https://www.booxtream.com/), one of the companies that does the marking, gives on its home page.

## Harry Potter, 2011 and 2012

J.K. Rowling kept the digital rights to her books and for years held out against ebook editions. On 23 June 2011 she announced Pottermore, a website that would sell the seven Harry Potter ebooks itself from that October, as [The New York Times reported that day](https://archive.nytimes.com/artsbeat.blogs.nytimes.com/2011/06/23/rowling-releases-harry-potter-into-the-ether-on-pottermore/). In the [Guardian](https://www.theguardian.com/books/booksblog/2011/jun/23/pottermore-jk-rowling-marketing-genius-harry-potter), Sam Jordison picked out the plan for copy protection: no DRM software, but a digital watermark tying each ebook to the identity of its buyer.

October came and went. The ebooks finally [went on sale on 27 March 2012](https://www.theguardian.com/books/2012/mar/27/pottermore-harry-potter-ebooks), at £4.99 for the first three books and £6.99 for the last four. They worked on the Kindle, the Nook, Sony's Reader and Google Play, but Pottermore was the only place to buy them. The next day Philip Jones of The Bookseller [set out in the Guardian](https://www.theguardian.com/books/booksblog/2012/mar/28/pottermore-ebook-amazon-harry-potter) what the missing DRM meant for buyers: a title could go onto eight devices, or you could take the plain EPUB and load it onto a Kobo. Amazon listed the books, yet its buy link sent Kindle owners to Pottermore to pay, and Jones called that perhaps the biggest climbdown in Amazon's history.

## What the mark holds

In 2012 watermarking was already a service that could be bought. That July the Firsty Group partnered with the Dutch company Icontact for the right to offer its watermarking system, BooXtream, in the UK, as the news list on [BooXtream's site](https://www.booxtream.com/) records. The same site, headed "Social DRM To The Max", spells out how it works. For each sale the shop sends three things: the customer's name, their email address and the order number. From those, BooXtream adds visible text, all of it optional: a bookplate image with the customer's name on page 2, a personal footer at the end of every chapter, and a disclaimer on the last page with its own entry in the table of contents. It also writes several invisible watermarks into every data file of the EPUB (the [post on what's inside an EPUB](/blog/what-is-an-epub-file/#what-is-inside-the-zip) lists those files), encoding the publisher, the customer and the shop. For Kindle owners it turns the marked EPUB into a Mobi file.

## Publishers drop Adobe DRM, 2015 onwards

On 22 June 2015 [heise online reported](https://www.heise.de/news/Verlagsgruppe-Bonnier-gibt-hartes-DRM-in-E-Books-auf-2720431.html) that the German publishers of the Swedish Bonnier group, Piper, Ullstein and Carlsen among them, would replace Adobe DRM with watermarks in their EPUBs on 1 July 2015, and called Bonnier the first large publishing house to make the switch. Adobe's DRM, the kind that usually arrives as an [ACSM file](/blog/what-is-an-acsm-file/), lets a book open only on devices signed in with the reader's Adobe ID. Bonnier said it was too complicated for readers and that its own tests had shown that even hard copy protection was easy to get round. The number of illegal downloads, it argued, depended on how much people wanted a title, not on how hard the protection was. Its books would carry an invisible watermark that traced back to the owner, and a page of warnings for what the company called an extra psychological effect. A spokeswoman told heise the next day that the whole list would change, older books too, unless an author or agent objected, and that the watermark was an encrypted transaction number. Bonnier also promised to chase pirated copies online harder than before.

The help pages of the publisher [Verso](https://help.versobooks.com/en-US/how-can-i-buy-verso-ebooks-193664) said in November 2026 that books bought on its own website are watermarked and DRM-free: you may put them on any of your devices, but not upload them to websites or file-sharing networks. The same Verso books bought from Amazon, Apple, Barnes & Noble or Google come with those stores' DRM. The page still names Sony too, although Sony's Reader Store [closed in the US and Canada in March 2014](https://www.shelf-awareness.com/theshelf/2014-02-07/sony_s_reader_store_customers_heading_to_kobo_ebookstore.html) and handed its customers to Kobo. Defective by Design's [guide to DRM-free ebook sellers](https://www.defectivebydesign.org/guide/ebooks) notes that the Finnish bookseller Suomalainen Kirjakauppa puts a watermark on the first page of each ebook in place of DRM. More shops of this kind are in the [list of DRM-free ebook sellers](/blog/where-to-buy-drm-free-ebooks/).

On the reading side, a watermarked book is an ordinary EPUB. Kobo's [file formats page](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) says its e-readers support both Adobe DRM and social DRM, and that a social DRM file opens without Adobe Digital Editions, which an Adobe-protected book needs before it can reach the e-reader.
