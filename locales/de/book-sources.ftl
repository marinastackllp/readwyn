book-sources-back = Zurück zur Bibliothek
book-sources-about = Klassische Bücher in Ausgaben von Readwyn. { $free }
book-sources-free = Die Bücher sind kostenlos.
book-sources-count = { $count ->
    [one] 1 Buch · { $size }
   *[other] { $shown } Bücher · { $size }
}
book-sources-count-owned = { $line } · { $owned } in „{ $library }“
book-sources-count-genre = { $count ->
    [one] { $shown } von 1 Buch · { $size }
   *[other] { $shown } von { $all } Büchern · { $size }
}
book-sources-genre = Genre: { $genre }
book-sources-genre-all = Alle
book-sources-genre-menu-spoken = Genre
book-sources-download-all = Alle herunterladen …
book-sources-download-genre = { $count ->
    [one] 1 Buch herunterladen …
   *[other] { $shown } Bücher herunterladen …
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } von 1 Buch
   *[other] { $shown } von { $all } Büchern
}
book-sources-books-spoken = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
book-sources-loading = Wird geladen …
book-sources-cancelled = Download abgebrochen

book-sources-download = Herunterladen
book-sources-read = Lesen
book-sources-try-again = Erneut versuchen
book-sources-skip = Nicht herunterladen
book-sources-stop = Stoppen
book-sources-continue = Fortsetzen
book-sources-open = Öffnen
book-sources-select = Auswählen
book-sources-deselect = Abwählen
book-sources-not-downloaded = Nicht heruntergeladen
book-sources-in-library = In „{ $library }“
book-sources-download-spoken = { $title } herunterladen
book-sources-download-size-spoken = { $title } herunterladen, { $size }
book-sources-read-spoken = { $title } lesen
book-sources-try-again-spoken = Herunterladen von { $title } erneut versuchen
book-sources-skip-spoken = { $title } nicht herunterladen
book-sources-stop-spoken = Download stoppen
book-sources-continue-spoken = Download fortsetzen
book-sources-menu-spoken = Weitere Aktionen für { $title }
book-sources-owned-state = in „{ $library }“
book-sources-waits-state = wartet
book-sources-downloading-state = wird heruntergeladen
book-sources-failed-state = nicht heruntergeladen

book-sources-selected = { $count ->
    [one] 1 Buch ausgewählt
   *[other] { $shown } Bücher ausgewählt
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, in „{ $library }“
   *[other] { $selected }, alle in „{ $library }“
}
book-sources-selected-nothing = { $selected }, nichts mehr herunterzuladen
book-sources-download-size = Herunterladen · { $size }
book-sources-download-some = { $count ->
    [one] 1 Buch herunterladen · { $size }
   *[other] { $shown } Bücher herunterladen · { $size }
}

book-sources-ask-title = { $count ->
    [one] 1 Buch herunterladen?
   *[other] { $shown } Bücher herunterladen?
}
book-sources-ask-size = { $count ->
    [one] Der Download ist { $size } groß. Das Buch wird zur Bibliothek „{ $library }“ hinzugefügt, sobald es angekommen ist.
   *[other] Der Download ist { $size } groß. Jedes Buch wird zur Bibliothek „{ $library }“ hinzugefügt, sobald es angekommen ist.
}
book-sources-ask-owned = { $count ->
    [one] Das Buch, das du schon hast, bleibt unverändert.
   *[other] Die { $shown } Bücher, die du schon hast, bleiben unverändert.
}
book-sources-ask-download = { $count ->
    [one] 1 Buch herunterladen
   *[other] { $shown } Bücher herunterladen
}
book-sources-ask-cancel = Abbrechen

book-sources-empty = Noch keine Bücher
book-sources-empty-line = Die ersten Bücher kommen bald.
book-sources-offline = Keine Verbindung
book-sources-offline-line = Das ist die Liste vom { $date }. Um ein Buch herunterzuladen, verbinde dich mit dem Internet.
book-sources-offline-line-no-date = Das ist die zuletzt geladene Liste. Um ein Buch herunterzuladen, verbinde dich mit dem Internet.
book-sources-old-list = Die neue Liste kann nicht geladen werden
book-sources-old-list-line = Das ist die Liste vom { $date }. Versuche es später erneut.
book-sources-old-list-line-no-date = Das ist die zuletzt geladene Liste. Versuche es später erneut.
book-sources-no-list = Die Bücher können nicht geladen werden
book-sources-no-list-offline = Prüfe die Internetverbindung.
book-sources-no-list-line = Der Server hat die Liste nicht geliefert. Versuche es später erneut.
book-sources-list-try-again = Erneut versuchen

book-sources-translators = Übersetzt von { $names }
book-sources-words = { $count ->
    [one] 1 Wort
   *[other] { $shown } Wörter
}
book-sources-year-bc = { $year } v. Chr.
book-sources-genres = Genres
book-sources-more = Mehr
book-sources-less = Weniger

book-sources-running = { $count ->
    [one] Buch { $place } von 1 wird heruntergeladen
   *[other] Buch { $place } von { $shown } wird heruntergeladen
}
book-sources-running-to = { $count ->
    [one] Buch { $place } von 1 wird in die Bibliothek „{ $library }“ heruntergeladen
   *[other] Buch { $place } von { $shown } wird in die Bibliothek „{ $library }“ heruntergeladen
}
book-sources-running-one = { $title } wird heruntergeladen
book-sources-running-now = · jetzt: { $title }
book-sources-bytes = { $done } von { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = etwa { $minutes } Min. übrig
book-sources-left-hours = etwa { $hours } Std. übrig
book-sources-left-alone-minutes = Etwa { $minutes } Min. übrig
book-sources-left-alone-hours = Etwa { $hours } Std. übrig
book-sources-bytes-failed = { $count ->
    [one] { $shown } nicht heruntergeladen · { $line }
   *[other] { $shown } nicht heruntergeladen · { $line }
}

book-sources-stopped = Der Download wurde gestoppt
book-sources-stopped-disk-full = Der Download wurde gestoppt: Der Datenträger ist voll.
book-sources-stopped-disk-error = Der Download wurde gestoppt: Readwyn kann nicht auf den Datenträger schreiben.
book-sources-stopped-library = Der Download wurde gestoppt: { $computer } ist nicht erreichbar.
book-sources-stopped-library-here = Der Download wurde gestoppt: Die Bibliothek „{ $library }“ kann nicht geöffnet werden.
book-sources-stopped-network = Der Download wurde gestoppt: Die Verbindung wurde unterbrochen.
book-sources-stopped-library-full = Der Download wurde gestoppt: Auf { $computer } ist fast kein Speicherplatz mehr frei.
book-sources-stopped-access = Der Download wurde gestoppt: Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $computer } nötig.
book-sources-stopped-gone = Der Download wurde gestoppt: Die Bibliothek „{ $library }“ gibt es nicht mehr.
book-sources-reason-disk-full = Der Datenträger ist voll.
book-sources-reason-disk-error = Readwyn kann nicht auf den Datenträger schreiben.
book-sources-reason-library = { $computer } ist nicht erreichbar.
book-sources-reason-library-here = Die Bibliothek „{ $library }“ kann nicht geöffnet werden.
book-sources-reason-network = Die Verbindung wurde unterbrochen.
book-sources-reason-library-full = Auf { $computer } ist fast kein Speicherplatz mehr frei.
book-sources-reason-access = Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $computer } nötig.
book-sources-reason-gone = Die Bibliothek „{ $library }“ gibt es nicht mehr.
book-sources-step-space = Schaffe Platz auf dem Datenträger.
book-sources-step-space-there = Schaffe dort Platz.
book-sources-arrived = { $count ->
    [one] In der Bibliothek „{ $library }“: { $added } von 1 Buch.
   *[other] In der Bibliothek „{ $library }“: { $added } von { $shown } Büchern.
}
book-sources-arrived-somewhere = { $count ->
    [one] { $added } von 1 Buch heruntergeladen.
   *[other] { $added } von { $shown } Büchern heruntergeladen.
}
book-sources-arrived-one = { $title } ist noch nicht in der Bibliothek „{ $library }“.
book-sources-wait = { $count ->
    [one] 1 Buch wartet.
   *[other] { $shown } Bücher warten.
}
book-sources-wait-for = { $count ->
    [one] 1 Buch für die Bibliothek „{ $library }“ wartet.
   *[other] { $shown } Bücher für die Bibliothek „{ $library }“ warten.
}
book-sources-lost = { $count ->
    [one] 1 Buch wurde nicht heruntergeladen.
   *[other] { $shown } Bücher wurden nicht heruntergeladen.
}
book-sources-cancel = Download abbrechen

book-sources-failed = { $count ->
    [one] { $failed } von 1 Buch nicht heruntergeladen
   *[other] { $failed } von { $shown } Büchern nicht heruntergeladen
}
book-sources-failed-all = { $count ->
    [one] Das Buch wurde nicht heruntergeladen
   *[other] Keines der { $shown } Bücher wurde heruntergeladen
}
book-sources-failed-one = { $title } wurde nicht heruntergeladen
book-sources-fault-damaged = { $title }: Die Datei ist beschädigt angekommen.
book-sources-fault-missing = { $title }: Der Server hat die Datei nicht.
book-sources-fault-refused = { $title }: Die Bibliothek „{ $library }“ hat die Datei nicht angenommen.
book-sources-fault-gone = { $title }: Die Bibliothek „{ $library }“ gibt es nicht mehr.
book-sources-fault-access = { $title }: Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $computer } nötig.
book-sources-fault-alone-damaged = Die Datei ist beschädigt angekommen.
book-sources-fault-alone-missing = Der Server hat die Datei nicht.
book-sources-fault-alone-refused = Die Bibliothek „{ $library }“ hat die Datei nicht angenommen.
book-sources-fault-alone-gone = Die Bibliothek „{ $library }“ gibt es nicht mehr.
book-sources-fault-alone-access = Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $computer } nötig.
book-sources-others = { $count ->
    [one] Das andere Buch ist in der Bibliothek „{ $library }“.
   *[other] Die anderen { $shown } Bücher sind in der Bibliothek „{ $library }“.
}
book-sources-others-somewhere = { $count ->
    [one] Das andere Buch wurde heruntergeladen.
   *[other] Die anderen { $shown } Bücher wurden heruntergeladen.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Herunterladen von 1 Buch erneut versuchen
   *[other] Herunterladen von { $shown } Büchern erneut versuchen
}

book-sources-card = Bücher werden heruntergeladen
book-sources-card-one = Ein Buch wird heruntergeladen
book-sources-card-place = { $place } von { $count }
book-sources-card-place-to = { $place } von { $count } für „{ $library }“
book-sources-card-opens = Öffnet { $source }.
book-sources-show = Anzeigen
book-sources-show-spoken = Download in { $source } anzeigen
book-sources-rail-spoken = Der Download wurde gestoppt

book-sources-added = { $count ->
    [one] 1 Buch zur Bibliothek „{ $library }“ hinzugefügt.
   *[other] { $shown } Bücher zur Bibliothek „{ $library }“ hinzugefügt.
}
book-sources-added-failed = { $count ->
    [one] 1 Buch wurde nicht heruntergeladen.
   *[other] { $shown } Bücher wurden nicht heruntergeladen.
}
book-sources-added-none = { $count ->
    [one] Das Buch wurde nicht heruntergeladen.
   *[other] Keines der { $shown } Bücher wurde heruntergeladen.
}
book-sources-added-one-failed = { $title } wurde nicht heruntergeladen.

book-sources-waits-for = { $count ->
    [one] Wartet auf 1 anderes Buch
   *[other] Wartet auf { $shown } andere Bücher
}
book-sources-not-loaded = Die Seite konnte nicht geladen werden. { $reason }
book-sources-queue-not-changed = Die Downloads wurden nicht geändert. { $reason }
book-sources-queue-not-loaded = { -brand-name } konnte die Downloads nicht prüfen. { $reason }
