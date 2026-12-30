book-sources-back = Terug naar de bibliotheek
book-sources-about = Klassieke boeken in edities van Readwyn. { $free }
book-sources-free = De boeken zijn gratis.
book-sources-count = { $count ->
    [one] 1 boek · { $size }
   *[other] { $shown } boeken · { $size }
}
book-sources-count-owned = { $line } · { $owned } in { $library }
book-sources-count-genre = { $count ->
    [one] { $shown } van 1 boek · { $size }
   *[other] { $shown } van { $all } boeken · { $size }
}
book-sources-genre = Genre: { $genre }
book-sources-genre-all = Alle
book-sources-genre-menu-spoken = Genre
book-sources-download-all = Download alles…
book-sources-download-genre = { $count ->
    [one] Download 1 boek…
   *[other] Download { $shown } boeken…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } van 1 boek
   *[other] { $shown } van { $all } boeken
}
book-sources-books-spoken = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
book-sources-loading = Laden…
book-sources-cancelled = Download geannuleerd

book-sources-download = Download
book-sources-read = Lees
book-sources-try-again = Probeer opnieuw
book-sources-skip = Niet downloaden
book-sources-stop = Stop
book-sources-continue = Ga verder
book-sources-open = Open
book-sources-select = Selecteer
book-sources-deselect = Deselecteer
book-sources-not-downloaded = Niet gedownload
book-sources-in-library = In { $library }
book-sources-download-spoken = Download { $title }
book-sources-download-size-spoken = Download { $title }, { $size }
book-sources-read-spoken = Lees { $title }
book-sources-try-again-spoken = Probeer { $title } opnieuw te downloaden
book-sources-skip-spoken = { $title } niet downloaden
book-sources-stop-spoken = Stop de download
book-sources-continue-spoken = Ga verder met de download
book-sources-menu-spoken = Meer acties voor { $title }
book-sources-owned-state = in { $library }
book-sources-waits-state = wacht
book-sources-downloading-state = wordt gedownload
book-sources-failed-state = niet gedownload

book-sources-selected = { $count ->
    [one] 1 boek geselecteerd
   *[other] { $shown } boeken geselecteerd
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, in { $library }
   *[other] { $selected }, allemaal in { $library }
}
book-sources-selected-nothing = { $selected }, niets meer te downloaden
book-sources-download-size = Download · { $size }
book-sources-download-some = { $count ->
    [one] Download 1 boek · { $size }
   *[other] Download { $shown } boeken · { $size }
}

book-sources-ask-title = { $count ->
    [one] 1 boek downloaden?
   *[other] { $shown } boeken downloaden?
}
book-sources-ask-size = { $count ->
    [one] De download is { $size }. Het boek komt in { $library } te staan zodra het binnen is.
   *[other] De download is { $size }. Elk boek komt in { $library } te staan zodra het binnen is.
}
book-sources-ask-owned = { $count ->
    [one] Het boek dat je al hebt, blijft zoals het is.
   *[other] De { $shown } boeken die je al hebt, blijven zoals ze zijn.
}
book-sources-ask-download = { $count ->
    [one] Download 1 boek
   *[other] Download { $shown } boeken
}
book-sources-ask-cancel = Annuleer

book-sources-empty = Nog geen boeken
book-sources-empty-line = De eerste boeken komen binnenkort.
book-sources-offline = Geen verbinding
book-sources-offline-line = Dit is de lijst van { $date }. Maak verbinding met het internet om een boek te downloaden.
book-sources-offline-line-no-date = Dit is de laatst geladen lijst. Maak verbinding met het internet om een boek te downloaden.
book-sources-old-list = Kan de nieuwe lijst niet laden
book-sources-old-list-line = Dit is de lijst van { $date }. Probeer het later opnieuw.
book-sources-old-list-line-no-date = Dit is de laatst geladen lijst. Probeer het later opnieuw.
book-sources-no-list = Kan de boeken niet laden
book-sources-no-list-offline = Controleer de internetverbinding.
book-sources-no-list-line = De server heeft de lijst niet geleverd. Probeer het later opnieuw.
book-sources-list-try-again = Probeer opnieuw

book-sources-translators = Vertaald door { $names }
book-sources-words = { $count ->
    [one] 1 woord
   *[other] { $shown } woorden
}
book-sources-year-bc = { $year } v.Chr.
book-sources-genres = Genres
book-sources-more = Meer
book-sources-less = Minder

book-sources-running = { $count ->
    [one] Boek { $place } van 1 wordt gedownload
   *[other] Boek { $place } van { $shown } wordt gedownload
}
book-sources-running-to = { $count ->
    [one] Boek { $place } van 1 wordt gedownload naar { $library }
   *[other] Boek { $place } van { $shown } wordt gedownload naar { $library }
}
book-sources-running-one = { $title } wordt gedownload
book-sources-running-now = · nu: { $title }
book-sources-bytes = { $done } van { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = nog ongeveer { $minutes } min
book-sources-left-hours = nog ongeveer { $hours } u
book-sources-left-alone-minutes = Nog ongeveer { $minutes } min
book-sources-left-alone-hours = Nog ongeveer { $hours } u
book-sources-bytes-failed = { $count ->
    [one] { $shown } niet gedownload · { $line }
   *[other] { $shown } niet gedownload · { $line }
}

book-sources-stopped = De download is gestopt
book-sources-stopped-disk-full = De download is gestopt: de schijf is vol.
book-sources-stopped-disk-error = De download is gestopt: Readwyn kan niet naar de schijf schrijven.
book-sources-stopped-library = De download is gestopt: kan { $computer } niet bereiken.
book-sources-stopped-library-here = De download is gestopt: kan { $library } niet openen.
book-sources-stopped-network = De download is gestopt: de verbinding is verbroken.
book-sources-stopped-library-full = De download is gestopt: { $computer } heeft bijna geen opslagruimte meer.
book-sources-stopped-access = De download is gestopt: voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $computer }.
book-sources-stopped-gone = De download is gestopt: { $library } bestaat niet meer.
book-sources-reason-disk-full = De schijf is vol.
book-sources-reason-disk-error = Readwyn kan niet naar de schijf schrijven.
book-sources-reason-library = Kan { $computer } niet bereiken.
book-sources-reason-library-here = Kan { $library } niet openen.
book-sources-reason-network = De verbinding is verbroken.
book-sources-reason-library-full = { $computer } heeft bijna geen opslagruimte meer.
book-sources-reason-access = Voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $computer }.
book-sources-reason-gone = { $library } bestaat niet meer.
book-sources-step-space = Maak ruimte vrij op de schijf.
book-sources-step-space-there = Maak daar ruimte vrij.
book-sources-arrived = { $count ->
    [one] In { $library }: { $added } van 1 boek.
   *[other] In { $library }: { $added } van { $shown } boeken.
}
book-sources-arrived-somewhere = { $count ->
    [one] { $added } van 1 boek gedownload.
   *[other] { $added } van { $shown } boeken gedownload.
}
book-sources-arrived-one = { $title } staat nog niet in { $library }.
book-sources-wait = { $count ->
    [one] 1 boek wacht.
   *[other] { $shown } boeken wachten.
}
book-sources-wait-for = { $count ->
    [one] Er wacht 1 boek voor { $library }.
   *[other] Er wachten { $shown } boeken voor { $library }.
}
book-sources-lost = { $count ->
    [one] 1 boek is niet gedownload.
   *[other] { $shown } boeken zijn niet gedownload.
}
book-sources-cancel = Annuleer download

book-sources-failed = { $count ->
    [one] { $failed } van 1 boek niet gedownload
   *[other] { $failed } van { $shown } boeken niet gedownload
}
book-sources-failed-all = { $count ->
    [one] Het boek is niet gedownload
   *[other] Geen van de { $shown } boeken is gedownload
}
book-sources-failed-one = { $title } is niet gedownload
book-sources-fault-damaged = { $title }: het bestand is beschadigd aangekomen.
book-sources-fault-missing = { $title }: de server heeft het bestand niet.
book-sources-fault-refused = { $title }: { $library } heeft het bestand niet geaccepteerd.
book-sources-fault-gone = { $title }: { $library } bestaat niet meer.
book-sources-fault-access = { $title }: voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $computer }.
book-sources-fault-alone-damaged = Het bestand is beschadigd aangekomen.
book-sources-fault-alone-missing = De server heeft het bestand niet.
book-sources-fault-alone-refused = { $library } heeft het bestand niet geaccepteerd.
book-sources-fault-alone-gone = { $library } bestaat niet meer.
book-sources-fault-alone-access = Voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $computer }.
book-sources-others = { $count ->
    [one] Het andere boek staat in { $library }.
   *[other] De andere { $shown } boeken staan in { $library }.
}
book-sources-others-somewhere = { $count ->
    [one] Het andere boek is gedownload.
   *[other] De andere { $shown } boeken zijn gedownload.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Probeer 1 boek opnieuw te downloaden
   *[other] Probeer { $shown } boeken opnieuw te downloaden
}

book-sources-card = Boeken worden gedownload
book-sources-card-one = Een boek wordt gedownload
book-sources-card-place = { $place } van { $count }
book-sources-card-place-to = { $place } van { $count } naar { $library }
book-sources-card-opens = Opent { $source }.
book-sources-show = Toon
book-sources-show-spoken = Toon de download in { $source }
book-sources-rail-spoken = De download is gestopt

book-sources-added = { $count ->
    [one] 1 boek toegevoegd aan { $library }.
   *[other] { $shown } boeken toegevoegd aan { $library }.
}
book-sources-added-failed = { $count ->
    [one] 1 boek is niet gedownload.
   *[other] { $shown } boeken zijn niet gedownload.
}
book-sources-added-none = { $count ->
    [one] Het boek is niet gedownload.
   *[other] Geen van de { $shown } boeken is gedownload.
}
book-sources-added-one-failed = { $title } is niet gedownload.

book-sources-waits-for = { $count ->
    [one] Wacht op 1 ander boek
   *[other] Wacht op { $shown } andere boeken
}
book-sources-not-loaded = De pagina kon niet worden geladen. { $reason }
book-sources-queue-not-changed = De downloads zijn niet gewijzigd. { $reason }
book-sources-queue-not-loaded = { -brand-name } kon de downloads niet controleren. { $reason }
