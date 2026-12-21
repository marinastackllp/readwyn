+++
title = "What metadata is in an EPUB, and how do you fix a wrong title or author?"
description = "An EPUB's title, author, series and cover come from its package file. What each field does, how to view and edit it, and the exact EPUB 3 and EPUB 2 rules."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["metadata", "epub", "publishing"]
topic = "collections"
order = 4
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
+++

The title, authors, series, cover and dates that a reading app shows for an EPUB you added yourself come from one place: the book's package file, the `.opf` file inside the EPUB, mostly its `metadata` section ([what an EPUB file is](/blog/what-is-an-epub-file/) shows how to open one). Renaming the `.epub` file changes none of it. To fix a wrong title or author, change the entry in the file, with Sigil, calibre's `ebook-meta` command or a text editor, or correct it in your library app, and then put the corrected copy on your e-reader again.

Most of the record is made of [Dublin Core](https://www.dublincore.org/specifications/dublin-core/dcmi-terms/) elements, the `dc:` names such as title, creator (the author), contributor, publisher, date, description, subject and language. EPUB adds `meta` entries for the sorting forms, the series and a last-modified timestamp, and a mark for the cover image. Only the identifier, the title, the language and, in EPUB 3, the timestamp are required, so a valid EPUB can have no author.

## Why a book shows the wrong details

Our test corpus holds 70 free EPUBs, 69 from Project Gutenberg and one from FreeTamilEbooks. Their package files show most of the usual faults.

- **A long title.** Gutenberg puts the subtitle into the single title after a slash, so Samuel Butler's Odyssey arrives as "The Odyssey / Rendered into English prose for the use of those who cannot read the original", and that is the title an app has to show.
- **An author written backwards.** `dc:creator` should hold the name [as the maker wants it displayed](https://www.w3.org/TR/epub-33/#sec-opf-dccreator), and a separate `file-as` value holds the form for sorting. Gutenberg's EPUBs from 2009 put "Dickens, Charles" in `dc:creator` with no sorting form, and calibre's `ebook-meta` reports the author as exactly that. Its current files write "James Joyce", with `file-as` set to "Joyce, James".
- **An odd author.** Gutenberg's [Meditations](https://www.gutenberg.org/ebooks/2680) gives the sorting form "Marcus Aurelius, Emperor of Rome", its catalogue heading without the dates, and as the display name that heading turned round: "Emperor of Rome Marcus Aurelius".
- **The wrong year.** `dc:date` is the [publication date of the EPUB](https://www.w3.org/TR/epub-33/#sec-opf-dcdate), not of the work. Leaves of Grass says 1998-05-01, the day Project Gutenberg [released it](https://www.gutenberg.org/ebooks/1322), not 1855.
- **No series.** None of the 70 names one. Dublin Core has no series element, so a book has a series only if its maker added one of the tags described below.
- **No cover.** None of the five files from 2009 names a cover in its metadata; Tom Sawyer points to one only from the old `guide` section. Gutenberg's newer EPUB 2 files mark it in the EPUB 2 way, and its EPUB 3 files mark it both ways.

A book bought from a store is a different case. Kobo's [guidelines for publishers](https://github.com/kobolabs/epub-spec) say its store reads the metadata that the publisher sends separately, "so most fields in the metadata section of the OPF file are not read". The one exception is `dc:identifier`, which should hold the ebook's ISBN so that Kobo can match the file to that record. A wrong title on a Kobo store book comes from Kobo's record, not from the file.

## How to see and change it

**In a text editor.** Unzip a copy of the book. `META-INF/container.xml` names the package file: `OEBPS/content.opf` in most of the Gutenberg books, plain `content.opf` in the five from 2009, `EPUB/content.opf` in the Tamil one. Edit the `metadata` section, zip the book again by the rules in [what an EPUB file is](/blog/what-is-an-epub-file/#what-is-inside-the-zip) (the `mimetype` file goes first, uncompressed), and run [EPUBCheck](/blog/check-epub-with-epubcheck/) on the result.

**calibre's `ebook-meta`.** This command-line tool comes with calibre and reads and writes the metadata inside the file. On a Mac it is at `/Applications/calibre.app/Contents/MacOS/ebook-meta` ([calibre's manual](https://manual.calibre-ebook.com/generated/en/cli-index.html)). Given only a file name, it prints the metadata, with each author's sorting form, if the file has one, in brackets:

```
Title               : Meditations
Author(s)           : Emperor of Rome Marcus Aurelius [Marcus Aurelius, Emperor of Rome]
```

[Its options](https://manual.calibre-ebook.com/generated/en/ebook-meta.html) set the fields: `-t` the title, `-a` the authors (separated by `&`), `--author-sort`, `-s` the series, `-i` its number, `--cover` the cover. It changes the file you name, so work on a copy. In our test with calibre 9.20, `--series "Test Series" --index 2` wrote the series into an EPUB 3 as `belongs-to-collection` with `collection-type` `series` and `group-position` 2, and into an EPUB 2 as the two tags `calibre:series` and `calibre:series_index`. It also rewrote the dates: Leaves of Grass's 1998-05-01 came back as `1998-05-02T00:00:00+00:00`. Compare the result with the original before you keep it.

**Sigil.** In this free EPUB editor, choose Tools › Metadata Editor. "Add Metadata" adds an element, such as an author with its role, and "Add Property" adds a refinement, such as File As for the sorting form. The Up and Down buttons reorder the entries, which [Sigil's user guide](https://github.com/Sigil-Ebook/sigil-user-guide/blob/master/src/OEBPS/Text/metadata.xhtml) says may change how e-readers display them.

**A library app.** calibre's Edit metadata (select the book and press E; a [button between Title and Authors](https://manual.calibre-ebook.com/metadata.html) swaps the two) changes calibre's database, `metadata.db`, where the [manual](https://manual.calibre-ebook.com/gui.html) says the metadata of the whole library lives ([where calibre keeps your books](/blog/where-calibre-keeps-books-metadata-db-opf/)). Save to disk then writes those details into the saved copy of the book, and [`calibredb embed_metadata`](https://manual.calibre-ebook.com/generated/en/calibredb.html) writes them into the files inside the library itself.

Readwyn, the app this site is about, stores a "Dickens, Charles" from a file as "Charles Dickens", and its "Edit details" changes the library and leaves your file as it was ([editing ebook metadata on a Mac](/blog/edit-ebook-metadata-on-mac/)). A copy that it sends to a Kobo carries the library's details in its package file, the series in both forms. On a Kobo that already has the book, the send keeps its reading position and highlights. For a Kindle it makes a MOBI with the new title ([changing the title on a Kindle](/blog/change-title-of-sideloaded-kindle-book/)).

Whichever way you fix it, copy the corrected file to the e-reader again. If the e-reader still lists the old details, delete the book on the device and copy the fixed file once more. On a Kobo, deleting a book you didn't buy from Kobo [removes your notes](https://help.kobo.com/hc/en-us/articles/360017481314-Remove-notes-from-your-eBook) in it, so copy out what you want to keep first.

## How apps use each field

**Title.** The first `dc:title` in the file is the [main title](https://www.w3.org/TR/epub-33/#sec-opf-dctitle). The standard asks for a single one, because reading systems may ignore extra titles or join them in unexpected ways. The DAISY Consortium's [accessibility knowledge base](https://kb.daisy.org/publishing/docs/epub/title.html) is blunter: most reading systems recognise only the first title, and largely ignore the `title-type` and `display-seq` properties meant to label the others.

**Authors.** Each person gets a `dc:creator` of their own. The first is the primary creator, and the order of the rest sets their display priority. People with a secondary part, such as a translator or an illustrator, go in `dc:contributor`, which [OPF 2.0.1](https://idpf.org/epub/20/spec/OPF_2.0.1_draft.htm#Section2.2.6) lets an app leave out of its display. The [`file-as`](https://www.w3.org/TR/epub-33/#sec-file-as) value is the form for sorting, the thing that shelves Lewis Carroll under C.

**Series.** EPUB 3 names a series with [`belongs-to-collection`](https://www.w3.org/TR/epub-33/#sec-belongs-to-collection), its kind with [`collection-type`](https://www.w3.org/TR/epub-33/#sec-collection-type) (`series` or `set`) and the number with [`group-position`](https://www.w3.org/TR/epub-33/#sec-group-position). EPUB 2 has no series element. The stand-in is calibre's pair of `meta` tags, and [Readium reads](https://readium.org/architecture/streamer/parser/metadata) the EPUB 3 form first and calibre's tags when there is none. Kobo's guidelines don't mention series at all. Amazon's [Kindle Paperwhite user guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_paperwhite_12th/v1/en-US/html/kug.html) describes automatic series grouping for comics, and doesn't say which field of a copied book that grouping or its sort by author reads. [The reading order of a series](/blog/find-the-reading-order-of-a-series/) goes into the numbering.

**Cover.** EPUB 3 marks the cover with the property [`cover-image`](https://www.w3.org/TR/epub-33/#sec-cover-image) on at most one image in the manifest. The EPUB 2 way, which EPUB 3 still [allows as a legacy feature](https://www.w3.org/TR/epub-33/#sec-opf2-meta), is `<meta name="cover" content="…"/>` in the metadata, whose `content` is that image's `id`. Kobo's guidelines for publishers say it uses the EPUB 2 tag for the thumbnail in its libraries, so keep both ([why a book has no cover on a Kobo](/blog/kobo-book-has-no-cover/)).

**Language.** [`dc:language`](https://www.w3.org/TR/epub-33/#sec-opf-dclanguage) takes a BCP 47 tag such as `en-GB`, and the first one is the primary language. The chapters don't inherit it, so each XHTML file declares its own language too.

## The EPUB 3 rules

This package records The Warden, the first of Anthony Trollope's [Chronicles of Barsetshire](https://en.wikipedia.org/wiki/Chronicles_of_Barsetshire):

```xml
<package xmlns="http://www.idpf.org/2007/opf" version="3.0"
         unique-identifier="pub-id" xml:lang="en">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="pub-id">urn:uuid:5b9e0c1a-7f3d-4c2e-9a61-2d8f4e7b3c10</dc:identifier>
    <dc:title>The Warden</dc:title>
    <dc:language>en-GB</dc:language>
    <dc:creator id="author">Anthony Trollope</dc:creator>
    <meta refines="#author" property="file-as">Trollope, Anthony</meta>
    <meta refines="#author" property="role" scheme="marc:relators">aut</meta>
    <dc:date>2026-12-05</dc:date>
    <meta property="belongs-to-collection" id="series">Chronicles of Barsetshire</meta>
    <meta refines="#series" property="collection-type">series</meta>
    <meta refines="#series" property="group-position">1</meta>
    <meta property="dcterms:modified">2026-12-05T09:30:00Z</meta>
    <meta name="cover" content="cover"/>
  </metadata>
  <manifest>
    <item id="cover" href="images/cover.jpg" media-type="image/jpeg"
          properties="cover-image"/>
    …
  </manifest>
  …
</package>
```

- **Required.** At least one `dc:identifier`, `dc:title` and `dc:language`, and [exactly one](https://www.w3.org/TR/epub-33/#sec-metadata-last-modified) `dcterms:modified`.
- **The unique identifier.** One `dc:identifier` must have an `id` that the `package` element names in `unique-identifier`. A UUID, a DOI or an [ISBN](/blog/isbn-for-ebooks/) will do. Keep it when you only fix errata or correct the metadata.
- **The timestamp.** UTC, ending in `Z`, in exactly the form `2016-01-01T00:00:01Z`. A value without the seconds or the `Z` is invalid.
- **The date.** At most [one `dc:date`](https://www.w3.org/TR/epub-33/#sec-opf-dcdate), the publication date of the EPUB. An EPUB 2 with several dates needs all but one removed before it is valid as EPUB 3.
- **Refinements.** A `meta` with `refines` adds a fact to the element whose `id` it names.

## The EPUB 2 rules

EPUB 2's package format, [OPF 2.0.1](https://idpf.org/epub/20/spec/OPF_2.0.1_draft.htm), puts the extra detail in `opf:` attributes on the Dublin Core elements themselves:

```xml
<package xmlns="http://www.idpf.org/2007/opf" version="2.0"
         unique-identifier="BookId">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"
            xmlns:opf="http://www.idpf.org/2007/opf">
    <dc:identifier id="BookId" opf:scheme="UUID">urn:uuid:5b9e0c1a-7f3d-4c2e-9a61-2d8f4e7b3c10</dc:identifier>
    <dc:title>The Warden</dc:title>
    <dc:language>en-GB</dc:language>
    <dc:creator opf:role="aut" opf:file-as="Trollope, Anthony">Anthony Trollope</dc:creator>
    <dc:date opf:event="publication">2026-12-05</dc:date>
    <meta name="calibre:series" content="Chronicles of Barsetshire"/>
    <meta name="calibre:series_index" content="1"/>
    <meta name="cover" content="cover"/>
  </metadata>
  …
</package>
```

- **Required.** At least one each of `dc:title`, `dc:identifier` and `dc:language`, with the identifier named in `unique-identifier`. There is no modified timestamp.
- **Roles and sorting.** `opf:role` and `opf:file-as` on `dc:creator` and `dc:contributor`. Role codes are the three-letter codes of the [MARC relator list](https://www.loc.gov/marc/relators/relacode.html), in lower case, and a role that isn't on the list must begin with `oth.`.
- **Dates.** Any number of `dc:date` elements, told apart by `opf:event`. OPF 2.0.1 leaves their values open.
