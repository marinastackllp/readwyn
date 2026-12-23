## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Bibliothek
window-place-notebook = Notizbuch
window-place-stats = Statistik
window-place-health = Aufräumen
window-place-sync = Synchronisierung
window-place-settings = Einstellungen
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Bibliothek, 1 Buch
   *[other] Bibliothek, { $shown } Bücher
}
window-place-notebook-spoken = { $count ->
    [one] Notizbuch, 1 Markierung
   *[other] Notizbuch, { $shown } Markierungen
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 Wort
   *[other] { $shown } Wörter
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = „Meine Wörter“ und deine Notizen zu den Büchern
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 Buch ausgelesen. Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
   *[other] { $count } Bücher ausgelesen. Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 Buch · Jahr ansehen
   *[other] { $count } Bücher · Jahr ansehen
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Dein Jahr ansehen
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: „Gerät auswerfen“, die Optionen dieses Geräts und die Prüfung seiner Änderungen.
window-place-health-spoken = { $count ->
    [one] Aufräumen, 1 Befund
   *[other] Aufräumen, { $shown } Befunde
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Seitenleiste einblenden
window-sidebar = Seitenleiste
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Titel, Autoren, Reihen suchen
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Titel, Autoren, Reihen suchen
window-shelf-name-placeholder = Neues Regal
window-find-author-placeholder = Autor suchen
window-find-tag-placeholder = Tag suchen
window-review-placeholder = Wie fandest du das Buch?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 nennt die Tasten des Fensters.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Keine Bibliothek
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, eine Bibliothek von { $device }, Zugriff: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Zu einer anderen wechseln oder eine neue erstellen
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = Bibliothek wählen. Dein Zugriff: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotheken auf diesem Mac
   *[other] Bibliotheken auf diesem Computer
}
window-create-library = Bibliothek erstellen …
window-import-calibre = Aus calibre importieren …
window-use-libraries-here = { $system ->
    [mac] Bibliotheken auf diesem Mac verwenden
   *[other] Bibliotheken auf diesem Computer verwenden
}
window-use-libraries-other = Bibliotheken auf einem anderen Computer verwenden …
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Bibliotheken verwalten …
# The title of the device card without a device.
window-no-device = Kein Gerät
# The buttons of a request to pair.
window-pair-deny = Ablehnen
window-pair-allow = Erlauben
window-device-access = Zugriff gewähren …
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Synchronisierung öffnen
window-device-review = Änderungen prüfen
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Mehr für dieses Gerät
window-device-more-spoken = Mehr für { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Synchronisieren
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = { $name } auswerfen
window-importing-calibre = Wird aus calibre importiert
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Import aus calibre stoppen und die App beenden?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Import von { $device } stoppen und die App beenden?
window-quit-importing-text = { $count ->
    [one] Der Import stoppt nach dem aktuellen Buch. Das angekommene Buch bleibt in „{ $library }“.
   *[other] Der Import stoppt nach dem aktuellen Buch. Die { $count } angekommenen Bücher bleiben in „{ $library }“.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Importe stoppen und die App beenden?
window-quit-imports-text = Jeder Import stoppt nach seinem aktuellen Buch. Die angekommenen Bücher bleiben in ihren Bibliotheken.
window-quit-importing-keep = Weiter importieren
window-quit-importing-quit = Stoppen und beenden
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Import wird gestoppt …
window-waiting-to-send = Senden ausstehend

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Privates Lesen
# The badge of the card. It shows in capitals.
window-guest-badge = GAST
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Verbunden mit { $name }
window-guest-unreachable-line = Keine Verbindung zu { $name }
window-guest-open = Jedes Buch öffnen und lesen
window-guest-nothing-saved = Nichts wird gespeichert: kein Fortschritt, keine Markierungen, keine Bewertungen

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Fehler
window-toast-dismiss = Schließen
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Widerrufen
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } „Widerrufen“ ist in der Meldung.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Dateiauswahl wird geöffnet …
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, Bibliotheken auf { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Bibliothek wählen. Mit „Lesen“ kannst du den Lesestatus eines Buchs festlegen, deine Lesestelle behalten, markieren, Bücher offline verfügbar halten und einen Kobo synchronisieren.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Öffnet „Andere Geräte“ in den Einstellungen: die Verbindung, deinen Zugriff und „Trennen“.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. „{ $action }“ ist in der Seitenleiste: von der Suche aus dreimal { $back }.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } möchte sich verbinden, mit der Kopplungsnummer { $number }. „Erlauben“ und „Ablehnen“ sind in der Seitenleiste: { $back } führt von der Suche aus dorthin. Unter „Andere Geräte“ in den Einstellungen kannst du auch den Zugriff wählen.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Die Bibliotheken auf { $name } werden angezeigt.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = Das Fenster zeigt jetzt { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab führt von der Seitenleiste zur Suche und zu den Büchern, und { $back } führt zurück. Die Seitenleiste enthält die Bibliothek, das Notizbuch mit deinen Markierungen und „Meine Wörter“, die Statistik und die Synchronisierung mit der Prüfung eines E-⁠Readers und „Gerät auswerfen“. Die Pfeiltasten führen von Buch zu Buch, und die Eingabetaste öffnet die Buchansicht. { $menu } öffnet das Menü eines Buchs. { $search } führt zur Suche. { $add } fügt Bücher hinzu. { $settings } öffnet die Einstellungen mit den Stimmen, den E-⁠Readern und den anderen Geräten. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Auf den Tabs zeigen die Pfeiltasten nach links und rechts „Markierungen“ oder „Meine Wörter“. Tab führt zur Suche, zu den Büchern und zur Liste. In der Liste führen die Pfeiltasten nach oben und unten von Eintrag zu Eintrag. Auf einer Markierung führt die Eingabetaste zu ihren Aktionen. Auf einem Wort zeigt die Eingabetaste seinen vollständigen Eintrag, und Tab führt zu „Entfernen“. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab führt durch die Aktionen des Buchs und zu seinen Tabs, und { $back } führt zurück. Auf den Tabs zeigen die Pfeiltasten nach links und rechts „Übersicht“, „Markierungen“, „Rezension“ und „Details“. „Übersicht“ enthält die Regale des Buchs. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab führt zum nächsten Kontrollkästchen oder Abschnitt, und { $back } führt zurück. Die Leertaste hakt ein Kontrollkästchen ab oder wählt einen Chip. In einem Abschnitt mit Chips führen die Pfeiltasten nach links und rechts von Chip zu Chip. Esc schließt den Filter. F1 nennt diese Tasten erneut.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab führt durch diese Seite und dann durch die Seitenleiste, und { $back } führt zurück. Esc führt zurück zur Bibliothek. { $search } führt zur Suche. { $settings } öffnet die Einstellungen. F1 nennt diese Tasten erneut.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } konnte nicht starten
window-start-failed-text = { $reason } Beende { -brand-name } und öffne es erneut.
window-start-failed-quit = Beenden
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = Das System hat kein Fenster für { -brand-name } geöffnet.
