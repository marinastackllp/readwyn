window-place-library = Bibliotheek
window-place-notebook = Notitieboek
window-place-stats = Statistieken
window-place-health = Opschonen
window-place-sync = Synchronisatie
window-place-settings = Instellingen
window-place-library-spoken = { $count ->
    [one] Bibliotheek, 1 boek
   *[other] Bibliotheek, { $shown } boeken
}
window-place-notebook-spoken = { $count ->
    [one] Notitieboek, 1 markering
   *[other] Notitieboek, { $shown } markeringen
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 woord
   *[other] { $shown } woorden
}
window-place-notebook-description = Mijn woorden en je notities bij de boeken
window-place-year-review-description = Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
window-place-year-review-description-books = { $count ->
    [one] 1 boek uitgelezen. Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
   *[other] { $count } boeken uitgelezen. Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
}
window-year-review-line = { $count ->
    [one] 1 boek · Bekijk je jaar
   *[other] { $count } boeken · Bekijk je jaar
}
window-year-review-line-see = Bekijk je jaar
window-sync-description = { $device }: ‘Werp apparaat uit’, de opties van dit apparaat en de controle van de wijzigingen.
window-place-health-spoken = { $count ->
    [one] Opschonen, 1 bevinding
   *[other] Opschonen, { $shown } bevindingen
}
window-show-sidebar = Toon navigatiekolom
window-sidebar = Navigatiekolom
window-title = { -brand-name }
window-search-placeholder = Zoek in titels, auteurs, series
window-search-spoken = Zoek in titels, auteurs, series
window-shelf-name-placeholder = Nieuwe plank
window-find-author-placeholder = Zoek auteur
window-find-tag-placeholder = Zoek tag
window-review-placeholder = Wat vond je van het boek?
window-search-description = F1 zegt de toetsen van het venster.

window-no-library = Geen bibliotheek
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, een bibliotheek van { $device }, toegang: { $level }
window-switcher-switch-or-create = Wissel naar een andere of maak een nieuwe aan
window-switcher-description-remote = Kies een bibliotheek. Je toegang: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotheken op deze Mac
   *[other] Bibliotheken op deze computer
}
window-create-library = Maak bibliotheek aan…
window-import-calibre = Importeer uit calibre…
window-use-libraries-here = { $system ->
    [mac] Gebruik de bibliotheken op deze Mac
   *[other] Gebruik de bibliotheken op deze computer
}
window-use-libraries-other = Gebruik de bibliotheken op een andere computer…
window-manage-libraries = Beheer bibliotheken…
window-no-device = Geen apparaat
window-pair-deny = Weiger
window-pair-allow = Sta toe
window-device-access = Geef toegang…
window-device-open-sync = Open Synchronisatie
window-device-review = Controleer wijzigingen
window-device-more = Meer voor dit apparaat
window-device-more-spoken = Meer voor { $device }
window-device-menu-sync = Synchronisatie
window-eject-device = Werp { $name } uit
window-importing-calibre = Importeren uit calibre
window-quit-importing-title = De import uit calibre stoppen en afsluiten?
window-quit-importing-device-title = De import van { $device } stoppen en afsluiten?
window-quit-importing-text = { $count ->
    [one] De import stopt na het huidige boek. Het boek dat al binnen is, blijft in ‘{ $library }’.
   *[other] De import stopt na het huidige boek. De { $count } boeken die al binnen zijn, blijven in ‘{ $library }’.
}
window-quit-imports-title = De imports stoppen en afsluiten?
window-quit-imports-text = Elke import stopt na het huidige boek. De boeken die al binnen zijn, blijven in hun bibliotheken.
window-quit-importing-keep = Ga door met importeren
window-quit-importing-quit = Stop en sluit af
window-quit-stopping-import = De import wordt gestopt…
window-quit-merge-title = Het samenvoegen stoppen en afsluiten?
window-quit-split-title = Het splitsen stoppen en afsluiten?
window-quit-add-title = Het toevoegen van boeken stoppen en afsluiten?
window-quit-fetch-title = Het ophalen van boekgegevens stoppen en afsluiten?
window-quit-covers-title = Het zoeken naar omslagen stoppen en afsluiten?
window-quit-count-title = Het tellen van woorden stoppen en afsluiten?
window-quit-convert-title = Het converteren van boeken stoppen en afsluiten?
window-quit-check-title = Het controleren van de boekbestanden stoppen en afsluiten?
window-quit-sync-title = De synchronisatie stoppen en afsluiten?
window-quit-send-title = Het sturen naar het apparaat stoppen en afsluiten?
window-quit-remove-title = Het weghalen van het boek van het apparaat stoppen en afsluiten?
window-quit-eject-title = Het uitwerpen van het apparaat stoppen en afsluiten?
window-quit-restore-title = Het terugzetten van de reservekopie stoppen en afsluiten?
window-quit-goodreads-title = De import uit Goodreads stoppen en afsluiten?
window-quit-offline-title = Het downloaden van het boek stoppen en afsluiten?
window-quit-tasks-title = Deze taken stoppen en afsluiten?
window-quit-whole-text = Als dit niet is voltooid, blijven je boeken zoals ze zijn.
window-quit-parts-text = Wat al klaar is, blijft behouden.
window-quit-search-text = Wat een zoekopdracht tot nu toe heeft gevonden, komt niet in je boeken. Je kunt later opnieuw zoeken.
window-quit-device-text = { -brand-name } maakt eerst af wat het naar het apparaat schrijft, maximaal één minuut lang. Houd het apparaat aangesloten tot { -brand-name } is afgesloten.
window-quit-tasks-device-text = Wat al klaar is, blijft behouden. Als er een apparaat is aangesloten, houd het dan aangesloten tot { -brand-name } is afgesloten.
window-quit-tasks-keep = Ga door met werken
window-quit-tasks-quit = Stop en sluit af
window-quit-stopping-tasks = De taken worden gestopt…
window-quit-lost-notes-title = { $count ->
    [one] Je notitie is niet bewaard.
   *[other] Je notities zijn niet bewaard.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } kan deze niet in de bibliotheek en ook niet op deze computer bewaren. Als je nu afsluit, gaat de notitie verloren.
   *[other] { -brand-name } kan ze niet in de bibliotheek en ook niet op deze computer bewaren. Als je nu afsluit, gaan de notities verloren.
}
window-quit-lost-reviews-title = { $count ->
    [one] Je recensie is niet bewaard.
   *[other] Je recensies zijn niet bewaard.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } kan deze niet in de bibliotheek en ook niet op deze computer bewaren. Als je nu afsluit, gaat de recensie verloren.
   *[other] { -brand-name } kan ze niet in de bibliotheek en ook niet op deze computer bewaren. Als je nu afsluit, gaan de recensies verloren.
}
window-quit-lost-both-title = Je notities en recensies zijn niet bewaard.
window-quit-lost-both-text = { -brand-name } kan ze niet in de bibliotheek en ook niet op deze computer bewaren. Als je nu afsluit, gaan de notities en recensies verloren.
window-quit-lost-quit = Sluit toch af
window-quit-lost-cancel = Annuleer
window-quit-saving-title = Je wijzigingen worden nog bewaard
window-quit-saving-text = Als je nu afsluit, gaan wijzigingen die niet zijn bewaard verloren.
window-quit-saving-keep = Blijf wachten
window-quit-saving-quit = Sluit toch af
window-waiting-to-send = Wachten om te sturen

window-guest-private = Privé lezen
window-guest-badge = GAST
window-guest-connected-line = Verbonden met { $name }
window-guest-unreachable-line = Geen verbinding met { $name }
window-guest-open = Elk boek openen en lezen
window-guest-nothing-saved = Er wordt niets bewaard: geen voortgang, markeringen of beoordelingen

window-toast-error = Fout
window-toast-dismiss = Sluit
window-toast-undo = Herstel
window-toast-held-spoken = { $text } ‘Herstel’ staat in de melding.
window-toast-more-failures = { $more ->
    [one] { $shown } En nog 1 probleem.
   *[other] { $shown } En nog { $more } problemen.
}
window-chooser-opens = Het venster om bestanden te kiezen wordt geopend…
window-chooser-failed = { $system ->
    [mac] Het venster om bestanden te kiezen is niet geopend. Start { -brand-name } opnieuw en probeer het nog eens.
    [windows] { -brand-name } heeft geen bestand of map gekregen van het venster om bestanden te kiezen. Kies er een op een schijf van deze computer en probeer het opnieuw.
   *[other] Het venster om bestanden te kiezen is niet geopend. Installeer xdg-desktop-portal-gtk en probeer het opnieuw.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, bibliotheken op { $name }
window-switcher-description-remote-read = Kies een bibliotheek. Met het niveau Lezen kun je de leesstatus van een boek instellen, je leespositie behouden, markeren, boeken offline beschikbaar houden en een e-⁠reader synchroniseren.
window-connection-description = Opent ‘Andere apparaten’ in Instellingen: de verbinding, je toegang en ‘Verbreek verbinding’.
window-device-status-spoken = { $device }, { $line }. ‘{ $action }’ staat in de navigatiekolom: druk vanuit het zoekveld drie keer op { $back }.
window-pair-request-spoken = { $name } vraagt om verbinding, met het koppelnummer { $number }. ‘Sta toe’ en ‘Weiger’ staan in de navigatiekolom: met { $back } vanuit het zoekveld ga je ernaartoe. In ‘Andere apparaten’ in Instellingen kies je ook de toegang.
window-remote-status-spoken = De bibliotheken op { $name } worden getoond.
window-library-opened-spoken = Het venster toont nu { $place }.
window-keys-spoken = Met de Tab-toets ga je van de navigatiekolom naar het zoekveld en de boeken, en met { $back } ga je terug. De navigatiekolom bevat de Bibliotheek, het Notitieboek met je markeringen en Mijn woorden, Statistieken en Synchronisatie, met de controle van een e-⁠reader en ‘Werp apparaat uit’. Met de pijltoetsen ga je van boek naar boek, en met de Return-toets open je het boekoverzicht. Met { $menu } open je het menu van een boek. Met { $search } ga je naar het zoekveld. Met { $add } voeg je boeken toe. Met { $settings } open je Instellingen, met de stemmen, de e-⁠readers en de andere apparaten. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
window-keys-notebook-spoken = Met de pijltoetsen links en rechts op de tabbladen toon je Markeringen of Mijn woorden. Met de Tab-toets ga je naar het zoekveld, de boeken en de lijst. In de lijst ga je met de pijltoetsen omhoog en omlaag van item naar item. Op een markering ga je met de Return-toets naar de acties ervan. Op een woord toon je met de Return-toets het volledige item, en met de Tab-toets ga je naar ‘Haal weg’. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
window-keys-book-spoken = Met de Tab-toets ga je door de acties van het boek en naar de tabbladen, en met { $back } ga je terug. Met de pijltoetsen links en rechts op de tabbladen toon je Overzicht, Markeringen, Recensie en Gegevens. Overzicht bevat de planken van het boek. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
window-keys-filter-spoken = Met de Tab-toets ga je naar het volgende selectievakje of de volgende sectie, en met { $back } ga je terug. Met de spatiebalk vink je een selectievakje aan of kies je een chip. In een sectie met chips ga je met de pijltoetsen links en rechts van chip naar chip. Met de Esc-toets sluit je het filter. F1 zegt deze toetsen opnieuw.
window-keys-place-spoken = Met de Tab-toets ga je door deze pagina en daarna door de navigatiekolom, en met { $back } ga je terug. Met de Esc-toets ga je terug naar de bibliotheek. Met { $search } ga je naar het zoekveld. Met { $settings } open je Instellingen. F1 zegt deze toetsen opnieuw.
window-start-failed-title = { -brand-name } kon niet starten
window-start-failed-text = { $reason } Stop { -brand-name } en open het opnieuw.
window-start-failed-quit = Stop
window-start-failed-no-window = Het systeem heeft geen venster voor { -brand-name } geopend.
