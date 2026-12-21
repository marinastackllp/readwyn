+++
title = "Why your Kobo does not sync new books"
description = "A Kobo fetches new store books only when a Wi-Fi sync runs on the right account. Check the network, the account, the archive, and free space, then repair the account."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "sync"]
topic = "fixes"
order = 8
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

Check two things first: that a sync really ran, and that the Kobo is signed in to the account that bought the book. A Kobo downloads new purchases only during a Wi-Fi sync, and only for the account it's signed in to. If both are right, the book may be in your archive, the Kobo may be out of space, or its copy of your account may need a repair. Most of these checks come from Kobo's own [list for missing books](https://help.kobo.com/hc/en-us/articles/360017605054-Troubleshoot-eBook-and-audiobook-issues).

One case is different: a book you copied over by cable, yourself or with an app on your computer, never comes through a Wi-Fi sync at all.

## Start a sync by hand

Kobo's article on [syncing over Wi-Fi](https://help.kobo.com/hc/en-us/articles/360017513334) has three steps: go to the Home screen, tap the Sync icon at the top, and tap Sync now. That sync downloads the books you've bought recently, previews you added to your account, your bookmarks and annotations, and any software update. Once it's done, new books show on the Home screen and in My Books.

Leave the Kobo awake while it works. Kobo's page on [turning the eReader on and off](https://help.kobo.com/hc/en-us/articles/360017477434) warns that putting it to sleep “can interrupt things like syncing”. A quick press of the power button is enough to send it to sleep.

If Sync now finishes and the book still isn't there, turn the Kobo off and on, then sync again: that's the second step on Kobo's list.

## The Kobo isn't on Wi-Fi

If Sync now fails, the network is the first suspect. Kobo's page on [fixing Wi-Fi issues](https://help.kobo.com/hc/en-us/articles/360017478194-Fix-Wi-Fi-issues-on-your-Kobo-eReader) points to one trap: most Kobo eReaders join only 2.4 GHz networks. The Kobo Elipsa, released in June 2021, and the models after it can use 5 GHz as well. If your router offers only 5 GHz, an older Kobo can't see it. [Which Kobo you have](/blog/which-kobo-do-i-have/) settles which side of that line yours is on.

The same page's other steps are the usual ones: check that the network works on a phone, turn Wi-Fi off and on, update the Kobo, restart it, restart the router, then remove the network and add it again. The list also has a factory reset. Keep that for last: the page says it erases your bookmarks, annotations, and settings.

## The Kobo is signed in to another account

Kobo's page on [checking the account](https://help.kobo.com/hc/en-us/articles/360017765893) tells you to open More, then Settings, then Accounts, and read the email address under Kobo. Compare it with the address on the receipt for the book. If they differ, the Kobo is syncing a library that doesn't have the book.

## The book is in your archive

A book in the archive of your Kobo account doesn't go to your devices: Kobo's page on [deleting a book](https://help.kobo.com/hc/en-us/articles/360017640033-Delete-a-book-from-your-eReader) says a book removed from My Books stays out of your library “even after you sync”. To restore it, follow Kobo's article on [moving items out of the archive](https://help.kobo.com/hc/en-us/articles/360017765873) on kobo.com: open My Books from your profile, click Archive, click the three dots next to the book, choose Restore to Library, and confirm with Yes, Move to Library. Then sync the Kobo again, and the book appears in My Books.

## The book is there but not downloaded

A synced book can sit in My Books without its file. Kobo's page on [searching your eReader](https://help.kobo.com/hc/en-us/articles/360017513474) has you tap the magnifying glass, switch the search from the Kobo Store to My Books, and type the title or author. If the result has “Download” beside it, tap the cover and wait for the download to finish.

If the download itself won't complete, the Kobo may be short of space. Kobo's [Kobo Cloud page](https://help.kobo.com/hc/en-us/articles/42850160943511-Kobo-Cloud-upload-eBooks-and-documents-with-Kobo-Stack) says that if your device is low on storage, “new uploads and synced content may not download successfully.” Remove books you've finished and sync again.

## Repair the account

When none of that helps, Kobo suggests a [repair of the account](https://help.kobo.com/hc/en-us/articles/360017605394) on the eReader: More, Settings, Device information, then Repair next to your Kobo account, and Repair now. It needs Wi-Fi, and with a large library it “may take a while”.

The last step on Kobo's list is to sign out of the Kobo and sign in again. Think twice before that one if your Kobo holds books you added yourself. Kobo's article on [missing books after a software update](https://help.kobo.com/hc/en-us/articles/43753873356055-Missing-books-reading-stats-or-notes-after-Kobo-software-update) warns that signing out or a reset can permanently delete what lives only on the eReader: sideloaded books and their annotations, My Words, reading stats, and Adobe authorisation.

## Books you copied over USB never sync

Wi-Fi sync brings what your Kobo account holds. An EPUB you copied over USB isn't in your account, so no sync fetches it, and no sync will copy it to your second Kobo either ([what a Kobo sync carries for a sideloaded book](/blog/does-kobo-sync-sideloaded-books/)). A book you uploaded to Kobo Cloud does come down with a sync, like a purchase, and on some models so does one from [Dropbox or Google Drive](/blog/send-books-to-kobo-with-dropbox-or-google-drive/). A Kobo adds a copied book when you eject it and it shows “Importing content”, and [why an EPUB does not show up on your Kobo](/blog/epub-not-showing-on-kobo/) goes through that route in order, from the eject to DRM.

The same goes for Readwyn. Its sync carries highlights, progress, and reading data between your Mac and the Kobo, and never adds a book: a book goes to the Kobo only with “Send to device”, which writes it to the Kobo over USB. The message afterwards says what to do next: “Copied to the device. Eject the device so it adds the book.” [Sending books to a Kobo from a Mac](/blog/send-books-to-kobo-from-mac/) has the steps.

## After a Kobo software update

One fault is Kobo's own, and it hits only the Kobo Libra Colour, Clara BW, and Clara Colour. After the beta software 5.18.270971 or 6.0.274403 (you can see your version under More, Settings, Device information), the [update article](https://help.kobo.com/hc/en-us/articles/43753873356055-Missing-books-reading-stats-or-notes-after-Kobo-software-update) gives two more reasons. Library loans stop arriving until you link your library card again under Discover, then Libby. And a book that you put inside the hidden `.kobo` folder after the 6.0 update isn't imported: copy it to the top level of the Kobo instead.

If sideloaded books vanished after that beta, the same article names the software versions that bring them back, and asks you not to roll back the software, reset the Kobo, or sign out while you wait.
