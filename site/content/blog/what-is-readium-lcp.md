+++
title = "What is Readium LCP, the newer ebook DRM?"
description = "Readium LCP is a DRM for ebooks that opens a book with a passphrase from the shop or library: what the .lcpl file is, how loans work, and how it differs from Adobe's."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["drm", "libraries", "epub"]
topic = "ownership"
order = 4
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps in Readwyn, with the OPDS address and three reader apps"
reviewed = 2026-11-02
review_rounds = 5
+++

Readium LCP (Licensed Content Protection) is a DRM system for ebooks, PDFs and audiobooks. The bookshop or library that sells or lends you a book gives you a passphrase, and that passphrase opens the book in any app that supports LCP. [EDRLab](https://www.edrlab.org/readium-lcp/), a non-profit in Paris, certifies every app and server that uses it, and the system is published as the international standard ISO/IEC 23078-2:2024.

## The licence file

What the shop or library hands you is usually a file ending in `.lcpl`: the licence, written as JSON, with the address of the book inside it. Under [the LCP specification](https://readium.org/lcp-specs/releases/lcp/latest), the reading app downloads the book from that address and then puts the licence into the downloaded file at `META-INF/license.lcpl`, so you end up with one EPUB that carries its own licence. The licence also holds the hint that the app shows when it asks for your passphrase, and the licence's own ID encrypted with your key, which lets the app see at once whether the passphrase you typed is right. Limits are optional: start and end dates for a loan, the most pages you may print, and the most characters you may copy to the clipboard over the life of the licence.

## The passphrase

You normally have one passphrase for each bookshop or library, either chosen by you or made by the shop; a library may use the number on your library card ([EDRLab's principles page](https://www.edrlab.org/readium-lcp/principles/)). Its example of the worst hint is "Enter your passphrase". A good hint is precise, such as "Enter your favorite adventure book", or one that tells you to type the 11 digits of the ID on your New York Public Library card. You type it the first time you open a book on a device, the app stores it, and the same passphrase then opens that provider's other books ([EDRLab's FAQ](https://www.edrlab.org/readium-lcp/faq/)). With automatic key retrieval, the app fetches the passphrase itself and you never type it. Checking it needs no connection, so a book still opens offline, even after the shop has closed.

There's no account to open with anyone else: EDRLab's [LCP page](https://www.edrlab.org/readium-lcp/) says readers "don't need to create a third-party account". That's the main difference from Adobe's DRM, where an ID activates each computer or e-reader, up to a fixed number of them (the [post on ACSM files](/blog/what-is-an-acsm-file/) covers that system). EDRLab's FAQ calls a fixed limit such as six devices a bad idea, because people replace phones and share books with family. An LCP app that opens a book while online may instead register the device with the licence server, and the distributor can revoke a licence that shows an unusually large number of devices. Adobe's products, Adobe Digital Editions among them, don't recognise LCP-protected content ([FAQ](https://www.edrlab.org/readium-lcp/faq/)).

## Loans

A loan runs on a second document, the [License Status Document](https://readium.org/lcp-specs/releases/lsd/latest), which gives each licence a state (ready, active, returned, revoked, cancelled or expired) and the links that an app uses to register a device, renew a loan or return a book early. A return sets the licence's end date to now, and the book locks.

## What stays closed

The specification's Basic profile, with AES-256 encryption and SHA-256 hashing, is meant for testing only. Because it's openly documented it isn't secure, so real books use closed "production" profiles that only certified software gets ([FAQ](https://www.edrlab.org/readium-lcp/faq/)). Certified companies pay EDRLab a yearly fee set by their digital revenue (a server that issues over a million licences a year pays by volume instead, if that comes to more), and must also be members of EDRLab. In November 2026, the [pricing page](https://www.edrlab.org/readium-lcp/pricing/) asks €1,200 a year for a licence server run by an organisation with up to €300,000 of digital sales, and €300 for a mobile app, before the membership fee.

## Where it came from

EDRLab's [history of the project](https://www.edrlab.org/readium-lcp/overview/) traces it to a 2012 paper by Bill Rosenblatt for the IDPF, then the body behind EPUB, titled "EPUB Lightweight Content Protection: Use Cases and Requirements", where the L was for lightweight. The work moved to the Readium Foundation, where people from De Marque, Feedbooks and Learning Ally drafted a specification, and the New York Public Library helped design the part that handles loans. EDRLab took charge of the implementation in December 2015.

In October 2024, EDRLab [counted 54 licence servers](https://www.edrlab.org/2024/10/25/more-than-12-million-ebooks-in-84-countries-are-available-with-lcp-protection/) and estimated that at least 12 million titles were available with LCP in 84 countries. The users it named include tolino in Germany, Bokus in Sweden, NetGalley, the National Library of Finland and the University of Chicago Press, and it said every publisher in France had adopted LCP. Its count of compatible readers came to 92 mobile apps, 13 desktop apps such as Thorium Reader and FBReader, one Braille device, and 21 e-ink readers from five brands: tolino, PocketBook, Vivlio, inkBook and Bookeen.
