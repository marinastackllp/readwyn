## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Status
smart-field-pages = Seiten
smart-field-language = Sprache
smart-field-author = Autor
smart-field-genre = Genre
smart-field-rating = Bewertung
smart-field-last-read = Zuletzt gelesen
smart-field-date-added = Hinzugefügt
smart-field-tag = Tag
smart-field-shelf = Regal
smart-field-series = Reihe
smart-field-format = Format
# The conditions follow the field: "Rating is over 3".
smart-condition-is = ist
smart-condition-is-not = ist nicht
smart-condition-contains = enthält
smart-condition-is-under = ist unter
smart-condition-is-over = ist über
smart-condition-in-last-days = in den letzten
smart-condition-not-in-last-days = nicht in den letzten
smart-condition-not-rated = ist nicht bewertet
smart-condition-never = nie

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Neues intelligentes Regal
smart-title-edit = Intelligentes Regal bearbeiten
# The line under the title.
smart-sheet-line = Bücher kommen von selbst in dieses Regal und verlassen es wieder.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Regal bearbeiten
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Du hast die Bücher selbst in dieses Regal gestellt.
smart-name = Name
smart-name-placeholder = Regal benennen
smart-name-taken = Ein Regal hat bereits diesen Namen. Wähle einen anderen Namen.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Bücher, die zu
smart-matching-after = dieser Regeln passen
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = Bücher, die zu { $matching } dieser Regeln passen
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Regel { $number }, Feld: { $value }
smart-rule-condition-spoken = Regel { $number }, Bedingung: { $value }
smart-rule-value-spoken = Regel { $number }, Wert: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Öffnet ein Menü mit den Optionen
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Regel { $number }, Wert
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Regel { $number } entfernen
smart-add-rule = Regel hinzufügen
# A rule that this version cannot read.
smart-rule-unknown = Eine neuere Version von { -brand-name } hat diese Regel erstellt. Sie passt hier zu keinem Buch.
# The menu of the values of a rule without a value.
smart-value-none = Noch keine
# The status "none" in the values of a Status rule.
smart-no-status = Kein Status
# The placeholders of the value of a rule.
smart-placeholder-days = Anzahl
smart-placeholder-pages = Seitenanzahl
smart-placeholder-status = Status wählen
smart-placeholder-language = Sprache wählen
smart-placeholder-genre = Genre wählen
smart-placeholder-rating = Bewertung wählen
smart-placeholder-shelf = Regal wählen
smart-placeholder-format = Format wählen
smart-placeholder-author = Name
smart-placeholder-tag = Tag
smart-placeholder-series = Reihe
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } Stern
   *[other] { $stars } Sterne
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } Stern
    [one] { $stars } Sterne
   *[other] { $stars } Sterne
}
smart-save = Speichern
smart-create = Regal erstellen
smart-cancel = Abbrechen
smart-delete = Regal löschen …

### The panel of the books that match.

smart-panel-no-rules = Noch keine Regeln
smart-panel-no-rules-line = Füge eine Regel hinzu, um zu sehen, welche Bücher zu den Regeln passen.
smart-panel-none-complete = Noch keine Regel ist vollständig
smart-panel-none-complete-line = Schließe eine Regel ab, um zu sehen, welche Bücher zu den Regeln passen.
smart-panel-counting = Wird gezählt …
smart-panel-failed = Die Bücher können gerade nicht gezählt werden.
smart-panel-failed-line = Versuche es gleich noch einmal.
smart-panel-no-match = Keine passenden Bücher
smart-panel-match = { $count ->
    [one] 1 passendes Buch
   *[other] { $shown } passende Bücher
}
smart-panel-not-complete = { $count ->
    [one] Eine Regel ist nicht vollständig. Sie zählt noch nicht.
   *[other] { $count } Regeln sind nicht vollständig. Sie zählen noch nicht.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Liest du eines zu Ende, verlässt es dieses Regal.
# Why no book matches.
smart-no-match = Ein Buch kommt in dieses Regal, sobald es zu den Regeln passt.
smart-no-match-unknown = { $system ->
    [mac] Für dieses Regal muss ein Buch zu jeder Regel passen, und dieser Mac kann eine davon nicht lesen. Aktualisiere { -brand-name } oder ändere die Regel.
   *[other] Für dieses Regal muss ein Buch zu jeder Regel passen, und dieser Computer kann eine davon nicht lesen. Aktualisiere { -brand-name } oder ändere die Regel.
}

### The alert of "Delete shelf…".

smart-delete-title = „{ $name }“ löschen?
smart-delete-message = { $count ->
    [0] Deine Bücher bleiben in deiner Bibliothek.
    [one] Das Buch bleibt in deiner Bibliothek.
   *[other] Die { $shown } Bücher bleiben in deiner Bibliothek.
} { $system ->
    [mac] Nur dieses Regal wird gelöscht, auf jedem Mac.
   *[other] Nur dieses Regal wird gelöscht, auf jedem Computer.
} Das kann nicht widerrufen werden.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] Deine Bücher bleiben in deiner Bibliothek und verlassen dieses Regal
    [one] Das Buch bleibt in deiner Bibliothek und verlässt dieses Regal
   *[other] Die { $shown } Bücher bleiben in deiner Bibliothek und verlassen dieses Regal
}, { $system ->
    [mac] auf jedem Mac
   *[other] auf jedem Computer
}. Das kann nicht widerrufen werden.
smart-delete-confirm = Regal löschen
