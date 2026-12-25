+++
title = "Connect your Goodreads account · Readwyn Help"
description = "Enter your Goodreads developer key, connect your Goodreads account to Readwyn, and know where Readwyn keeps the key and the sign-in."
weight = 20
[extra]
heading = "Connect your Goodreads account"
area = "services"
+++

Connect Goodreads before your first sync of shelves, ratings, and reviews with Goodreads. You need a Goodreads developer key and its secret: Goodreads gave no new keys after 8 December 2020, so only a key that Goodreads gave you before then works.

1. Open Settings: press ⌘, on a Mac, Ctrl+, on Windows and Linux. Click the tab "Reading services".
2. The row "Goodreads" says "Needs a developer key". Click "Add key…".
3. In the sheet "Goodreads developer key", enter the "Key" and the "Secret", then click "Save". Readwyn checks the key with Goodreads first, and the button says "Checking…".
4. In the row "Goodreads", click "Connect…".
5. In the browser, sign in to Goodreads and allow access for Readwyn.
6. Back in Readwyn, click "Finish connecting". The row "Goodreads" then says "Connected · shelves, ratings, reviews and dates read".

{{<plate screen="settings-libraries" alt="Settings on Linux with the tab Libraries open. The row of tabs has Appearance, Language, Reading, Accessibility, Libraries, 3D library, E-readers, Reading services, and Other devices." caption="The tab “Reading services” is between “E-readers” and “Other devices”." system="help" w={880} h={616} />}}

Readwyn sends no change of your books to Goodreads until you sync. The sync runs from the Sync screen, and you check each change first: see [Sync your shelves, ratings, and reviews with Goodreads](@/help/sync-your-reading-with-goodreads.md).

The Sync screen has the same row under "Reading services". There, a row without a key says "Needs a developer key · Settings › Reading services", and its button "Add key…" opens Settings › Reading services.

## If Goodreads refuses the key

The sheet says "Goodreads did not accept this key and secret. Check both, then save again." Readwyn keeps nothing until Goodreads accepts the key.

## If you have no developer key

You cannot connect Goodreads. Your status, ratings, reviews, and shelves stay in your Readwyn library.

## Where Readwyn keeps the key and the sign-in

Readwyn keeps the key and the sign-in of your account in the secret store of the system, never in a library folder:

- macOS: the Keychain of this Mac.
- Windows: a file in the app folder that only your Windows user can open.
- Linux: the secret store of the desktop, for example GNOME Keyring or KWallet.

If the secret store is locked, Readwyn says "Readwyn could not use the secret store of this computer. Unlock it, then try again." On a Mac, the message names the Keychain.

If Windows can no longer decrypt the key or the sign-in, for example after a reset of your Windows password, the row "Goodreads" says "Readwyn can’t read the stored developer key. Add the key again." or "Readwyn can’t read the stored sign-in. Connect again." Click "Add key…" or "Connect…". Readwyn keeps the old file beside the new one, with ".damaged-" and the time at the end of its name.

If Readwyn shows the libraries of another computer, the key goes to that computer, and the sheet names it.
