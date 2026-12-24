kobo-still-adding-files = { $count ->
    [one] de Kobo voegt het boek { $files } nog toe; werp hem uit, wacht tot hij klaar is en sluit hem opnieuw aan
   *[other] de Kobo voegt nog { $count } boeken ({ $files }) toe; werp hem uit, wacht tot hij klaar is en sluit hem opnieuw aan
}
kobo-still-adding-highlights-files = { $count ->
    [one] de Kobo voegt het boek { $files } nog toe; markeringen worden bij de volgende synchronisatie geschreven
   *[other] de Kobo voegt nog { $count } boeken ({ $files }) toe; markeringen worden bij de volgende synchronisatie geschreven
}
kobo-card-not-mounted = de geheugenkaart is niet geactiveerd
kobo-book-not-on-device = het boekbestand staat niet op het apparaat
kobo-not-opened = de Kobo heeft het boek nog niet geopend, dus de hoofdstukken staan nog niet in de database van de Kobo
kobo-not-a-folder-open = { $path } is geen map; { -brand-name } opent deze apparaatdatabase niet
kobo-not-a-file-open = { $path } is geen bestand; { -brand-name } opent deze apparaatdatabase niet
kobo-not-a-file-write = { $path } is geen bestand; { -brand-name } schrijft niet naar dit apparaat
kobo-too-large-write = { $path } is groter dan { $size } MB; { -brand-name } schrijft niet naar dit apparaat
kobo-database-unreadable = { -brand-name } kan de apparaatdatabase niet lezen
kobo-database-unusable = de apparaatdatabase heeft geen tabel met boeken die { -brand-name } kan lezen; { -brand-name } opent de database niet
kobo-linked-file-open = { $path } heeft een andere naam op het apparaat; { -brand-name } opent deze apparaatdatabase niet
kobo-damaged-write = de apparaatdatabase is beschadigd; { -brand-name } schrijft niet naar dit apparaat
kobo-damaged-backup = de database van deze reservekopie is beschadigd; { -brand-name } zet die niet op de Kobo
kobo-layout-no-version = De database van deze Kobo heeft geen databaseversie, dus { -brand-name } schrijft er niets naar.
kobo-layout-too-old = De firmware van deze Kobo is ouder dan 3.19 (databaseversie { $version }), dus { -brand-name } schrijft niets naar de database. Werk de Kobo bij.
kobo-layout-too-new = { -brand-name } kent de database van deze Kobo niet (databaseversie { $version }) en schrijft er dus niets naar. Werk { -brand-name } bij.
kobo-layout-table = { -brand-name } kent de tabel { $table } in de database van deze Kobo niet (databaseversie { $version }) en schrijft er dus niets naar. Werk { -brand-name } bij.
kobo-lacks-time = Deze Kobo bewaart geen leestijd: de database komt van firmware 3.19, waarin die kolom ontbreekt.
kobo-lacks-time-old-firmware = Kobo-firmware ouder dan 4.0 bewaart geen leestijd.
kobo-lacks-colours = Deze Kobo-firmware bewaart geen markeringskleur. Markeringen worden als geel overgenomen, en een kleur die in { -brand-name } is ingesteld, blijft behouden.
kobo-lacks-words = Kobo-firmware ouder dan 4.3 heeft geen Mijn woorden.
kobo-lacks-collections = De database van deze Kobo heeft geen collecties.
kobo-system-collection = De Kobo reserveert de collectie ‘{ $name }’ voor zichzelf, dus { -brand-name } schrijft die niet.
