+++
title = "Where does Apple Books keep its files on a Mac?"
description = "In hidden folders of your user Library: store downloads in a Books app container, and imported EPUBs in a hidden iCloud Drive folder. Apple documents neither."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "pdf", "organizing"]
topic = "moving"
order = 3
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

In two hidden folders inside the Library folder of your home folder, and Apple's own guides name neither of them. Books you download from the Book Store go to `~/Library/Containers/com.apple.BKAgentService/Data/Documents/iBooks/Books`, according to [iDownloadBlog's guide](https://www.idownloadblog.com/2018/05/24/ibooks-library-location-mac/), last updated in August 2026. EPUBs that you imported yourself were under `~/Library/Mobile Documents/iCloud~com~apple~iBooks/Documents/iBooks/Books` for one user on [Apple's community forum](https://discussions.apple.com/thread/256106715) in July 2025. The poster who asked then found the EPUBs in a hidden “books” folder of iCloud Drive.

| Folder | What it holds |
|---|---|
| `~/Library/Containers/com.apple.BKAgentService/Data/Documents/iBooks/Books` | Downloads from the Book Store |
| `~/Library/Mobile Documents/iCloud~com~apple~iBooks/Documents/iBooks/Books` | EPUBs and PDFs that you added yourself, if Books keeps them in iCloud Drive |

The second folder applies if Books keeps your files in iCloud Drive. In [an older thread](https://discussions.apple.com/thread/251153381), an answer puts a PDF added to Books in that iCloud container when iCloud Drive for Books is on. If it's off, the same answer puts your own EPUBs and PDFs in the first folder, with the store downloads.

To open the container folder, choose Go › Go to Folder in Finder and start typing the path ([Apple's guide](https://support.apple.com/guide/mac-help/go-directly-to-a-specific-folder-on-mac-mchlp1236/mac)). Finder may refuse the iCloud folder: in [the older thread](https://discussions.apple.com/thread/251153381), the asker could open it only by pasting the path into Spotlight.

Neither path is a promise. The person who asked on the forum in 2025 had first looked in the container folder and found only audiobooks there. What found the EPUBs in the end was a Finder search for “.epub”, which the same reply had suggested.

## What the folders contain

Inside the `iBooks` folder of the container, iDownloadBlog lists four folders: `Books` for downloaded titles, `Downloads` for downloads that haven't finished, `Temporary`, and `Updates` for new versions of a book that wait to be installed. If `Books` holds only a file called `Books.plist`, nothing has been downloaded to this Mac. The books themselves don't carry their titles: each one is named with a string of numbers, so you can't tell one book from another by its name.

The same guide warns against deleting, renaming, or moving anything in these folders by hand, because such a change can break the structure of the library. Copy files out if you want them, and leave the originals where they are.

## If the command line can't list the folders

On a Mac with macOS 27.0.1, `ls` on `com.apple.BKAgentService/Data`, on `com.apple.iBooksX/Data` (the Books app's own container), on the group container `group.com.apple.iBooks`, and on `~/Library/Mobile Documents` each came back with “Operation not permitted”.

There's a way round that needs no folder. iDownloadBlog's guide gives it: open the All collection in Books, click the three dots under the book, choose Download, and then drag the book from the Books window to the desktop or to a folder. The copy that lands there has the book's real title instead of a number. PDFs come out the same way.

## Freeing the space instead

If what you really want is the disk space back, you don't need the folders either. Apple's guide to [deleting books in Books on Mac](https://support.apple.com/guide/books/delete-books-or-audiobooks-ibks67184a3a/mac) has you click the More button on a book, then Remove, then Remove Download. Book Store purchases stay in iCloud and download again whenever you want them. The same page shows how to set a collection to remove downloads automatically when you finish a book.

macOS counts these files too. In System Settings, General, Storage, Books has no row of its own: [Apple's storage guide](https://support.apple.com/guide/mac-help/change-storage-settings-mchl3d437fbc/mac) puts it in “TV, Music, Books, and Podcasts”, and says that each app category holds purchases that can be removed from the Mac and downloaded again.

If you're moving your own EPUBs out of Books ([which books can leave, and how they get to a Kindle or a Kobo](/blog/move-apple-books-purchases-to-kindle-or-kobo/)), a library app with a folder you can open helps. Readwyn keeps each library in its own data folder, and Settings › Libraries has “Show in Finder” for each library of the Mac. Book files dragged from Finder onto its window come in like any other book ([adding books by dragging them onto the window](/blog/add-books-by-dragging/)).
