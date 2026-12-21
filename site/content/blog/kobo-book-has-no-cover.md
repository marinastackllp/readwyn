+++
title = "Why a book has no cover on a Kobo"
description = "A Kobo store book can lose its cover until you repair the account. A book you copied over needs a cover that its EPUB marks in the way the Kobo reads."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "epub", "metadata"]
topic = "fixes"
order = 6
share = "mac-sync"
share_alt = "The Sync screen of a Kobo, with the option Convert EPUB to KEPUB when sending"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

It depends on where the book came from. A book bought from Kobo can show a blank tile because the cover image never stayed on the device, and repairing your Kobo account brings it back. A book that you copied over yourself has to name its cover inside the file. Kobo's EPUB guidelines for the people who make books for it say that Kobo picks the library thumbnail from one line in the book's package file, the EPUB 2 cover `meta` tag, so check first whether your book has that line or marks its cover only in the EPUB 3 form. A picture on the first page may not be enough.

## A book from the Kobo store

Kobo has a help page called [Missing book cover images](https://help.kobo.com/hc/en-us/articles/360037971714-Missing-book-cover-images). It says that an issue which hid some covers on eReaders and in Kobo Desktop has been resolved, but that a cover which wasn't downloaded for good is lost again when the device restarts or goes offline. To download the covers permanently, it tells you to repair your account.

On the eReader, Kobo's [repair steps](https://help.kobo.com/hc/en-us/articles/360017605394-Repair-your-Kobo-account-on-your-Kobo-eReader) are: on the Home screen, tap More at the bottom, then Settings, then Device information, then Repair next to “Repair your Kobo account”, and Repair now. You need Wi-Fi, and with a large library it takes a while.

Both of Kobo's pages are about the books and covers of your Kobo account. Neither says that a repair helps a book that you copied from your computer.

## A book you copied over

Here the cover has to come from inside the file. An EPUB keeps a list of all its files in its package document (the `.opf` file; [what is inside an EPUB file](/blog/what-is-an-epub-file/#what-is-inside-the-zip) walks through it), and a reading system needs a mark in that list to know which image is the cover. There are two such marks:

- **EPUB 2:** a `meta` element in the metadata, `<meta name="cover" content="…"/>`, whose `content` is the `id` of the image in the manifest.
- **EPUB 3:** the property `cover-image` on the manifest item of the image. The [EPUB 3.3 specification](https://www.w3.org/TR/epub-33/#sec-cover-image) allows it on at most one item, and it [recommends setting it](https://www.w3.org/TR/epub-33/#sec-item-resource-properties) when the book has a cover, without making it compulsory.

A book with neither mark has a cover only by accident: it may open on a picture, but nothing in the book marks that picture as the cover.

Kobo's own [EPUB guidelines](https://github.com/kobolabs/epub-spec), as they read in November 2026, show only the EPUB 2 mark as the cover in their example. They say that Kobo uses the `meta` tag “to identify which image to display as a thumbnail” in readers' libraries. They also advise tags for manifest items, “specifically the cover tag”, but say only that some of these tags are read across Kobo's platforms. The EPUB 3.3 specification files that tag under [legacy features](https://www.w3.org/TR/epub-33/#sec-opf2-meta), kept for EPUB 2 reading systems, and allows an EPUB 3 book to carry it alongside `cover-image`. A book that has both marks works whichever one a reading system looks for.

## Other things in the file that hide a cover

The same guidelines, written for books that go to Kobo, give three more rules that are worth following in a copied book too:

- **GIF.** “GIF files are not supported for covers.” A cover in JPEG or PNG avoids the question.
- **A cover drawn with CSS.** Kobo's automatic cover extraction doesn't support a cover set as a CSS `background-image`. The guidelines ask for an `img` element in the cover page instead.
- **KEPUB files you add yourself.** In the section on sideloading for testing, they warn that for a sideloaded `.kepub.epub` file, “Thumbnails for covers may not display.”

The last one is worth knowing if your books go over as KEPUB. Readwyn sends an EPUB to a Kobo as a `.kepub.epub` by default; “Convert EPUB to KEPUB when sending” on the Sync screen turns that off for one Kobo, and the book then goes as a plain `.epub` ([KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/) gives what each form does for highlights).

## How to look at the file

You can open the `.opf` file of a copy of the book in any text editor and look for `name="cover"` and `cover-image`. On a Mac with Readwyn installed, select the EPUB in Finder and press Space. If the Quick Look preview shows a drawn cover, the file has no cover image that the preview could find and open. A real cover there doesn't prove that the Kobo mark is present, because the preview also takes an image named like a cover, so the `.opf` file is still the place to check.

To fix the file, add the missing mark (or both), point it at a JPEG or PNG image, and copy the book to the Kobo again. ([What size should an ebook cover be?](/blog/ebook-cover-size/) gives the shape that Kobo asks for.)
