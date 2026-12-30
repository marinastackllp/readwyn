+++
title = "Send books to a Kindle and sync it · Readwyn Help"
description = "What Readwyn sends to a Kindle and brings back from it, which Kindles it finds, and how to make a classic Kindle show its new collections."
weight = 80
[extra]
heading = "Send books to a Kindle and sync it"
area = "e-readers"
+++

A Kindle keeps less in files that a computer can reach over USB than a Kobo does. So Readwyn does less with a Kindle, and the Sync screen tells you what it leaves out.

1. [Connect the Kindle](@/help/connect-your-kobo-or-kindle.md) with a USB cable, and give access to it if the Mac App Store build asks. For a Kindle that shows up as a drive, the Sync screen shows the name of the drive, for example "Kindle", until you give the Kindle another name.
2. Read the list "Not available on this Kindle" under the two cards: each thing that this Kindle cannot sync, with the reason.
3. [Send books](@/help/send-a-book-to-your-kobo-or-kindle.md) as to a Kobo. Readwyn converts each book to MOBI and copies it to the folder `documents`.
4. Run "Device → Readwyn" to bring your progress, highlights, and notes into Readwyn. From Kindle firmware 5.4.2, the words of the Vocabulary Builder come into My Words too, unless the Kindle hides them (see below).
5. On a classic Kindle (firmware 1 to 4), run "Readwyn → Device" to send your progress, and from firmware 2.5 your shelves, to it.
6. If that sync wrote collections, eject the Kindle, unplug it, and restart it from its Settings menu (see below).

{{<plate screen="sync-kindle" alt="The Sync screen of a Kindle, with the two cards and the list Not available on this Kindle, each item with its reason." caption="The Sync screen of a classic Kindle." system="help" w={1280} h={800} />}}

## What goes each way

- Progress comes from every Kindle that Readwyn finds, for MOBI books, and on firmware 5 also for AZW3 books. Progress goes to a classic Kindle only for a book that the Kindle has opened: open the book once on the Kindle first.
- Highlights and notes come from the Kindle. They never go to a Kindle.
- Some MOBI files hold the book twice, as MOBI and as AZW3. If a Kindle with firmware 5 opens such a file as AZW3, its progress and highlights do not come in. The review of the sync names the book if it leaves out highlights.
- Highlights come in as yellow. From Kindle firmware 5.18.1, yellow, pink, blue, and green highlights come in with their colour. A colour that you set in Readwyn stays.
- A Kindle keeps no reading status, rating, or time read that Readwyn can reach. These do not sync.
- For some books, the highlights come from the Kindle's file `My Clippings.txt`. A highlight that you delete on the Kindle stays in that file, so it stays in Readwyn.
- Collections of a classic Kindle (firmware 2.5 to 4) come in as shelves. Shelves go to a classic Kindle as collections. This is experimental.
- A Kindle has no KEPUB option, and a comic does not go to a Kindle.

## Make a classic Kindle show its new collections

A classic Kindle reads its collections only when it restarts from its Settings menu. The review shows "Restart the Kindle to see the collections" with the tag "Experimental", and the message after the sync ends with "Restart the Kindle to see the collections."

"After you apply, eject the Kindle and unplug it. On the Kindle, press Home, then Menu, choose Settings, press Menu again, and choose Restart. The power button does not load them. Readwyn backs up the old collections file first."

If the collections still do not show, the copy of your collections at Amazon can have replaced them. Turn off the wireless of the Kindle, sync again, and restart it again.

## Kindles that connect over MTP

The newest Kindles connect over MTP and do not show up as a drive. Readwyn finds them over USB, sends and removes books, and brings in your progress, highlights, and notes. Most of them hide the folder with the firmware version and the Vocabulary Builder, so Readwyn cannot read these. The newest Kindles are the Kindle (2024) and later, the Kindle Paperwhite (2024) and later, every Kindle Colorsoft, and the Kindle Scribe from firmware 5.16.3. [The list of e-readers](@/e-readers.md) gives what Readwyn does with each Kindle firmware.
