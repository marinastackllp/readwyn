+++
title = "Does a Kobo sync sideloaded books?"
description = "No. A book you copy to a Kobo stays on that Kobo, and Kobo's sync carries neither the book nor your place in it to another eReader or the Kobo Books app."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "sync"]
topic = "using-e-readers"
order = 9
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

No. Kobo's sync is for the books in your Kobo account, and a book you copy onto the eReader over USB never joins that account. Kobo's page on [adding EPUB and PDF files from a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) says the content “will only appear on the device that you used to import the content”, and that even after you sync, “you won't see the item on your other eReaders or apps.” Copying the same file to a second Kobo doesn't help either: your position, highlights and notes stay on the Kobo where you made them.

## What a Kobo sync does carry

Kobo describes the sync in two places. Over Wi-Fi, you tap the Sync icon on the Home screen and then “Sync now”; [that page](https://help.kobo.com/hc/en-us/articles/360017513334) says a sync brings in recently purchased books and previews, checks for software updates, and updates your bookmarks and annotations. Through the Kobo Desktop app with a cable, [Kobo's list](https://help.kobo.com/hc/en-us/articles/360017478174) is almost the same: it “downloads books you've recently purchased”, checks for updates, and “updates any bookmarks or annotations that you've made to your eBooks.” Neither page offers to upload a file that came from somewhere else.

The phone and tablet apps follow the same rule. Kobo's import pages for [Android](https://help.kobo.com/hc/en-us/articles/360017864893-Import-items-from-your-Android-device-to-your-Kobo-Books-library) and for [iPhone, iPad and Mac](https://help.kobo.com/hc/en-us/articles/360060463753-Import-items-from-your-iOS-or-macOS-device-onto-your-Kobo-Books-app) repeat the sentence word for word: an imported EPUB appears only on the device that imported it. So a book you add to the Kobo Books app on your phone won't reach your eReader by sync either. A Kindle has its own rules: see [whether a Kindle syncs the progress of sideloaded books](/blog/does-kindle-sync-sideloaded-books/).

## The 2026 rebuild didn't change it

In September 2026 Kobo rebuilt the system that syncs bookmarks and reading progress. Nathan Groezinger [wrote at The eBook Reader](https://blog.the-ebook-reader.com/2026/09/11/sync-issues-with-kobo-ereaders-and-apps-finally-fixed/) that the fix is “strictly for syncing purchased Kobo ebooks”, and that each eReader has to be reconnected through Settings, Device information, Repair your Kobo account (an app needs you to sign out and back in). [Notebookcheck](https://www.notebookcheck.net/Kobo-finally-fixes-syncing-issues-on-its-e-readers.1398521.0.html) reported the same limit: the fix “does not extend to sideloaded content.”

## Dropbox and Google Drive

Some Kobos can fetch books from the cloud instead of a cable. Kobo's pages on [Dropbox](https://help.kobo.com/hc/articles/360033830114-Add-books-to-your-eReader-using-Dropbox) and [Google Drive](https://help.kobo.com/hc/en-us/articles/15335985512983-Add-books-to-your-eReader-using-Google-Drive) name the models that have the feature: the Forma, Sage, Elipsa, Elipsa 2E and Libra Colour. The book lands in My Books on that eReader. Neither page says that your place in it syncs to another device, so don't count on it. [Sending books to a Kobo with Dropbox or Google Drive](/blog/send-books-to-kobo-with-dropbox-or-google-drive/) gives the setup.

## Carrying your place by hand

If you read one sideloaded book on two devices, the plain answer is to copy it to both and note the page or percentage when you switch. A Kobo keeps your percent read, the date you last read, and the time you've spent in each book in its own database on the eReader, `.kobo/KoboReader.sqlite`.

Readwyn, the ebook library app for Mac and Linux that this blog belongs to, reads that database over USB, for the books that are also in your Readwyn library (a copy you added by hand matches its library book by title and author). Plug in the first Kobo and run “Device → Readwyn” to bring its progress, highlights, notes, status and time read into your library; then plug in the second and run “Readwyn → Device” to write them, all but the time read, to the same book there ([why the order matters](/blog/sync-reading-progress-kobo-and-mac/)). None of it reaches the Kobo Books app on your phone. If a copied book never turned up on the Kobo in the first place, start with [why an EPUB doesn't show up on your Kobo](/blog/epub-not-showing-on-kobo/).
