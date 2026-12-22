## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Text
settings-accessibility-seeing = Sehen
settings-accessibility-motion = Bewegung
settings-accessibility-sound = Ton
settings-larger-text = Größerer Text
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Größerer Text in der App und in Büchern. Auch im Menü „Darstellung“.
   *[other] Größerer Text in der App und in Büchern. Auch { $larger } und { $smaller } ändern ihn.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Aus
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent } %
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } von { $count }
settings-easy-books = Leicht lesbare Bücher
settings-easy-books-explanation = Bücher öffnen sich im Lesestil „Gut lesbar“: eine klare Schrift mit mehr Abstand. Eine andere Schrift, ein anderer Abstand oder ein anderer Rand schaltet ihn aus.
settings-stronger-contrast = Stärkerer Kontrast
settings-stronger-contrast-explanation = Stärkere Kanten und Linien und die Seite „Hoher Kontrast“ in der Leseansicht.
settings-shapes = Formen, nicht nur Farben
settings-shapes-explanation = Der Lesestatus und die Fehler zeigen eine Form oder ein Wort.
settings-less-motion = Weniger Bewegung
settings-less-motion-explanation = Kein Einrollen und kein Schieben der Seiten. Die 3D-Bibliothek blendet über, statt zu gleiten.
settings-sound-cues = Akustische Hinweise in der 3D-Bibliothek
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Höre den Rand eines Regalbretts, das Ende einer Regalreihe und eine Tür aus der Richtung, in der sie liegen.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Startet so, wie „Kontrast erhöhen“ auf diesem Mac eingestellt ist.
    [windows] Startet so, wie „Kontrastdesigns“ auf diesem Computer eingestellt ist.
   *[other] Startet so, wie „Hoher Kontrast“ auf diesem Computer eingestellt ist.
}
settings-motion-system = { $system ->
    [mac] Startet so, wie „Bewegung reduzieren“ auf diesem Mac eingestellt ist.
    [windows] Startet so, wie „Animationseffekte“ auf diesem Computer eingestellt ist.
   *[other] Startet so, wie die Animationen des Desktops eingestellt sind.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Startet so, wie „Ohne Farbe unterscheiden“ auf diesem Mac eingestellt ist.
# The line at the foot of the tab.
settings-accessibility-foot = Änderungen gelten sofort.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Natürlich
settings-voice-standard = Standard

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Name
settings-mod-save = Speichern
settings-mod-cancel = Abbrechen
settings-mod-settings = Einstellungen
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Öffnet ein Menü mit Optionen.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Gespeichert. Eine Änderung in den Einstellungen gilt sofort.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Design
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = Die Farben der Fenster. Ein Buch übernimmt sie auch, außer du öffnest es und wählst unter „Text“ eine andere Seitenfarbe.
settings-appearance-accent-colour = Akzentfarbe
settings-appearance-show-progress-under-covers = Fortschritt unter den Covern anzeigen
settings-appearance-bar-under-each-book-you = Ein Balken unter jedem Buch, das du gerade liest.
settings-appearance-show-counts-sidebar = Anzahl in der Seitenleiste anzeigen
settings-appearance-show-covers-larger = Cover größer anzeigen
settings-appearance-fewer-books-row-more-each = Weniger Bücher pro Zeile, mehr von jedem Cover.
settings-appearance-library = Bibliothek
settings-appearance-changes-apply-right-away = Änderungen gelten sofort.
settings-appearance-about-app = Über { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Tastenkombinationen
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name }-Hilfe
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Einführung in { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = jetzt geöffnet
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Öffnen
settings-libraries-rename = Umbenennen …
settings-libraries-stop = Stoppen
settings-libraries-compact = Platz freigeben
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Löschen …
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Im Finder anzeigen
    [windows] Im Datei-Explorer anzeigen
   *[other] Im Ordner anzeigen
}
settings-libraries-create = Erstellen
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Name der neuen Bibliothek
settings-libraries-new-name-hint-spoken = Gib den Namen ein und drücke dann die Eingabetaste, um die Bibliothek zu erstellen.
settings-libraries-cancel = Abbrechen
settings-libraries-create-library = Bibliothek erstellen …
settings-libraries-import-from-calibre = Aus calibre importieren …
settings-libraries-libraries = Bibliotheken
settings-libraries-storage = Speicher
settings-libraries-app-keeps-every-change-log = { -brand-name } hält jede Änderung in einem Protokoll fest, damit andere Geräte aufholen können. Ein entferntes Buch bleibt mit seinen Dateien im Protokoll, bis du den Speicherplatz seiner Bibliothek freigibst.
settings-libraries-compact-deletes-removed-books = Klicke oben in der Zeile einer Bibliothek auf „Platz freigeben“. Dabei werden die entfernten Bücher endgültig gelöscht. Die anderen Bücher, Markierungen und Notizen bleiben.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Lesedienste
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = Die Synchronisierung mit einem Lesedienst läuft über die Ansicht „Synchronisierung“, unter „Lesedienste“.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Befehlszeile
settings-command-line-intro = Mit readwyn-cli verwendest du deine Bibliotheken im Terminal, oder ein KI-Agent verwendet sie.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Installieren …
# The spoken name of the button "Install…".
settings-command-line-install-spoken = readwyn-cli installieren …
# The button while the password dialog of macOS is open.
settings-command-line-installing = Wird installiert …
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = „Installieren“ legt readwyn-cli in { $folder } ab, damit das Terminal es über seinen Namen findet. macOS fragt nach deinem Passwort.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } ist ein anderes Programm. „Installieren“ ersetzt es.
# The line of the group when the link leads to this app.
settings-command-line-installed = Installiert. Gib im Terminal readwyn-cli help ein, um die Befehle zu sehen.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Befehl kopieren
settings-command-line-copied = Kopiert
settings-command-line-copy-note = Führe diesen Befehl im Terminal aus, damit das Terminal readwyn-cli über seinen Namen findet.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli liest Bücher in deinem Ordner „Downloads“. Füge einen Ordner hinzu, damit es die Dateien darin lesen und schreiben kann.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Ordner hinzufügen …
settings-command-line-allow-folder = Erlauben
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Entfernen
settings-command-line-remove-folder-spoken = { $folder } entfernen
settings-libraries-disconnect = Trennen …
settings-libraries-allow-access-browser-then-click = Erlaube den Zugriff im Browser und klicke dann auf „Verbindung abschließen“.
settings-libraries-finish-connecting = Verbindung abschließen
settings-libraries-not-connected = Nicht verbunden
settings-libraries-connect = Verbinden …
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Braucht einen Entwicklerschlüssel
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Schlüssel hinzufügen …
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Entwicklerschlüssel …

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Entwicklerschlüssel für { $service }
settings-service-key-intro = { $service } vergibt keine neuen Entwicklerschlüssel. Wenn du einen Schlüssel und sein Secret hast, synchronisiert { -brand-name } damit dein Konto bei { $service }.
# The label of the field of the key.
settings-service-key-key = Schlüssel
# The label of the field of the secret of the key.
settings-service-key-secret = Secret
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } prüft den Schlüssel bei { $service } und speichert ihn im Schlüsselbund dieses Macs.
   *[other] { -brand-name } prüft den Schlüssel bei { $service } und speichert ihn im Passwortspeicher dieses Computers.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } prüft den Schlüssel bei { $service } und speichert ihn auf { $name }.
# The note of a connected account.
settings-service-key-disconnects = Dein Konto bei { $service } ist mit dem verwendeten Schlüssel verbunden. Ein anderer Schlüssel trennt diese Verbindung: Verbinde dich nach dem Speichern erneut.
settings-service-key-remove = Schlüssel entfernen
settings-service-key-cancel = Abbrechen
settings-service-key-save = Speichern
# The button Save while the app checks the key with the service.
settings-service-key-checking = Wird geprüft …

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Größe
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = Die Größe jeder Bibliothek
settings-library3d-look-speed = Blickgeschwindigkeit
settings-library3d-slower = Langsamer
settings-library3d-faster = Schneller
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Fortbewegung
settings-library3d-materials = Materialien
settings-library3d-changes-apply-right-away = Änderungen gelten sofort.
settings-library3d-remove = Entfernen …
settings-library3d-stop = Stoppen
settings-library3d-automatic-chooses-space-from-number = „Automatisch“ wählt die Größe nach der Anzahl der Bücher. Du kannst die Größe erhöhen, aber nicht verringern: Jedes Buch hat immer seinen Platz.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …denn das wachsende Gute in der Welt hängt zum Teil von unhistorischen Taten ab; und dass es um dich und mich nicht so schlimm steht, wie es hätte kommen können, verdanken wir zur Hälfte den vielen, die treu ein verborgenes Leben führten und in unbesuchten Gräbern ruhen.
settings-reading-text = Text
settings-reading-two-pages-when-window-wide = Zwei Seiten, wenn das Fenster breit ist
settings-reading-side-by-side-from-1000 = Nebeneinander ab 1000 px, wie ein offenes Buch.
settings-reading-always-one-page = Immer eine Seite
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Seiten
settings-reading-turning-pages = Umblättern
settings-reading-animation = Umblättern
settings-reading-slide-cover-fade-curl-flip = Schieben, Überdecken, Überblenden, Einrollen, Wenden oder Keine
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = „Weniger Bewegung“ ist aktiviert: Seiten werden überblendet.
settings-reading-turn-page-click-its-left = Mit einem Klick links oder rechts auf die Seite umblättern
settings-reading-look-up = Nachschlagen
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = Das erste Wörterbuch, das das Wort enthält
settings-reading-speak = Anhören
settings-reading-one-voice-each-language = Eine Stimme für jede Sprache
settings-reading-font = Schrift
settings-reading-size = Größe
settings-reading-line-spacing = Zeilenabstand
settings-reading-margins = Ränder
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Textgröße in Punkt
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } von { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Seitenfarbe
settings-reading-look-speed = Blickgeschwindigkeit
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Schritt { $stop } von { $count }, von langsamer zu schneller
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Bereit
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = Die Pfeiltasten nach oben und nach unten verschieben das Wörterbuch in der Liste
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Bereit
settings-reading-remove = Entfernen …
settings-reading-stop = Stoppen

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Ändern …
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Stimmen …
settings-speak-another-language = Andere Sprache …
settings-speak-open-spoken-content-settings = Einstellungen für „Gesprochene Inhalte“ öffnen
settings-speak-stop = Stoppen
settings-speak-remove = Entfernen …
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = Die natürlichen Stimmen

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Bisher wurde kein E-⁠Reader synchronisiert. Verbinde einen Kobo oder einen Kindle mit einem USB-Kabel, um ihn zu synchronisieren.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } ist verbunden. Das Gerät erscheint hier nach der ersten Synchronisierung oder dem ersten Senden eines Buchs.
settings-ereaders-connected = ● Verbunden
settings-ereaders-rename = Umbenennen …
settings-ereaders-forget = Vergessen …
settings-ereaders-your-e-readers = Deine E-⁠Reader
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = „Synchronisierung“ mit der Anzahl der Änderungen anzeigen
settings-ereaders-stay-where-i-am = Bleiben, wo ich bin
settings-ereaders-sidebar-still-shows-device-its = Die Seitenleiste zeigt weiterhin das Gerät und seine Änderungen.
settings-ereaders-when-e-reader-connects = Wenn sich ein E-⁠Reader verbindet
settings-ereaders-sending-books = Bücher senden
settings-ereaders-convert-epub-kepub-kobo-e = EPUB beim Senden in KEPUB konvertieren
settings-ereaders-same-text-kobos-page-numbers = Derselbe Text, mit den Seitenzahlen und der Lesestatistik von Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Kindle-Bücher senden als
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Bücher
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Der Kindle zeigt sie unter „Bücher“.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Der Kindle zeigt das Cover aus der Buchdatei.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Persönliche Dokumente
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Der Kindle zeigt sie unter „Dokumente“.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Der Kindle zeigt das Cover aus der Buchdatei.
settings-ereaders-syncing = Synchronisierung
settings-ereaders-defaults-each-review-can-change = Standardwerte; jede Prüfung kann sie ändern
settings-ereaders-merge-highlights-notes-words-instead = Markierungen, Notizen und Wörter zusammenführen
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Bei „Aus“ werden sie ersetzt, sodass jedes Buch im Ziel am Ende genau der Quelle entspricht.
settings-ereaders-keep-finished-books = Ausgelesene Bücher behalten
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Gerät → { -brand-name } ändert den Status, den Fortschritt und die Lesezeit eines Buchs nicht, das in { -brand-name } zu 100 % gelesen ist.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Bei „Aus“ werden sie ersetzt, sodass jedes Buch im Ziel am Ende genau der Quelle entspricht.
settings-ereaders-backups = Sicherungen
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Bevor eine Synchronisierung auf einen E-⁠Reader schreibt oder das Senden eines Buchs die Datenbank eines Kobo ändert, speichert { -brand-name } auf diesem Mac eine Kopie jeder Datei, die der Schreibvorgang ändert.
   *[other] Bevor eine Synchronisierung auf einen E-⁠Reader schreibt oder das Senden eines Buchs die Datenbank eines Kobo ändert, speichert { -brand-name } auf diesem Computer eine Kopie jeder Datei, die der Schreibvorgang ändert.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Sicherungen im Finder anzeigen
    [windows] Sicherungen im Datei-Explorer anzeigen
   *[other] Sicherungsordner anzeigen
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Nicht verbunden. Verbinde ihn, um eine Sicherung wiederherzustellen.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Andere { $maker }-Sicherungen
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Die Kobo-Datenbank
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 Datei: { $names }
   *[other] { $count } Dateien: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } und { $more } weitere
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Alle { $count } Sicherungen anzeigen
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Wiederherstellen …
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Sicherung ({ $time }) auf { $device } wiederherstellen …
# The button while its restore runs.
settings-ereaders-restoring = Wird wiederhergestellt …
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Verbinde { $device }, um diese Sicherung wiederherzustellen.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Verbinde den { $maker } dieser Sicherung, um sie wiederherzustellen.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Verbinde nur einen { $maker }, um diese Sicherung wiederherzustellen.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } ist verbunden, aber { -brand-name } kann das Gerät gerade nicht lesen. Öffne die Synchronisierung, um den Grund zu sehen.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Sicherung ({ $time }) auf { $device } wiederherstellen?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = Die Datenbank der Sicherung ersetzt die Datenbank auf { $device }: Der Kobo verliert den Lesefortschritt, die Markierungen und die Notizen, die er nach der Sicherung bekommen hat. { -brand-name } speichert die Datenbank des Kobo zuerst in einer neuen Sicherung, oben in dieser Liste. Um die Wiederherstellung rückgängig zu machen, stelle diese Sicherung wieder her.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = Die Sicherung schreibt ihre Dateien zurück auf { $device }: { $files }. Der { $maker } verliert den Lesefortschritt, die Markierungen und die Notizen in diesen Dateien, die er nach der Sicherung bekommen hat. { -brand-name } speichert die Dateien, die die Wiederherstellung ersetzt, zuerst in einer neuen Sicherung, oben in dieser Liste. Um die Wiederherstellung rückgängig zu machen, stelle diese Sicherung wieder her.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Um die Lesedaten in { -brand-name } zu behalten, synchronisiere zuerst Gerät → { -brand-name }.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Erst synchronisieren, dann wiederherstellen
settings-ereaders-restore-now = Ohne Synchronisierung wiederherstellen
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Wiederherstellen
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Die Sicherung ({ $time }) ist auf { $device } wiederhergestellt. Die Sicherung ({ $new }) enthält, was die Wiederherstellung ersetzt hat: Stelle sie wieder her, um die Wiederherstellung rückgängig zu machen.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } hatte die Dateien der Sicherung ({ $time }) schon. Nichts hat sich geändert.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name }-Server
settings-devices-show-libraries-from = Bibliotheken anzeigen von
settings-devices-your-access = Dein Zugriff
settings-devices-offline-books = Offline-Bücher
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Aus, solange dieser Mac die Bibliotheken eines anderen Geräts anzeigt.
   *[other] Aus, solange dieser Computer die Bibliotheken eines anderen Geräts anzeigt.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] Der Server teilt die Bibliotheken dieses Macs. Wähle oben „Dieser Mac“, um ihn zu aktivieren und Geräte zu koppeln.
   *[other] Der Server teilt die Bibliotheken dieses Computers. Wähle oben „Dieser Computer“, um ihn zu aktivieren und Geräte zu koppeln.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Ein. Andere Geräte können die Bibliotheken dieses Macs weiterhin öffnen.
   *[other] Ein. Andere Geräte können die Bibliotheken dieses Computers weiterhin öffnen.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] Der Server teilt die Bibliotheken dieses Macs. Wähle oben „Dieser Mac“, um ihn zu deaktivieren oder Geräte zu koppeln.
   *[other] Der Server teilt die Bibliotheken dieses Computers. Wähle oben „Dieser Computer“, um ihn zu deaktivieren oder Geräte zu koppeln.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Netzwerk
settings-devices-paired-devices = Gekoppelte Geräte
settings-devices-reader-apps = Lese-Apps
settings-devices-while-server-shows-who-connected = Solange der Server aktiv ist. Er zeigt, wer verbunden ist, und lässt dich ein Gerät koppeln.
settings-devices-loading = Wird geladen …
settings-devices-on = Ein
settings-devices-off = Aus
settings-devices-no-other-device-can-open = { $system ->
    [mac] Kein anderes Gerät kann die Bibliotheken dieses Macs öffnen. Aktiviere den Server, um sie mit Geräten zu teilen, die du koppelst.
   *[other] Kein anderes Gerät kann die Bibliotheken dieses Computers öffnen. Aktiviere den Server, um sie mit Geräten zu teilen, die du koppelst.
}
settings-devices-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
settings-devices-another-device = Anderes Gerät
settings-devices-address = Adresse
settings-devices-connect = Verbinden
settings-devices-pair = Koppeln
settings-devices-choose-allow-there-notification-settings = Wähle dort „Erlauben“, in der Mitteilung oder unter „Einstellungen › Andere Geräte“.
settings-devices-pairing-number = Kopplungsnummer
settings-devices-cancel = Abbrechen
settings-devices-try-again = Erneut versuchen
settings-devices-disconnect = Trennen …
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Alle entfernen …
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Port für Geräte
settings-devices-turn-app-server-let-other = Aktiviere den { -brand-name }-Server, damit sich andere Geräte verbinden können.
settings-devices-devices-below-connect-again-when = Die Geräte unten verbinden sich erneut, wenn er aktiv ist.
settings-devices-turn-on = Aktivieren
settings-devices-deny = Ablehnen
settings-devices-allow = Erlauben
settings-devices-no-device-paired-yet = Noch ist kein Gerät gekoppelt.
settings-devices-pair-a-device = Gerät koppeln …
settings-devices-remove = Entfernen …
settings-devices-copy = Kopieren
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Dieser Mac nimmt nur Verbindungen von sich selbst an. Wähle zuerst unter „Netzwerk“ ein Netzwerk.
   *[other] Dieser Computer nimmt nur Verbindungen von sich selbst an. Wähle zuerst unter „Netzwerk“ ein Netzwerk.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Gilt einmal, für die nächsten 10 Minuten, auch nachdem du auf „Fertig“ geklickt hast.
settings-devices-new-code = Neuer Code
settings-devices-pair-a-device-2 = Gerät koppeln
settings-devices-other-device-connect-then-code = Öffne auf dem anderen Gerät „{ -brand-name } › Einstellungen › Andere Geräte“, wähle „Anderes Gerät“, gib die Adresse ein und klicke auf „Verbinden“. Gib dann den Code ein.
settings-devices-code = Code
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Zugriff
settings-devices-done = Fertig

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Wird geladen …
settings-reader-apps-share-reader-apps-opds = Mit Lese-Apps teilen (OPDS)
settings-reader-apps-address = Adresse
settings-reader-apps-copy = Kopieren
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Port des Katalogs
settings-reader-apps-other-names = Andere Namen
settings-reader-apps-other-names-example = Zum Beispiel: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Für eine Lese-App, die diesen Mac unter einem anderen Namen erreicht, zum Beispiel unter einem Namen von deinem Router. Trenne die Namen mit Kommas. Die Adresse und der .local-Name dieses Macs funktionieren immer.
   *[other] Für eine Lese-App, die diesen Computer unter einem anderen Namen erreicht, zum Beispiel unter einem Namen von deinem Router. Trenne die Namen mit Kommas. Die Adresse und der .local-Name dieses Computers funktionieren immer.
}
settings-reader-apps-no-reader-apps-yet-add = Noch keine Lese-Apps. Füge eine hinzu, um ihren Benutzernamen und ihr Passwort zu erhalten.
settings-reader-apps-add-a-reader-app = Lese-App hinzufügen …
settings-reader-apps-currently-reading = Aktuelle Lektüre
settings-reader-apps-remove = Entfernen …
settings-reader-apps-name = Name
settings-reader-apps-name-helps-you-tell-reader = Der Name hilft dir, die Lese-Apps zu unterscheiden.
settings-reader-apps-show-currently-reading = „Aktuelle Lektüre“ anzeigen
settings-reader-apps-reader-app-also-lists-books = Die Lese-App zeigt auch die Bücher, die du gerade liest. Sie erhält nie deinen Fortschritt, deine Bewertungen oder deine Rezensionen.
settings-reader-apps-add = Hinzufügen
settings-reader-apps-cancel = Abbrechen
settings-reader-apps-add-a-reader-app-2 = Lese-App hinzufügen
settings-reader-apps-app-makes-user-name-password = { -brand-name } erstellt einen Benutzernamen und ein Passwort für eine Lese-App. Entferne die App hier, um ihren Zugriff sofort zu beenden.
settings-reader-apps-catalogue-off-turn-share-reader = Der Katalog ist deaktiviert. Aktiviere zuerst „Mit Lese-Apps teilen“.
settings-reader-apps-user-name = Benutzername
settings-reader-apps-password = Passwort
settings-reader-apps-shows-only-now-if-you = Wird nur jetzt angezeigt. Wenn du es verlierst, entferne die Lese-App und füge sie erneut hinzu.
settings-reader-apps-done = Fertig
settings-reader-apps-reader-app-add-opds-catalogue = Füge in der Lese-App einen OPDS-Katalog hinzu und gib ein:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Erscheinungsbild
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = Die Sprache der App und die Schriften für die Sprachen deiner Bücher.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Design, Akzentfarbe und die Bibliothek: Fortschritt unter den Covern, Anzahl in der Seitenleiste und größere Cover.
settings-state-reading = Lesen
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Text, Seiten, Umblättern, Nachschlagen und „Anhören“ mit den Stimmen, die Bücher vorlesen. Für eine andere Seitenfarbe öffne ein Buch und wähle sie unter „Text“.
settings-state-accessibility = Bedienungshilfen
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Größerer Text, leicht lesbare Bücher, stärkerer Kontrast, Formen, weniger Bewegung und die akustischen Hinweise der 3D-Bibliothek.
settings-state-libraries = Bibliotheken
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Bibliotheken umbenennen und öffnen, ihren Speicherplatz auf dem Datenträger freigeben, Bibliotheken erstellen und löschen, ihre Ordner anzeigen und aus calibre importieren.
settings-state-3d-library = 3D-Bibliothek
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = Die Größe jeder Bibliothek, Blickgeschwindigkeit, Fortbewegung und Materialien. Die akustischen Hinweise sind unter „Bedienungshilfen“.
settings-state-e-readers = E-⁠Reader
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = E-⁠Reader umbenennen oder vergessen, was passiert, wenn sich ein E-⁠Reader verbindet, Bücher senden, die Standardwerte der Synchronisierung und Sicherungen.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Lesedienste
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Goodreads verbinden oder trennen und den Entwicklerschlüssel dafür verwalten. Die Synchronisierung läuft über die Ansicht „Synchronisierung“.
settings-state-other-devices = Andere Geräte
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = Die Bibliotheken eines anderen Computers, das Koppeln, der { -brand-name }-Server dieses Computers und Lese-Apps.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Menüleiste
    [windows] Infobereich
   *[other] Systemabschnitt
}
settings-state-tray-option = { $system ->
    [mac] Symbol von { -brand-name } in der Menüleiste anzeigen
    [windows] Symbol von { -brand-name } im Infobereich anzeigen
   *[other] Symbol von { -brand-name } im Systemabschnitt anzeigen
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] Das Symbol in der Menüleiste ist ausgeblendet. Um es wieder einzublenden, aktiviere „Symbol von { -brand-name } in der Menüleiste anzeigen“.
    [windows] Das Symbol im Infobereich ist ausgeblendet. Um es wieder einzublenden, aktiviere „Symbol von { -brand-name } im Infobereich anzeigen“.
   *[other] Das Symbol im Systemabschnitt ist ausgeblendet. Um es wieder einzublenden, aktiviere „Symbol von { -brand-name } im Systemabschnitt anzeigen“.
}
settings-state-colours-main-button-current-place = Färbt die Hauptschaltfläche, den aktuellen Ort und den Fortschritt.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Färbt die Hauptschaltfläche, den aktuellen Ort, den Fortschritt und das App-Symbol im Dock.
settings-state-how-far-view-turns-when = Wie weit sich die Ansicht dreht, wenn du die Maus oder einen Finger auf dem Touchpad bewegst, während der Zeiger gesperrt ist.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Wie weit sich die Ansicht dreht, wenn du die Maus oder einen Finger auf dem Trackpad bewegst, während der Zeiger gesperrt ist.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Wenn „Bewegung reduzieren“ unter „Systemeinstellungen › Bedienungshilfen › Anzeige“ aktiviert ist, wird das Gleiten zu einem Buch ein kurzes Überblenden.
    [windows] Wenn „Animationseffekte“ in den Einstellungen deaktiviert ist, wird das Gleiten zu einem Buch ein kurzes Überblenden.
   *[other] Wenn die Animationen in den Einstellungen des Desktops deaktiviert sind, wird das Gleiten zu einem Buch ein kurzes Überblenden.
}
settings-state-nothing-to-free = Nichts freizugeben
settings-state-never-compacted = nie freigegeben
settings-state-on-this-mac-2 = { $system ->
    [mac] Auf diesem Mac
   *[other] Auf diesem Computer
}
settings-state-not-on-this-mac = { $system ->
    [mac] Nicht auf diesem Mac
   *[other] Nicht auf diesem Computer
}
settings-state-off = Aus
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Andere Geräte können die Bibliotheken dieses Macs öffnen. Der Server läuft weiter, wenn du { -brand-name } beendest, und startet bei der Anmeldung.
   *[other] Andere Geräte können die Bibliotheken dieses Computers öffnen. Der Server läuft weiter, wenn du { -brand-name } beendest, und startet bei der Anmeldung.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Andere Geräte können die Bibliotheken dieses Macs öffnen, solange { -brand-name } geöffnet ist. Deaktiviere den { -brand-name }-Server und aktiviere ihn wieder, damit er weiterläuft, wenn du die App beendest.
   *[other] Andere Geräte können die Bibliotheken dieses Computers öffnen, solange { -brand-name } geöffnet ist. Deaktiviere den { -brand-name }-Server und aktiviere ihn wieder, damit er weiterläuft, wenn du die App beendest.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Nur dieser Mac kann den Server jetzt erreichen. Um die Bibliotheken mit einem anderen Gerät zu teilen, wähle unter „Netzwerk“ das Netzwerk dieses Macs.
   *[other] Nur dieser Computer kann den Server jetzt erreichen. Um die Bibliotheken mit einem anderen Gerät zu teilen, wähle unter „Netzwerk“ das Netzwerk dieses Computers.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] Das Teilen ist pausiert: Dieser Mac ist in einem Netzwerk, in dem du nicht teilst. Andere Geräte in diesem Netzwerk können ihn nicht erreichen.
   *[other] Das Teilen ist pausiert: Dieser Computer ist in einem Netzwerk, in dem du nicht teilst. Andere Geräte in diesem Netzwerk können ihn nicht erreichen.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = In diesem Netzwerk teilen
settings-state-connected = Verbunden
settings-state-never-connected = Nie verbunden
settings-state-1-week-ago = vor 1 Woche
settings-state-just-now = Gerade eben
settings-state-no-code-is-open = Es ist kein Code offen.
settings-state-waiting-other-device = Warten auf das andere Gerät …
settings-state-no-libraries-yet = Noch keine Bibliotheken
settings-state-shelves-ratings-reviews-progress-dates = Regale, Bewertungen, Rezensionen und Lesezeiträume
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Das Gerät kann diese Bibliotheken erst wieder öffnen, wenn es erneut gekoppelt ist. Was es gespeichert hat, bleibt hier.
settings-state-remove-device = Gerät entfernen
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Die Lese-App kann den Katalog nicht mehr öffnen. Die Bücher, die sie heruntergeladen hat, bleiben auf dem Gerät.
settings-state-remove-reader-app = Lese-App entfernen
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Die Synchronisierungen und Optionen des E-⁠Readers werden entfernt. Seine Bücher, Markierungen und Lesedaten bleiben in deinen Bibliotheken. Bei der nächsten Synchronisierung wird er wieder hinzugefügt.
settings-state-forget-e-reader = E-⁠Reader vergessen
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Das Wörterbuch wird von diesem Mac entfernt. Du kannst es erneut herunterladen.
   *[other] Das Wörterbuch wird von diesem Computer entfernt. Du kannst es erneut herunterladen.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Entfernen
settings-state-disconnect = Trennen
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Dieser Mac zeigt wieder seine eigenen Bibliotheken. Um dich erneut zu verbinden, gib die Adresse des Geräts ein.
   *[other] Dieser Computer zeigt wieder seine eigenen Bibliotheken. Um dich erneut zu verbinden, gib die Adresse des Geräts ein.
}
settings-state-forget = Vergessen
settings-state-remove-all-offline-books = Alle Offline-Bücher entfernen?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Alle entfernen
settings-state-remove-materials-3d-library = Materialien der 3D-Bibliothek entfernen?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Bibliothek löschen
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = Sie enthält keine Bücher. Das kann nicht widerrufen werden.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = Die einzige Bibliothek kann nicht gelöscht werden. Erstelle zuerst eine andere Bibliothek.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Warte, bis der Vorgang dieser Bibliothek beendet ist.
settings-state-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
settings-state-wood-plaster-furniture-3d-libraries = Das Holz, der Putz und die Möbel deiner 3D-Bibliotheken. Eine größere Bibliothek lädt nur herunter, was sie hinzufügt.
settings-state-not-downloaded-3d-library-asks = Nicht heruntergeladen. Die 3D-Bibliothek fragt, wenn du sie öffnest.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Nur dieser Mac
   *[other] Nur dieser Computer
}
settings-devices-all-networks = Alle Netzwerke
settings-devices-port-number-from-1-65535 = Der Port ist eine Zahl von 1 bis 65535.
settings-devices-read-from-device-that-keeps = Lies von einem Gerät, das deine Bibliotheken bereithält. Die Bibliotheken hier bleiben unverändert.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Lies von einem Gerät, das deine Bibliotheken bereithält. Der { -brand-name }-Server muss dafür nicht aktiviert sein.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Wird gestartet …
settings-devices-stopping = Wird gestoppt …

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Lese-Apps wie KOReader, Thorium oder Moon+ Reader können die Bibliotheken dieses Macs durchstöbern und Bücher herunterladen. Sie ändern nichts.
   *[other] Lese-Apps wie KOReader, Thorium oder Moon+ Reader können die Bibliotheken dieses Computers durchstöbern und Bücher herunterladen. Sie ändern nichts.
}
settings-reader-apps-turn-app-server-share-reader = Aktiviere den { -brand-name }-Server, um mit Lese-Apps zu teilen.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Herunterladen
settings-reading-try-again = Erneut versuchen

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = { $name } verschieben

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Schrift: { $font }
settings-reading-page-turn-spoken = Animation beim Umblättern: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = Die Animation beim Umblättern und das Umblättern mit einem Klick links oder rechts auf die Seite.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = Der Standardwert für jeden E-⁠Reader. „Optionen für dieses Gerät“ in der Ansicht „Synchronisierung“ eines E-⁠Readers ändert ihn für diesen E-⁠Reader.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } von { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } von { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Für eine Spalte, die scrollt, öffne ein Buch und wähle unter „Text“, „Anpassen“, „Layout“ die Ansicht „Scrollen“.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Nebeneinander, wie ein offenes Buch.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Eine Stimme für jede Sprache.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } schlägt ein Wort im ersten Wörterbuch der Liste nach, das es enthält.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Jetzt geöffnet. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Jetzt geöffnet. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, verbunden. { $line }.
settings-reading-remove-spoken = { $name } entfernen …
settings-reading-stop-spoken = Download von { $name } stoppen
settings-reading-download-spoken = { $name } herunterladen
settings-reading-try-again-spoken = Download von { $name } erneut versuchen
settings-speak-change-spoken = Stimme für { $language } ändern …
settings-speak-play-sample = Hörprobe der Stimme für { $language } wiedergeben
settings-speak-stop-sample = Hörprobe der Stimme für { $language } stoppen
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
settings-libraries-open-spoken = { $name } öffnen
settings-libraries-rename-spoken = { $name } umbenennen …
settings-libraries-compact-spoken = Platz in { $name } freigeben
settings-libraries-delete-spoken = { $name } löschen …
settings-libraries-stop-spoken = Freigabe von Speicherplatz in { $name } stoppen
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] { $name } im Finder anzeigen
   *[other] Ordner von { $name } anzeigen
}
settings-libraries-disconnect-spoken = Verbindung mit { $name } trennen …
settings-libraries-connect-spoken = Mit { $name } verbinden …
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Größe der 3D-Bibliothek von { $name }: { $tier }
settings-ereaders-rename-spoken = { $name } umbenennen …
settings-ereaders-forget-spoken = { $name } vergessen …
settings-devices-listen-on-spoken = Netzwerk: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Zugriff von { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Zugriff von { $name }
settings-devices-deny-spoken = { $name } ablehnen
settings-devices-allow-spoken = { $name } erlauben
settings-devices-remove-spoken = { $name } entfernen …
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Verbindung mit { $name } trennen …
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Kopplungscode
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Sechs Ziffern. Die Kopplung startet nach der sechsten Ziffer.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Leer. Zum Beispiel { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Wenn das andere Gerät den Kopplungscode anfordert, folgt er als Nächstes.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Verbunden
settings-devices-unreachable-spoken = Nicht erreichbar

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Dieser Mac:{ "\u00A0" }
   *[other] Dieser Computer:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }möchte sich verbinden

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 Bibliothek
   *[other] { $shown } Bibliotheken
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · auf „{ $volume }“
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } freizugeben
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = zuletzt freigegeben: { $date }
settings-state-compacting = Platz wird freigegeben · { $percent } %
# A day in a line, in lower case.
settings-state-today = heute
settings-state-yesterday = gestern
settings-state-days-ago = vor { $days } Tagen
settings-state-weeks-ago = vor { $weeks } Wochen
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Zuletzt verbunden: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · zuletzt synchronisiert am { $date }
settings-state-ereader-since = { $books } · synchronisiert seit { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } auf diesem Mac
   *[other] { $size } auf diesem Computer
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = aktualisiert: { $date }
settings-state-kept = { $size } gespeichert. Der Download wird dort fortgesetzt.
settings-state-offline-size = Etwa { $size } für die Offline-Nutzung
settings-state-getting-ready = Wird vorbereitet · { $percent } %
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Neuer Versuch …
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } Die bisherigen { $size } bleiben erhalten.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } von { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Läuft · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Läuft. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Auf { $name }
settings-state-connected-scope = Verbunden · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = „{ $name }“ entfernen?
settings-state-forget-quoted-title = „{ $name }“ vergessen?
settings-state-remove-title = { $name } entfernen?
settings-state-dictionary-leaves = { $system ->
    [mac] { $size } werden auf diesem Mac frei. Du kannst das Wörterbuch erneut herunterladen.
   *[other] { $size } werden auf diesem Computer frei. Du kannst das Wörterbuch erneut herunterladen.
}
settings-state-voices-leave = { $system ->
    [mac] { $size } werden auf diesem Mac frei. Du kannst die Stimmen erneut herunterladen.
   *[other] { $size } werden auf diesem Computer frei. Du kannst die Stimmen erneut herunterladen.
}
settings-state-disconnect-service-title = Verbindung mit { $name } trennen?
settings-state-disconnect-service = { -brand-name } beendet die Synchronisierung mit { $name }. Deine Bücher und ihre Lesedaten bleiben.
settings-state-disconnect-title = Verbindung mit „{ $name }“ trennen?
settings-state-forget-server = { $system ->
    [mac] Dieser Mac vergisst den Schlüssel von { $name }. Kopple erneut, um die Bibliotheken dort zu verwenden. Tu das nur, wenn { $name } einen neuen Schlüssel erhalten hat, zum Beispiel nach einer Neuinstallation.
   *[other] Dieser Computer vergisst den Schlüssel von { $name }. Kopple erneut, um die Bibliotheken dort zu verwenden. Tu das nur, wenn { $name } einen neuen Schlüssel erhalten hat, zum Beispiel nach einer Neuinstallation.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Offline vorgenommene Änderungen gehen trotzdem an { $name }, sobald das Gerät wieder erreichbar ist.
settings-state-materials-leave = { $system ->
    [mac] { $size } werden auf diesem Mac frei. Die 3D-Bibliothek fragt erneut, wenn sie die Materialien braucht.
   *[other] { $size } werden auf diesem Computer frei. Die 3D-Bibliothek fragt erneut, wenn sie die Materialien braucht.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Zurücksetzen …
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Zurücksetzen
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Einstellungen des { -brand-name }-Servers zurücksetzen?
settings-state-reset-server-settings = Der { -brand-name }-Server erhält die Standardeinstellungen: Er ist aus, und andere Geräte können sich erst verbinden, wenn du ihn aktivierst. Die gekoppelten Geräte und die Lese-Apps bleiben. { -brand-name } behält die alte Datei unter einem neuen Namen im selben Ordner.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Schlüssel dieses Servers zurücksetzen?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } erstellt einen neuen Schlüssel für diesen Mac. Danach lehnt jedes gekoppelte Gerät diesen Mac ab: Wähle auf jedem Gerät „Vergessen“ und kopple es erneut. Die Lese-Apps bleiben. { -brand-name } behält den alten Schlüssel unter einem neuen Namen.
   *[other] { -brand-name } erstellt einen neuen Schlüssel für diesen Computer. Danach lehnt jedes gekoppelte Gerät diesen Computer ab: Wähle auf jedem Gerät „Vergessen“ und kopple es erneut. Die Lese-Apps bleiben. { -brand-name } behält den alten Schlüssel unter einem neuen Namen.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Zugriff auf deine Ordner zurücksetzen?
settings-state-reset-folder-access = { -brand-name } vergisst die Ordner, die calibre-Bibliotheken und die E-⁠Reader, die du erlaubt hast. Wähle jedes davon erneut aus, wenn { -brand-name } danach fragt. { -brand-name } behält die alte Datei unter einem neuen Namen im selben Ordner.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = „{ $name }“ löschen?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] { $books } dieser Bibliothek wird auf jedem Gerät endgültig gelöscht, mit seinen Markierungen, Notizen und seinem Fortschritt. Dadurch werden { $size } frei. Das kann nicht widerrufen werden.
   *[other] { $books } dieser Bibliothek werden auf jedem Gerät endgültig gelöscht, mit ihren Markierungen, Notizen und ihrem Fortschritt. Dadurch werden { $size } frei. Das kann nicht widerrufen werden.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = { $name } verschieben

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Festgelegt auf dem Gerät { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] { $name } gefunden. Das Gerät muss diesen Mac zuerst kennen.
   *[other] { $name } gefunden. Das Gerät muss diesen Computer zuerst kennen.
}
settings-devices-forget-device = { $name } vergessen …
settings-devices-ask-to-pair = { $system ->
    [mac] Stattdessen { $name } bitten, diesem Mac den Zugriff zu erlauben
   *[other] Stattdessen { $name } bitten, diesem Computer den Zugriff zu erlauben
}
settings-devices-waiting-for = Warten auf { $name }
settings-devices-unreachable-at = Nicht erreichbar · { $address }
settings-devices-connected-at = Verbunden · { $address }
settings-devices-asked = Du hast { $access } bei { $name } angefordert. Die Antwort kommt von dort.
settings-devices-offline-note = Aktiviere „Offline verfügbar“ im Menü „…“ eines Buchs. Fortschritt, Markierungen und Notizen, die offline entstehen, gehen an { $name }, sobald das Gerät wieder erreichbar ist.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }fordert { $access } an
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Derzeit: { $level } · { $when }
settings-devices-paired = { $name } ist gekoppelt.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } möchte sich verbinden. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Kopplungsnummer { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } fordert { $access } an. { $when }. Zugriff derzeit: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Dein Zugriff: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } ist gekoppelt und hat { $access }.
settings-devices-answer-not-paired-spoken = { $name } ist nicht gekoppelt.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } hat jetzt { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } behält { $access }.
