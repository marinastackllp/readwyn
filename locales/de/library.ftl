library-title = Bibliothek
library-add-books = Bücher hinzufügen
library-add-books-more = Weitere Möglichkeiten, Bücher hinzuzufügen
library-add-choose-files = Dateien wählen …
library-add-import-calibre = Aus calibre importieren …
library-add-import-goodreads = Aus Goodreads importieren …
library-browse-source = In { $source } stöbern
library-menu-open = Öffnen
library-loading = Wird geladen …
library-enter-3d = 3D-Bibliothek betreten
library-try-again = Erneut versuchen
library-empty = Keine passenden Bücher.
library-empty-on-device = Kein Buch dieser Liste ist auf dem Gerät.

library-filter = Filter
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 Filter aktiv
   *[other] Filter, { $count } Filter aktiv
}
library-filter-description = Regale und intelligente Regale, Genres, Tags, Autoren, Reihen, Sprachen und Formate
library-sort-button = Sortierung: { $key }
library-sort-by = Sortieren nach
library-sort-newest = Neueste zuerst
library-sort-oldest = Älteste zuerst
library-sort-most-read = Am weitesten gelesene zuerst
library-sort-least-read = Am wenigsten gelesene zuerst
library-sort-highest = Höchste zuerst
library-sort-lowest = Niedrigste zuerst
library-sort-z-a = Z bis A
library-sort-a-z = A bis Z
library-sorted-default = Sortiert nach „Hinzugefügt am“, neueste zuerst
library-group-series = Reihen gruppieren
library-group-series-line = Eine Kachel für jede Reihe
library-layout-grid = Raster
library-layout-list = Liste
library-status-tabs = Lesestatus
library-tab-all = Alle
library-tab-reading = Wird gelesen
library-tab-next-up = Als Nächstes
library-tab-to-read = Zu lesen
library-tab-read = Gelesen
library-tab-did-not-finish = Abgebrochen
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } mit den Filtern
library-offline-all = Alle
library-offline-only = Offline verfügbar
library-column-title = Titel
library-column-author = Autor
library-column-status = Status
library-column-progress = Fortschritt
library-column-rating = Bewertung
library-column-last-read = Zuletzt gelesen
library-column-added = Hinzugefügt
library-column-sorted = sortiert, { $order }
library-layout-tabs = Ansicht
library-sort-description = Wählt die Reihenfolge der Bücher und ob die Bücher einer Reihe als eine Gruppe erscheinen

library-book-no-status = kein Lesestatus
library-book-language = auf { $language }
library-book-comic = Comic
library-book-series = Nummer { $number } in der Reihe { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, Status { $status }
library-book-selected = ausgewählt
library-book-place = Position { $index } von { $count }
library-book-series-group = { $books } von { $size ->
    [one] { $size } Buch
   *[other] { $size } Büchern
} hier
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, { $read } gelesen
library-book-kept = offline verfügbar
library-book-only-on = nur auf { $device }
library-book-audiobook-making = Hörbuch wird erstellt
library-book-audiobook-ready = Hörbuch bereit
library-book-opens-page = Die Eingabetaste öffnet die Buchansicht
library-series-opens-page = Die Eingabetaste öffnet die Reihenansicht
library-series-item = Reihe { $series }
library-book-last-read = Zuletzt gelesen: { $date }
library-book-not-read = Noch nicht gelesen
library-book-no-last-read = Zuletzt gelesen: kein Datum
library-book-added = Hinzugefügt: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Suche zurücksetzen
library-search-books = Bücher
library-search-authors = Autoren
library-search-series = Reihen
library-search-hint = { $system ->
    [mac] ↑ ↓ zum Bewegen · Eingabe zum Öffnen · Esc zum Schließen
   *[other] ↑ ↓ zum Bewegen · Eingabe zum Öffnen · Esc zum Schließen
}
library-key-return = { $system ->
    [mac] Eingabe
   *[other] Eingabe
}
library-search-line = { $count ->
    [0] Keine Bücher passen
    [one] 1 Buch passt
   *[other] { $shown } Bücher passen
} zu „{ $query }“ in Titeln, Autoren und Reihen
library-search-name-line = { $books } · nur diese anzeigen
library-search-spoken = { $words }, Ergebnis { $place } von { $count }
library-search-spoken-keys-book = { $result }. Die Pfeiltasten nach unten und oben führen durch die Ergebnisse, die Eingabetaste öffnet die Buchansicht
library-search-spoken-keys-name = { $result }. Die Pfeiltasten nach unten und oben führen durch die Ergebnisse, die Eingabetaste zeigt nur diese Bücher
library-search-spoken-book = { $title }, Buch
library-search-spoken-book-sub = { $title }, { $sub }, Buch
library-search-spoken-name = { $name }, { $kind ->
    [author] Autor
   *[series] Reihe
}, { $books }

library-filter-title = Filter
library-filters-on = { $count } aktiv
library-clear-all = Alle zurücksetzen
library-new-smart-shelf = Neues intelligentes Regal
library-filter-shelf = Regal
library-filter-genre = Genre
library-filter-tag = Tag
library-filter-author = Autor
library-filter-series = Reihe
library-filter-language = Sprache
library-filter-format = Format
library-filter-no-tag = Kein Tag hat diesen Namen.
library-filter-no-author = Kein Autor hat diesen Namen.
library-filter-find-author-cut = { $find }. { $shown } von { $total } Autoren werden angezeigt. Gib etwas ein, um die anderen zu finden.
library-filter-find-tag-cut = { $find }. { $shown } von { $total } Tags werden angezeigt. Gib etwas ein, um die anderen zu finden.
library-filter-chip-place = { $index } von { $count }
library-filter-chip-first = 1 von { $count }, die Pfeiltasten nach links und rechts führen zu den anderen
library-filter-check-first = 1 von { $count }, die Pfeiltasten nach oben und unten führen zu den anderen
library-filter-checked-first = Abgehakte { $kind ->
    [shelf] Regale
    [tag] Tags
   *[author] Autoren
} stehen oben
library-filter-smart-shelf = intelligentes Regal
library-filter-one-chosen = 1 gewählt
library-filter-none-chosen = Keine gewählt
library-filter-any-series = Alle Reihen
library-show-all-shelves = Alle { $count } Regale anzeigen
library-edit-smart-shelf = Intelligentes Regal „{ $name }“ bearbeiten
library-filter-more-tags = { $count ->
    [one] { $shown } von 1 Tag · eingeben, um weitere zu finden
   *[other] { $shown } von { $total } Tags · eingeben, um weitere zu finden
}
library-filter-more-authors = { $count ->
    [one] { $shown } von 1 Autor · eingeben, um weitere zu finden
   *[other] { $shown } von { $total } Autoren · eingeben, um weitere zu finden
}
library-all-genres = Alle { $count }
library-only-on-device = Nur Bücher auf { $name }
library-on-device = Auf { $name }
library-on-the-device = Auf dem Gerät
library-send-to = An { $maker } senden
library-send-to-device = An Gerät senden
library-send-short = Senden
library-chip-shelf = Regal: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Reihe: { $value }
library-chip-language = Sprache: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
library-showing = { $shown } angezeigt, { $books } insgesamt:
library-showing-spoken = { $line } { $filters }
library-showing-tab = Tab „{ $tab }“
library-filter-chip-description = Entfernt diesen Filter

library-series-of = { $books } von { $size }
library-with-read = { $count } · { $read } gelesen
library-series-page-of = { $books } von { $size } Büchern hier
library-series-page-here = { $books } hier
library-series-start = Mit { $title } beginnen
library-series-continue = { $title } weiterlesen
library-series-read-again = { $title } erneut lesen
library-series-gap-book = Band { $number }
library-series-gap-books = Bände { $from } bis { $to }

library-welcome = Willkommen bei { -brand-name }
library-welcome-lead = Deine Bücher, deine Markierungen und dein E-⁠Reader an einem Ort. Beginne mit den Büchern, die du schon hast.
library-welcome-add = Bücher hinzufügen
library-welcome-add-line = EPUB-, MOBI-, AZW3-, PDF- und OEB-Dateien sowie CBZ-, CB7- und CBT-Comics. Ältere Formate erhalten zum Lesen eine Kopie in EPUB 3.
library-welcome-choose = Dateien wählen …
library-welcome-import = Aus calibre importieren
library-welcome-import-line = Übernimmt Cover, Reihen, Tags, Bewertungen, Rezensionen, Goodreads-Regale und deine Kobo-Daten. Einmalig, und calibre bleibt, wie es ist.
library-welcome-remote = Bibliotheken auf einem anderen Computer verwenden
library-welcome-remote-line = { $system ->
    [mac] Deine Bücher liegen auf einem anderen Computer; lies sie auch auf diesem Mac.
   *[other] Deine Bücher liegen auf einem anderen Computer; lies sie auch auf diesem Computer.
}
library-welcome-drop = Oder lege Buchdateien irgendwo in diesem Fenster ab.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Keine Bücher gefunden
library-scan = Gefunden: { $books }, { $size }
library-estimate-short = Weniger als eine Minute für diese Bibliothek.
library-estimate-minutes = { $minutes ->
    [one] Etwa 1 Minute für diese Bibliothek.
   *[other] Etwa { $minutes } Minuten für diese Bibliothek.
}
library-estimate-hours = { $hours ->
    [one] Etwa 1 Stunde für diese Bibliothek.
   *[other] Etwa { $hours } Stunden für diese Bibliothek.
}
library-estimate-hours-minutes = Etwa { $hours ->
    [one] 1 Stunde
   *[other] { $hours } Stunden
} { $minutes ->
    [one] 1 Minute
   *[other] { $minutes } Minuten
} für diese Bibliothek.
library-import = Importieren
library-import-books = { $books } importieren
library-done-of-total = { $done } von { $total }
library-import-headline = Wird importiert: { $done } von { $total } { $count ->
    [one] Buch
   *[other] Büchern
}
library-import-now = jetzt: { $title }
library-import-now-copying = jetzt: { $title }, wird kopiert
library-import-now-converting = jetzt: { $title }, { $format } wird in EPUB 3 konvertiert
library-import-note = Bücher erscheinen unten, sobald sie ankommen. Du kannst lesen und synchronisieren, während der Import läuft.
library-stop-import = Import stoppen
library-left-short = Weniger als eine Minute übrig
library-left-about = Etwa { $time } übrig
library-time-minutes = { $minutes } Min.
library-time-hours = { $hours } Std.
library-time-hours-minutes = { $hours } Std. { $minutes } Min.
library-stack-left = { $progress } · { $time } übrig
library-stack-left-short = { $progress } · weniger als eine Minute übrig
library-importing = Wird importiert · { $progress }
library-job-failed = { $kind ->
    [import] Der Import aus calibre wurde gestoppt.
    [compact] Das Freigeben von Platz wurde gestoppt.
    [covers] Die Suche nach Covern wurde gestoppt.
   *[details] Die Suche nach Details wurde gestoppt.
} { $reason }
library-import-stopped = Import gestoppt. In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt.
library-imported = { $books } in die Bibliothek „{ $library }“ importiert.
library-import-problems = { $count ->
    [one] Bei 1 Buch gab es Probleme.
   *[other] Bei { $count } Büchern gab es Probleme.
}
library-import-more-warnings = { $count ->
    [one] 1 weiteres Problem.
   *[other] { $count } weitere Probleme.
}
library-compact-stopped = Freigabe von Speicherplatz gestoppt. Nichts geändert.
library-compacted = Speicherplatz von „{ $library }“ freigegeben.
library-covers-stopped = Die Suche nach Covern wurde gestoppt.
library-covers-ended = Die Suche nach Covern ist beendet.
library-details-stopped = Die Suche nach Details wurde gestoppt.
library-details-ended = Die Suche nach Details ist beendet.

library-unreachable = { $name } ist nicht erreichbar.
library-unreachable-text = Die offline verfügbaren Bücher lassen sich weiter öffnen. Dein Fortschritt und deine Markierungen gehen an { $name }, sobald die Verbindung wieder besteht. { -brand-name } versucht es alle 30 Sekunden erneut.
library-connection-unread = { -brand-name } kann deine Bibliotheken nicht öffnen
library-connection-unread-text = { $system ->
    [mac] { -brand-name } ändert bis dahin nichts. Du kannst auch die Bibliotheken auf diesem Mac verwenden.
   *[other] { -brand-name } ändert bis dahin nichts. Du kannst auch die Bibliotheken auf diesem Computer verwenden.
}
library-connection-unread-here = { $system ->
    [mac] Bibliotheken auf diesem Mac verwenden
   *[other] Bibliotheken auf diesem Computer verwenden
}
library-sync-needs = Synchronisierung braucht { $name }
library-sending-to = Wird an { $name } gesendet
library-sending = { $sent } von { $count ->
    [one] 1 Offline-Änderung
   *[other] { $shown } Offline-Änderungen
}
library-access-request = Fordert Zugriff „{ $level }“ an. Hat jetzt die Stufe „{ $current }“.
library-pair-request = Möchte deine Bibliotheken öffnen. Erhält die Stufe „{ $level }“; du kannst sie in den Einstellungen ändern.
library-libraries-on = Bibliotheken auf { $name }
library-connection-to = Verbindung zu { $name } …
library-libraries = { $count ->
    [0] Noch keine Bibliotheken
    [one] 1 Bibliothek
   *[other] { $shown } Bibliotheken
}
library-offline-count = { $count } offline
