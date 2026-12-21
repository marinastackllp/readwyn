## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] il Kobo sta ancora aggiungendo il libro { $files }; espellilo, lascia che finisca e ricollegalo
    [many] il Kobo sta ancora aggiungendo { $count } libri ({ $files }); espellilo, lascia che finisca e ricollegalo
   *[other] il Kobo sta ancora aggiungendo { $count } libri ({ $files }); espellilo, lascia che finisca e ricollegalo
}
kobo-still-adding-highlights-files = { $count ->
    [one] il Kobo sta ancora aggiungendo il libro { $files }; le evidenziazioni vengono scritte alla prossima sincronizzazione
    [many] il Kobo sta ancora aggiungendo { $count } libri ({ $files }); le evidenziazioni vengono scritte alla prossima sincronizzazione
   *[other] il Kobo sta ancora aggiungendo { $count } libri ({ $files }); le evidenziazioni vengono scritte alla prossima sincronizzazione
}
kobo-card-not-mounted = la scheda non è montata
kobo-book-not-on-device = il file del libro non è sul dispositivo
kobo-not-opened = il Kobo non ha ancora aperto il libro, quindi i capitoli del libro non sono nel database del Kobo
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } non è una cartella; { -brand-name } non apre questo database del dispositivo
kobo-not-a-file-open = { $path } non è un file; { -brand-name } non apre questo database del dispositivo
kobo-not-a-file-write = { $path } non è un file; { -brand-name } non scrive su questo dispositivo
kobo-too-large-write = { $path } è più grande di { $size } MB; { -brand-name } non scrive su questo dispositivo
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } non riesce a leggere il database del dispositivo
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = il database del dispositivo non ha una tabella dei libri che { -brand-name } possa leggere; { -brand-name } non lo apre
kobo-linked-file-open = { $path } ha un altro nome sul dispositivo; { -brand-name } non apre questo database del dispositivo
# The check of the pages of the device database fails before a write.
kobo-damaged-write = il database del dispositivo è danneggiato; { -brand-name } non scrive su questo dispositivo
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = il database di questo backup è danneggiato; { -brand-name } non lo copia sul Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = Il database di questo Kobo non ha una versione del database, quindi { -brand-name } non vi scrive nulla.
kobo-layout-too-old = Il firmware di questo Kobo è precedente alla versione 3.19 (versione del database { $version }), quindi { -brand-name } non scrive nulla nel suo database. Aggiorna il Kobo.
kobo-layout-too-new = { -brand-name } non conosce il database di questo Kobo (versione del database { $version }), quindi non vi scrive nulla. Aggiorna { -brand-name }.
kobo-layout-table = { -brand-name } non conosce la tabella { $table } nel database di questo Kobo (versione del database { $version }), quindi non vi scrive nulla. Aggiorna { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Questo Kobo non conserva il tempo di lettura: il suo database viene dal firmware 3.19, che non ha quella colonna.
kobo-lacks-colours = Questo firmware del Kobo non conserva il colore delle evidenziazioni. Le evidenziazioni arrivano in giallo e un colore impostato in { -brand-name } resta.
kobo-lacks-words = Il firmware del Kobo precedente alla versione 4.3 non ha Le mie parole.
kobo-lacks-collections = Il database di questo Kobo non ha raccolte.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = Il Kobo riserva per sé la raccolta “{ $name }”, quindi { -brand-name } non la scrive.
