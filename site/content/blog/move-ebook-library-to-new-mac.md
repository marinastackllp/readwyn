+++
title = "Move your ebook library to a new Mac"
description = "Readwyn has no move command: close it, copy five items from its app folder, start Readwyn once on the new Mac, then put the copies into the new app folder."
date = 2026-11-24
updated = 2026-12-18
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["safety", "mac-app-store", "getting-started"]
topic = "library"
order = 87
share = "mac-library"
share_alt = "The Readwyn library in the grid view, with covers and the Kobo card in the sidebar"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-24T13:00:00Z"
+++

Readwyn has no command that moves a library, so you copy the folders yourself. Close the app on the old Mac, copy five items out of its app folder (`Libraries/`, `My Words/`, `fonts/`, `owner-id` and `libraries.json`), start Readwyn once on the new Mac, then put the copies into its app folder. On 10 November 2026 we tried this between two macOS virtual machines with the Mac App Store build, and the books, progress, highlights and My Words all arrived intact.

## Where the app folder is

The Mac App Store build runs in Apple's App Sandbox, so its app folder sits inside the app's container:

`~/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn/`

To reach it, hold the Option key in Finder's Go menu and choose Library, then open `Containers`, or use Go › Go to Folder and paste the path ([Apple's guide](https://support.apple.com/guide/mac-help/go-directly-to-a-specific-folder-on-mac-mchlp1236/mac) describes both).

## The steps

1. **Turn off the server, then close Readwyn on the old Mac.** If “Readwyn server” is on in Settings › Other devices, it keeps running after you quit and still holds the libraries, so turn it off first. Then quit Readwyn.
2. **Copy five items** from the app folder: `Libraries/`, `My Words/`, `fonts/` (it exists only if you added a font to the reader), `owner-id` and `libraries.json`. Any way of copying files between the Macs will do.
3. **Start Readwyn once on the new Mac, then close it.** The first start creates the app folder (in the Mac App Store build, the container), which doesn't exist before that.
4. **Put the copies into the new app folder.** The first start made its own `Libraries/`, `owner-id` and `libraries.json`: replace them with yours.
5. **Start Readwyn.** If your account name on the new Mac differs from the old one, fix `libraries.json` first ([see below](#a-different-account-name)).

`Libraries/` holds the data folder of each library, with its log and its book files. `My Words/` belongs to the app rather than to a library, which is why it's a separate copy. Every record in the log names the owner ID, so `owner-id` travels with the libraries. And `libraries.json` is the list of libraries that the app knows about. Apart from `libraries.json`, these are the items that [a backup](/blog/back-up-ebook-library/) should include.

## What you'll see on the new Mac

At the first start, Readwyn builds its cache again from the log on its own. In our check, covers showed, and a book opened at the same place in its text. Library health counts the files again, so its findings are complete only once the files have been read. Adding a book and a highlight on the new Mac worked without an error.

A Kobo that the old Mac synced is the same device on the new one. The library records the device, and the Kobo carries its own ID in `.readwyn/device-id`. In our check, the Sync screen kept the original “syncing since” date of 10 Nov 2026, and both directions counted the same changes as on the old Mac.

## A different account name

`libraries.json` stores the full path of each library's data folder, and that path includes your home folder. If your account name differs on the new Mac, each library shows “No books yet”. Before the first start with your copies, open `libraries.json` in a text editor and change the home folder in each path to the one on the new Mac.

## What stays behind

The copy brings the libraries, not the setup around them. On the new Mac you'll set these again:

- **App settings.** `settings.json` holds the theme, the accent and the reader settings. `config.json`, which holds a Google Books API key if you added one by hand, doesn't come either.
- **Readwyn server.** Its settings, the paired Macs and the reader apps (`server.json`, `macs.json`, `connection.json` and `reader-apps.json`) stay on the old Mac. The new Mac also has its own `device-id`, so every other Mac has to [pair with it again](/blog/pair-second-mac/), and each reader app needs adding again.
- **Keychain items.** The sign-in of each reading service and the keys of the pairings live in the Keychain, not in the app folder.
- **Access to your e-reader.** The sandbox's permission for each device and each folder you selected (`access.json`) doesn't move. The first time each e-reader connects, the Sync screen shows “Give Readwyn access to” followed by the name of the device, as [on a first connection](/blog/kobo-access-mac-app-store/).
- **Offline books and device backups.** Books kept offline from another device (`Offline/`) and the backups made before writes to an e-reader (`kobo-backups/`) stay put.
- **Dictionaries.** `Dictionaries/` stays behind. If you used Open English WordNet, download it again in Settings › Reading › Look up.

You can leave the caches in `~/Library/Containers/com.readwyn.Readwyn/Data/Library/Caches/readwyn/` behind as well. Readwyn rebuilds them.

If the books you're moving are still in a calibre library rather than in Readwyn, the steps above don't apply: copy the calibre library to the new Mac and [import it](/blog/import-calibre-library/) into Readwyn there.
