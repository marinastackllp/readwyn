omnibus-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
omnibus-pages = { $count ->
    [one] 1 Seite
   *[other] { $shown } Seiten
}
omnibus-more-actions = Weitere Aktionen
omnibus-cancel = Abbrechen

omnibus-merge-menu = In ein Buch zusammenführen …
omnibus-merge-line = { $books } werden zu einem neuen Buch
omnibus-merge-needs-epub = Jedes Buch braucht eine EPUB-Datei
omnibus-merge-needs-two = Wähle zwei oder mehr Bücher aus
omnibus-reading-books = Bücher werden gelesen
omnibus-merge-title = In ein Buch zusammenführen
omnibus-heading-many-authors = { $books } · { $first }, { $second } und { $others ->
    [one] 1 weiterer Autor
   *[other] { $others } weitere Autoren
}
omnibus-books-in-order = Bücher, in Reihenfolge
omnibus-move-up = Nach oben verschieben
omnibus-move-down = Nach unten verschieben
omnibus-title = Titel
omnibus-authors = Autoren
omnibus-add-author = Autor hinzufügen
omnibus-series = Reihe
omnibus-series-none = Keine
omnibus-number = Nummer in der Reihe
omnibus-change-cover = Cover ändern
omnibus-no-cover = Kein Cover
omnibus-cover-of = Das Cover von { $title }
omnibus-cover-pages = Jedes Buch mit seinem Cover beginnen
omnibus-cover-pages-line = Jedes Buch beginnt mit seiner eigenen Coverseite.
omnibus-remove-books = Zusammengeführte Bücher entfernen
omnibus-remove-books-on = Ein: Die { $count } Bücher werden entfernt, samt Markierungen, Fortschritt und Lesedurchgängen.
omnibus-remove-books-off = Aus: Die { $count } Bücher bleiben, samt Markierungen, Fortschritt und Lesedurchgängen.
omnibus-summary = Das neue Buch erhält eine EPUB-Datei mit einem Eintrag im Inhaltsverzeichnis für jedes Buch.
omnibus-summary-pages = Das neue Buch erhält eine EPUB-Datei mit einem Eintrag im Inhaltsverzeichnis für jedes Buch. Etwa { $pages }.
omnibus-merge = { $books } zusammenführen
omnibus-title-needed = Gib dem neuen Buch einen Titel.
omnibus-number-invalid = Die Nummer in der Reihe ist keine Zahl. Gib eine Zahl ein, zum Beispiel 2 oder 2.5.
omnibus-merging = Bücher werden zusammengeführt
omnibus-merged = { $books } in „{ $title }“ zusammengeführt.

omnibus-reading-contents = Inhaltsverzeichnis wird gelesen
omnibus-no-entry-to-split = Dieses Buch hat keinen Eintrag im Inhaltsverzeichnis, an dem es aufgeteilt werden kann.
omnibus-split-title = In Bücher aufteilen
omnibus-split-help = Hake jeden Eintrag ab, mit dem ein neues Buch beginnt. Ein Buch reicht bis zum nächsten abgehakten Eintrag. Jedes neue Buch erhält die Autoren dieses Buchs und kein Cover.
omnibus-part-title = Titel des neuen Buchs
omnibus-part-checked-spoken = Abgehakt. Tab führt zum Titel des neuen Buchs.
omnibus-split-count = Buch { $number } · ~{ $pages }
omnibus-before-entry = { $entry } steht vor dem ersten abgehakten Eintrag: Dieser Teil ist in keinem neuen Buch.
omnibus-before-text = Der Text vor dem ersten abgehakten Eintrag ist in keinem neuen Buch.
omnibus-before-entries = Die Einträge vor dem ersten abgehakten Eintrag sind in keinem neuen Buch.
omnibus-remove-source = Quellbuch entfernen
omnibus-remove-source-on = Ein: { $title } wird entfernt, samt Markierungen, Fortschritt und Lesedurchgängen.
omnibus-remove-source-off = Aus: { $title } bleibt, samt Markierungen, Fortschritt und Lesedurchgängen.
omnibus-new-books = { $count ->
    [one] 1 neues Buch.
   *[other] { $shown } neue Bücher.
}
omnibus-note-source-goes = Das Quellbuch wird entfernt.
omnibus-note-source-stays = Das Quellbuch ändert sich nicht.
omnibus-split = In { $books } aufteilen
omnibus-check-an-entry = Hake einen Eintrag ab, um ein neues Buch zu beginnen.
omnibus-part-title-needed = Gib dem Buch, das mit „{ $entry }“ beginnt, einen Titel.
omnibus-splitting = Buch wird aufgeteilt
omnibus-made = { $books } aus „{ $title }“ erstellt.
omnibus-contents-not-loaded = Das Inhaltsverzeichnis des Buchs konnte nicht geladen werden. { $reason }
omnibus-not-merged = Die Bücher wurden nicht zusammengeführt. { $reason }
omnibus-not-split = Das Buch wurde nicht aufgeteilt. { $reason }
