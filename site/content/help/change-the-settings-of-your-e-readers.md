+++
title = "Change the settings of your e-readers · Readwyn Help"
description = "Choose what Readwyn does when an e-reader connects, set the sync options of each Kobo or Kindle, rename or forget an e-reader, and restore a backup."
weight = 110
[extra]
heading = "Change the settings of your e-readers"
area = "e-readers"
+++

Change these settings when Readwyn should act differently with your e-readers, or when you stop using one.

1. Open Settings: press ⌘, on a Mac, Ctrl+, on Windows and Linux. Click the tab "E-readers".
2. Under "When an e-reader connects", choose "Show Sync with the changes counted" or "Stay where I am". The sidebar shows the device and its changes in both cases.
3. Under "Sending books", "Send Kindle books as", and "Syncing", set the defaults for each e-reader that has no options of its own.
4. Under "Your e-readers", click "Rename…" to give an e-reader another name, or "Forget…" to remove it from Readwyn.
5. To change the options of one e-reader, connect it and use "Options for this device" on the Sync screen.

## The options of each e-reader

Each e-reader has its own "Convert EPUB to KEPUB when sending" (a Kobo only), "Send books as personal documents" (a Kindle only, the default of "Send Kindle books as"), "Keep finished books", and "Merge highlights, notes and words". An e-reader without options of its own takes the defaults of Settings › E-readers. Before the first sync or send of an e-reader, "Options for this device" on the Sync screen changes these defaults, not options of that e-reader. A change of the defaults does not change an e-reader that has its own options. The sheet "Review the sync" can change "Keep finished books" and the merge switch for one sync. [Choose what a sync keeps on each side](@/help/choose-what-a-sync-keeps-on-each-side.md) explains them.

The options belong to this computer, not to your library.

## Your e-readers

The list shows each e-reader that synced with a library, also when it is not connected: its name, "Connected" if it is plugged in, its books, and the date of its first or last sync. An e-reader shows in the list after its first sync or send. If no e-reader has synced yet, the list names a connected e-reader instead: "Kobo Libra Colour is connected. It shows here after its first sync or send."

- A new name applies in every library.
- "Forget…" removes the e-reader from every library: its record, which books are on it, its syncs, and its options on this computer. The books and the reading that came from it stay in your library. The next sync or send adds the e-reader again.
- If one of your libraries cannot take the change, for example because its disk is not connected, "Rename…" and "Forget…" change nothing in any library. The message names that library. Connect its disk, then try again.

## Backups

Before every write to the database of a Kobo, Readwyn saves a copy of the database on your computer. A send of a new book and "Remove from device" do not write to the database, so they make no backup. Before a sync writes to a Kindle, Readwyn saves a copy of each file that the sync changes. Readwyn keeps the newest 20 backups of each e-reader: the writes to one e-reader never remove the backups of another e-reader.

Under "Backups", Readwyn lists the backups on this computer, one list for each e-reader, the newest first. Each backup shows its time and what it holds: the database of a Kobo, or the files of a Kindle. A list shows the newest three backups: click "Show all" to see the others.

To put an e-reader back as it was before a write:

1. Connect the e-reader. "Restore…" is dimmed while the e-reader of the backup is not connected.
2. Click "Restore…" of the backup. An alert tells what the restore replaces.
3. Click "Sync first, then restore" to bring the reading of the e-reader into the open library first, then restore. Click "Restore without syncing" to restore at once. If no library is open, the alert has only "Restore". Cancel leaves the e-reader as it is.

After the restore, a note names the new backup that undoes the restore. The sync first is experimental in the beta.

On the [command line](@/help/command-line.md), `readwyn-cli device backups` lists the backups, and `readwyn-cli device restore NAME --yes` puts the files of the backup `NAME` back on the connected e-reader. Readwyn restores only a backup of that e-reader. The command does not reach an e-reader that connects over MTP (a newer Kindle, or a Tolino with Android): restore its backup in Settings › E-readers. Before the restore, Readwyn saves a copy of each file that the restore replaces in a new backup, so a restore of that new backup undoes the restore. A backup of a Kobo holds the whole database of the Kobo: its restore also removes the changes that you made on the Kobo after the backup, for example a new highlight. The new backup keeps them.

The button opens the folder of the backups: "Show backups in Finder" on a Mac, "Show backups in File Explorer" on Windows, and "Show the backups folder" on Linux. The folder is `kobo-backups` in the folder of the app:

- macOS: `~/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn/kobo-backups` in the Mac App Store build. A build without the App Sandbox uses `~/Library/Application Support/readwyn/kobo-backups`.
- Windows: `%LOCALAPPDATA%\Readwyn\kobo-backups`
- Linux: `~/.local/share/readwyn/kobo-backups`
