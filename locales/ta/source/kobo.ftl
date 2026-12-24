kobo-still-adding-files = { $count ->
    [one] the Kobo is still adding the book { $files }; eject it, let it finish, and connect it again
   *[other] the Kobo is still adding { $count } books ({ $files }); eject it, let it finish, and connect it again
}
kobo-still-adding-highlights-files = { $count ->
    [one] the Kobo is still adding the book { $files }; highlights are written at the next sync
   *[other] the Kobo is still adding { $count } books ({ $files }); highlights are written at the next sync
}
kobo-card-not-mounted = the card is not mounted
kobo-book-not-on-device = the book file is not on the device
kobo-not-opened = the Kobo has not opened the book yet, so its chapters are not in its database
kobo-not-a-folder-open = { $path } is not a folder; { -brand-name } does not open this device database
kobo-not-a-file-open = { $path } is not a file; { -brand-name } does not open this device database
kobo-not-a-file-write = { $path } is not a file; { -brand-name } does not write to this device
kobo-too-large-write = { $path } is larger than { $size } MB; { -brand-name } does not write to this device
kobo-database-unreadable = { -brand-name } cannot read the device database
kobo-database-unusable = the device database has no table of books that { -brand-name } can read; { -brand-name } does not open it
kobo-linked-file-open = { $path } has another name on the device; { -brand-name } does not open this device database
kobo-damaged-write = the device database is damaged; { -brand-name } does not write to this device
kobo-damaged-backup = the database of this backup is damaged; { -brand-name } does not put it on the Kobo
kobo-layout-no-version = The database of this Kobo has no database version, so { -brand-name } writes nothing to it.
kobo-layout-too-old = The firmware of this Kobo is older than 3.19 (database version { $version }), so { -brand-name } writes nothing to its database. Update the Kobo.
kobo-layout-too-new = { -brand-name } does not know the database of this Kobo (database version { $version }), so it writes nothing to it. Update { -brand-name }.
kobo-layout-table = { -brand-name } does not know the table { $table } in the database of this Kobo (database version { $version }), so it writes nothing to it. Update { -brand-name }.
kobo-lacks-time = This Kobo keeps no time read: its database comes from firmware 3.19, which left out that column.
kobo-lacks-time-old-firmware = Kobo firmware older than 4.0 keeps no time read.
kobo-lacks-colours = This Kobo firmware keeps no highlight colour. Highlights come in as yellow, and a colour set in { -brand-name } stays.
kobo-lacks-words = Kobo firmware older than 4.3 has no My Words.
kobo-lacks-collections = The database of this Kobo has no collections.
kobo-system-collection = The Kobo keeps the collection “{ $name }” for itself, so { -brand-name } does not write it.
