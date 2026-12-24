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
kobo-not-a-folder-open = { $path } ist kein Ordner; { -brand-name } öffnet diese Gerätedatenbank nicht
kobo-not-a-file-open = { $path } ist keine Datei; { -brand-name } öffnet diese Gerätedatenbank nicht
kobo-not-a-file-write = { $path } ist keine Datei; { -brand-name } schreibt nicht auf dieses Gerät
kobo-too-large-write = { $path } ist größer als { $size } MB; { -brand-name } schreibt nicht auf dieses Gerät
kobo-database-unreadable = { -brand-name } kann die Gerätedatenbank nicht lesen
kobo-database-unusable = die Gerätedatenbank hat keine Tabelle mit Büchern, die { -brand-name } lesen kann; { -brand-name } öffnet sie nicht
kobo-linked-file-open = { $path } hat auf dem Gerät einen anderen Namen; { -brand-name } öffnet diese Gerätedatenbank nicht
kobo-damaged-write = die Gerätedatenbank ist beschädigt; { -brand-name } schreibt nicht auf dieses Gerät
kobo-damaged-backup = die Datenbank dieser Sicherung ist beschädigt; { -brand-name } überträgt sie nicht auf den Kobo
kobo-layout-no-version = Die Datenbank dieses Kobo hat keine Datenbankversion, daher schreibt { -brand-name } nichts hinein.
kobo-layout-too-old = Die Firmware dieses Kobo ist älter als 3.19 (Datenbankversion { $version }), daher schreibt { -brand-name } nichts in seine Datenbank. Aktualisiere den Kobo.
kobo-layout-too-new = { -brand-name } kennt die Datenbank dieses Kobo nicht (Datenbankversion { $version }) und schreibt daher nichts hinein. Aktualisiere { -brand-name }.
kobo-layout-table = { -brand-name } kennt die Tabelle { $table } in der Datenbank dieses Kobo nicht (Datenbankversion { $version }) und schreibt daher nichts hinein. Aktualisiere { -brand-name }.
kobo-lacks-time = Dieser Kobo speichert keine Lesezeit: Seine Datenbank stammt von Firmware 3.19, in der diese Spalte fehlt.
kobo-lacks-time-old-firmware = Kobo-Firmware vor Version 4.0 speichert keine Lesezeit.
kobo-lacks-colours = Diese Kobo-Firmware speichert keine Markierungsfarbe. Markierungen werden gelb übernommen, und eine in { -brand-name } festgelegte Farbe bleibt erhalten.
kobo-lacks-words = Kobo-Firmware vor Version 4.3 hat kein „Meine Wörter“.
kobo-lacks-collections = Die Datenbank dieses Kobo hat keine Sammlungen.
kobo-system-collection = Der Kobo reserviert die Sammlung „{ $name }“ für sich, daher schreibt { -brand-name } sie nicht.
