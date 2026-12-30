+++
title = "Connect your Kobo or Kindle · Readwyn Help"
description = "Plug a Kobo or a Kindle into your computer, check that Readwyn finds it, and open the Sync screen for it."
weight = 10
[extra]
heading = "Connect your Kobo or Kindle"
area = "e-readers"
+++

Connect your e-reader each time you want to send books to it, remove books from it, or sync your reading with it. Readwyn works with a Kobo, a Tolino, and a Kindle.

1. Plug the e-reader into your computer with a USB cable. On a Kobo, tap "Connect" on its screen.
2. Readwyn shows the Sync screen of the e-reader. If you chose "Stay where I am" in Settings › E-readers, click "Sync" in the sidebar.
3. In the Mac App Store build, the first time an e-reader shows up as a drive, the Sync screen asks for access to it, for example "Give Readwyn access to KOBOeReader". Click "Select KOBOeReader…", then click "Allow" in the Finder window that opens at the device.
4. Check the top of the Sync screen: the name of the e-reader, "Connected over USB", the number of books on the device, the free space, and the firmware. The cards under it count the changes of each direction.

{{<plate screen="sync" alt="The Sync screen of a connected Kobo Clara 2E, with the two cards Device → Readwyn and Readwyn → Device." caption="The Sync screen of a connected Kobo." system="help" w={1280} h={800} />}}

## The device card in the sidebar

While an e-reader is connected, a card near the foot of the sidebar shows its name and its state:

- "Connected · 13 changes to review": the device and your library differ. Nothing changes until you review the changes and apply them.
- "Connected · up to date": the device and your library agree.
- "Connected · 22 books not in this library": the device has books that your open library does not have, so a sync skips them. See [Bring the books on your e-reader into Readwyn](@/help/bring-the-books-on-your-e-reader-into-readwyn.md).
- "Connected · needs access" (in the Mac App Store build): click "Give access…", then click "Allow" in the Finder window that opens at the device.

Two more lines can show under the state:

- "Eject to add 1 book": you sent a book, and the Kobo adds it after you [eject it](@/help/eject-your-kobo-or-kindle.md). The line stays until the eject.
- "1 more e-reader is connected": the card shows one e-reader at a time. To use the other one, eject the first.

"Review changes" (or "Open Sync" when there are no changes) and a click on the name of the device open the Sync screen. The button at the head of the card ejects the device. Without a device, the card names the e-reader that synced last, for example "Last: Kobo Clara 2E, 2 h ago".

## What Readwyn changes on your e-reader

Connecting an e-reader only reads it. Readwyn writes to it only when you send a book, remove a book, or apply a sync. At the first sync or send, Readwyn writes a small file that identifies the device (`.readwyn/device-id`). After a factory reset of the e-reader, Readwyn counts it as a new device. If Readwyn can’t read that file (a newer version of Readwyn wrote it, or it is damaged), Readwyn doesn’t write over it, and a sync or a send says so. Update Readwyn, or remove the file to make the e-reader a new device.

## On Windows and Linux

- On Windows, Readwyn finds an e-reader that Windows shows as a drive with a drive letter.
- On Linux, Readwyn finds an e-reader that your desktop mounts as a drive: in `/media/<your user name>` (Ubuntu, Debian) or in `/run/media/<your user name>` (Fedora).

## Which e-readers work

[The list of e-readers](@/e-readers.md) gives what Readwyn does with each Kobo, Tolino, and Kindle firmware. In short:

- A Kobo with firmware 3.19 to 6.0, and a Tolino made by Kobo (firmware 5), sync both ways.
- A Kindle syncs less than a Kobo, because it keeps less in files that a computer can reach. See [Send books to a Kindle and sync it](@/help/send-books-to-a-kindle-and-sync-it.md).
- The newest Kindles connect over MTP and do not show up as a drive. Readwyn finds them over USB and syncs them like the other Kindles, but most of them hide their firmware version and the Vocabulary Builder. These are the Kindle (2024) and later, the Kindle Paperwhite (2024) and later, every Kindle Colorsoft, and the Kindle Scribe from firmware 5.16.3.
- An older Tolino (firmware 1 to 16) takes the books that you send, and gives the highlights and notes of its file notes.txt. It keeps the rest of your reading inside the device, so nothing else goes either way. The list "Not available on this Tolino" on the Sync screen gives each reason.
