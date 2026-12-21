+++
title = "How to sync a Kobo on Linux"
description = "Readwyn on Linux syncs a Kobo as it does on a Mac. It finds the Kobo where udisks mounts it and backs up the Kobo’s database to ~/.local/share/readwyn."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "linux", "sync"]
topic = "kobo"
order = 38
share = "linux-library"
share_alt = "The library of Readwyn on Linux, with the Kobo card in the sidebar"
reviewed = 2026-11-01
review_rounds = 5
+++

Plug the Kobo in with a USB cable and let your desktop mount it, as it would any USB drive. Readwyn finds it where udisks puts it, the sidebar shows the Kobo card, and from there a sync works as it does on a Mac: open “Sync”, review a direction, apply.

The app runs on x86_64 and arm64. The [download page](/download/#linux) has the deb and rpm packages, and [Install Readwyn on Ubuntu](/blog/install-readwyn-on-ubuntu/) and [Install Readwyn on Fedora](/blog/install-readwyn-on-fedora/) go through the steps.

{{<plate screen="library" system="linux" alt="The library of Readwyn on Linux, with the window controls at the right of the top bar and the card Kobo Clara 2E, Connected · 13 changes, Review changes in the sidebar" caption="The Kobo card on Linux" />}}

The card gives the Kobo’s name and how many changes are waiting in both directions, for example “Connected · 13 changes”, and “Review changes” opens the Sync screen. A normal session is Device → Readwyn, then Readwyn → Device, and each direction [shows its changes](/blog/kobo-sync-preview/) before it writes any. Books go onto the Kobo with “Send to device” on the book’s page, [as on a Mac](/blog/send-books-to-kobo-from-mac/).

## If the Kobo doesn’t show up

Readwyn looks in the folders where udisks mounts removable devices:

| System | Folder |
|---|---|
| Ubuntu, Debian | `/media/<user>` |
| Fedora | `/run/media/<user>` |

`<user>` is your login name. If the card doesn’t appear, check that the desktop actually mounted the Kobo in one of these folders.

There’s no sandbox on Linux, so unlike the Mac App Store version, Readwyn doesn’t ask you to grant access to the Kobo.

## Where the backups go

Before each write, Readwyn copies the Kobo’s database into its app folder. On Linux that folder is `$XDG_DATA_HOME/readwyn`, which is `~/.local/share/readwyn` unless you’ve changed it, so the backups end up in `~/.local/share/readwyn/kobo-backups/`. The “Backups” section of Settings › E-readers has a button that opens it. The backup lands there even when your libraries live on another computer, such as a Mac or a headless `ryn-server`: that computer runs the sync on [a copy of the Kobo’s files](/blog/how-readwyn-writes-to-kobo-safely/), and the Linux machine with the Kobo backs up the database and writes the changes.

Where the Mac app says “this Mac”, the Linux app says “this computer”, so the backup note there reads “Before a sync writes to an e-reader, or a send changes the database of a Kobo, Readwyn saves on this computer a copy of each file that the write changes.”
