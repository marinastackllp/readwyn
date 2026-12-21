+++
title = "Move a large calibre library without losing your ISBNs"
description = "Readwyn’s calibre import keeps every ISBN and other identifier, shows them in Edit details, gives reader apps the ISBN, and estimates 10,000 EPUBs at about 12 minutes."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["calibre", "metadata", "large-libraries"]
reviewed = 2026-11-01
review_rounds = 5
topic = "calibre"
order = 5
share = "mac-import"
share_alt = "The Import from calibre sheet, with Book IDs and identifiers in the list of what comes over"
+++

Your ISBNs come across untouched. Readwyn copies every identifier calibre has for a book (the ISBN, the Goodreads ID and the rest), plus its calibre book ID. The Import from calibre sheet promises as much before you start: “Book IDs and identifiers” is the second item under “What comes over”.

## Where the ISBNs show up afterwards

Open a book and choose “Edit details”, or press ⌘E. The identifiers sit on the left of the sheet, under the cover. calibre’s `uuid` is kept too, out of sight ([what it’s for](/blog/what-the-calibre-import-keeps/)).

If a book is missing an identifier, “Fetch details” in the same sheet fills the gaps from Open Library and Google Books. The fetched values wait in the sheet, and nothing is stored until you save.

Reader apps get the ISBN as well. If you turn on “Share with reader apps (OPDS)” in Settings › Other devices › Reader apps (Readwyn server has to be on too), each book that has an ISBN carries it in the catalogue as a `urn:isbn:` identifier, next to the title, authors, publisher and publication date.

{{<plate screen="reader-apps" alt="Settings › Other devices › Reader apps: the switch Share with reader apps (OPDS) is on, with the address of the catalogue and the list of reader apps" caption="The catalogue that carries the ISBNs to reader apps" class="whole" w={880} h={1143} />}}

## A large library

The import adds one whole book at a time, identifiers included, so if you stop it partway, every book that made it across is complete.

For 10,000 EPUBs of 2 MB each, the sheet estimates about 12 minutes; as MOBI files, the same books come to about 4 hours 20 minutes, because each MOBI gets an EPUB 3 copy ([how the sheet adds it up](/blog/how-long-calibre-import-takes/)). Once they’re in, a library of 10,000 books in Readwyn’s own tests drew its first frame 222 ms after a cold start ([the other timings](/blog/large-ebook-library-on-mac/)).
