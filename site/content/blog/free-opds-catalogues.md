+++
title = "Free OPDS catalogues to add to a reader app"
description = "Project Gutenberg, Wikisource, Unglue.it, and ManyBooks run free OPDS catalogues that any reader app can open without an account. Standard Ebooks asks most apps for a patron login."
date = 2026-11-17
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["opds", "public-domain", "reader-apps"]
topic = "free-books"
order = 25
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps in Readwyn, with the OPDS address and three reader apps"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-17T13:00:00Z"
+++

In English, four general catalogues in the common OPDS 1 format open in a reader app with no account at all: Project Gutenberg, English Wikisource, Unglue.it, and ManyBooks. Paste one of the addresses from the table below into the app's list of catalogues and you can browse and download books on the device. Gutenberg's and ManyBooks' have a search; the other two are lists to browse. [The Anarchist Library](https://theanarchistlibrary.org/) is a fifth, for anarchist texts only. The Internet Archive has a much larger catalogue, but in the newer OPDS 2 format, which fewer apps read. Standard Ebooks also has an OPDS catalogue, but it asks most apps for a login that only its patrons, the people who produced one of its ebooks, and its corporate sponsors have.

Each address below loaded as an OPDS feed when it was checked on 11 November 2026.

| Catalogue | Address | What is in it |
|---|---|---|
| Project Gutenberg | `https://www.gutenberg.org/ebooks.opds/` | Public-domain books |
| Wikisource (English) | `https://ws-export.wmcloud.org/opds/en/Ready_for_export.xml` | Transcribed works that Wikisource marks ready for export |
| Unglue.it | `https://unglue.it/api/opds/` | Free ebooks, many under Creative Commons licences |
| ManyBooks | `https://manybooks.net/opds` | Free modern and classic ebooks |
| The Anarchist Library | `https://theanarchistlibrary.org/opds` | An archive of anarchist texts |
| Wolne Lektury | `https://wolnelektury.pl/opds/` | Polish literature, mostly public domain |
| textos.info | `https://textos.info/opds` | Spanish-language books, free to download |
| Chitanka | `https://chitanka.info/catalog.opds` | Bulgarian books, with lists by author, translator, and series |

## Project Gutenberg

Gutenberg's root feed is short. It has three lists, Popular, Latest, and Random, and a search box that the app fills from Gutenberg's own [search description](https://www.gutenberg.org/catalog/osd-books.xml). The [offline catalogues page](https://www.gutenberg.org/ebooks/offline_catalogs.html) tells apps to start at `https://www.gutenberg.org/ebooks/search.opds/` instead, which lists every book, 25 to a page. Both addresses work.

Open a book and the entry offers several files. For Pride and Prejudice, [the entry](https://www.gutenberg.org/ebooks/1342.opds) has an EPUB 3 with images (labelled for e-readers and Send to Kindle), an older EPUB, a KF8 file for Kindles, and a MOBI file for older Kindles, plus versions of some of these without images. An app that reads EPUB should take the EPUB 3.

Two things on that offline catalogues page are worth knowing. Gutenberg says its OPDS feeds are "primarily intended for machine-to-machine communication", so expect plain lists rather than a shop window. It also plans to retire the current XML feeds in 2027, in favour of a JSON feed in the newer OPDS 2 format that is still being tested. An address that works today may stop working then, so check that page if Gutenberg goes quiet in your app.

There's more on the project itself in [what Project Gutenberg is](/blog/what-is-project-gutenberg/).

## Wikisource

Wikisource's catalogue is one long list: every work in the category "Ready for export", about 700 of them, in a single feed of about 1 MB with no search and no lists by author or subject. [Its help page](https://en.wikisource.org/wiki/Help:OPDS) says the catalogue is rebuilt every day, and that other categories can have catalogues of their own on request. The post on [Wikisource](/blog/what-is-wikisource/) explains how those transcriptions are made. The server puts a bot check in front of requests that look like they come from a web browser, so if an app shows an error instead of the list, that check is the likely cause.

## Unglue.it

Unglue.it is a site for books whose creators have set them free under Creative Commons licences ([its about page](https://unglue.it/about/)). Its root has lists of popular and new free ebooks, a list of Creative Commons books, lists by subject (fiction, history, science, software, and more), and a list by format, so `https://unglue.it/api/opds/epub/` shows only the books that come as EPUB. It also lists the books that are still raising money to be made free.

## ManyBooks

ManyBooks describes itself as a selection of modern and classic books, all free ([its home page](https://manybooks.net/)). Its root has lists of new titles, authors, titles, and genres, and a search. The books in it are not all old: the new titles in November 2026 included books published that year, and the one checked downloaded as an EPUB without an account.

## Internet Archive

The Internet Archive's catalogue at `https://archive.org/services/opds` is in OPDS 2, a JSON format, so it opens only in an app that reads OPDS 2. Thorium does: [its guide](https://thorium.edrlab.org/en/docs/220_organizing/222_catalogs/) says it reads OPDS 1 and 2 catalogues, and names the Archive's feed as one to browse and borrow from. The root has a search, and a group of open-access and public-domain ebooks that counted 3,667,217 items on 11 November 2026. Borrowing a book needs an archive.org account, as the guide also says; the steps are in [borrowing from the Internet Archive](/blog/borrow-a-book-from-the-internet-archive/).

## Catalogues in other languages

Wolne Lektury is run by a Polish foundation and has more than 7,000 works. Its [about page](https://wolnelektury.pl/info/o-projekcie/) says that most of them are in the public domain and the rest are under free licences, and that nothing needs registration. The catalogue browses by author, kind, genre, and literary period. [textos.info](https://textos.info/) calls itself an open, free digital library of more than 6,000 books in Spanish, and its feed browses by author, title, and tag. [Chitanka](https://chitanka.info/)'s catalogue is in Bulgarian.

The [MobileRead wiki](https://wiki.mobileread.com/wiki/OPDS) keeps a longer list of catalogues, grouped by language, with some stores among them. Several of its entries are marked as dead, so expect some addresses there to fail.

## Standard Ebooks

Standard Ebooks publishes careful new editions of public-domain books ([more about them](/blog/standard-ebooks/)), and its [feeds page](https://standardebooks.org/feeds) lists an OPDS catalogue at `https://standardebooks.org/feeds/opds`. Access to it is "a benefit of membership in our Patrons Circle", the page says, along with people who have produced a Standard Ebooks book and corporate sponsors. Without a login, the address answered most apps with HTTP 401 (Unauthorized) when it was checked on 11 November 2026, and an app then asks for a user name and password. The exception was a request that named KOReader or Readest as the app: the server sent the whole catalogue, with its download links, and asked for no login. A patron enters the email address and leaves the password blank. The free way to their books is the website, and the New Releases RSS and Atom feeds, which the same page says are open to everyone.

## Adding a catalogue

In KOReader, the [OPDS page of its wiki](https://github.com/koreader/koreader/wiki/OPDS-support) says to open the catalogues from the search (magnifying glass) menu of the file browser, not from inside a book, and then add a new one with the button in the top left corner. In Thorium Reader, [its guide](https://thorium.edrlab.org/en/docs/220_organizing/222_catalogs/) says to open the “Catalogs” tab of the library, choose “+ Add an OPDS feed”, give the catalogue a name, paste the address, and confirm with “Add”.

A catalogue of your own books works the same way. Readwyn serves your library as an OPDS 1.2 catalogue on your home network, with a user name and password for each app ([what OPDS is](/blog/what-is-opds/), and [the steps in KOReader](/blog/opds-catalogue-for-koreader/)). A book downloaded from Gutenberg can then sit in the same app as the rest of your library.
