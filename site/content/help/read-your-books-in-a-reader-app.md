+++
title = "Read your books in a reader app on a tablet or a phone · Readwyn Help"
description = "Let a reader app such as KOReader, Thorium, or Moon+ Reader browse your libraries and download books over your home network, with its own password."
weight = 140
[extra]
heading = "Read your books in a reader app on a tablet or a phone"
area = "libraries"
+++

Reader apps on a phone, a tablet, or an e-reader, for example KOReader, Thorium, Moon+ Reader, Panels, or Chunky, can browse your libraries and download books. They change nothing in Readwyn. Do this on the computer that keeps your books.

1. Turn on "Readwyn server", and choose your network in "Network": see [Share your libraries on your home network](@/help/share-your-libraries-on-your-home-network.md).
2. In Settings › Other devices › "Reader apps", turn on "Share with reader apps (OPDS)". Readwyn shows the "Address" of the catalogue, for example "http://192.168.1.20:7314/opds".
3. Click "Add a reader app…", and type a "Name" that tells you which app it is, for example "Kindle Scribe KOReader". Turn on "Show Currently reading" if the app should also list the books that you are reading now.
4. Click "Add". Readwyn shows the "Address", the "User name", and the "Password", each with "Copy".
5. Write down the password now. Readwyn shows it only this once.
6. In the reader app, add an OPDS catalogue, and type the address, the user name, and the password. Then click "Done" in Readwyn.

{{<plate screen="reader-apps" alt="The part Reader apps of Settings, Other devices: Share with reader apps (OPDS) on, the address with Copy, Catalogue port 7314, Other names, the warning about the network, three reader apps with Currently reading and Remove…, and Add a reader app…." caption="Each reader app has its own row and its own password." system="help" w={880} h={960} />}}

## What a reader app sees

- Every library of this computer. You cannot share only one library.
- The books and their covers, to download. It shows no status, no progress, no rating, and no review.
- With "Currently reading" on in its row, also the list of the books that you are reading now, without your progress.

## Stop a reader app

Click "Remove…" in the row of the app, then "Remove reader app". The app can no longer open the catalogue, at once. The books that it downloaded stay on the device. To stop every reader app, turn off "Share with reader apps (OPDS)".

If you lose a password, remove the reader app and add it again.

## Safety

The warning under the address names your network: anything on it can reach the catalogue, and reader apps send their password without encryption. Share only on a network that you trust. The catalogue works on your home network only.

## Two ports

"Catalogue port" (7314 at first) is the port of the reader apps. "Port for devices" (7313 at first) is the port of Readwyn on your other computers. Type the address that "Reader apps" shows, with its port.

## If the app cannot connect

- The catalogue answers only under the address or the ".local" name of this computer. If the app reaches this computer by another name, for example one from your router, type it in "Other names" and press Return (Enter on Windows and Linux). Separate names with commas.
- If Readwyn says "Only apps on this computer can reach the catalogue." ("this Mac" on a Mac), choose your network in "Network".
- "Readwyn can’t read the list of the reader apps …" with **Reset…** under it: a newer version of Readwyn wrote the list, or the file is damaged. Install the newer version again, or click **Reset…** and add each reader app again. Your paired devices stay. Readwyn keeps the old file beside the new one, with ".damaged-" and the time at the end of its name.
- Each row says when its app last connected, for example "Last connected today", or "Never connected".
- A Linux home server without a screen cannot share with reader apps yet.
