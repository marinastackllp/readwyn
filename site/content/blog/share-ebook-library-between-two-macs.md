+++
title = "Share one ebook library between two Macs"
description = "Two Macs can use one Readwyn library with nothing to sync: one Mac keeps the books and reading data, and the other opens them over your home network."
date = 2026-10-31
updated = 2026-12-18
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["other-macs", "home-server"]
reviewed = 2026-11-01
review_rounds = 5
topic = "devices"
order = 82
share = "mac-notebook"
share_alt = "The Notebook, with the highlights of Middlemarch grouped by chapter, their colours, and a note"
+++

One Mac keeps the books, your progress, your highlights, and My Words. The other pairs with it and opens those same libraries over your home network. Because they live in one place, there's nothing to sync between the two Macs.

To set it up, turn on “Readwyn server” in Settings › Other devices on the Mac that keeps the books and choose your network in “Listen on”. Then [pair the second Mac](/blog/pair-second-mac/) once. The server keeps going after you quit Readwyn and starts again when you log in.

Once paired, the second Mac opens with the first Mac's libraries. Its library switcher names the other Mac, says whether it's connected, and shows this Mac's level. The libraries the second Mac had before aren't touched, and “Use the libraries on this Mac” takes you back to them at any time. You see one Mac's libraries at a time; Readwyn never merges two.

## What both Macs share

Either Mac shows the same books, covers, and details. Your progress and the status of each book are the same on both, and so are your highlights, notes, My Words, time read, and reading stats.

Each Mac checks for changes every 2 seconds, so a highlight you make on one shows up on the other almost at once. An open book or an open edit sheet isn't reloaded until you close it.

{{<plate screen="notebook" alt="The Notebook: the books with highlights at the left, and the highlights of Middlemarch at the right, grouped by chapter, with their colours, pages, and a note" caption="The Notebook lists the same highlights on either Mac" w={1280} h={1000} />}}

Some things belong to the Mac in front of you rather than to the library. The theme and the reader settings are per Mac, and so are the dictionaries and their order (each Mac downloads Open English WordNet for itself). A spoken word uses the voices installed on the Mac you're reading on.

What the second Mac may change depends on [its level](/blog/read-guest-admin-access-levels/), which you set on the first Mac: Guest, Read, or Admin. Read is the default. A Read Mac saves your place and your highlights and can sync an e-reader plugged into it, but adding, removing, or editing books needs Admin.

## Limits

Both Macs have to be on the same home network. There's no access from outside it and no hosted service: your library stays on your own Mac. If that Mac can't be reached, the second one shows the last lists it saw and the books you [kept with “Available offline”](/blog/keep-book-offline-on-laptop/).
