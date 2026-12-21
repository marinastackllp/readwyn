+++
title = "What file format does Apple Books use, and what is an .ibooks file?"
description = "Apple Books uses EPUB, for store books and your own files alike, and also takes PDFs and audiobooks. An .ibooks file came from iBooks Author: EPUB 3 with Apple's own extensions."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["file-formats", "epub", "publishing"]
topic = "format-guides"
order = 14
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

EPUB. A book sent to Apple's Book Store today is an EPUB file: Apple's publishing portal asks authors for "the EPUB file, cover image, sample, and description", and every book sent to Apple Books has to pass the latest version of EPUBCheck ([Apple Books for Authors](https://authors.apple.com/support/4574-publish-book-from-web)). The files you can add yourself include EPUBs too, alongside PDFs and audiobooks. An .ibooks file is the odd one out. It was the export format of iBooks Author, Apple's app for making interactive books, and it borrowed from EPUB 3 without being EPUB. Apple stopped updating iBooks Author in 2020 and now points authors to Pages, which exports EPUB.

## What Books opens

Apple's guide to [importing into Books on Mac](https://support.apple.com/guide/books/ibkseed72068/mac) lists the content you can bring in from outside the Book Store: "PDFs, mp3 audiobooks, Audible audiobooks, and many EPUB books". File > Import, or a drag into the library, does it. The same page adds two things that catch people out. On a Mac, a PDF in your library opens in Preview (or your default PDF app), not in Books. And ACSM, AZW, and ODM files open only in their own third-party apps, so an [ACSM file](/blog/what-is-an-acsm-file/) or an AZW file won't open in Books.

"Many EPUB books" is a careful phrase: Apple doesn't promise that every EPUB comes in. If one won't, a [check with EPUBCheck](/blog/check-epub-with-epubcheck/) lists the errors in the file.

## What the Book Store sells

The publisher decides for each book whether Apple adds DRM, and a book with DRM stays inside Apple's apps ([what can and can't move to a Kindle or a Kobo](/blog/move-apple-books-purchases-to-kindle-or-kobo/)). On disk, the downloads sit in a hidden container folder under numbered names ([where Apple Books keeps its files](/blog/where-apple-books-keeps-files-on-mac/)), so you won't find a tidy folder of .epub files with titles.

## The .ibooks file

When Apple released iBooks Author in January 2012, [MacRumors reported](https://www.macrumors.com/2012/01/19/new-ibooks-not-technically-in-epub-format/), quoting TechCrunch's notes from the event, that its books were "not technically in the EPUB format, but they borrow from it", that Apple said the interactive parts needed the different format, and that no other vendor seemed to support it.

Daniel Glazman unpacked an exported book the next day and [described what he found](https://www.glazman.org/weblog/dotclear/index.php?post/2012/01/20/iBooks-Author-a-nice-tool-but). On the outside, an .ibooks file is packed like an EPUB, with a `mimetype` file in first position in the package. Inside, the differences start:

- The `mimetype` says `application/x-ibooks+zip`, not the `application/epub+zip` that the EPUB standard requires, which he wrote is enough to make a conforming reader "choke".
- The XHTML pages use an Apple namespace, `http://www.apple.com/2011/iBooks`.
- The CSS has many properties with an `-ibooks-` prefix, and the pages use media queries with two keywords of Apple's own, `paginated` and `nonpaginated`.

Changing the extension from .ibooks to .epub doesn't help either, he added. The editable project file of iBooks Author, with the extension .iba, was a ZIP archive.

Apple later added an EPUB export to iBooks Author. In the comments under [TidBITS' report of the end of the app](https://tidbits.com/2020/06/11/apple-to-end-support-for-ibooks-author/), Michael E. Cohen notes that those EPUBs had to start from one of the EPUB templates, which supported only some of the widgets.

## After iBooks Author

In June 2020, Apple said the app "will no longer be updated and will soon be removed from the Mac App Store" (TidBITS, same report). Apple's support article [Transition from iBooks Author to Pages](https://support.apple.com/en-us/HT211136) gives the state of things now. iBooks Author is no longer available, though a copy you downloaded before is still in your App Store purchase history and runs on macOS Catalina or earlier. If you published books to Apple Books with it, you keep access to them.

The project files have a way out. Pages opens an iBooks Author file with File > Open With > Pages ([Apple's steps](https://support.apple.com/guide/pages/open-an-ibooks-author-book-in-pages-tanee9d5036e/mac)). Some widgets don't come across: Pages puts what it can't use in a separate folder for reference. A reflowable book becomes a word-processing document, and a [fixed-layout book](/blog/fixed-layout-vs-reflowable/) becomes a page layout document. From there, File > Export To > EPUB makes an EPUB that Books opens with a double click ([Apple's Pages guide](https://support.apple.com/en-us/108362)). Unlike iBooks Author, TidBITS notes, Pages makes standard EPUB books that devices other than Apple's can read.

An .ibooks file on its own was made for Apple's reading app and for nothing else. If you still have the .iba project behind it, Pages turns it into an EPUB, which reading apps outside Apple's open as well. Readwyn's “Add books”, for example, takes EPUB and PDF, with MOBI, AZW3, OEB packages, and comic archives.
