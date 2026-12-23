importer-format-skipped = { $title } ({ $id }): formaat { $format } wordt niet ondersteund en is overgeslagen
importer-file-outside = { $title } ({ $id }): bestand { $path } staat buiten de calibre-bibliotheek en is overgeslagen
importer-file-missing = { $title } ({ $id }): bestand { $path } ontbreekt
importer-format-same = { $title } ({ $id }): bestand { $file } is overgeslagen, want het boek behoudt één bestand van dit formaat ({ $kept })
importer-file-repeated = { $title } ({ $id }): bestand { $path } is hetzelfde bestand als een ander formaat van het boek en is overgeslagen
importer-file-not-a-book = { $title } ({ $id }): bestand { $path } is geen boek in het formaat { $format } en is overgeslagen
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg is geen afbeelding
    [too-large] { $title } ({ $id }): cover.jpg is groter dan { $size } MB en is overgeslagen
    [outside] { $title } ({ $id }): cover.jpg staat buiten de calibre-bibliotheek en is overgeslagen
    [not-a-file] { $title } ({ $id }): cover.jpg is geen bestand en is overgeslagen
   *[missing] { $title } ({ $id }): cover.jpg ontbreekt
}
importer-exclusive-shelves = { $title } ({ $id }): meerdere exclusieve planken { $shelves }; behouden: { $kept }
importer-review-skipped = { $title } ({ $id }): de Goodreads-recensie is groter dan { $size } MB en is overgeslagen
importer-description-cut = { $title } ({ $id }): de beschrijving is langer dan { $size } MB en is ingekort
importer-description-skipped = { $title } ({ $id }): de beschrijving kan niet worden gelezen en is overgeslagen
importer-column-value-skipped = { $title } ({ $id }): de waarde van de aangepaste kolom { $column } is te groot en is overgeslagen
importer-shelves-cut = { $title } ({ $id }): het boek staat op { $count } Goodreads-planken en behoudt de eerste { $kept }
importer-book-number-changed = { $title } ({ $id }): het nummer in calibre valt buiten het bereik, dus het boek krijgt het nummer { $number }
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): nog 1 waarschuwing over het boek wordt niet getoond
   *[other] { $title } ({ $id }): nog { $count } waarschuwingen over het boek worden niet getoond
}
importer-table-skipped = De tabel { $table } van de calibre-database kan niet worden gelezen; de import gaat zonder deze tabel verder
importer-column-skipped = De aangepaste kolom { $column } van de calibre-database kan niet worden gelezen; de import gaat zonder deze kolom verder
importer-column-computed = De kolom { $column } van de tabel { $table } van de calibre-database berekent zijn waarden zelf; de import gaat zonder deze kolom verder
importer-library-unfinished = De calibre-bibliotheek is niet gelezen, omdat calibre midden in een wijziging is gestopt. Open de bibliotheek in calibre en probeer het opnieuw.
