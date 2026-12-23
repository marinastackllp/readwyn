## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Bibliotheek
window-place-notebook = Notitieboek
window-place-stats = Statistieken
window-place-health = Opschonen
window-place-sync = Synchronisatie
window-place-settings = Instellingen
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Bibliotheek, 1 boek
   *[other] Bibliotheek, { $shown } boeken
}
window-place-notebook-spoken = { $count ->
    [one] Notitieboek, 1 markering
   *[other] Notitieboek, { $shown } markeringen
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 woord
   *[other] { $shown } woorden
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Mijn woorden en je notities bij de boeken
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 boek uitgelezen. Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
   *[other] { $count } boeken uitgelezen. Een kort verhaal van je jaar, kaart voor kaart. Elk jaar staat in Statistieken.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 boek · Bekijk je jaar
   *[other] { $count } boeken · Bekijk je jaar
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Bekijk je jaar
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: ‘Werp apparaat uit’, de opties van dit apparaat en de controle van de wijzigingen.
window-place-health-spoken = { $count ->
    [one] Opschonen, 1 bevinding
   *[other] Opschonen, { $shown } bevindingen
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Toon navigatiekolom
window-sidebar = Navigatiekolom
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Zoek in titels, auteurs, series
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Zoek in titels, auteurs, series
window-shelf-name-placeholder = Nieuwe plank
window-find-author-placeholder = Zoek auteur
window-find-tag-placeholder = Zoek tag
window-review-placeholder = Wat vond je van het boek?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 zegt de toetsen van het venster.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Geen bibliotheek
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, een bibliotheek van { $device }, toegang: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Wissel naar een andere of maak een nieuwe aan
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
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
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Beheer bibliotheken…
# The title of the device card without a device.
window-no-device = Geen apparaat
# The buttons of a request to pair.
window-pair-deny = Weiger
window-pair-allow = Sta toe
window-device-access = Geef toegang…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Open Synchronisatie
window-device-review = Controleer wijzigingen
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Meer voor dit apparaat
window-device-more-spoken = Meer voor { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Synchronisatie
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Werp { $name } uit
window-importing-calibre = Importeren uit calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = De import uit calibre stoppen en afsluiten?
# The same question for an import from an e-reader.
window-quit-importing-device-title = De import van { $device } stoppen en afsluiten?
window-quit-importing-text = { $count ->
    [one] De import stopt na het huidige boek. Het boek dat al binnen is, blijft in ‘{ $library }’.
   *[other] De import stopt na het huidige boek. De { $count } boeken die al binnen zijn, blijven in ‘{ $library }’.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = De imports stoppen en afsluiten?
window-quit-imports-text = Elke import stopt na het huidige boek. De boeken die al binnen zijn, blijven in hun bibliotheken.
window-quit-importing-keep = Ga door met importeren
window-quit-importing-quit = Stop en sluit af
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = De import wordt gestopt…
window-waiting-to-send = Wachten om te sturen

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Privé lezen
# The badge of the card. It shows in capitals.
window-guest-badge = GAST
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Verbonden met { $name }
window-guest-unreachable-line = Geen verbinding met { $name }
window-guest-open = Elk boek openen en lezen
window-guest-nothing-saved = Er wordt niets bewaard: geen voortgang, markeringen of beoordelingen

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Fout
window-toast-dismiss = Sluit
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Herstel
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } ‘Herstel’ staat in de melding.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Het venster om bestanden te kiezen wordt geopend…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, bibliotheken op { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Kies een bibliotheek. Met het niveau Lezen kun je de leesstatus van een boek instellen, je leespositie behouden, markeren, boeken offline beschikbaar houden en een Kobo synchroniseren.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Opent ‘Andere apparaten’ in Instellingen: de verbinding, je toegang en ‘Verbreek verbinding’.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. ‘{ $action }’ staat in de navigatiekolom: druk vanuit het zoekveld drie keer op { $back }.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } vraagt om verbinding, met het koppelnummer { $number }. ‘Sta toe’ en ‘Weiger’ staan in de navigatiekolom: met { $back } vanuit het zoekveld ga je ernaartoe. In ‘Andere apparaten’ in Instellingen kies je ook de toegang.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = De bibliotheken op { $name } worden getoond.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = Het venster toont nu { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Met de Tab-toets ga je van de navigatiekolom naar het zoekveld en de boeken, en met { $back } ga je terug. De navigatiekolom bevat de Bibliotheek, het Notitieboek met je markeringen en Mijn woorden, Statistieken en Synchronisatie, met de controle van een e-⁠reader en ‘Werp apparaat uit’. Met de pijltoetsen ga je van boek naar boek, en met de Return-toets open je het boekoverzicht. Met { $menu } open je het menu van een boek. Met { $search } ga je naar het zoekveld. Met { $add } voeg je boeken toe. Met { $settings } open je Instellingen, met de stemmen, de e-⁠readers en de andere apparaten. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Met de pijltoetsen links en rechts op de tabbladen toon je Markeringen of Mijn woorden. Met de Tab-toets ga je naar het zoekveld, de boeken en de lijst. In de lijst ga je met de pijltoetsen omhoog en omlaag van item naar item. Op een markering ga je met de Return-toets naar de acties ervan. Op een woord toon je met de Return-toets het volledige item, en met de Tab-toets ga je naar ‘Haal weg’. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Met de Tab-toets ga je door de acties van het boek en naar de tabbladen, en met { $back } ga je terug. Met de pijltoetsen links en rechts op de tabbladen toon je Overzicht, Markeringen, Recensie en Gegevens. Overzicht bevat de planken van het boek. Met de Esc-toets ga je terug naar de bibliotheek. F1 zegt deze toetsen opnieuw.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Met de Tab-toets ga je naar het volgende selectievakje of de volgende sectie, en met { $back } ga je terug. Met de spatiebalk vink je een selectievakje aan of kies je een chip. In een sectie met chips ga je met de pijltoetsen links en rechts van chip naar chip. Met de Esc-toets sluit je het filter. F1 zegt deze toetsen opnieuw.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Met de Tab-toets ga je door deze pagina en daarna door de navigatiekolom, en met { $back } ga je terug. Met de Esc-toets ga je terug naar de bibliotheek. Met { $search } ga je naar het zoekveld. Met { $settings } open je Instellingen. F1 zegt deze toetsen opnieuw.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } kon niet starten
window-start-failed-text = { $reason } Stop { -brand-name } en open het opnieuw.
window-start-failed-quit = Stop
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = Het systeem heeft geen venster voor { -brand-name } geopend.
