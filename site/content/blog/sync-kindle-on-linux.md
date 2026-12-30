+++
title = "How to sync a Kindle on Linux"
description = "Readwyn syncs a Kindle on Linux as on a Mac. It finds an older Kindle as a drive that udisks mounts, and a Kindle Scribe or a 2024 Kindle over MTP."
date = 2026-11-27
authors = ["Siddharth Venu"]
updated = 2026-12-30
draft = false

[extra]
tags = ["kindle", "linux", "sync"]
topic = "kindle"
order = 7
share = "linux-library"
share_alt = "The library of Readwyn on Linux, with the card of a connected Kobo in the sidebar"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Connect the Kindle with its USB cable and let your desktop mount it. Readwyn looks for it where udisks mounts removable devices: `/media/<user>` on Ubuntu and Debian, `/run/media/<user>` on Fedora, with your login name as `<user>`. Once the Kindle is there, a card for it appears in the sidebar, and the rest is [the sync that a Mac gets](/blog/sync-kindle-with-mac-without-calibre/). “Review changes” opens [the Sync screen](/features/#kobo), and each direction, “Device → Readwyn” and “Readwyn → Device”, lists its changes before anything is written. Readwyn installs from a deb or an rpm package for x86_64 and arm64 on [the download page](/download/#linux), and [Install Readwyn on Ubuntu](/blog/install-readwyn-on-ubuntu/) goes through the steps.

The newest Kindles don't mount. The Kindle Scribe moved from USB mass storage to MTP, the Media Transfer Protocol, with [software 5.16.3 in 2023](https://blog.the-ebook-reader.com/2023/09/01/kindle-scribe-now-supports-mtp-instead-of-usb-mass-storage-after-update/), and since then it no longer shows up as a drive. The basic Kindle, the Paperwhite and the Colorsoft of the line-up that Amazon [announced on 16 October 2024](https://press.aboutamazon.com/2024/10/amazon-launches-entirely-new-kindle-lineup-including-reimagined-kindle-scribe-and-first-ever-color-kindle) use MTP as well, as [The eBook Reader reported](https://blog.the-ebook-reader.com/2024/11/01/how-to-connect-kindles-to-macs-to-transfer-connect-via-usb/) on 1 November 2024. None of them mounts as a drive, on Linux or [on a Mac](/blog/kindle-not-showing-up-on-mac/), so Readwyn reaches them over MTP. The deb and rpm packages add the rule that lets you open such a Kindle. If your file manager has opened it, unmount it there first, because another program can't use it at the same time. If you aren't sure which model you have, [Which Kindle do I have?](/blog/which-kindle-do-i-have/) tells them apart.

## The Kindle that was checked on Linux

On 21 November 2026 the sync ran on Linux against a copy of the disk of a real Kindle. It's a classic Kindle, from the generation with firmware 1 to 4, which keeps an `.mbp` file beside each book it has opened. The machine was a virtual machine with Ubuntu 24.04 and GNOME on arm64, and udisks mounted the copy at `/media/admin/Kindle`. A test of Readwyn's sync code then went through each feature on that mount:

- Readwyn found the Kindle with 5 books, gave it the keyboard drawing of a classic Kindle, and reported the same unavailable features as on a Mac.
- Device → Readwyn brought in the progress of four books (1%, 0%, 30% and 2%), and a note from the Kindle's own user's guide arrived anchored to its place in the library's copy of the book.
- Readwyn → Device backed up one book's `.mbp` file and wrote 60% into it, and put the shelf “Readwyn test” into a new `system/collections.json` as a collection.
- A book sent from the library arrived as `documents/A Sent Book - Readwyn Test.mobi`, and “Remove from device” deleted it again.
- With a write held open, the eject waited 1.9 seconds for it to end, and then udisks unmounted the volume and `/media/admin/Kindle` went away.

No Kindle with firmware 5 or later, such as a Touch, a Paperwhite from before 2024, a Voyage or an Oasis, was part of that run. The Linux app [has every feature of the Mac app](/features/#linux), so such a Kindle should sync there as it does on a Mac, bringing its data in and writing nothing back, but no check has used one on Linux yet.

## What goes each way

A classic Kindle syncs in both directions. Its first card reads “Bring progress, highlights, notes and shelves from the Kindle into the library.” and its second “Send progress and shelves from the library to the Kindle.” Progress goes back only to a book that the Kindle has opened at least once. Shelves go back as collections, which is experimental: the review carries the notice “Restart the Kindle to see the collections”, with the steps of the restart from the Kindle's Settings menu.

On firmware 5 or later, progress (of MOBI and AZW3 books, not KFX), [highlights and notes](/blog/kindle-highlights-in-ebook-library/), and the words of [the Vocabulary Builder](/blog/kindle-vocabulary-builder-on-mac/) come in, and nothing goes back. Most Kindles that connect over MTP hide the Vocabulary Builder, so no words come from them. Reading status, rating and time read don't sync with any Kindle, because a Kindle keeps none of them in a file that Readwyn can reach over USB.

Books go over with “Send to device” on the book's page. A Kindle doesn't read EPUB over USB, so Readwyn converts the book to MOBI and writes it to `documents/<title> - <first author>.mobi`, [as it does from a Mac](/blog/put-epub-on-kindle-from-mac-usb/). Comics stay behind, with “Not copied: a Kindle does not read comics”.

## Ejecting through udisks

“Eject device” at the top of the Sync screen hands a mounted Kindle to udisks: it unmounts the volume, then powers off the drive that the volume sits on, the same two steps as `udisksctl unmount` and `udisksctl power-off`. A drive that can't be powered off still counts as ejected, since its volume is already gone. The check above covered the unmount. A disk in a virtual machine isn't removable, so the power-off on real hardware wasn't part of it.

When the eject of a mounted Kindle is done, the message is “Ejected Kindle. You can unplug it.”, with the name that you gave the Kindle in Readwyn, or else the name of its drive. If Readwyn is still writing (a book going over, a Readwyn → Device sync, a removal), an alert says “Readwyn is still writing to the Kindle”, with “Wait” and “Stop and eject”. Even “Stop and eject” waits for the write to finish, however long it takes, and a message says so until the eject starts.

## Backups and access

Before each write of progress or collections, Readwyn copies the old file into its app folder. On Linux that's `$XDG_DATA_HOME/readwyn`, which is `~/.local/share/readwyn` unless you've changed it, and the Kindle's files land in `kobo-backups/` there, in a folder whose name ends in `-kindle`, beside the backups of any Kobo. After a Readwyn → Device sync the message adds “The Kindle’s files are backed up.”

Readwyn on Linux runs without a sandbox, so there's no “Give Readwyn access to Kindle” step of the kind that the Mac App Store version shows the first time a device connects. If you also sync a Kobo, [its Linux post](/blog/sync-kobo-on-linux/) covers the same folders from the Kobo's side.
