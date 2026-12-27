library-title = Bibliotheek
library-add-books = Voeg boeken toe
library-add-books-more = Meer manieren om boeken toe te voegen
library-add-choose-files = Kies bestanden…
library-add-import-calibre = Importeer uit calibre…
library-add-import-goodreads = Importeer uit Goodreads…
library-browse-source = Blader door { $source }
library-menu-open = Open
library-loading = Laden…
library-enter-3d = Betreed de 3D-bibliotheek
library-try-again = Probeer opnieuw
library-empty = Geen boeken komen overeen.
library-empty-on-device = Geen boek van deze lijst staat op het apparaat.

library-filter = Filter
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 filter aan
   *[other] Filter, { $count } filters aan
}
library-filter-description = Planken en slimme planken, genres, tags, auteurs, series, talen en formaten
library-sort-button = Sortering: { $key }
library-sort-by = Sorteer op
library-sort-newest = Nieuwste eerst
library-sort-oldest = Oudste eerst
library-sort-most-read = Meeste voortgang eerst
library-sort-least-read = Minste voortgang eerst
library-sort-highest = Hoogste eerst
library-sort-lowest = Laagste eerst
library-sort-z-a = Z tot A
library-sort-a-z = A tot Z
library-sorted-default = Gesorteerd op datum toegevoegd, nieuwste eerst
library-group-series = Groepeer series
library-group-series-line = Eén tegel per serie
library-layout-grid = Raster
library-layout-list = Lijst
library-status-tabs = Leesstatus
library-tab-all = Alle
library-tab-reading = Aan het lezen
library-tab-next-up = Hierna
library-tab-to-read = Te lezen
library-tab-read = Gelezen
library-tab-did-not-finish = Afgehaakt
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } met de filters
library-offline-all = Alle
library-offline-only = Offline beschikbaar
library-column-title = Titel
library-column-author = Auteur
library-column-status = Status
library-column-progress = Voortgang
library-column-rating = Beoordeling
library-column-last-read = Laatst gelezen
library-column-added = Toegevoegd
library-column-sorted = gesorteerd, { $order }
library-layout-tabs = Weergave
library-sort-description = Kiest de volgorde van de boeken, en of de boeken van een serie als één groep verschijnen

library-book-no-status = geen leesstatus
library-book-language = in het { $language }
library-book-comic = Strip
library-book-series = nummer { $number } in de serie { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, status { $status }
library-book-selected = geselecteerd
library-book-place = positie { $index } van { $count }
library-book-series-group = { $books } van { $size ->
    [one] { $size } boek
   *[other] { $size } boeken
} hier
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, { $read } gelezen
library-book-kept = offline beschikbaar
library-book-only-on = alleen op { $device }
library-book-audiobook-making = luisterboek wordt gemaakt
library-book-audiobook-ready = luisterboek klaar
library-book-opens-page = de Return-toets opent het boekoverzicht
library-series-opens-page = de Return-toets opent de pagina van de serie
library-series-item = Serie { $series }
library-book-last-read = Laatst gelezen: { $date }
library-book-not-read = Nog niet gelezen
library-book-no-last-read = Laatst gelezen: geen datum
library-book-added = Toegevoegd: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Wis zoekopdracht
library-search-books = Boeken
library-search-authors = Auteurs
library-search-series = Series
library-search-hint = { $system ->
    [mac] ↑ ↓ om te bewegen · Return om te openen · Esc om te sluiten
   *[other] ↑ ↓ om te bewegen · Enter om te openen · Esc om te sluiten
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = { $count ->
    [0] Geen boeken komen overeen
    [one] 1 boek komt overeen
   *[other] { $shown } boeken komen overeen
} met ‘{ $query }’ in titels, auteurs en series
library-search-name-line = { $books } · toon alleen deze
library-search-spoken = { $words }, resultaat { $place } van { $count }
library-search-spoken-keys-book = { $result }. Met de pijltoetsen omlaag en omhoog ga je door de resultaten, en de Return-toets opent het boekoverzicht
library-search-spoken-keys-name = { $result }. Met de pijltoetsen omlaag en omhoog ga je door de resultaten, en de Return-toets toont alleen deze boeken
library-search-spoken-book = { $title }, boek
library-search-spoken-book-sub = { $title }, { $sub }, boek
library-search-spoken-name = { $name }, { $kind ->
    [author] auteur
   *[series] serie
}, { $books }

library-filter-title = Filter
library-filters-on = { $count } aan
library-clear-all = Wis alles
library-new-smart-shelf = Nieuwe slimme plank
library-filter-shelf = Plank
library-filter-genre = Genre
library-filter-tag = Tag
library-filter-author = Auteur
library-filter-series = Serie
library-filter-language = Taal
library-filter-format = Formaat
library-filter-no-tag = Er is geen tag met deze naam.
library-filter-no-author = Er is geen auteur met deze naam.
library-filter-find-author-cut = { $find }. { $shown } van { $total } auteurs zichtbaar. Typ om de andere te vinden.
library-filter-find-tag-cut = { $find }. { $shown } van { $total } tags zichtbaar. Typ om de andere te vinden.
library-filter-chip-place = { $index } van { $count }
library-filter-chip-first = 1 van { $count }, met de pijltoetsen links en rechts ga je naar de andere
library-filter-check-first = 1 van { $count }, met de pijltoetsen omhoog en omlaag ga je naar de andere
library-filter-checked-first = Aangevinkte { $kind ->
    [shelf] planken
    [tag] tags
   *[author] auteurs
} staan bovenaan
library-filter-smart-shelf = slimme plank
library-filter-one-chosen = 1 gekozen
library-filter-none-chosen = Niets gekozen
library-filter-any-series = Elke serie
library-show-all-shelves = Toon alle { $count } planken
library-edit-smart-shelf = Wijzig de slimme plank ‘{ $name }’
library-filter-more-tags = { $count ->
    [one] { $shown } van 1 tag · typ om meer te vinden
   *[other] { $shown } van { $total } tags · typ om meer te vinden
}
library-filter-more-authors = { $count ->
    [one] { $shown } van 1 auteur · typ om meer te vinden
   *[other] { $shown } van { $total } auteurs · typ om meer te vinden
}
library-all-genres = Alle { $count }
library-only-on-device = Alleen boeken op { $name }
library-on-device = Op { $name }
library-on-the-device = Op het apparaat
library-send-to = Stuur naar { $maker }
library-send-to-device = Stuur naar apparaat
library-send-short = Stuur
library-chip-shelf = Plank: { $value }
library-chip-author = Auteur: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Taal: { $value }
library-chip-format = Formaat: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
library-showing = { $shown } van { $books } getoond:
library-showing-spoken = { $line } { $filters }
library-showing-tab = tabblad ‘{ $tab }’
library-filter-chip-description = Haalt dit filter weg

library-series-of = { $books } van { $size }
library-with-read = { $count } · { $read } gelezen
library-series-page-of = { $books } van { $size } boeken hier
library-series-page-here = { $books } hier
library-series-start = Begin aan { $title }
library-series-continue = Lees verder in { $title }
library-series-read-again = Lees { $title } opnieuw
library-series-gap-book = Deel { $number }
library-series-gap-books = Delen { $from } tot en met { $to }

library-welcome = Welkom bij { -brand-name }
library-welcome-lead = Je boeken, je markeringen en je e-⁠reader op één plek. Begin met de boeken die je al hebt.
library-welcome-add = Voeg boeken toe
library-welcome-add-line = EPUB-, MOBI-, AZW3-, PDF- en OEB-bestanden en CBZ-, CB7- en CBT-strips. Oudere formaten krijgen een kopie in EPUB 3 om te lezen.
library-welcome-choose = Kies bestanden…
library-welcome-import = Importeer uit calibre
library-welcome-import-line = Behoudt omslagen, series, tags, beoordelingen, recensies, Goodreads-planken en je Kobo-gegevens. Eenmalig, en calibre blijft zoals het is.
library-welcome-remote = Gebruik de bibliotheken op een andere computer
library-welcome-remote-line = { $system ->
    [mac] Je boeken staan op een andere computer; lees ze ook op deze Mac.
   *[other] Je boeken staan op een andere computer; lees ze ook op deze computer.
}
library-welcome-drop = Of zet boekbestanden ergens in dit venster neer.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Geen boeken gevonden
library-scan = { $books } gevonden, { $size }
library-estimate-short = Minder dan een minuut voor deze bibliotheek.
library-estimate-minutes = { $minutes ->
    [one] Ongeveer 1 minuut voor deze bibliotheek.
   *[other] Ongeveer { $minutes } minuten voor deze bibliotheek.
}
library-estimate-hours = { $hours ->
    [one] Ongeveer 1 uur voor deze bibliotheek.
   *[other] Ongeveer { $hours } uur voor deze bibliotheek.
}
library-estimate-hours-minutes = Ongeveer { $hours ->
    [one] 1 uur
   *[other] { $hours } uur
} { $minutes ->
    [one] 1 minuut
   *[other] { $minutes } minuten
} voor deze bibliotheek.
library-import = Importeer
library-import-books = Importeer { $books }
library-done-of-total = { $done } van { $total }
library-import-headline = Importeren: { $done } van { $total } { $count ->
    [one] boek
   *[other] boeken
}
library-import-now = nu: { $title }
library-import-now-copying = nu: { $title }, kopiëren
library-import-now-converting = nu: { $title }, { $format } naar EPUB 3 converteren
library-import-note = Boeken verschijnen hieronder zodra ze binnenkomen. Je kunt lezen en synchroniseren terwijl de import loopt.
library-stop-import = Stop import
library-left-short = Nog minder dan een minuut
library-left-about = Nog ongeveer { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } u
library-time-hours-minutes = { $hours } u { $minutes } min
library-stack-left = { $progress } · nog { $time }
library-stack-left-short = { $progress } · nog minder dan een minuut
library-importing = Importeren · { $progress }
library-job-failed = { $kind ->
    [import] De import uit calibre is gestopt.
    [compact] Het vrijmaken van ruimte is gestopt.
    [covers] De zoekopdracht naar omslagen is gestopt.
   *[details] De zoekopdracht naar gegevens is gestopt.
} { $reason }
library-import-stopped = Import gestopt. { $done } van { $books } staan in { $library }.
library-imported = { $books } geïmporteerd in { $library }.
library-import-problems = { $count ->
    [one] 1 boek had problemen.
   *[other] { $count } boeken hadden problemen.
}
library-import-more-warnings = { $count ->
    [one] Nog 1 probleem.
   *[other] Nog { $count } problemen.
}
library-compact-stopped = Vrijmaken van ruimte gestopt. Er is niets gewijzigd.
library-compacted = Ruimte van { $library } vrijgemaakt.
library-covers-stopped = De zoekopdracht naar omslagen is gestopt.
library-covers-ended = De zoekopdracht naar omslagen is voltooid.
library-details-stopped = De zoekopdracht naar gegevens is gestopt.
library-details-ended = De zoekopdracht naar gegevens is voltooid.

library-unreachable = Kan { $name } niet bereiken.
library-unreachable-text = De boeken die offline beschikbaar zijn, openen nog steeds. Je voortgang en markeringen gaan naar { $name } zodra het apparaat weer bereikbaar is. { -brand-name } probeert het elke 30 seconden opnieuw.
library-connection-unread = { -brand-name } kan je bibliotheken niet openen
library-connection-unread-text = { $system ->
    [mac] { -brand-name } verandert tot dan niets. Je kunt ook de bibliotheken op deze Mac gebruiken.
   *[other] { -brand-name } verandert tot dan niets. Je kunt ook de bibliotheken op deze computer gebruiken.
}
library-connection-unread-here = { $system ->
    [mac] Gebruik de bibliotheken op deze Mac
   *[other] Gebruik de bibliotheken op deze computer
}
library-sync-needs = Synchronisatie heeft { $name } nodig
library-sending-to = Sturen naar { $name }
library-sending = { $sent } van { $count ->
    [one] 1 offline wijziging
   *[other] { $shown } offline wijzigingen
}
library-access-request = Vraagt om toegang ‘{ $level }’. Heeft nu toegang ‘{ $current }’.
library-pair-request = Vraagt of het je bibliotheken mag openen. Krijgt toegang ‘{ $level }’; je kunt dit wijzigen in Instellingen.
library-libraries-on = Bibliotheken op { $name }
library-connection-to = Verbinding met { $name }…
library-libraries = { $count ->
    [0] Nog geen bibliotheken
    [one] 1 bibliotheek
   *[other] { $shown } bibliotheken
}
library-offline-count = { $count } offline
