notebook-format-markdown = Markdown
notebook-format-plain-text = Reiner Text
notebook-export-file = { $title } - Markierungen.{ $extension }
notebook-untitled = Ohne Titel
notebook-word-in-book = , in { $title }

notebook-title = Notizbuch
notebook-tab-highlights = Markierungen
notebook-tab-words = Meine Wörter
notebook-search-highlights = Markierungen und Notizen durchsuchen
notebook-search-words = Meine Wörter durchsuchen
notebook-export = Exportieren
notebook-exported = Exportiert.
notebook-exported-file = „{ $file }“ exportiert.
notebook-show-in-folder = { $system ->
    [mac] Im Finder anzeigen
    [windows] Im Datei-Explorer anzeigen
   *[other] Im Ordner anzeigen
}
notebook-exported-spoken = „{ $file }“ in { $folder } gespeichert.
notebook-export-chooser-opens = Dateiauswahl wird in { $folder } geöffnet …
notebook-could-not-save = Die Datei wurde nicht gespeichert. Wähle einen anderen Ordner und versuche es dann erneut.
notebook-copy-all-highlights = Alle kopieren
notebook-open-book = Buch öffnen
notebook-opening-book = Buch wird geöffnet
notebook-not-offline = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.

notebook-book-line = { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
} · { $notes ->
    [one] 1 Notiz
   *[other] { $notes } Notizen
}
notebook-chip-all = Alle { $count }
notebook-source-this-mac = { $system ->
    [mac] diesem Mac
   *[other] diesem Computer
}
notebook-from-a-kobo = einem { $maker }
notebook-unplaced = { $system ->
    [mac] Diese Markierungen stammen von { $from }. Die Kopie auf diesem Mac ist eine andere Ausgabe und enthält ihren Text nicht, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch und auf dem Gerät.
   *[other] Diese Markierungen stammen von { $from }. Die Kopie auf diesem Computer ist eine andere Ausgabe und enthält ihren Text nicht, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch und auf dem Gerät.
}
notebook-unplaced-tolino = Diese Markierungen stammen von einem Tolino. Die Datei notes.txt nennt keine Stelle im Buch, und ihr markierter Text steht nicht genau einmal im Buch, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch.
notebook-matches = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
}
notebook-no-hits = Keine Markierungen oder Notizen enthalten „{ $query }“.
notebook-no-highlights-yet = Noch keine Markierungen. Markiere Text in der Leseansicht oder synchronisiere ein Gerät.
notebook-loading = Wird geladen …
notebook-highlights-not-loaded = Die Markierungen konnten nicht geladen werden
notebook-try-again = Erneut versuchen
notebook-highlight-spoken = Markierung in { $colour }
notebook-highlight-spoken-page = Markierung in { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Notiz: { $note }
notebook-page-spoken = Seite { $page }
notebook-page-estimated-spoken = etwa Seite { $page }
notebook-percent-spoken = bei etwa { $percent } %
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung, und die Eingabetaste führt zu ihren Aktionen.
notebook-highlight-start = { $start } …
notebook-highlight-action = { $action }: „{ $highlight }“
notebook-export-format = { $format } …
notebook-export-count = { $count ->
    [one] 1 Markierung exportieren
   *[other] { $count } Markierungen exportieren
}
notebook-highlight-colour = Farbe: { $colour }
notebook-colour-menu = Farbe
notebook-book-first-row = { $highlight } Umschalt+Tab führt zu „Im Notizbuch öffnen“, „Exportieren“ und „Alle kopieren“.

notebook-words = { $count ->
    [one] 1 Wort
   *[other] { $count } Wörter
}
notebook-all-words = { $count ->
    [one] 1 Wort
   *[other] { $count } Wörter
} · alle Bibliotheken
notebook-all-books = Alle Bücher
notebook-words-loading = Wird geladen …
notebook-words-not-loaded = Die Wörter konnten nicht geladen werden
notebook-no-words-yet = Noch keine Wörter
notebook-no-words-help = Halte ein Wort in der Leseansicht gedrückt, um es nachzuschlagen, und speichere es dann in „Meine Wörter“.
notebook-no-words-help-sync = Halte ein Wort in der Leseansicht gedrückt, um es nachzuschlagen, und speichere es dann in „Meine Wörter“. Wörter, die du auf einem Kobo oder einem Kindle speicherst, kommen mit einer Synchronisierung hinzu: Prüfe „Gerät → { -brand-name }“ in der Ansicht „Synchronisierung“.
notebook-go-to-sync = Zur Synchronisierung springen
notebook-no-words-hold = Keine Wörter enthalten „{ $query }“.
notebook-words-order = Neueste zuerst · klicke auf ein Wort, um seinen ganzen Eintrag zu sehen
notebook-copy-all-words = Alle kopieren
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Kein Eintrag in den Wörterbüchern auf diesem Mac.
   *[other] Kein Eintrag in den Wörterbüchern auf diesem Computer.
}
notebook-no-dictionary = Kein Wörterbuch ist bereit. Lade eines unter „Einstellungen › Lesen › Nachschlagen“ herunter.
notebook-remove-words = { $count ->
    [0] Entfernen
    [one] Entfernen
   *[other] { $count } Wörter entfernen
}
notebook-remove-words-name = { $count ->
    [0] Entfernen: { $word }
    [one] Entfernen: { $word }
   *[other] { $count } Wörter entfernen: { $word }
}
notebook-word-remove-keys = Tab führt zu „{ $remove }“.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] { $word } aus „Meine Wörter“ entfernt.
   *[other] { $count } Wörter zu { $word } aus „Meine Wörter“ entfernt.
}
notebook-not-exported = Die Markierungen wurden nicht exportiert. { $reason }
notebook-word-not-spoken = Das Wort wurde nicht vorgelesen. { $reason }
notebook-words-not-loaded-reason = Die Wörter konnten nicht geladen werden. { $reason }
