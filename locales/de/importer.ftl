importer-format-skipped = { $title } ({ $id }): Das Format { $format } wird nicht unterstützt und wurde übersprungen
importer-file-outside = { $title } ({ $id }): Die Datei { $path } liegt außerhalb der calibre-Bibliothek und wurde übersprungen
importer-file-missing = { $title } ({ $id }): Die Datei { $path } fehlt
importer-format-same = { $title } ({ $id }): Die Datei { $file } wurde übersprungen: Das Buch behält eine Datei seines Formats, { $kept }
importer-file-repeated = { $title } ({ $id }): Die Datei { $path } ist dieselbe Datei wie ein anderes Format des Buchs und wurde übersprungen
importer-file-not-a-book = { $title } ({ $id }): Die Datei { $path } ist kein Buch im Format { $format } und wurde übersprungen
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg ist kein Bild
    [too-large] { $title } ({ $id }): cover.jpg ist größer als { $size } MB und wurde übersprungen
    [outside] { $title } ({ $id }): cover.jpg liegt außerhalb der calibre-Bibliothek und wurde übersprungen
    [not-a-file] { $title } ({ $id }): cover.jpg ist keine Datei und wurde übersprungen
   *[missing] { $title } ({ $id }): cover.jpg fehlt
}
importer-exclusive-shelves = { $title } ({ $id }): mehrere exklusive Regale { $shelves }; behalten: { $kept }
importer-review-skipped = { $title } ({ $id }): Die Goodreads-Rezension ist größer als { $size } MB und wurde übersprungen
importer-description-cut = { $title } ({ $id }): Die Beschreibung ist länger als { $size } MB und wurde gekürzt
importer-description-skipped = { $title } ({ $id }): Die Beschreibung kann nicht gelesen werden und wurde übersprungen
importer-column-value-skipped = { $title } ({ $id }): Der Wert der benutzerdefinierten Spalte { $column } ist zu groß und wurde übersprungen
importer-shelves-cut = { $title } ({ $id }): Das Buch ist in { $count } Goodreads-Regalen und behält die ersten { $kept }
importer-book-number-changed = { $title } ({ $id }): Die Nummer in calibre liegt außerhalb des gültigen Bereichs, daher erhält das Buch die Nummer { $number }
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): 1 weitere Warnung zum Buch wird nicht angezeigt
   *[other] { $title } ({ $id }): { $count } weitere Warnungen zum Buch werden nicht angezeigt
}
importer-table-skipped = Die Tabelle { $table } der calibre-Datenbank kann nicht gelesen werden; der Import läuft ohne sie weiter
importer-column-skipped = Die benutzerdefinierte Spalte { $column } der calibre-Datenbank kann nicht gelesen werden; der Import läuft ohne sie weiter
importer-column-computed = Die Spalte { $column } der Tabelle { $table } der calibre-Datenbank berechnet ihre Werte; der Import läuft ohne sie weiter
importer-library-unfinished = Die calibre-Bibliothek wurde nicht gelesen, weil calibre mitten in einer Änderung beendet wurde. Öffne die Bibliothek in calibre und versuche es dann erneut.
