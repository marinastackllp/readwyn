edit-title = Details bearbeiten
edit-fetch-metadata = Details abrufen
edit-fetching-metadata = Details werden abgerufen
edit-cancel = Abbrechen
edit-saving = Details werden gespeichert

edit-label-title = Titel
edit-authors = Autoren
edit-genres = Genres
edit-tags = Tags
edit-label-series = Reihe
edit-label-number = Nummer in der Reihe
edit-label-publisher = Verlag
edit-label-published = Erschienen
edit-label-language = Sprache
edit-label-pages = Seiten
edit-label-voice = Stimme
edit-label-section = Abschnitt in der 3D-Bibliothek
edit-label-description = Beschreibung
edit-identifiers = Kennungen
edit-identifiers-none = Keine Kennungen
edit-add-identifier = Kennung hinzufügen
edit-placeholder-title = Titel
edit-placeholder-none = Nicht festgelegt
edit-placeholder-count-words = Zuerst Wörter zählen
edit-placeholder-description = Keine Beschreibung
edit-placeholder-author = Autor hinzufügen
edit-placeholder-genre = Genre hinzufügen
edit-placeholder-tag = Tag hinzufügen
edit-add-name-hint = Die Eingabetaste fügt den Namen hinzu. Tab fügt ihn auch hinzu und geht weiter.
edit-remove-name = { $name } entfernen
edit-not-set = Nicht festgelegt
edit-automatic = Automatisch
edit-section-automatic = Automatisch ({ $section })
edit-automatic-line = Aus den Genres und Tags
edit-pages-from-word-count = { $pages } aus der Wortanzahl
edit-note-word-count = Aus der Wortanzahl

edit-more-details = Weitere Details
edit-more-details-changes = Weitere Details · { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
edit-more-details-changes-spoken = Weitere Details, { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
}

edit-was = Vorher
edit-added = Hinzugefügt: { $names }
edit-undo = Widerrufen

edit-voice-note = Liest das Buch vor und spricht nachgeschlagene Wörter.
edit-system-voice = Systemstimme
edit-voice-name = { $language } ({ $region })
edit-region-au = Australien
edit-region-gb = Vereinigtes Königreich
edit-region-us = USA
edit-region-ca = Kanada
edit-region-in = Indien
edit-region-ie = Irland
edit-region-nz = Neuseeland
edit-region-za = Südafrika
edit-region-fr = Frankreich
edit-region-be = Belgien
edit-region-ch = Schweiz
edit-region-es = Spanien
edit-region-mx = Mexiko
edit-region-br = Brasilien
edit-voice-automatic-from = Automatisch · { $source }
edit-voice-from-setting = anhand des Schauplatzes
edit-voice-from-spelling = anhand der Schreibweise
edit-voice-from-isbn = anhand der ISBN
edit-voice-from-publisher = anhand des Verlags
edit-voice-from-language-tag = anhand des Sprachcodes
edit-voice-from-settings = Automatisch · aus den Einstellungen
edit-voice-automatic-none = { $system ->
    [mac] Automatisch · noch keine Stimme für { $language } auf diesem Mac
   *[other] Automatisch · noch keine Stimme für { $language } auf diesem Computer
}
edit-voice-chosen = Von dir gewählt
edit-voice-chosen-lookup = Von dir gewählt · nur für nachgeschlagene Wörter
edit-voice-automatic = Automatisch · { $voice }
edit-voice-line-settings = Die Stimme für { $language } in den Einstellungen
edit-voice-line-accent = Der nächstliegende Akzent des Buchs
edit-voice-line-none = { $system ->
    [mac] Noch keine Stimme für { $language } auf diesem Mac
   *[other] Noch keine Stimme für { $language } auf diesem Computer
}
edit-voice-system-line = Nur für nachgeschlagene Wörter · { $accent }

edit-change-cover = Cover ändern
edit-choose-image = Bild wählen …
edit-choose-prompt = Wählen
edit-paste-image = Bild einfügen
edit-clipboard-no-image = Die Zwischenablage enthält kein Bild.
edit-cover-from-file = Cover aus der Buchdatei verwenden
edit-fetch-cover = Cover abrufen
edit-cover-from-open-library = Von Open Library
edit-cover-from-google = Von Google Books
edit-fetching-cover = Cover wird abgerufen
edit-remove-cover = Cover entfernen
edit-no-cover = Kein Cover
edit-new-cover = Neues Cover
edit-new-cover-from = Neues Cover · { $source }
edit-spine = Buchrücken
edit-change-spine = Buchrücken ändern
edit-spine-from-file = Buchrücken aus der Buchdatei verwenden
edit-remove-spine = Buchrücken entfernen
edit-no-spine = Kein Bild für den Buchrücken
edit-new-spine = Neuer Buchrücken
edit-spine-chosen = Gewähltes Bild
edit-spine-book-file = Aus der Buchdatei
edit-spine-from-cover = Aus dem Cover erstellt

edit-fetch-nothing-new = Nichts Neues von { $sources }.
edit-fetch-nothing-new-line = Die Felder behalten ihre Werte.
edit-fetched = Von { $sources } abgerufen. { $count ->
    [one] 1 Feld geändert
   *[other] { $count } Felder geändert
}.
edit-fetched-line = Prüfe sie, widerrufe, was du nicht willst, und speichere dann. Tags werden beim Abrufen nie geändert.

edit-summary = { $count ->
    [0] Keine Änderungen
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
edit-summary-device = { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
} · das Gerät ({ $kind }) behält die alten Details, bis du das Buch erneut sendest
edit-save = { $count ->
    [0] Speichern
    [one] 1 Änderung speichern
   *[other] { $count } Änderungen speichern
}
edit-changes = { $count ->
    [0] Keine Änderungen.
    [one] 1 Änderung.
   *[other] { $count } Änderungen.
}
edit-device-keeps = Das Gerät ({ $kind }) behält die alten Details, bis du das Buch erneut sendest.
edit-saved = { $count ->
    [0] Nichts geändert.
    [one] 1 Änderung gespeichert.
   *[other] { $count } Änderungen gespeichert.
}

edit-discard-title = { $count ->
    [one] 1 Änderung verwerfen?
   *[other] { $count } Änderungen verwerfen?
}
edit-field-title = der Titel
edit-field-authors = die Autoren
edit-field-series = die Reihe
edit-field-number = die Nummer in der Reihe
edit-field-publisher = der Verlag
edit-field-published = das Erscheinungsdatum
edit-field-language = die Sprache
edit-field-pages = die Seitenanzahl
edit-field-voice = die Stimme
edit-field-genres = die Genres
edit-field-tags = die Tags
edit-field-section = der Abschnitt in der 3D-Bibliothek
edit-field-description = die Beschreibung
edit-field-cover = das Cover
edit-field-spine = der Buchrücken
edit-field-isbn = die ISBN
edit-field-identifier = die { $scheme }-ID
edit-identifier-spoken = Kennung, { $scheme }
edit-fields-others = { $first }, { $second } und { $others ->
    [one] 1 weiteres Feld
   *[other] { $others } weitere Felder
}
edit-discard-text = { $fields } { $number ->
    [one] erhält wieder den alten Wert.
   *[other] erhalten wieder die alten Werte.
}
edit-keep-editing = Weiter bearbeiten
edit-discard = Änderungen verwerfen

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Änderung widerrufen: { $field }
edit-was-spoken = Vorher: { $old }
edit-added-spoken = Hinzugefügt: { $names }
edit-name-added-spoken = { $name } hinzugefügt. Feld: { $field }
edit-name-removed-spoken = { $name } entfernt. Feld: { $field }
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Genre
   *[tags] Tag
} { $index } von { $count }
edit-note-number-default = 1, wenn du das Feld leer lässt
edit-saved-with-number = { $saved } Die Nummer in der Reihe ist { $number }.
edit-dialog-spoken = Details bearbeiten: { $title }, von { $authors }
edit-dialog-spoken-no-author = Details bearbeiten: { $title }
edit-reader-closed-spoken = Die Leseansicht wurde geschlossen. „Details bearbeiten“ öffnet sich über der Buchansicht.
edit-dialog-keys = Die Eingabetaste in einem Feld speichert. „Weitere Details“ nach der Beschreibung zeigt die anderen Felder. Nach „Speichern“ führt Tab weiter zu „Details abrufen“ und zum Cover.
edit-not-saved = Die Details wurden nicht gespeichert. { $reason }
edit-cover-not-loaded = Das Cover konnte nicht geladen werden. { $reason }
edit-spine-not-loaded = Der Buchrücken konnte nicht geladen werden. { $reason }
