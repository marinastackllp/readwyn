+++
title = "What is Open Library?"
description = "Open Library is the Internet Archive's free, editable catalogue of books, with a page for each edition. It also lends scans, and that part is the one the courts limited."
date = 2026-11-17
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["libraries", "law", "metadata"]
topic = "free-books"
order = 24
share = "mac-book"
share_alt = "The book screen of Middlemarch with its description on the Overview tab"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-17T13:00:00Z"
+++

Open Library is a free catalogue of books run by the Internet Archive, a non-profit library. Its [FAQ](https://openlibrary.org/help/faq/about) calls it "a universal catalog for book metadata" that anyone can edit, and its aim is a web page for every book ever published. On top of the catalogue sit two other services: free downloads of public-domain books, and loans of scanned books that are still in copyright. A US court case did not touch the catalogue or the public-domain downloads. It was about the loans, and since the case more than 500,000 books have been taken out of lending.

## A catalogue first

A book on Open Library is two kinds of record, not one. The [Books API documentation](https://openlibrary.org/dev/docs/api/books) separates a **work**, "a logical collection of similar Editions", from an **edition**, the particular printing with its own ISBN. A work has an ID ending in W (OL45804W), an edition one ending in M (OL7353617M), and an address such as `openlibrary.org/isbn/9780140328721` jumps from an ISBN straight to its edition.

The scale is large. In November 2026 the [stats page](https://openlibrary.org/stats) counted nearly 57 million editions, nearly 42 million works and nearly 15.5 million authors. The [about page](https://openlibrary.org/about) still says "over 20 million records", less than half the number of editions on the stats page.

Every record has an “Edit” button. The early catalogue came from libraries that gave their records to the public domain, according to the [FAQ on using the data](https://openlibrary.org/help/faq/using), and contributors are asked to license their edits under CC0, so others can reuse them freely. The records are published as [monthly data dumps](https://openlibrary.org/developers/dumps), and the code of the site is on [GitHub](https://github.com/internetarchive/openlibrary) under the GNU Affero General Public License, version 3.

## What you can read

The FAQ says Open Library offers "over 1.7 million public domain books" in PDF, ePub, DAISY, DjVu, and plain text. [Project Gutenberg](/blog/what-is-project-gutenberg/) and [Standard Ebooks](/blog/standard-ebooks/) also give away classics.

Borrowing works like a library with one copy on the shelf. The [borrowing FAQ](https://openlibrary.org/help/faq/borrow) says a book can be lent "by one patron at a time from anywhere in the world for free". A loan lasts one hour, for browsing, or 14 days if the book is fully borrowable, and you can have ten books out at once. If someone else has the book, you can join a waiting list; when it comes back you get an email and 24 hours to take it. Borrowed books open in the reader in your browser, and are usually also offered as PDF and EPUB.

## Is Open Library legal?

For the catalogue, yes: its records are in the public domain or under CC0. The free downloads are books that Open Library lists as public domain, but a book can be [public domain in one country and not another](/blog/public-domain-differs-by-country/), so a reader outside the US should check the rules where they live.

Lending in-copyright books is the part that went to court. The Internet Archive added lending to Open Library in June 2010, [with two-week loans](https://blog.archive.org/2010/06/28/digital-lending-library/). It later defended the lending of its scans with a theory called controlled digital lending, which ties the number of scans on loan to the print copies it owns. In 2020 four publishers sued. The Archive lost *Hachette v. Internet Archive*, and on 4 December 2024 it [said](https://blog.archive.org/2024/12/04/end-of-hachette-v-internet-archive/) it would not ask the Supreme Court to review the case. The post on [controlled digital lending](/blog/controlled-digital-lending/) gives the history and what the courts held.

The result shows on the Internet Archive as books marked “Borrow Unavailable”. Its [help page](https://help.archive.org/help/why-are-so-many-books-listed-as-borrow-unavailable-at-the-internet-archive/) says more than 500,000 books have been taken out of lending because of the suit and the publishers' requests that followed, though they stay available to readers with print disabilities.

## Open Library behind other apps

Other apps can read the catalogue through Open Library's [API](https://openlibrary.org/developers/api). It allows one request a second from an anonymous client, and three from one that names itself in the User-Agent header with the app's name and a contact email or phone number. It also asks that nobody bulk download through the API, since the dumps exist for that.

Readwyn is one of those apps. “Fetch details” asks Open Library first and Google Books second for a book's cover, description, page count and genres, and each request names the app as `Readwyn/<version> (https://readwyn.com)`. The post on [fetching covers and descriptions](/blog/fetch-covers-and-descriptions/) shows what the fetch fills in.
