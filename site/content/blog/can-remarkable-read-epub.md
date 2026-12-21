+++
title = "Can a reMarkable read EPUB books?"
description = "Yes. A reMarkable opens EPUB files without DRM and lets you change the font, the text size and the margins. Kindle books and other DRM files won't open."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["hardware", "epub", "e-ink"]
topic = "screens"
order = 15
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

Yes. reMarkable's [support page on ebooks](https://support.remarkable.com/articles/Knowledge/Ebooks) puts it in one line: the tablet supports ebooks in the EPUB format. The catch is DRM. An EPUB with DRM can't be opened, and Kindle books aren't compatible at all, so what a reMarkable reads is a plain EPUB that nobody has locked.

## Which tablets

Every current model, and the reMarkable 2 before them. reMarkable's spec pages list the same two formats for import, "PDF, EPUB", on each, and PDF, PNG and SVG for export:

| Tablet | Screen | Density |
|---|---|---|
| [reMarkable Paper Pro](https://remarkable.com/products/remarkable-paper/pro/details/features) | 11.8 inch, colour (E Ink Gallery 3), reading light | 229 ppi |
| [reMarkable Paper Pro Move](https://remarkable.com/products/remarkable-paper/pro-move/details/features) | 7.3 inch, colour (E Ink Gallery 3), reading light | 264 ppi |
| [reMarkable Paper Pure](https://remarkable.com/products/remarkable-paper/pure/details/features) | 10.3 inch, black and white | 226 ppi |

The [reMarkable 2](https://remarkable.com/products/remarkable-2) is discontinued, and its page points to the Paper Pure. It lists the same formats. MOBI, AZW3 and KFX are on none of these lists.

What those densities mean for small type is in [how many pixels per inch an e-reader needs](/blog/e-reader-pixels-per-inch/). The colour screens trade some speed for colour, as [colour e-ink for reading](/blog/colour-e-ink-for-reading/) explains.

## What you can change on the page

Open the book, tap the Ebook settings icon, then Text and layout, and you can set the text size, the font, justification, line spacing and the page margins. These settings apply to EPUB files only; a PDF has none of them.

The defaults changed in [software update 2.6](https://remarkable.com/blog/software-update-2-6-pinch-to-zoom) of March 2021. reMarkable gave ebooks "smarter formatting" and made justified text the default for newly imported EPUBs, with better margins and alignment. A book that still looks wrong can be fixed in Text and layout, and if that fails, the support page says to delete it and import it again from the desktop or mobile app.

Swipe left or right to turn the page. Page overview shows every page; tap one, or use "Go to page" with a number. Ebooks gather under their own Ebooks filter on the home screen, even after you move them into folders.

## Writing in an EPUB

This is a tablet for a pen, so the obvious question is whether you can write on a book. The support page for the [Read on reMarkable extension](https://support.remarkable.com/articles/Knowledge/Read-on-reMarkable-Google-Chrome-Extension) says that EPUB files are read-only: you can't change the text, but you can annotate on top of it. The ebooks page adds blank note pages, which you insert after the current page from the Document settings icon or from Page overview. You can delete a note page you added; the pages of the book itself can't be deleted or moved.

## Getting the file onto the tablet

The ebooks page names three ways in: the desktop app, the mobile app, and the web app at my.remarkable.com. The [integrations page](https://support.remarkable.com/articles/Knowledge/Integrations) adds Google Drive, Dropbox and OneDrive, from which .epub files import too, and these cloud links need no Connect subscription. For web articles, the Chrome extension sends a page to the tablet as an EPUB, and its support page says that option needs no subscription either.

## Books that won't open

reMarkable's answer to [whether it can read Kindle books](https://support.remarkable.com/articles/Knowledge/Can-I-read-Kindle-ebooks-on-reMarkable-2) is no, because of Amazon's DRM, and it suggests DRM-free EPUBs instead. The same applies to a library loan or a store book that comes as an EPUB with DRM: the format is right, but the lock keeps it shut. Shops that sell books without DRM are listed in [where to buy DRM-free ebooks](/blog/where-to-buy-drm-free-ebooks/), and public-domain sites such as [Project Gutenberg](/blog/what-is-project-gutenberg/) offer EPUBs that open anywhere.

An old MOBI or AZW3 file without DRM is a different case: it isn't locked, only in a format the tablet doesn't take. Readwyn converts such a file to EPUB 3 when you add it to the library and keeps the original. On the book's Details tab, the line “For reading” is the converted EPUB, and its “Show in Finder” button opens the folder that holds it, so you can import that file into the reMarkable app ([how to open a MOBI file on a Mac, or convert it to EPUB](/blog/open-mobi-file-on-mac/)).
