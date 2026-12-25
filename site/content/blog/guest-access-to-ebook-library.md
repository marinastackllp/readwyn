+++
title = "Give another Mac guest access to your library"
description = "Pair a Mac at the Guest level: it can open every book in your libraries, but only in private reading, so nothing it reads is saved."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["other-macs", "privacy"]
reviewed = 2026-11-01
review_rounds = 5
topic = "devices"
order = 85
share = "mac-reader-private"
share_alt = "The reader in private reading, with the pill Private reading · nothing is saved"
+++

A Mac paired at the Guest level can open every book in your libraries, but each one opens in private reading: it saves no progress, no time read, no highlights, and no status. It can't add, remove, or edit books either. Your reading data stays exactly as it was, and you can [raise or lower the level](/blog/read-guest-admin-access-levels/) whenever you like.

## Pairing as a guest

First, “Readwyn server” has to be on, with your network chosen in “Listen on”. The [steps for pairing a second Mac](/blog/pair-second-mac/) go through that, and through the errors you might see. Then:

1. Choose “Pair a device…”. The sheet shows your Mac's address, a 6-digit code, and “It can” with a level. Under the code it says “Works once, for the next 10 minutes.”
2. Set “It can” to Guest. The menu describes it as “Read books. Nothing is saved; every book opens privately.”
3. On the other Mac, open Settings › Other devices › Another device, type the address, choose Connect, and enter the code.

If the other Mac sends a request instead of entering a code, the request appears in “Paired devices” with a level menu, Deny, and Allow. Set the menu to Guest before you allow it. Allowing from the notification gives Read instead, though you can lower it to Guest in the list afterwards.

## What the Guest Mac shows

Under “Your access” in Settings › Other devices, the Guest Mac says “Read every book privately. Nothing is saved.” It doesn't show what it can't use:

- The book screen's main button is “Read privately”, with no status, no “Edit details”, and no “…” menu, so there's no “Available offline” either.
- The reader's top bar shows the pill “Private reading · nothing is saved”.
- Selecting text offers no highlight colours; the popover says “No highlights in private reading”.
- There's no Stats in the sidebar.
- The Notebook has My Words and no highlights.
- The library shows no status, progress, or rating, and neither do the 3D library and the page of a series.

You can share those last three. On your Mac, “Guests can see” under “Pair a device…” has the switches “Status”, “Progress and last read”, and “Rating”. They count for every Guest Mac, and all three are off at first. Your reviews, highlights, and reading time stay hidden either way.

{{<plate screen="reader-private" alt="A two-page spread in the reader with the pill Private reading, nothing is saved, in the top bar, and a selection popover that says No highlights in private reading" caption="Each book on a Guest Mac opens in private reading" />}}

Looking up a word, hearing it spoken, copying text, and finding text in the book all still work, with the Guest Mac's own dictionaries and voices. It's the same private reading that [“Read privately”](/blog/read-a-book-privately/) gives you for one book on your own Mac.

## Changing the level or removing the Mac

In “Paired devices” on your Mac, each device has a level menu and “Remove…”. The other Mac picks up a new level within about 30 seconds while its window is open, without having to reconnect. “Remove…” asks first, and a removed Mac can't connect again until it pairs with a new code.

## When the Guest Mac asks for more

The Guest Mac has “Ask for Read access…” under “Your access”. Your Mac then posts a notification such as “Living room iMac asks for Read access.”, with “Allow gives it the Read level. You can change it in Settings.” You can answer there or in “Paired devices”. If you deny it, the Guest Mac keeps its level and shows a line such as “Sid’s iMac did not allow Read access.”
