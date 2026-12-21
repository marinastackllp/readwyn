## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Details bearbeiten
edit-fetch-metadata = Details abrufen
# The status while the app fetches.
edit-fetching-metadata = Details werden abgerufen
edit-cancel = Abbrechen
# The status while the app saves.
edit-saving = Details werden gespeichert

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Nicht festgelegt
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Zuerst Wörter zählen
edit-placeholder-description = Keine Beschreibung
edit-placeholder-author = Autor hinzufügen
edit-placeholder-genre = Genre hinzufügen
edit-placeholder-tag = Tag hinzufügen
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Die Eingabetaste fügt den Namen hinzu. Tab fügt ihn auch hinzu und geht weiter.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = { $name } entfernen
edit-not-set = Nicht festgelegt
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatisch
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatisch ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Aus den Genres und Tags
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } aus der Wortanzahl
# The note under the page count.
edit-note-word-count = Aus der Wortanzahl

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Weitere Details
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Weitere Details · { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Weitere Details, { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Vorher
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Hinzugefügt: { $names }
edit-undo = Widerrufen

### The voice.

edit-voice-note = Liest das Buch vor und spricht nachgeschlagene Wörter.
edit-system-voice = Systemstimme
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatisch · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = anhand des Schauplatzes
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = Automatisch · { $voice }
edit-voice-line-settings = Die Stimme für { $language } in den Einstellungen
edit-voice-line-accent = Der nächstliegende Akzent des Buchs
edit-voice-line-none = { $system ->
    [mac] Noch keine Stimme für { $language } auf diesem Mac
   *[other] Noch keine Stimme für { $language } auf diesem Computer
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Nur für nachgeschlagene Wörter · { $accent }

### The cover and the spine.

edit-change-cover = Cover ändern
edit-choose-image = Bild wählen …
# The button of the file dialog.
edit-choose-prompt = Wählen
edit-paste-image = Bild einfügen
edit-clipboard-no-image = Die Zwischenablage enthält kein Bild.
edit-cover-from-file = Cover aus der Buchdatei verwenden
edit-fetch-cover = Cover abrufen
edit-cover-from-open-library = Von Open Library
edit-cover-from-google = Von Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Cover wird abgerufen
edit-remove-cover = Cover entfernen
edit-no-cover = Kein Cover
edit-new-cover = Neues Cover
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Nichts Neues von { $sources }.
edit-fetch-nothing-new-line = Die Felder behalten ihre Werte.
edit-fetched = Von { $sources } abgerufen. { $count ->
    [one] 1 Feld geändert
   *[other] { $count } Felder geändert
}.
edit-fetched-line = Prüfe sie, widerrufe, was du nicht willst, und speichere dann. Tags werden beim Abrufen nie geändert.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Keine Änderungen
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] 1 Änderung verwerfen?
   *[other] { $count } Änderungen verwerfen?
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = die { $scheme }-ID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Kennung, { $scheme }
edit-fields-others = { $first }, { $second } und { $others ->
    [one] 1 weiteres Feld
   *[other] { $others } weitere Felder
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] erhält wieder den alten Wert.
   *[other] erhalten wieder die alten Werte.
}
edit-keep-editing = Weiter bearbeiten
edit-discard = Änderungen verwerfen

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Änderung widerrufen: { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Vorher: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Hinzugefügt: { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = { $name } hinzugefügt. Feld: { $field }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $name } entfernt. Feld: { $field }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Autor
    [genres] Genre
   *[tags] Tag
} { $index } von { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1, wenn du das Feld leer lässt
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } Die Nummer in der Reihe ist { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Details bearbeiten: { $title }, von { $authors }
edit-dialog-spoken-no-author = Details bearbeiten: { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = Die Leseansicht wurde geschlossen. „Details bearbeiten“ öffnet sich über der Buchansicht.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Die Eingabetaste in einem Feld speichert. „Weitere Details“ nach der Beschreibung zeigt die anderen Felder. Nach „Speichern“ führt Tab weiter zu „Details abrufen“ und zum Cover.
