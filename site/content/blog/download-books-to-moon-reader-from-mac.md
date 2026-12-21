+++
title = "Download books to Moon+ Reader from your Mac"
description = "Download books from the Readwyn library on your Mac to Moon+ Reader over Wi-Fi, and pick between the EPUB 3 copy and the original file."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["opds", "reader-apps", "phones"]
topic = "opds"
order = 61
share = "mac-settings-devices"
share_alt = "Settings › Other devices, with Readwyn server on, the network in Listen on, and the paired devices"
reviewed = 2026-11-01
review_rounds = 5
+++

In Readwyn’s OPDS catalogue, a book that Readwyn converted gives Moon+ Reader a choice of two files: the EPUB 3 copy that Readwyn made, and the original you added, such as a MOBI, AZW3, PDF, or EPUB 2. Moon+ Reader downloads whichever you pick straight from the Mac over your home Wi-Fi.

## What the Mac has to do

Moon+ Reader downloads from the Mac itself, so the Mac has to be on, with you logged in. Readwyn doesn’t have to be open. The line under “Readwyn server” in Settings › Other devices says so: “Other devices can open the libraries of this Mac. It keeps running when you quit Readwyn, and starts at login.”

With that setting on, pick your Wi-Fi in “Listen on”, turn on the catalogue under “Reader apps”, and add a reader app called “Moon+ Reader”. The sheet that follows gives the address, user name, and password to type into the app. Moon+ Reader itself hasn’t been tried against the catalogue yet. KOReader has, and [its post](/blog/opds-catalogue-for-koreader/) gives the steps and what happened.

{{<plate screen="settings-devices" alt="Settings › Other devices: Readwyn server is on and running with 2 devices connected, Listen on shows Wi-Fi · 192.168.1.20 with port 7313 and a warning, the paired devices, and the reader apps with the address http://192.168.1.20:7314/opds" caption="Readwyn server on, listening on the Wi-Fi" class="whole" w={880} h={1143} />}}

## Which file to download

Each book lists one download per format, with its file type and size, always in this order:

1. The EPUB that Readwyn’s own reader opens: the converted EPUB 3, labelled “EPUB 3”, or the original EPUB if there’s no converted copy.
2. The original file the EPUB 3 was made from, such as “MOBI (original)” or “EPUB (original)”.

Take “EPUB 3” if you want what Readwyn itself reads, or the original if you want the file exactly as it came; Readwyn never changes it. A book that Readwyn couldn’t convert, such as a scanned PDF, has only its original, and a comic has only its archive (CBZ, CB7, or CBT). The [formats section](/features/#formats) on the home page covers the conversion.

Nothing you do in Moon+ Reader reaches back to the Mac. The catalogue is read only, so what you read there doesn’t move your place in Readwyn.

## File names

Readwyn suggests a name made of the title and the first author, for example `Klara and the Sun - Kazuo Ishiguro.epub`. It sends that name twice, once in plain ASCII and once in UTF-8, so an app that reads the UTF-8 version keeps a title in Tamil or any other script intact.
