## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] der Kobo fügt noch das Buch { $files } hinzu; wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut
   *[other] der Kobo fügt noch { $count } Bücher ({ $files }) hinzu; wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut
}
kobo-still-adding-highlights-files = { $count ->
    [one] der Kobo fügt noch das Buch { $files } hinzu; Markierungen werden bei der nächsten Synchronisierung geschrieben
   *[other] der Kobo fügt noch { $count } Bücher ({ $files }) hinzu; Markierungen werden bei der nächsten Synchronisierung geschrieben
}
kobo-card-not-mounted = die Speicherkarte ist nicht eingebunden
kobo-book-not-on-device = die Buchdatei ist nicht auf dem Gerät
kobo-not-opened = der Kobo hat das Buch noch nicht geöffnet, daher stehen die Kapitel noch nicht in der Datenbank des Kobo
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } ist kein Ordner; { -brand-name } öffnet diese Gerätedatenbank nicht
kobo-not-a-file-open = { $path } ist keine Datei; { -brand-name } öffnet diese Gerätedatenbank nicht
kobo-not-a-file-write = { $path } ist keine Datei; { -brand-name } schreibt nicht auf dieses Gerät
kobo-too-large-write = { $path } ist größer als { $size } MB; { -brand-name } schreibt nicht auf dieses Gerät
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } kann die Gerätedatenbank nicht lesen
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = die Gerätedatenbank hat keine Tabelle mit Büchern, die { -brand-name } lesen kann; { -brand-name } öffnet sie nicht
kobo-linked-file-open = { $path } hat auf dem Gerät einen anderen Namen; { -brand-name } öffnet diese Gerätedatenbank nicht
# The check of the pages of the device database fails before a write.
kobo-damaged-write = die Gerätedatenbank ist beschädigt; { -brand-name } schreibt nicht auf dieses Gerät
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = die Datenbank dieser Sicherung ist beschädigt; { -brand-name } überträgt sie nicht auf den Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = Die Datenbank dieses Kobo hat keine Datenbankversion, daher schreibt { -brand-name } nichts hinein.
kobo-layout-too-old = Die Firmware dieses Kobo ist älter als 3.19 (Datenbankversion { $version }), daher schreibt { -brand-name } nichts in seine Datenbank. Aktualisiere den Kobo.
kobo-layout-too-new = { -brand-name } kennt die Datenbank dieses Kobo nicht (Datenbankversion { $version }) und schreibt daher nichts hinein. Aktualisiere { -brand-name }.
kobo-layout-table = { -brand-name } kennt die Tabelle { $table } in der Datenbank dieses Kobo nicht (Datenbankversion { $version }) und schreibt daher nichts hinein. Aktualisiere { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Dieser Kobo speichert keine Lesezeit: Seine Datenbank stammt von Firmware 3.19, in der diese Spalte fehlt.
kobo-lacks-colours = Diese Kobo-Firmware speichert keine Markierungsfarbe. Markierungen werden gelb übernommen, und eine in { -brand-name } festgelegte Farbe bleibt erhalten.
kobo-lacks-words = Kobo-Firmware vor Version 4.3 hat kein „Meine Wörter“.
kobo-lacks-collections = Die Datenbank dieses Kobo hat keine Sammlungen.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Der Kobo reserviert die Sammlung „{ $name }“ für sich, daher schreibt { -brand-name } sie nicht.
