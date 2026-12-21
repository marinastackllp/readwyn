+++
title = "Download books to an e-reader over Wi-Fi from your own library"
description = "Download books from your Readwyn library to an e-reader over Wi-Fi with an OPDS app such as KOReader, with one sign-in per device and a password that’s easy to type."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["opds", "reader-apps", "home-server"]
topic = "opds"
order = 66
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps, with reader apps named for a Kindle Scribe and a Boox Note Air"
reviewed = 2026-11-01
review_rounds = 5
+++

Readwyn gives each e-reader a password of its own, something like `k7mq-2xfp-9rtw-hb3n`, plain enough to type on the e-reader itself. With that password, a user name, and an address, an OPDS reader app such as KOReader downloads books from the library on your Mac over your home Wi-Fi.

On the Mac, it takes three settings in Settings › Other devices: “Readwyn server” on, the e-reader’s network in “Listen on”, and “Share with reader apps (OPDS)” on. [Browse your ebook library from your phone on the home network](/blog/browse-ebook-library-from-phone/) explains “Listen on” and the warnings that come with it.

## One sign-in for each e-reader

Click “Add a reader app…” and type a name for this e-reader and its app. The sheet’s hint is “The name helps you tell the reader apps apart.” Readwyn builds the user name from it: the ASCII letters and digits in lower case, words joined by hyphens, 24 characters at most. “Kindle Scribe KOReader” becomes `kindle-scribe-koreader`. If another reader app already has that user name, the new one gets `-2` on the end, then `-3`.

{{<plate screen="reader-apps" alt="Settings › Other devices › Reader apps: the address http://192.168.1.20:7314/opds with a warning about the Wi-Fi, and three reader apps: Kindle Scribe KOReader, last connected today, Sid’s iPad · Panels, last connected yesterday, and Boox Note Air, never connected" caption="One reader app for each e-reader" class="whole" w={880} h={1143} />}}

## A password you can type on an e-reader

The next sheet takes the name you typed as its title, with “In the reader app, add an OPDS catalogue and type:” in smaller text below. It shows the address, user name, and password, each with a Copy button, though Copy won’t help much if you’re typing on the e-reader.

That’s why the password has 16 characters in four groups of four, all lowercase letters and digits, with no i, l, o, 0, or 1, so there’s little to mistype. It’s random, with about 79 bits of entropy.

You see it once: “Shows only now. If you lose it, remove the reader app and add it again.” Readwyn keeps only a salted hash, never the password itself.

## Download a book

On the e-reader you browse your libraries by author, series, or shelf, or search them. Each book offers one download per format, the EPUB first ([which one to take](/blog/download-books-to-moon-reader-from-mac/)). In Readwyn’s test with KOReader, the EPUB 3 of “Crime and Punishment” downloaded and opened ([the full test](/blog/opds-catalogue-for-koreader/)).

To see the books you’re reading on the Mac, tick “Currently reading” next to the e-reader in the list. The catalogue then lists them, without your progress.

## If you lose an e-reader

Click “Remove…” next to it in the list of reader apps. The same goes for one you give away. Readwyn asks first, then shuts it out at once: its next request is refused with HTTP 401, even on a connection that’s already open. Your other e-readers keep their passwords.

## A Kobo over USB

A Kobo can also go by cable. Plugged into the Mac, it takes books over USB with “Send to device” ([how to send books to a Kobo](/blog/send-books-to-kobo-from-mac/)). A sync also brings your progress, highlights, and time read back to the Mac, which the read-only catalogue can’t do.
