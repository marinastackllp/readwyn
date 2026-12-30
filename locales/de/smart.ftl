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
smart-condition-is = ist
smart-condition-is-not = ist nicht
smart-condition-contains = enthält
smart-condition-is-under = ist unter
smart-condition-is-over = ist über
smart-condition-in-last-days = in den letzten
smart-condition-not-in-last-days = nicht in den letzten
smart-condition-not-rated = ist nicht bewertet
smart-condition-never = nie

smart-title-new = Neues intelligentes Regal
smart-title-edit = Intelligentes Regal bearbeiten
smart-sheet-line = Bücher kommen von selbst in dieses Regal und verlassen es wieder.
smart-title-shelf = Regal bearbeiten
smart-sheet-line-hand = Du hast die Bücher selbst in dieses Regal gestellt.
smart-name = Name
smart-name-placeholder = Regal benennen
smart-name-taken = Ein Regal hat bereits diesen Namen. Wähle einen anderen Namen.
smart-matching-before = Bücher, die zu
smart-matching-after = Regeln passen
smart-match-all = allen diesen
smart-match-any = mindestens einer dieser
smart-matching-spoken =
    Bücher, die zu { $matching ->
        [all] allen diesen
        [any] mindestens einer dieser
       *[other] { $matching }
    } Regeln passen
smart-rule-field-spoken = Regel { $number }, Feld: { $value }
smart-rule-condition-spoken = Regel { $number }, Bedingung: { $value }
smart-rule-value-spoken = Regel { $number }, Wert: { $value }
smart-choice-description = Öffnet ein Menü mit den Optionen
smart-rule-value-field-spoken = Regel { $number }, Wert
smart-remove-rule-spoken = Regel { $number } entfernen
smart-add-rule = Regel hinzufügen
smart-rule-unknown = Eine neuere Version von { -brand-name } hat diese Regel erstellt. Sie passt hier zu keinem Buch.
smart-rule-days-unit = { $count ->
    [one] Tag
   *[other] Tagen
}
smart-value-none = Noch keine
smart-no-status = Kein Status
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
smart-rating-stars = { $count ->
    [one] { $stars } Stern
   *[other] { $stars } Sterne
}
smart-rating-stars-half = { $whole ->
    [0] { $stars } Stern
    [one] { $stars } Sterne
   *[other] { $stars } Sterne
}
smart-save = Speichern
smart-create = Regal erstellen
smart-cancel = Abbrechen
smart-delete = Regal löschen …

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
smart-panel-finishing-leaves = Liest du eines zu Ende, verlässt es dieses Regal.
smart-no-match = Ein Buch kommt in dieses Regal, sobald es zu den Regeln passt.
smart-no-match-unknown = { $system ->
    [mac] Für dieses Regal muss ein Buch zu jeder Regel passen, und dieser Mac kann eine davon nicht lesen. Aktualisiere { -brand-name } oder ändere die Regel.
   *[other] Für dieses Regal muss ein Buch zu jeder Regel passen, und dieser Computer kann eine davon nicht lesen. Aktualisiere { -brand-name } oder ändere die Regel.
}

smart-delete-title = „{ $name }“ löschen?
smart-delete-message = { $count ->
    [0] Deine Bücher bleiben in deiner Bibliothek.
    [one] Das Buch bleibt in deiner Bibliothek.
   *[other] Die { $shown } Bücher bleiben in deiner Bibliothek.
} { $system ->
    [mac] Nur dieses Regal wird gelöscht, auf jedem Mac.
   *[other] Nur dieses Regal wird gelöscht, auf jedem Computer.
} Das kann nicht widerrufen werden.
smart-delete-hand-message = { $count ->
    [0] Deine Bücher bleiben in deiner Bibliothek und verlassen dieses Regal
    [one] Das Buch bleibt in deiner Bibliothek und verlässt dieses Regal
   *[other] Die { $shown } Bücher bleiben in deiner Bibliothek und verlassen dieses Regal
}, { $system ->
    [mac] auf jedem Mac
   *[other] auf jedem Computer
}. Das kann nicht widerrufen werden.
smart-delete-confirm = Regal löschen
smart-not-saved = Das Regal wurde nicht gespeichert. { $reason }
smart-not-deleted = Das Regal wurde nicht gelöscht. { $reason }
