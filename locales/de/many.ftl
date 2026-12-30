many-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}

many-selected = { $books } ausgewählt
many-bar-spoken = Aktionen für { $books } in der Auswahl
many-merge-hint = { $system ->
    [mac] Wähle weitere Bücher mit ⌘-Klick aus, dann „… › In ein Buch zusammenführen …“
   *[other] Wähle weitere Bücher mit Strg+Klick aus, dann „… › In ein Buch zusammenführen …“
}
many-bar-edit = Details bearbeiten …
many-bar-shelf = Zu Regal hinzufügen
many-bar-status = Status
many-bar-remove = Entfernen …
many-bar-clear = Auswahl aufheben
many-key-esc = Esc
many-selection-cleared = Auswahl aufgehoben
many-status-heading = Status für { $books }
many-status-set = Status für { $books } festgelegt: { $status }
many-no-status = Kein Status
many-no-status-line = Die Bücher verschwinden aus allen Status-Tabs. Der Fortschritt bleibt.
many-reread-line = Bücher bei 100 % beginnen einen neuen Lesedurchgang bei 0 %
many-shelves-heading = { $books } zu einem Regal hinzufügen
many-shelf-share = { $on } von den { $count } Büchern
many-shelf-add = Hinzufügen
many-shelves-after = Nach den Regalen: „Neues Regal“, ein Feld für den Namen eines neuen Regals und dann „Hinzufügen“. Die Pfeiltaste nach unten führt nach dem letzten Regal zum Feld.
many-shelf-first-share = { $on } von den { $count } Büchern. Nach den Regalen: „Neues Regal“, ein Feld für den Namen eines neuen Regals und dann „Hinzufügen“. Die Pfeiltaste nach unten führt nach dem letzten Regal zum Feld.
many-shelf-added = { $books } zum Regal „{ $shelf }“ hinzugefügt
many-cancel = Abbrechen

many-remove-title = { $books } aus { $library } entfernen?
many-the-library = der Bibliothek
many-quoted-title = „{ $title }“
many-remove-others = { $named } und { $others ->
    [one] 1 anderes Buch
   *[other] { $others } andere Bücher
}
many-remove-go = { $subject } werden mit ihren Dateien entfernt.
many-remove-go-highlights = { $subject } werden mit ihren Dateien und { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
} entfernt.
many-remove-go-reviews = { $subject } werden mit ihren Dateien und { $reviews ->
    [one] deiner Rezension
   *[other] deinen Rezensionen
} entfernt.
many-remove-go-highlights-reviews = { $subject } werden mit ihren Dateien, { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
} und { $reviews ->
    [one] deiner Rezension
   *[other] deinen Rezensionen
} entfernt.
many-remove-copies-stay = Die Kopien auf deinem Gerät ({ $kind }) bleiben erhalten.
many-remove-cant-undo = Die Meldung nach dem Entfernen bietet einige Sekunden lang „Widerrufen“ an. Danach kannst du die Bücher nicht zurückholen. Ihre Daten werden vom Datenträger gelöscht, wenn du den Speicherplatz der Bibliothek freigibst.
many-remove-button = { $books } entfernen
many-removed = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} entfernt.

many-title = Details für { $books } bearbeiten
many-more = und { $count } weitere
many-authors-others = { $first }, { $second } und { $others ->
    [one] 1 weiterer Autor
   *[other] { $others } weitere Autoren
}
many-reading = Details werden gelesen
many-authors = Autoren
many-genres = Genres
many-tags = Tags
many-series = Reihe
many-number = Nummer in der Reihe
many-number-in-order = In Reihenfolge nummerieren
many-number-from = ab
many-publisher = Verlag
many-published = Erschienen
many-language = Sprache
many-section = Abschnitt in der 3D-Bibliothek
many-mode-replace = Ersetzen durch
many-mode-add = Hinzufügen
many-mode-remove = Entfernen
many-mixed = Unterschiedliche Werte
many-add-author = Autor hinzufügen
many-add-genre = Genre hinzufügen
many-add-tag = Tag hinzufügen
many-not-set = Nicht festgelegt
many-automatic = Automatisch
many-automatic-line = Aus den Genres und Tags
many-was = Vorher
many-undo = Widerrufen
many-was-add = { $field ->
    [authors] Jedes Buch behält seine anderen Autoren.
    [genres] Jedes Buch behält seine anderen Genres.
   *[tags] Jedes Buch behält seine anderen Tags.
}
many-was-remove = Jedes Buch, das diesen Wert hat, verliert ihn.
many-was-number = { $from } bis { $last }, in der Reihenfolge der Bibliothek: { $order }
many-changes = { $count ->
    [0] Keine Änderungen.
    [one] 1 Änderung.
   *[other] { $count } Änderungen.
}
many-on-device = { $count ->
    [one] 1 dieser Bücher ist auf deinem Gerät ({ $kind }). Es behält die alten Details, bis du es erneut sendest.
   *[other] { $count } dieser Bücher sind auf deinem Gerät ({ $kind }). Sie behalten die alten Details, bis du sie erneut sendest.
}
many-save = { $books } speichern
many-saving = Details werden gespeichert
many-nothing-changed = Nichts geändert.
many-saved = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} gespeichert.

many-discard-title = { $count ->
    [one] 1 Änderung verwerfen?
   *[other] { $count } Änderungen verwerfen?
}
many-field-authors = die Autoren
many-field-series = die Reihe
many-field-number = die Nummern in der Reihe
many-field-publisher = der Verlag
many-field-published = das Erscheinungsdatum
many-field-language = die Sprache
many-field-genres = die Genres
many-field-tags = die Tags
many-field-section = der Abschnitt in der 3D-Bibliothek
many-fields-others = { $first }, { $second } und { $others ->
    [one] 1 weiteres Feld
   *[other] { $others } weitere Felder
}
many-discard-text = { $fields } { $number ->
    [one] erhält wieder den alten Wert.
   *[other] erhalten wieder die alten Werte.
}
many-keep-editing = Weiter bearbeiten
many-discard = Änderungen verwerfen

many-field-mixed-spoken = { $label }, unterschiedliche Werte
many-from-spoken = Erste Nummer (1, wenn du das Feld leer lässt)
many-undo-spoken = Änderung widerrufen: { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = Der Status der Bücher wurde nicht gespeichert. { $reason }
many-shelf-on-not-saved = Die Bücher wurden nicht zu { $shelf } hinzugefügt. { $reason }
many-shelf-off-not-saved = Die Bücher wurden nicht aus { $shelf } entfernt. { $reason }
many-details-not-loaded = Die Details der Bücher konnten nicht geladen werden. { $reason }
many-not-removed = Die Bücher wurden nicht entfernt. { $reason }
