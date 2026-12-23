## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}

### The selection bar.

many-selected = { $books } ausgewählt
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Aktionen für { $books } in der Auswahl
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] Wähle weitere Bücher mit ⌘-Klick aus, dann „… › In ein Buch zusammenführen …“
   *[other] Wähle weitere Bücher mit Strg+Klick aus, dann „… › In ein Buch zusammenführen …“
}
many-bar-edit = Details bearbeiten …
many-bar-shelf = Zu Regal hinzufügen
many-bar-status = Status
many-bar-remove = Entfernen …
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Auswahl aufheben
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Auswahl aufgehoben
many-status-heading = Status für { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Status für { $books } festgelegt: { $status }
many-no-status = Kein Status
many-no-status-line = Die Bücher verschwinden aus allen Status-Tabs. Der Fortschritt bleibt.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Bücher bei 100 % beginnen einen neuen Lesedurchgang bei 0 %
many-shelves-heading = { $books } zu einem Regal hinzufügen
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } von den { $count } Büchern
many-shelf-add = Hinzufügen
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Nach den Regalen: „Neues Regal“, ein Feld für den Namen eines neuen Regals und dann „Hinzufügen“. Die Pfeiltaste nach unten führt nach dem letzten Regal zum Feld.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } von den { $count } Büchern. Nach den Regalen: „Neues Regal“, ein Feld für den Namen eines neuen Regals und dann „Hinzufügen“. Die Pfeiltaste nach unten führt nach dem letzten Regal zum Feld.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = { $books } zum Regal „{ $shelf }“ hinzugefügt
many-cancel = Abbrechen

### The alert of "Remove…".

many-remove-title = { $books } aus { $library } entfernen?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = der Bibliothek
# A title of a book in the text of the alert.
many-quoted-title = „{ $title }“
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = Die Kopien auf deinem Gerät ({ $kind }) bleiben erhalten.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Die Meldung nach dem Entfernen bietet einige Sekunden lang „Widerrufen“ an. Danach kannst du die Bücher nicht zurückholen. Ihre Daten werden vom Datenträger gelöscht, wenn du den Speicherplatz der Bibliothek freigibst.
many-remove-button = { $books } entfernen
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} entfernt.

### The sheet "Edit details of many books".

many-title = Details für { $books } bearbeiten
# The books after the first covers: "and 7 more".
many-more = und { $count } weitere
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } und { $others ->
    [one] 1 weiterer Autor
   *[other] { $others } weitere Autoren
}
# The status while the app reads the details.
many-reading = Details werden gelesen
many-authors = Autoren
many-genres = Genres
many-tags = Tags
many-series = Reihe
many-number = Nummer in der Reihe
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = In Reihenfolge nummerieren
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = ab
many-publisher = Verlag
many-published = Erschienen
many-language = Sprache
many-section = Abschnitt in der 3D-Bibliothek
# The modes of a list field.
many-mode-replace = Ersetzen durch
many-mode-add = Hinzufügen
many-mode-remove = Entfernen
# The placeholders of the fields.
many-mixed = Unterschiedliche Werte
many-add-author = Autor hinzufügen
many-add-genre = Genre hinzufügen
many-add-tag = Tag hinzufügen
many-not-set = Nicht festgelegt
many-automatic = Automatisch
# The second line of Automatic in the section menu.
many-automatic-line = Aus den Genres und Tags
# The line under a changed field: "Was Mixed values · Undo".
many-was = Vorher
many-undo = Widerrufen
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Jedes Buch behält seine anderen Autoren.
    [genres] Jedes Buch behält seine anderen Genres.
   *[tags] Jedes Buch behält seine anderen Tags.
}
many-was-remove = Jedes Buch, das diesen Wert hat, verliert ihn.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } bis { $last }, in der Reihenfolge der Bibliothek: { $order }
many-changes = { $count ->
    [0] Keine Änderungen.
    [one] 1 Änderung.
   *[other] { $count } Änderungen.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 dieser Bücher ist auf deinem Gerät ({ $kind }). Es behält die alten Details, bis du es erneut sendest.
   *[other] { $count } dieser Bücher sind auf deinem Gerät ({ $kind }). Sie behalten die alten Details, bis du sie erneut sendest.
}
many-save = { $books } speichern
# The status while the app saves.
many-saving = Details werden gespeichert
many-nothing-changed = Nichts geändert.
many-saved = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} gespeichert.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] 1 Änderung verwerfen?
   *[other] { $count } Änderungen verwerfen?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] erhält wieder den alten Wert.
   *[other] erhalten wieder die alten Werte.
}
many-keep-editing = Weiter bearbeiten
many-discard = Änderungen verwerfen

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, unterschiedliche Werte
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Erste Nummer (1, wenn du das Feld leer lässt)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Änderung widerrufen: { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
