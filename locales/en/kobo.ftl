## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".
## $maker is Kobo, or Tolino for a Tolino that Kobo made.

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] the { $maker } is still adding the book { $files }; eject it, let it finish, and connect it again
   *[other] the { $maker } is still adding { $count } books ({ $files }); eject it, let it finish, and connect it again
}
kobo-still-adding-highlights-files = { $count ->
    [one] the { $maker } is still adding the book { $files }; highlights are written at the next sync
   *[other] the { $maker } is still adding { $count } books ({ $files }); highlights are written at the next sync
}
kobo-card-not-mounted = the card is not mounted
kobo-book-not-on-device = the book file is not on the device
kobo-not-opened = the { $maker } has not opened the book yet, so its chapters are not in its database
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } is not a folder; { -brand-name } does not open this device database
kobo-not-a-file-open = { $path } is not a file; { -brand-name } does not open this device database
kobo-not-a-file-write = { $path } is not a file; { -brand-name } does not write to this device
kobo-too-large-write = { $path } is larger than { $size } MB; { -brand-name } does not write to this device
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } cannot read the device database
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = the device database has no table of books that { -brand-name } can read; { -brand-name } does not open it
kobo-linked-file-open = { $path } has another name on the device; { -brand-name } does not open this device database
# The check of the pages of the device database fails before a write.
kobo-damaged-write = the device database is damaged; { -brand-name } does not write to this device
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = the database of this backup is damaged; { -brand-name } does not put it on the { $maker }
# The check of the layout of the device database before a write. The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = The database of this { $maker } has no database version, so { -brand-name } writes nothing to it.
kobo-layout-too-old = The firmware of this { $maker } is older than 3.19 (database version { $version }), so { -brand-name } writes nothing to its database. Update the { $maker }.
kobo-layout-too-new = { -brand-name } does not know the database of this { $maker } (database version { $version }), so it writes nothing to it. Update { -brand-name }.
kobo-layout-table = { -brand-name } does not know the table { $table } in the database of this { $maker } (database version { $version }), so it writes nothing to it. Update { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = This { $maker } keeps no time read: its database comes from firmware 3.19, which left out that column.
kobo-lacks-time-old-firmware = Kobo firmware older than 4.0 keeps no time read.
kobo-lacks-colours = This { $maker } firmware keeps no highlight colour. Highlights come in as yellow, and a colour set in { -brand-name } stays.
kobo-lacks-words = Kobo firmware older than 4.3 has no My Words.
kobo-lacks-collections = The database of this { $maker } has no collections.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = The { $maker } keeps the collection “{ $name }” for itself, so { -brand-name } does not write it.
