## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Tekst
settings-accessibility-seeing = Zien
settings-accessibility-motion = Beweging
settings-accessibility-sound = Geluid
settings-larger-text = Grotere tekst
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Grotere tekst in de app en in boeken. Ook in het menu ‘Weergave’.
   *[other] Grotere tekst in de app en in boeken. Ook { $larger } en { $smaller } wijzigen dit.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Uit
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } van { $count }
settings-easy-books = Goed leesbare boeken
settings-easy-books-explanation = Boeken openen in de leesstijl ‘Goed leesbaar’: een duidelijk lettertype met meer ruimte. Een ander lettertype, een andere afstand of een andere marge schakelt deze uit.
settings-stronger-contrast = Sterker contrast
settings-stronger-contrast-explanation = Sterkere randen en lijnen, en de pagina ‘Hoog contrast’ in de leesweergave.
settings-shapes = Vormen, niet alleen kleuren
settings-shapes-explanation = De leesstatus en de fouten tonen een vorm of een woord.
settings-less-motion = Minder beweging
settings-less-motion-explanation = Geen omkrullende pagina’s en geen schuifbewegingen. De 3D-bibliotheek vervaagt in plaats van te glijden.
settings-sound-cues = Geluidssignalen in de 3D-bibliotheek
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Hoor de rand van een legplank, het einde van een kastenrij en een deur, vanaf de plek waar ze zijn.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Begint zoals ‘Verhoog contrast’ op deze Mac is ingesteld.
    [windows] Begint zoals ‘Contrastthema’s’ op deze computer is ingesteld.
   *[other] Begint zoals ‘Hoog contrast’ op deze computer is ingesteld.
}
settings-motion-system = { $system ->
    [mac] Begint zoals ‘Verminder beweging’ op deze Mac is ingesteld.
    [windows] Begint zoals ‘Animatie-effecten’ op deze computer is ingesteld.
   *[other] Begint zoals de animaties van het bureaublad zijn ingesteld.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Begint zoals ‘Maak onderscheid zonder kleur’ op deze Mac is ingesteld.
# The line at the foot of the tab.
settings-accessibility-foot = Wijzigingen gelden meteen.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Natuurlijk
settings-voice-standard = Standaard

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Naam
settings-mod-save = Bewaar
settings-mod-cancel = Annuleer
settings-mod-settings = Instellingen
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Opent een menu met keuzes.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Bewaard. Een wijziging in Instellingen geldt meteen.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Thema
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = De kleuren van de vensters. Een boek krijgt ze ook, tenzij je het opent en in Tekst een andere paginakleur kiest.
settings-appearance-accent-colour = Accentkleur
settings-appearance-show-progress-under-covers = Toon voortgang onder omslagen
settings-appearance-bar-under-each-book-you = Een balk onder elk boek dat je aan het lezen bent.
settings-appearance-show-counts-sidebar = Toon aantallen in de navigatiekolom
settings-appearance-show-covers-larger = Toon omslagen groter
settings-appearance-fewer-books-row-more-each = Minder boeken per rij, meer van elke omslag.
settings-appearance-library = Bibliotheek
settings-appearance-changes-apply-right-away = Wijzigingen gelden meteen.
settings-appearance-about-app = Over { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Toetscombinaties
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name }-help
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Introductie van { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = nu open
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Open
settings-libraries-rename = Wijzig naam…
settings-libraries-stop = Stop
settings-libraries-compact = Maak ruimte vrij
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Verwijder…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Toon in Finder
    [windows] Toon in Verkenner
   *[other] Toon in map
}
settings-libraries-create = Maak aan
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Naam van de nieuwe bibliotheek
settings-libraries-new-name-hint-spoken = Typ de naam en druk daarna op de Return-toets om de bibliotheek aan te maken.
settings-libraries-cancel = Annuleer
settings-libraries-create-library = Maak bibliotheek aan…
settings-libraries-import-from-calibre = Importeer uit calibre…
settings-libraries-libraries = Bibliotheken
settings-libraries-storage = Opslag
settings-libraries-app-keeps-every-change-log = { -brand-name } bewaart elke wijziging in een logboek, zodat andere apparaten hun achterstand kunnen inhalen. Een weggehaald boek blijft met zijn bestanden in het logboek tot je de ruimte van de bibliotheek vrijmaakt.
settings-libraries-compact-deletes-removed-books = Klik hierboven in de rij van een bibliotheek op ‘Maak ruimte vrij’. Dat verwijdert de weggehaalde boeken definitief. De andere boeken, markeringen en notities blijven.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Leesdiensten
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = De synchronisatie met een leesdienst start je op de pagina Synchronisatie, bij Leesdiensten.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Opdrachtregel
settings-command-line-intro = Gebruik je bibliotheken vanuit Terminal, of laat een AI-agent ze gebruiken, met readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Installeer…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Installeer readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Installeren…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = ‘Installeer’ zet readwyn-cli in { $folder }, zodat Terminal het programma op naam vindt. macOS vraagt om je wachtwoord.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } is een ander programma. ‘Installeer’ vervangt het.
# The line of the group when the link leads to this app.
settings-command-line-installed = Geïnstalleerd. Typ readwyn-cli help in Terminal om de opdrachten te zien.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Kopieer opdracht
settings-command-line-copied = Gekopieerd
settings-command-line-copy-note = Voer deze opdracht uit in Terminal, zodat Terminal readwyn-cli op naam vindt.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli leest boeken in je map Downloads. Voeg een map toe om readwyn-cli de bestanden daarin te laten lezen en schrijven.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Voeg map toe…
settings-command-line-allow-folder = Sta toe
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Haal weg
settings-command-line-remove-folder-spoken = Haal { $folder } weg
settings-libraries-disconnect = Verbreek verbinding…
settings-libraries-allow-access-browser-then-click = Sta toegang toe in de browser en klik daarna op ‘Voltooi verbinding’.
settings-libraries-finish-connecting = Voltooi verbinding
settings-libraries-not-connected = Niet verbonden
settings-libraries-connect = Verbind…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Ontwikkelaarssleutel nodig
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Voeg sleutel toe…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Ontwikkelaarssleutel…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Ontwikkelaarssleutel voor { $service }
settings-service-key-intro = { $service } geeft geen nieuwe ontwikkelaarssleutels meer uit. Als je een sleutel en het geheim ervan hebt, synchroniseert { -brand-name } daarmee je account bij { $service }.
# The label of the field of the key.
settings-service-key-key = Sleutel
# The label of the field of the secret of the key.
settings-service-key-secret = Geheim
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } controleert de sleutel bij { $service } en bewaart hem in de sleutelhanger van deze Mac.
   *[other] { -brand-name } controleert de sleutel bij { $service } en bewaart hem in de sleutelopslag van deze computer.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } controleert de sleutel bij { $service } en bewaart hem op { $name }.
# The note of a connected account.
settings-service-key-disconnects = Je account bij { $service } is verbonden met de sleutel die nu in gebruik is. Een andere sleutel verbreekt die verbinding: verbind opnieuw nadat je hebt bewaard.
settings-service-key-remove = Haal sleutel weg
settings-service-key-cancel = Annuleer
settings-service-key-save = Bewaar
# The button Save while the app checks the key with the service.
settings-service-key-checking = Controleren…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Grootte
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = De grootte van elke bibliotheek
settings-library3d-look-speed = Kijksnelheid
settings-library3d-slower = Langzamer
settings-library3d-faster = Sneller
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Bewegen
settings-library3d-materials = Materialen
settings-library3d-changes-apply-right-away = Wijzigingen gelden meteen.
settings-library3d-remove = Haal weg…
settings-library3d-stop = Stop
settings-library3d-automatic-chooses-space-from-number = ‘Automatisch’ kiest de grootte op basis van het aantal boeken. Je kunt een grotere kiezen, geen kleinere: elk boek heeft altijd zijn plek.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …want het groeiende goed van de wereld hangt deels af van daden die de geschiedenis niet halen; en dat het met jou en mij niet zo slecht gesteld is als het had kunnen zijn, is half te danken aan de velen die trouw een verborgen leven leidden en rusten in graven die niemand bezoekt.
settings-reading-text = Tekst
settings-reading-two-pages-when-window-wide = Twee pagina’s als het venster breed is
settings-reading-side-by-side-from-1000 = Naast elkaar vanaf 1000 px, als een open boek.
settings-reading-always-one-page = Altijd één pagina
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Pagina’s
settings-reading-turning-pages = Bladeren
settings-reading-animation = Bladeren
settings-reading-slide-cover-fade-curl-flip = Schuiven, Bedekken, Vervagen, Omkrullen, Omslaan of Geen
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = ‘Minder beweging’ staat aan: pagina’s vervagen.
settings-reading-turn-page-click-its-left = Sla de pagina om met een klik op de linker- of rechterkant
settings-reading-look-up = Opzoeken
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = Het eerste dat het woord bevat
settings-reading-speak = Luisteren
settings-reading-one-voice-each-language = Eén stem per taal
settings-reading-font = Lettertype
settings-reading-size = Grootte
settings-reading-line-spacing = Regelafstand
settings-reading-margins = Marges
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Tekstgrootte in punten
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } van { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Paginakleur
settings-reading-look-speed = Kijksnelheid
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Stap { $stop } van { $count }, van langzamer naar sneller
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Klaar
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = Met de pijltoetsen omhoog en omlaag verplaats je het woordenboek in de lijst
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Klaar
settings-reading-remove = Haal weg…
settings-reading-stop = Stop

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Wijzig…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Stemmen…
settings-speak-another-language = Andere taal…
settings-speak-open-spoken-content-settings = Open instellingen voor ‘Gesproken materiaal’
settings-speak-stop = Stop
settings-speak-remove = Haal weg…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = de natuurlijke stemmen

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Er is nog geen e-⁠reader gesynchroniseerd. Sluit een Kobo of Kindle aan met een USB-kabel om hem te synchroniseren.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } is aangesloten. Het apparaat verschijnt hier na de eerste synchronisatie of het eerste boek dat je ernaartoe stuurt.
settings-ereaders-connected = ● Aangesloten
settings-ereaders-rename = Wijzig naam…
settings-ereaders-forget = Vergeet…
settings-ereaders-your-e-readers = Je e-⁠readers
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Toon ‘Synchronisatie’ met het aantal wijzigingen
settings-ereaders-stay-where-i-am = Blijf waar ik ben
settings-ereaders-sidebar-still-shows-device-its = De navigatiekolom toont het apparaat en de wijzigingen nog steeds.
settings-ereaders-when-e-reader-connects = Als een e-⁠reader wordt aangesloten
settings-ereaders-sending-books = Boeken sturen
settings-ereaders-convert-epub-kepub-kobo-e = Converteer EPUB naar KEPUB bij het versturen
settings-ereaders-same-text-kobos-page-numbers = Dezelfde tekst, met de paginanummers en leesstatistieken van Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Kindle-boeken sturen als
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Boeken
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = De Kindle toont ze onder Boeken.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = De Kindle toont de omslag uit het boekbestand.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Persoonlijke documenten
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = De Kindle toont ze onder Documenten.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = De Kindle toont de omslag uit het boekbestand.
settings-ereaders-syncing = Synchroniseren
settings-ereaders-defaults-each-review-can-change = Standaardwaarden; elke controle kan ze wijzigen
settings-ereaders-merge-highlights-notes-words-instead = Voeg markeringen, notities en woorden samen
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Als dit uit staat, worden ze vervangen, zodat elk boek op het doel precies gelijk wordt aan de bron.
settings-ereaders-keep-finished-books = Behoud uitgelezen boeken
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = ‘Apparaat → { -brand-name }’ wijzigt de status, voortgang of leestijd niet van een boek dat in { -brand-name } voor 100% gelezen is.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Als dit uit staat, worden ze vervangen, zodat elk boek op het doel precies gelijk wordt aan de bron.
settings-ereaders-backups = Reservekopieën
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Voordat een synchronisatie naar een e-⁠reader schrijft, of het sturen van een boek de database van een Kobo wijzigt, bewaart { -brand-name } op deze Mac een kopie van elk bestand dat daarbij wordt gewijzigd.
   *[other] Voordat een synchronisatie naar een e-⁠reader schrijft, of het sturen van een boek de database van een Kobo wijzigt, bewaart { -brand-name } op deze computer een kopie van elk bestand dat daarbij wordt gewijzigd.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Toon reservekopieën in Finder
    [windows] Toon reservekopieën in Verkenner
   *[other] Toon map met reservekopieën
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Niet aangesloten. Sluit hem aan om een reservekopie terug te zetten.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Andere reservekopieën van { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = De database van de Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 bestand: { $names }
   *[other] { $count } bestanden: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } en nog { $more }
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Toon alle { $count } reservekopieën
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Zet terug…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Zet de reservekopie van { $time } terug op { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Terugzetten…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Sluit { $device } aan om deze reservekopie terug te zetten.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Sluit de { $maker } van deze reservekopie aan om hem terug te zetten.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Sluit maar één { $maker } aan om deze reservekopie terug te zetten.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } is aangesloten, maar { -brand-name } kan het apparaat nu niet lezen. Open Synchronisatie om te zien waarom.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Reservekopie van { $time } terugzetten op { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = De database van de reservekopie vervangt de database op { $device }: de Kobo verliest de voortgang, markeringen en notities die hij na de reservekopie kreeg. { -brand-name } bewaart de database van de Kobo eerst in een nieuwe reservekopie, bovenaan deze lijst. Zet die reservekopie terug om het terugzetten ongedaan te maken.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = De reservekopie zet haar bestanden terug op { $device }: { $files }. De { $maker } verliest de voortgang, markeringen en notities in deze bestanden die hij na de reservekopie kreeg. { -brand-name } bewaart de bestanden die het terugzetten vervangt eerst in een nieuwe reservekopie, bovenaan deze lijst. Zet die reservekopie terug om het terugzetten ongedaan te maken.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Synchroniseer eerst ‘Apparaat → { -brand-name }’ om je leesgegevens in { -brand-name } te behouden.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Synchroniseer eerst, zet dan terug
settings-ereaders-restore-now = Zet terug zonder te synchroniseren
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Zet terug
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = De reservekopie van { $time } is teruggezet op { $device }. De reservekopie van { $new } bevat wat het terugzetten verving: zet die terug om het terugzetten ongedaan te maken.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } had de bestanden van de reservekopie van { $time } al. Er is niets veranderd.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name }-server
settings-devices-show-libraries-from = Toon bibliotheken van
settings-devices-your-access = Je toegang
settings-devices-offline-books = Offline boeken
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Uit zolang deze Mac de bibliotheken van een ander apparaat toont.
   *[other] Uit zolang deze computer de bibliotheken van een ander apparaat toont.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] De server deelt de bibliotheken van deze Mac. Kies hierboven ‘Deze Mac’ om de server in te schakelen en apparaten te koppelen.
   *[other] De server deelt de bibliotheken van deze computer. Kies hierboven ‘Deze computer’ om de server in te schakelen en apparaten te koppelen.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Aan. Andere apparaten kunnen de bibliotheken van deze Mac nog steeds openen.
   *[other] Aan. Andere apparaten kunnen de bibliotheken van deze computer nog steeds openen.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] De server deelt de bibliotheken van deze Mac. Kies hierboven ‘Deze Mac’ om de server uit te schakelen of apparaten te koppelen.
   *[other] De server deelt de bibliotheken van deze computer. Kies hierboven ‘Deze computer’ om de server uit te schakelen of apparaten te koppelen.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Netwerk
settings-devices-paired-devices = Gekoppelde apparaten
settings-devices-reader-apps = Leesapps
settings-devices-while-server-shows-who-connected = Zolang de server aan is. Het symbool toont wie er verbonden is en laat je een apparaat koppelen.
settings-devices-loading = Laden…
settings-devices-on = Aan
settings-devices-off = Uit
settings-devices-no-other-device-can-open = { $system ->
    [mac] Geen ander apparaat kan de bibliotheken van deze Mac openen. Schakel de server in om ze te delen met apparaten die je koppelt.
   *[other] Geen ander apparaat kan de bibliotheken van deze computer openen. Schakel de server in om ze te delen met apparaten die je koppelt.
}
settings-devices-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
settings-devices-another-device = Ander apparaat
settings-devices-address = Adres
settings-devices-connect = Verbind
settings-devices-pair = Koppel
settings-devices-choose-allow-there-notification-settings = Kies daar ‘Sta toe’, in de melding of in Instellingen › Andere apparaten.
settings-devices-pairing-number = Koppelnummer
settings-devices-cancel = Annuleer
settings-devices-try-again = Probeer opnieuw
settings-devices-disconnect = Verbreek verbinding…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Haal alles weg…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Poort voor apparaten
settings-devices-turn-app-server-let-other = Schakel de { -brand-name }-server in om andere apparaten verbinding te laten maken.
settings-devices-devices-below-connect-again-when = De apparaten hieronder maken weer verbinding als de server aan is.
settings-devices-turn-on = Schakel in
settings-devices-deny = Weiger
settings-devices-allow = Sta toe
settings-devices-no-device-paired-yet = Er is nog geen apparaat gekoppeld.
settings-devices-pair-a-device = Koppel apparaat…
settings-devices-remove = Haal weg…
settings-devices-copy = Kopieer
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Deze Mac is alleen voor zichzelf bereikbaar. Kies eerst een netwerk bij ‘Netwerk’.
   *[other] Deze computer is alleen voor zichzelf bereikbaar. Kies eerst een netwerk bij ‘Netwerk’.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Werkt één keer, de komende 10 minuten, ook nadat je op ‘Gereed’ hebt geklikt.
settings-devices-new-code = Nieuwe code
settings-devices-pair-a-device-2 = Koppel apparaat
settings-devices-other-device-connect-then-code = Open op het andere apparaat { -brand-name } › Instellingen › Andere apparaten, kies ‘Ander apparaat’, typ het adres en klik op ‘Verbind’. Typ daarna de code.
settings-devices-code = Code
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Toegang
settings-devices-done = Gereed

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Laden…
settings-reader-apps-share-reader-apps-opds = Deel met leesapps (OPDS)
settings-reader-apps-address = Adres
settings-reader-apps-copy = Kopieer
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Poort van de catalogus
settings-reader-apps-other-names = Andere namen
settings-reader-apps-other-names-example = Bijvoorbeeld: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Voor een leesapp die deze Mac via een andere naam bereikt, bijvoorbeeld een naam die je router toekent. Scheid namen met komma’s. Het adres en de .local-naam van deze Mac werken altijd.
   *[other] Voor een leesapp die deze computer via een andere naam bereikt, bijvoorbeeld een naam die je router toekent. Scheid namen met komma’s. Het adres en de .local-naam van deze computer werken altijd.
}
settings-reader-apps-no-reader-apps-yet-add = Nog geen leesapps. Voeg er een toe om de gebruikersnaam en het wachtwoord ervan te krijgen.
settings-reader-apps-add-a-reader-app = Voeg leesapp toe…
settings-reader-apps-currently-reading = Nu aan het lezen
settings-reader-apps-remove = Haal weg…
settings-reader-apps-name = Naam
settings-reader-apps-name-helps-you-tell-reader = Met de naam kun je de leesapps uit elkaar houden.
settings-reader-apps-show-currently-reading = Toon ‘Nu aan het lezen’
settings-reader-apps-reader-app-also-lists-books = De leesapp toont ook de boeken die je nu leest. De app krijgt nooit je voortgang, beoordelingen of recensies.
settings-reader-apps-add = Voeg toe
settings-reader-apps-cancel = Annuleer
settings-reader-apps-add-a-reader-app-2 = Voeg leesapp toe
settings-reader-apps-app-makes-user-name-password = { -brand-name } maakt een gebruikersnaam en een wachtwoord voor één leesapp. Haal de app hier weg om hem meteen te stoppen.
settings-reader-apps-catalogue-off-turn-share-reader = De catalogus is uit. Schakel eerst ‘Deel met leesapps’ in.
settings-reader-apps-user-name = Gebruikersnaam
settings-reader-apps-password = Wachtwoord
settings-reader-apps-shows-only-now-if-you = Alleen nu zichtbaar. Als je het wachtwoord kwijtraakt, haal dan de leesapp weg en voeg hem opnieuw toe.
settings-reader-apps-done = Gereed
settings-reader-apps-reader-app-add-opds-catalogue = Voeg in de leesapp een OPDS-catalogus toe en typ:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Weergave
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = De taal van de app en de lettertypen voor de talen van je boeken.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Thema, accentkleur en de bibliotheek: voortgang onder omslagen, aantallen in de navigatiekolom en grotere omslagen.
settings-state-reading = Lezen
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Tekst, pagina’s, bladeren, opzoeken en Luisteren, met de stemmen die boeken voorlezen. Open voor een andere paginakleur een boek en kies die in Tekst.
settings-state-accessibility = Toegankelijkheid
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Grotere tekst, goed leesbare boeken, sterker contrast, vormen, minder beweging en de geluidssignalen van de 3D-bibliotheek.
settings-state-libraries = Bibliotheken
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Bibliotheken een andere naam geven en openen, hun ruimte op de schijf vrijmaken, bibliotheken aanmaken en verwijderen, hun mappen tonen en importeren uit calibre.
settings-state-3d-library = 3D-bibliotheek
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = De grootte van elke bibliotheek, kijksnelheid, bewegen en materialen. De geluidssignalen staan bij Toegankelijkheid.
settings-state-e-readers = E-⁠readers
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Een e-⁠reader een andere naam geven of vergeten, wat er gebeurt als een e-⁠reader wordt aangesloten, boeken sturen, de standaardwaarden van synchroniseren en reservekopieën.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Leesdiensten
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Goodreads verbinden of de verbinding verbreken, en de ontwikkelaarssleutel ervan. De synchronisatie start je op de pagina Synchronisatie.
settings-state-other-devices = Andere apparaten
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = De bibliotheken van een andere computer, koppelen, de { -brand-name }-server van deze computer en leesapps.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Menubalk
    [windows] Systeemvak
   *[other] Systeemvak
}
settings-state-tray-option = { $system ->
    [mac] Toon het symbool van { -brand-name } in de menubalk
    [windows] Toon het symbool van { -brand-name } in het systeemvak
   *[other] Toon het symbool van { -brand-name } in het systeemvak
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] Het symbool in de menubalk is verborgen. Schakel ‘Toon het symbool van { -brand-name } in de menubalk’ in om het weer te tonen.
    [windows] Het symbool in het systeemvak is verborgen. Schakel ‘Toon het symbool van { -brand-name } in het systeemvak’ in om het weer te tonen.
   *[other] Het symbool in het systeemvak is verborgen. Schakel ‘Toon het symbool van { -brand-name } in het systeemvak’ in om het weer te tonen.
}
settings-state-colours-main-button-current-place = Kleurt de hoofdknop, de huidige plek en de voortgang.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Kleurt de hoofdknop, de huidige plek, de voortgang en het appsymbool in het Dock.
settings-state-how-far-view-turns-when = Hoe ver het beeld draait als je de muis of één vinger op het touchpad beweegt terwijl de aanwijzer vergrendeld is.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Hoe ver het beeld draait als je de muis of één vinger op het trackpad beweegt terwijl de aanwijzer vergrendeld is.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Met ‘Verminder beweging’ aan in Systeeminstellingen › Toegankelijkheid › Weergave is een glijbeweging naar een boek een korte vervaging.
    [windows] Met ‘Animatie-effecten’ uit in Instellingen is een glijbeweging naar een boek een korte vervaging.
   *[other] Met animaties uit in de instellingen van het bureaublad is een glijbeweging naar een boek een korte vervaging.
}
settings-state-nothing-to-free = Niets vrij te maken
settings-state-never-compacted = nooit vrijgemaakt
settings-state-on-this-mac-2 = { $system ->
    [mac] Op deze Mac
   *[other] Op deze computer
}
settings-state-not-on-this-mac = { $system ->
    [mac] Niet op deze Mac
   *[other] Niet op deze computer
}
settings-state-off = Uit
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Andere apparaten kunnen de bibliotheken van deze Mac openen. De server blijft actief als je { -brand-name } stopt, en start bij het inloggen.
   *[other] Andere apparaten kunnen de bibliotheken van deze computer openen. De server blijft actief als je { -brand-name } stopt, en start bij het inloggen.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Andere apparaten kunnen de bibliotheken van deze Mac openen zolang { -brand-name } open is. Schakel de { -brand-name }-server uit en weer in om hem actief te houden als je de app stopt.
   *[other] Andere apparaten kunnen de bibliotheken van deze computer openen zolang { -brand-name } open is. Schakel de { -brand-name }-server uit en weer in om hem actief te houden als je de app stopt.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Alleen deze Mac kan de server nu bereiken. Kies bij ‘Netwerk’ het netwerk van deze Mac om de bibliotheken met een ander apparaat te delen.
   *[other] Alleen deze computer kan de server nu bereiken. Kies bij ‘Netwerk’ het netwerk van deze computer om de bibliotheken met een ander apparaat te delen.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] Delen is gepauzeerd: deze Mac zit op een netwerk waarop je niet hebt gedeeld. Andere apparaten op dit netwerk kunnen de Mac niet bereiken.
   *[other] Delen is gepauzeerd: deze computer zit op een netwerk waarop je niet hebt gedeeld. Andere apparaten op dit netwerk kunnen de computer niet bereiken.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Deel op dit netwerk
settings-state-connected = Verbonden
settings-state-never-connected = Nooit verbonden
settings-state-1-week-ago = 1 week geleden
settings-state-just-now = Zojuist
settings-state-no-code-is-open = Er is geen code actief.
settings-state-waiting-other-device = Wachten op het andere apparaat…
settings-state-no-libraries-yet = Nog geen bibliotheken
settings-state-shelves-ratings-reviews-progress-dates = planken, beoordelingen, recensies en leesdatums
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Het apparaat kan deze bibliotheken pas weer openen als het opnieuw is gekoppeld. Wat het heeft bewaard, blijft hier.
settings-state-remove-device = Haal apparaat weg
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = De leesapp kan de catalogus niet meer openen. De boeken die de app heeft gedownload, blijven op het apparaat.
settings-state-remove-reader-app = Haal leesapp weg
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = De synchronisaties en opties van de e-⁠reader verdwijnen. De boeken, markeringen en leesgegevens blijven in je bibliotheken. Bij de volgende synchronisatie wordt de e-⁠reader weer toegevoegd.
settings-state-forget-e-reader = Vergeet e-⁠reader
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Het woordenboek verdwijnt van deze Mac. Je kunt het opnieuw downloaden.
   *[other] Het woordenboek verdwijnt van deze computer. Je kunt het opnieuw downloaden.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Haal weg
settings-state-disconnect = Verbreek verbinding
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Deze Mac toont weer zijn eigen bibliotheken. Voer het adres van het apparaat in om opnieuw verbinding te maken.
   *[other] Deze computer toont weer zijn eigen bibliotheken. Voer het adres van het apparaat in om opnieuw verbinding te maken.
}
settings-state-forget = Vergeet
settings-state-remove-all-offline-books = Alle offline boeken weghalen?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Haal alles weg
settings-state-remove-materials-3d-library = Materialen van de 3D-bibliotheek weghalen?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Verwijder bibliotheek
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = De bibliotheek heeft geen boeken. Dit kan niet ongedaan worden gemaakt.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = De enige bibliotheek kan niet worden verwijderd. Maak eerst een andere bibliotheek aan.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Wacht tot de taak van deze bibliotheek klaar is.
settings-state-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
settings-state-wood-plaster-furniture-3d-libraries = Het hout, het pleisterwerk en de meubels van je 3D-bibliotheken. Een grotere bibliotheek downloadt alleen wat erbij komt.
settings-state-not-downloaded-3d-library-asks = Niet gedownload. De 3D-bibliotheek vraagt erom als je hem opent.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Alleen deze Mac
   *[other] Alleen deze computer
}
settings-devices-all-networks = Alle netwerken
settings-devices-port-number-from-1-65535 = De poort is een getal van 1 tot en met 65535.
settings-devices-read-from-device-that-keeps = Lees vanaf een apparaat dat je bibliotheken bewaart. De bibliotheken hier blijven zoals ze zijn.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Lees vanaf een apparaat dat je bibliotheken bewaart. De { -brand-name }-server hoeft niet aan te staan.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Starten…
settings-devices-stopping = Stoppen…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Leesapps zoals KOReader, Thorium of Moon+ Reader kunnen door de bibliotheken van deze Mac bladeren en boeken downloaden. Ze wijzigen niets.
   *[other] Leesapps zoals KOReader, Thorium of Moon+ Reader kunnen door de bibliotheken van deze computer bladeren en boeken downloaden. Ze wijzigen niets.
}
settings-reader-apps-turn-app-server-share-reader = Schakel de { -brand-name }-server in om met leesapps te delen.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Download
settings-reading-try-again = Probeer opnieuw

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Verplaats { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Lettertype: { $font }
settings-reading-page-turn-spoken = Animatie bij bladeren: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = De animatie bij het omslaan van een pagina, en omslaan met een klik op een kant van de pagina.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = De standaard voor elke e-⁠reader. ‘Opties voor dit apparaat’ op de pagina Synchronisatie van een e-⁠reader wijzigt dit voor die e-⁠reader.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } van { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } van { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Voor één kolom die scrolt: open een boek en kies Scrollen in Tekst, Pas aan, Opmaak.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Naast elkaar, als een open boek.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Eén stem per taal.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } zoekt een woord op in het eerste woordenboek van de lijst dat het woord bevat.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Nu open. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Nu open. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, aangesloten. { $line }.
settings-reading-remove-spoken = Haal { $name } weg…
settings-reading-stop-spoken = Stop de download van { $name }
settings-reading-download-spoken = Download { $name }
settings-reading-try-again-spoken = Probeer de download van { $name } opnieuw
settings-speak-change-spoken = Wijzig de stem in het { $language }…
settings-speak-play-sample = Speel een fragment af van de stem in het { $language }
settings-speak-stop-sample = Stop het fragment van de stem in het { $language }
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Open { $name }
settings-libraries-rename-spoken = Wijzig naam van { $name }…
settings-libraries-compact-spoken = Maak ruimte vrij in { $name }
settings-libraries-delete-spoken = Verwijder { $name }…
settings-libraries-stop-spoken = Stop het vrijmaken van ruimte in { $name }
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Toon { $name } in Finder
   *[other] Toon de map van { $name }
}
settings-libraries-disconnect-spoken = Verbreek verbinding met { $name }…
settings-libraries-connect-spoken = Verbind { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Grootte van de 3D-bibliotheek van { $name }: { $tier }
settings-ereaders-rename-spoken = Wijzig naam van { $name }…
settings-ereaders-forget-spoken = Vergeet { $name }…
settings-devices-listen-on-spoken = Netwerk: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Toegang van { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Toegang van { $name }
settings-devices-deny-spoken = Weiger { $name }
settings-devices-allow-spoken = Sta { $name } toe
settings-devices-remove-spoken = Haal { $name } weg…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Verbreek verbinding met { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Koppelcode
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Zes cijfers. Het koppelen begint na het zesde cijfer.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Leeg. Bijvoorbeeld { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Als het andere apparaat erom vraagt, volgt daarna de koppelcode.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Verbonden
settings-devices-unreachable-spoken = Kan het apparaat niet bereiken

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Deze Mac:{ "\u00A0" }
   *[other] Deze computer:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }vraagt om verbinding

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 bibliotheek
   *[other] { $shown } bibliotheken
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · op ‘{ $volume }’
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } vrij te maken
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = vrijgemaakt: { $date }
settings-state-compacting = Ruimte vrijmaken · { $percent }%
# A day in a line, in lower case.
settings-state-today = vandaag
settings-state-yesterday = gisteren
settings-state-days-ago = { $days } dagen geleden
settings-state-weeks-ago = { $weeks } weken geleden
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Laatst verbonden: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · laatst gesynchroniseerd: { $date }
settings-state-ereader-since = { $books } · synchroniseert sinds { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } op deze Mac
   *[other] { $size } op deze computer
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = bijgewerkt: { $date }
settings-state-kept = { $size } bewaard. De download gaat vanaf daar verder.
settings-state-offline-size = Ongeveer { $size } voor offline gebruik
settings-state-getting-ready = Voorbereiden · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Nieuwe poging…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } De { $size } die al is gedownload, blijft bewaard.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } van { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Actief · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Actief. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Op { $name }
settings-state-connected-scope = Verbonden · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = ‘{ $name }’ weghalen?
settings-state-forget-quoted-title = ‘{ $name }’ vergeten?
settings-state-remove-title = Wil je { $name } weghalen?
settings-state-dictionary-leaves = { $system ->
    [mac] Het woordenboek ({ $size }) verdwijnt van deze Mac. Je kunt het opnieuw downloaden.
   *[other] Het woordenboek ({ $size }) verdwijnt van deze computer. Je kunt het opnieuw downloaden.
}
settings-state-voices-leave = { $system ->
    [mac] De stemmen ({ $size }) verdwijnen van deze Mac. Je kunt ze opnieuw downloaden.
   *[other] De stemmen ({ $size }) verdwijnen van deze computer. Je kunt ze opnieuw downloaden.
}
settings-state-disconnect-service-title = Verbinding met { $name } verbreken?
settings-state-disconnect-service = { -brand-name } stopt met synchroniseren met { $name }. Je boeken en hun leesgegevens blijven.
settings-state-disconnect-title = Verbinding met ‘{ $name }’ verbreken?
settings-state-forget-server = { $system ->
    [mac] Deze Mac vergeet de sleutel van { $name }. Koppel opnieuw om de bibliotheken ervan te gebruiken. Doe dit alleen als { $name } een nieuwe sleutel heeft gekregen, bijvoorbeeld na een herinstallatie.
   *[other] Deze computer vergeet de sleutel van { $name }. Koppel opnieuw om de bibliotheken ervan te gebruiken. Doe dit alleen als { $name } een nieuwe sleutel heeft gekregen, bijvoorbeeld na een herinstallatie.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Offline wijzigingen gaan nog steeds naar { $name } zodra het apparaat weer bereikbaar is.
settings-state-materials-leave = { $system ->
    [mac] De materialen ({ $size }) verdwijnen van deze Mac. De 3D-bibliotheek vraagt er opnieuw om als ze nodig zijn.
   *[other] De materialen ({ $size }) verdwijnen van deze computer. De 3D-bibliotheek vraagt er opnieuw om als ze nodig zijn.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Reset…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Reset
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = De instellingen van de { -brand-name }-server resetten?
settings-state-reset-server-settings = De { -brand-name }-server krijgt de standaardinstellingen: hij staat uit, en andere apparaten kunnen pas verbinding maken als je hem inschakelt. De gekoppelde apparaten en de leesapps blijven. { -brand-name } bewaart het oude bestand onder een nieuwe naam in dezelfde map.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = De sleutel van deze server resetten?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } maakt een nieuwe sleutel voor deze Mac. Elk gekoppeld apparaat weigert deze Mac dan: kies op elk apparaat ‘Vergeet’ en koppel opnieuw. De leesapps blijven. { -brand-name } bewaart de oude sleutel onder een nieuwe naam.
   *[other] { -brand-name } maakt een nieuwe sleutel voor deze computer. Elk gekoppeld apparaat weigert deze computer dan: kies op elk apparaat ‘Vergeet’ en koppel opnieuw. De leesapps blijven. { -brand-name } bewaart de oude sleutel onder een nieuwe naam.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = De toegang tot je mappen resetten?
settings-state-reset-folder-access = { -brand-name } vergeet de mappen, de calibre-bibliotheken en de e-⁠readers die je hebt toegestaan. Selecteer ze elk opnieuw als { -brand-name } erom vraagt. { -brand-name } bewaart het oude bestand onder een nieuwe naam in dezelfde map.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = ‘{ $name }’ verwijderen?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] { $books } verdwijnt definitief, met de markeringen, notities en voortgang ervan, op elk apparaat. Dit maakt { $size } vrij. Dit kan niet ongedaan worden gemaakt.
   *[other] { $books } verdwijnen definitief, met hun markeringen, notities en voortgang, op elk apparaat. Dit maakt { $size } vrij. Dit kan niet ongedaan worden gemaakt.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Verplaats { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Ingesteld via { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] { $name } gevonden. Dat apparaat moet deze Mac eerst kennen.
   *[other] { $name } gevonden. Dat apparaat moet deze computer eerst kennen.
}
settings-devices-forget-device = Vergeet { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Vraag { $name } om in plaats daarvan deze Mac toe te staan
   *[other] Vraag { $name } om in plaats daarvan deze computer toe te staan
}
settings-devices-waiting-for = Wachten op { $name }
settings-devices-unreachable-at = Niet bereikbaar · { $address }
settings-devices-connected-at = Verbonden · { $address }
settings-devices-asked = Je hebt { $name } om { $access } gevraagd. Het antwoord komt op dat apparaat.
settings-devices-offline-note = Schakel ‘Offline beschikbaar’ in via het menu … van een boek. Voortgang, markeringen en notities die je offline maakt, gaan naar { $name } zodra het apparaat weer bereikbaar is.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }vraagt om { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Nu: { $level } · { $when }
settings-devices-paired = { $name } is gekoppeld.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } vraagt om verbinding. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Koppelnummer { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } vraagt om { $access }. { $when }. Toegang nu: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Je toegang: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } is gekoppeld, met { $access }.
settings-devices-answer-not-paired-spoken = { $name } is niet gekoppeld.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } heeft nu { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } behoudt { $access }.
