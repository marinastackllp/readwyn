kobo-still-adding-files = { $count ->
    [one] il { $maker } sta ancora aggiungendo il libro { $files }; espellilo, lascia che finisca e ricollegalo
    [many] il { $maker } sta ancora aggiungendo { $count } libri ({ $files }); espellilo, lascia che finisca e ricollegalo
   *[other] il { $maker } sta ancora aggiungendo { $count } libri ({ $files }); espellilo, lascia che finisca e ricollegalo
}
kobo-still-adding-highlights-files = { $count ->
    [one] il { $maker } sta ancora aggiungendo il libro { $files }; le evidenziazioni vengono scritte alla prossima sincronizzazione
    [many] il { $maker } sta ancora aggiungendo { $count } libri ({ $files }); le evidenziazioni vengono scritte alla prossima sincronizzazione
   *[other] il { $maker } sta ancora aggiungendo { $count } libri ({ $files }); le evidenziazioni vengono scritte alla prossima sincronizzazione
}
kobo-card-not-mounted = la scheda non è montata
kobo-book-not-on-device = il file del libro non è sul dispositivo
kobo-not-opened = il { $maker } non ha ancora aperto il libro, quindi i capitoli del libro non sono nel database del { $maker }
kobo-not-a-folder-open = { $path } non è una cartella; { -brand-name } non apre questo database del dispositivo
kobo-not-a-file-open = { $path } non è un file; { -brand-name } non apre questo database del dispositivo
kobo-not-a-file-write = { $path } non è un file; { -brand-name } non scrive su questo dispositivo
kobo-too-large-write = { $path } è più grande di { $size } MB; { -brand-name } non scrive su questo dispositivo
kobo-database-unreadable = { -brand-name } non riesce a leggere il database del dispositivo
kobo-database-unusable = il database del dispositivo non ha una tabella dei libri che { -brand-name } possa leggere; { -brand-name } non lo apre
kobo-linked-file-open = { $path } ha un altro nome sul dispositivo; { -brand-name } non apre questo database del dispositivo
kobo-damaged-write = il database del dispositivo è danneggiato; { -brand-name } non scrive su questo dispositivo
kobo-damaged-backup = il database di questo backup è danneggiato; { -brand-name } non lo copia sul { $maker }
kobo-layout-no-version = Il database di questo { $maker } non ha una versione del database, quindi { -brand-name } non vi scrive nulla.
kobo-layout-too-old = Il firmware di questo { $maker } è precedente alla versione 3.19 (versione del database { $version }), quindi { -brand-name } non scrive nulla nel suo database. Aggiorna il { $maker }.
kobo-layout-too-new = { -brand-name } non conosce il database di questo { $maker } (versione del database { $version }), quindi non vi scrive nulla. Aggiorna { -brand-name }.
kobo-layout-table = { -brand-name } non conosce la tabella { $table } nel database di questo { $maker } (versione del database { $version }), quindi non vi scrive nulla. Aggiorna { -brand-name }.
kobo-lacks-time = Questo { $maker } non conserva il tempo di lettura: il suo database viene dal firmware 3.19, che non ha quella colonna.
kobo-lacks-time-old-firmware = Il firmware del Kobo precedente alla versione 4.0 non conserva il tempo di lettura.
kobo-lacks-colours = Questo firmware del { $maker } non conserva il colore delle evidenziazioni. Le evidenziazioni arrivano in giallo e un colore impostato in { -brand-name } resta.
kobo-lacks-words = Il firmware del Kobo precedente alla versione 4.3 non ha Le mie parole.
kobo-lacks-collections = Il database di questo { $maker } non ha raccolte.
kobo-system-collection = Il { $maker } riserva per sé la raccolta “{ $name }”, quindi { -brand-name } non la scrive.
