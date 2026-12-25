+++
title = "Read, Guest, and Admin: access levels for your ebook library"
description = "What a paired Mac can and can't do at the Readwyn levels Guest, Read, and Admin, and how to change a level or answer a request for more access."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["other-macs", "privacy", "home-server"]
reviewed = 2026-11-01
review_rounds = 5
topic = "devices"
order = 87
share = "mac-settings-devices"
share_alt = "Settings › Other devices, with paired devices at the levels Admin, Guest, and Read"
+++

Every Mac you pair with your libraries gets one of three levels: Guest, Read (the default), or Admin. The Mac that holds the libraries is always Admin for itself.

## The three levels

The level menu in Settings › Other devices sums up each one in a line:

| Level | What the menu says |
|---|---|
| Guest | “Read books. Nothing is saved; every book opens privately.” |
| Read | “Also keep progress, highlights, notes and My Words, keep books offline and sync an e-reader.” |
| Admin | “Everything, also adding and removing books, editing details, libraries and these settings.” |

Admin gets a second line as a warning: “Only for a device you own. It can delete books and libraries for every device.”

{{<plate screen="settings-devices" alt="Settings, Other devices: Paired devices with Studio Mac mini at Admin, Living room iMac at Guest, and Old MacBook Pro at Read, each with a level menu and Remove" caption="Each paired device has its own level" class="whole" w={880} h={1143} />}}

### Guest

A [Guest Mac](/blog/guest-access-to-ebook-library/) can browse the lists, open any book or comic, look up words, and search inside a book. Every book opens in private reading, so nothing it does is saved. Its book screen offers “Read privately” and leaves out the controls that would change anything. There's no Stats and no year in review, and it can't keep books offline. It sees no status, progress, or rating of your books unless you turn on the switches under “Guests can see”.

### Read

A Read Mac can also see and change your reading data, just as you can on the Mac that holds the libraries:

- progress, the reading status, and shelves, even for many books at once,
- the rating, the review, and its spoiler flag,
- highlights, notes, and My Words,
- keeping books [offline](/blog/keep-book-offline-on-laptop/) with “Available offline”,
- the sync of an e-reader and sending books to it, with “Remove from device”,
- the reading stats and year in review.

What it can't do is add or remove a book, convert it, edit its details or its cover, or fetch metadata.

### Admin

An Admin Mac can also change the libraries themselves and Readwyn server's settings. That covers adding, removing, converting, and editing books, fetching metadata, importing from calibre, creating and renaming libraries, and running compaction. Connecting or disconnecting a reading service, and pairing or removing a device, need Admin.

## What the other Mac sees

On a paired Mac, Settings › Other devices has a “Your access” section, marked “Set on Sid’s iMac”, that says what the level allows. At Read it says “Read, keep your place, highlight, keep books offline and sync an e-reader.” A Read Mac never shows “Edit details”: the app leaves out each control the level doesn't allow. The library switcher's menu gives the level as well.

## Changing a level

In Settings › Other devices on the Mac that holds the libraries, every device under “Paired devices” has its own level menu. While its window is open, a paired Mac asks for its level every 30 seconds, so it picks up a change without reconnecting.

A pairing code carries a level too. Set it in “It can” on the “Pair a device…” sheet before you hand the code over.

## Asking for more

A Guest or Read Mac can ask to move up one level: “Your access” has “Ask for Read access…” on a Guest Mac and “Ask Sid’s iMac for Admin access…” on a Read Mac. On the Mac that holds the libraries, the request shows up both as a notification with Allow and Deny and as an entry in “Paired devices”. Allow gives the level that was asked for. Deny leaves the level as it was, and the other Mac shows that the request was turned down. A request waits for 24 hours, and a new one replaces the old.

## Reader apps

A reader app such as KOReader, which reads your libraries over [OPDS](/blog/what-is-opds/), isn't a paired Mac. It gets the Guest level, so its feeds show no status, progress, rating, or review. The one exception is each reader app's “Currently reading” setting, which lets that app see the books you're reading, though not your progress in them.
