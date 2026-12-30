notebook-format-markdown = Markdown
notebook-format-plain-text = Platte tekst
notebook-export-file = { $title } - Markeringen.{ $extension }
notebook-untitled = Zonder titel
notebook-word-in-book = , in { $title }

notebook-title = Notitieboek
notebook-tab-highlights = Markeringen
notebook-tab-words = Mijn woorden
notebook-search-highlights = Zoek in markeringen en notities
notebook-search-words = Zoek in mijn woorden
notebook-export = Exporteer
notebook-exported = Geëxporteerd.
notebook-exported-file = ‘{ $file }’ geëxporteerd.
notebook-show-in-folder = { $system ->
    [mac] Toon in Finder
    [windows] Toon in Verkenner
   *[other] Toon in map
}
notebook-exported-spoken = ‘{ $file }’ bewaard in { $folder }.
notebook-export-chooser-opens = Het venster om bestanden te kiezen wordt geopend in { $folder }…
notebook-could-not-save = Het bestand is niet bewaard. Kies een andere map en probeer het opnieuw.
notebook-copy-all-highlights = Kopieer alles
notebook-open-book = Open boek
notebook-opening-book = Het boek wordt geopend
notebook-not-offline = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.

notebook-book-line = { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
} · { $notes ->
    [one] 1 notitie
   *[other] { $notes } notities
}
notebook-chip-all = Alle { $count }
notebook-source-this-mac = { $system ->
    [mac] deze Mac
   *[other] deze computer
}
notebook-from-a-kobo = een { $maker }
notebook-unplaced = { $system ->
    [mac] Deze markeringen komen van { $from }. De kopie op deze Mac is een andere editie en heeft hun tekst niet, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek en op het apparaat.
   *[other] Deze markeringen komen van { $from }. De kopie op deze computer is een andere editie en heeft hun tekst niet, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek en op het apparaat.
}
notebook-unplaced-tolino = Deze markeringen komen van een Tolino. Het bestand notes.txt geeft geen plek in het boek, en hun gemarkeerde tekst staat niet precies één keer in het boek, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek.
notebook-matches = { $count ->
    [one] 1 resultaat
   *[other] { $count } resultaten
}
notebook-no-hits = Geen markering of notitie bevat ‘{ $query }’.
notebook-no-highlights-yet = Nog geen markeringen. Markeer in de leesweergave of synchroniseer een apparaat.
notebook-loading = Laden…
notebook-highlights-not-loaded = De markeringen konden niet worden geladen
notebook-try-again = Probeer opnieuw
notebook-highlight-spoken = Markering ({ $colour })
notebook-highlight-spoken-page = Markering ({ $colour }), { $page }
notebook-highlight-spoken-note = { $highlight }. Notitie: { $note }
notebook-page-spoken = pagina { $page }
notebook-page-estimated-spoken = ongeveer pagina { $page }
notebook-percent-spoken = bij ongeveer { $percent }%
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering, en met de Return-toets naar de acties ervan.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: ‘{ $highlight }’
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Exporteer 1 markering
   *[other] Exporteer { $count } markeringen
}
notebook-highlight-colour = Kleur: { $colour }
notebook-colour-menu = Kleur
notebook-book-first-row = { $highlight } Met Shift+Tab ga je naar ‘Open in Notitieboek’, ‘Exporteer’ en ‘Kopieer alles’.

notebook-words = { $count ->
    [one] 1 woord
   *[other] { $count } woorden
}
notebook-all-words = { $count ->
    [one] 1 woord
   *[other] { $count } woorden
} · alle bibliotheken
notebook-all-books = Alle boeken
notebook-words-loading = Laden…
notebook-words-not-loaded = De woorden konden niet worden geladen
notebook-no-words-yet = Nog geen woorden
notebook-no-words-help = Houd in de leesweergave een woord ingedrukt om het op te zoeken en bewaar het daarna in Mijn woorden.
notebook-no-words-help-sync = Houd in de leesweergave een woord ingedrukt om het op te zoeken en bewaar het daarna in Mijn woorden. Woorden die op een Kobo of een Kindle zijn bewaard, komen binnen met een synchronisatie: controleer ‘Apparaat → { -brand-name }’ op de pagina Synchronisatie.
notebook-go-to-sync = Ga naar Synchronisatie
notebook-no-words-hold = Geen woord bevat ‘{ $query }’.
notebook-words-order = Nieuwste eerst · klik op een woord om het volledige item te zien
notebook-copy-all-words = Kopieer alles
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Geen item in de woordenboeken op deze Mac.
   *[other] Geen item in de woordenboeken op deze computer.
}
notebook-no-dictionary = Er is geen woordenboek klaar voor gebruik. Download er een in Instellingen › Lezen › Opzoeken.
notebook-remove-words = { $count ->
    [0] Haal weg
    [one] Haal weg
   *[other] Haal { $count } woorden weg
}
notebook-remove-words-name = { $count ->
    [0] Haal weg: { $word }
    [one] Haal weg: { $word }
   *[other] Haal { $count } woorden weg: { $word }
}
notebook-word-remove-keys = Met de Tab-toets ga je naar ‘{ $remove }’.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] { $word } weggehaald uit Mijn woorden.
   *[other] { $count } woorden van { $word } weggehaald uit Mijn woorden.
}
notebook-not-exported = De markeringen zijn niet geëxporteerd. { $reason }
notebook-word-not-spoken = Het woord is niet uitgesproken. { $reason }
notebook-words-not-loaded-reason = De woorden konden niet worden geladen. { $reason }
