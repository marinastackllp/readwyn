## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Status
sync-field-progress = Fortschritt
sync-field-rating = Bewertung
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Lesezeit
# What a row of the preview does.
sync-action-add = Hinzufügen
sync-action-update = Aktualisieren
sync-action-delete = Löschen
sync-action-keep = Behalten
sync-action-set = Festlegen
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Hinzufügen
sync-change-update = Aktualisieren
sync-change-delete = Löschen
sync-change-keep = Behalten
# The thing that a change changes: "Add · Note".
sync-item-note = Notiz
sync-item-highlight = Markierung
sync-item-colour = Farbe
sync-item-date = Datum
sync-item-word = Wort
sync-item-shelf = Regal

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Modell
sync-feature-firmware = Firmwareversion
sync-feature-progress = Fortschritt
sync-feature-status = Lesestatus
sync-feature-rating = Bewertung
sync-feature-time-read = Lesezeit
sync-feature-progress-to-device = Fortschritt zum Gerät
sync-feature-reading-to-device = Lesestatus, Bewertung und Lesezeit zum Gerät
sync-feature-highlight-colours = Markierungsfarben
sync-feature-highlight-deletions = Gelöschte Markierungen
sync-feature-highlights-to-device = Markierungen und Notizen zum Gerät
sync-feature-my-words = Meine Wörter
sync-feature-my-words-to-device = Meine Wörter zum Gerät
sync-feature-collections = Regale als Sammlungen
sync-feature-collections-to-device = Regale zum Gerät
# The title of a sync in the history.
sync-record-from-device = Gerät → { -brand-name }
sync-record-to-device = { -brand-name } → Gerät
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Datei
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = Fortschritt
sync-carries-highlights = Markierungen
sync-carries-notes = Notizen
sync-carries-status = Status
sync-carries-rating = Bewertung
# How long the reader read the book.
sync-carries-time-read = Lesezeit
sync-carries-shelves = Regale
sync-carries-my-words = Meine Wörter

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Gerät → { -brand-name }
sync-rules-app-device = { -brand-name } → Gerät
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Erneut prüfen
sync-rules-review = Prüfen
sync-rules-counted-again-after-last-sync = Nach der letzten Synchronisierung neu gezählt.
sync-rules-connected = Verbunden
sync-rules-app-can-see-model-books = { -brand-name } kann das Modell und deine Bücher sehen, nachdem du den Zugriff gewährt hast.
sync-rules-not-yet-added-by-device = noch nicht vom Gerät hinzugefügt
sync-rules-not-opened = nicht geöffnet
sync-rules-on-the-sd-card = auf der SD-Karte
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Regale, Bewertungen, Rezensionen und Lesezeiträume
sync-rules-convert-epub-kepub-when-sending = EPUB beim Senden in KEPUB konvertieren
sync-rules-kobos-own-format-better-page = Das eigene Format von Kobo: bessere Seitenzahlen und Lesestatistiken. Der Text bleibt gleich.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Bücher als persönliche Dokumente senden
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Der Kindle zeigt sie unter „Dokumente“, nicht unter „Bücher“.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Ausgelesene Bücher behalten
sync-rules-device-app-leaves-out-status = Gerät → { -brand-name } ändert den Status, den Fortschritt und die Lesezeit eines Buchs nicht, das in { -brand-name } zu 100 % gelesen ist.
sync-rules-merge-highlights-notes-words = Markierungen, Notizen und Wörter zusammenführen
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Bei „Aus“ werden sie ersetzt, sodass jedes Buch im Ziel am Ende genau der Quelle entspricht.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Erlaube den Zugriff im Browser und schließe dann die Verbindung ab.
sync-rules-not-connected = Nicht verbunden
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Braucht einen Entwicklerschlüssel · Einstellungen › Lesedienste
sync-rules-connected-needs-access = Verbunden · braucht Zugriff
sync-rules-connected-up-to-date = Verbunden · aktuell
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Verbunden · beschäftigt
sync-rules-connected-in-use = Verbunden · in Verwendung
sync-rules-connected-no-permission = Verbunden · keine Berechtigung
sync-rules-connect-kobo-kindle-usb-cable = Kobo oder Kindle mit einem USB-Kabel verbinden
sync-rules-in-app = in { -brand-name }
sync-rules-on-the-device = auf dem Gerät
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Keine
sync-rules-no-note = Keine Notiz
sync-rules-a-shelf-in-app = ein Regal in { -brand-name }
sync-rules-not-device-replacing-deletes-here = Nicht auf dem Gerät. Ersetzen löscht es hier.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = nicht abgehakt

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Verbunden.
sync-state-allow-access-browser-then-click = Erlaube den Zugriff im Browser und klicke dann auf „Verbindung abschließen“.
sync-state-disconnected = Getrennt.
sync-state-apply = Anwenden

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Synchronisierung
sync-screen-eject-device = Gerät auswerfen
sync-screen-no-device-connected = Kein Gerät verbunden
sync-screen-connect-kobo-kindle-sync-reads = Verbinde deinen Kobo oder Kindle mit einem USB-Kabel. Tippe auf einem Kobo auf dem Bildschirm auf „Verbinden“. Eine Synchronisierung liest das Gerät nur, bis du sie prüfst.
sync-screen-options = Optionen
sync-screen-your-devices = Deine E-⁠Reader
sync-screen-finder-window-opens-at-device = Ein Finder-Fenster mit dem Gerät öffnet sich. Klicke auf „Erlauben“.
sync-screen-choose-what-to-sync = Wählen, was synchronisiert wird
sync-screen-run-either-direction-first-only = Führe zuerst eine der beiden Richtungen aus oder nur eine. Du siehst jede Änderung, bevor etwas geschrieben wird.
sync-screen-where-two-differ-target-takes = Wo sich die beiden unterscheiden, übernimmt das Ziel den Wert der Quelle.
sync-screen-so-order-matters-after-you = Die Reihenfolge ist also wichtig: Nachdem du eine Richtung angewendet hast, zählt die andere ihre Änderungen neu.
sync-screen-up-to-date = Aktuell
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Noch kein Buch ist auf beiden Seiten
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Sende zuerst ein Buch an: { $maker }
sync-screen-how-to-send = Eine Synchronisierung kopiert keine Bücher. Zeige in der Bibliothek auf ein Cover und klicke auf „{ $button }“.
# The button of the notice: it shows the library.
sync-screen-open-library = Bibliothek öffnen
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Keine Änderungen
sync-screen-counting-changes = Änderungen werden gezählt …
sync-screen-hide = Ausblenden
sync-screen-show = Einblenden
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] Die Synchronisierung überspringt es. Eine Synchronisierung fügt auf dem Gerät nie Bücher hinzu und entfernt nie welche: Sende oder entferne ein Buch in seiner Buchansicht.
   *[other] Die Synchronisierung überspringt sie. Eine Synchronisierung fügt auf dem Gerät nie Bücher hinzu und entfernt nie welche: Sende oder entferne ein Buch in seiner Buchansicht.
}
sync-screen-keep-one-app-add-its = Um ein Buch in { -brand-name } zu behalten, füge seine Datei mit „Bücher hinzufügen“ hinzu. Die nächste Synchronisierung erfasst es dann.
sync-screen-app-leaves-these-out-every = { -brand-name } lässt diese bei jeder Synchronisierung mit diesem Gerät weg.
sync-screen-options-for-this-device = Optionen für dieses Gerät
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Bis dieses Gerät zum ersten Mal synchronisiert wird oder Bücher erhält, ändern diese Schalter die Standardwerte unter „Einstellungen › E-⁠Reader“, für jeden E-⁠Reader ohne eigene Optionen.
sync-screen-reading-services = Lesedienste
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Trennen …
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Abbrechen
sync-screen-recent-syncs = Letzte Synchronisierungen
sync-screen-wait = Warten
sync-screen-stop-and-eject = Stoppen und auswerfen
sync-screen-wait-sync-finish-before-you = Warte, bis die Synchronisierung abgeschlossen ist, bevor du das Gerät abziehst, sonst verliert das Gerät vielleicht seine Markierungen.
sync-screen-ejecting-the-device = Gerät wird ausgeworfen
sync-screen-allow = Erlauben
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Umbenennen …
sync-screen-rename-spoken = { $device } umbenennen …
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Name des Geräts
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Speichern

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Markierungen, Notizen und Wörter zusammenführen
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Ausgelesene Bücher behalten
sync-review-review-the-sync = Synchronisierung prüfen
sync-review-nothing-change-device-app-agree = Nichts zu ändern: Das Gerät und { -brand-name } stimmen überein.
sync-review-left-out = Weggelassen

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Experimentell

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Gerät wird gelesen
sync-ui-actions-syncing = Wird synchronisiert
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Verbindung wird hergestellt

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = Gerät
sync-not-available = Nicht verfügbar auf diesem { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Nicht verfügbar auf diesem Gerät
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = Der { $maker } ist beschäftigt
sync-blocked-held = Ein anderes Programm verwendet den { $maker }
sync-blocked-no-permission = { -brand-name } kann den { $maker } nicht öffnen
sync-try-again = Erneut versuchen
sync-changes = { $count ->
    [one] 1 Änderung
   *[other] { $count } Änderungen
}
sync-in-books = { $count ->
    [one] in 1 Buch
   *[other] in { $count } Büchern
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = { $changes } prüfen
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Nach der letzten Synchronisierung neu gezählt: { $books } wird nicht mehr zurückgesetzt.
sync-counted-again-many = Nach der letzten Synchronisierung neu gezählt: { $books } werden nicht mehr zurückgesetzt.
sync-nothing-goes = Nichts wird von der Bibliothek zu diesem { $maker } übertragen. Die Liste unten nennt die Gründe.
# The same text for a device without a model name.
sync-nothing-goes-device = Nichts wird von der Bibliothek zu diesem Gerät übertragen. Die Liste unten nennt die Gründe.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Sende und entferne Bücher in ihrer Buchansicht: EPUB, PDF und TXT kommen in den Ordner Books, ein Buch eines Regals in einen Ordner des Regals. Sonst wird nichts an diesen Tolino übertragen. Die Liste unten nennt die Gründe.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } und { $last }
# $library is the name of the open library.
sync-bring = { $list } vom { $maker } in { $library } speichern.
sync-send = { $list } aus { $library } zum { $maker } senden.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = Dein { $maker } fügt die gesendeten Bücher beim Auswerfen hinzu. Wirf das Gerät aus, lass es fertig werden und verbinde es erneut, um diese Änderungen zu senden.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $changes } { $when } angewendet.
sync-applied-unticked = { $applied } Nicht abgehakt: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 Buch auf dem Gerät
   *[other] { $count } Bücher auf dem Gerät
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 gesendet, wird nach dem Auswerfen hinzugefügt
   *[other] { $count } gesendet, werden nach dem Auswerfen hinzugefügt
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Auswerfen, um 1 Buch hinzuzufügen
   *[other] Auswerfen, um { $count } Bücher hinzuzufügen
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] 1 weiterer E-⁠Reader ist verbunden
   *[other] { $count } weitere E-⁠Reader sind verbunden
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } frei
sync-firmware = Firmware { $version }
sync-since = synchronisiert seit { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 Buch synchronisiert
   *[other] { $count } Bücher synchronisiert
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Wählen, was synchronisiert wird · { $changes }
sync-menu-sync-up-to-date = Wählen, was synchronisiert wird · aktuell
sync-connected-over = Verbunden über { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = dieser Bibliothek
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } auf { $device } ist nicht in { $library }
   *[other] { $books } auf { $device } sind nicht in { $library }
}
sync-read-on-device = { $percent } auf dem Gerät gelesen
# A time of a sync: "Today, 14:02".
sync-today-at = Heute, { $time }
sync-yesterday-at = Gestern, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = heute, { $time }
sync-yesterday-at-in-line = gestern, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = heute
sync-yesterday = gestern
sync-last-synced = zuletzt synchronisiert: { $when }
sync-service-line = { $what } · zuletzt synchronisiert: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Verbindung mit { $name } abschließen
sync-connect = Mit { $name } verbinden
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Schlüssel hinzufügen …
# The result of a sync in the list of recent syncs.
sync-applied = Angewendet: { $changes }
sync-applied-left-out = Angewendet: { $changes } · Weggelassen: { $left_out }
sync-books-changed = { $count ->
    [one] 1 Buch geändert
   *[other] { $count } Bücher geändert
}
sync-connected-changes = Verbunden · { $changes } zu prüfen
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Verbunden · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 Änderung vom { $maker }
   *[other] { $count } Änderungen vom { $maker }
}
sync-changes-to-maker = { $count ->
    [one] 1 Änderung zum { $maker }
   *[other] { $count } Änderungen zum { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Verbunden · 1 Buch nicht in dieser Bibliothek
   *[other] Verbunden · { $count } Bücher nicht in dieser Bibliothek
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Zuletzt: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = „{ $word }“ bleibt { $place }; beim Zusammenführen wird nichts gelöscht.
sync-on-maker = auf dem { $maker }
sync-shelf-stays = Das Buch bleibt { $place } in „{ $shelf }“; beim Zusammenführen wird nichts gelöscht.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = das Buch wird daraus entfernt ({ $place })
sync-collection-on = eine Sammlung auf dem { $maker }
sync-moves-back = Dein { $maker } ist weiter. Dies setzt das Buch dort auf { $to } zurück. Führe zuerst „Gerät → { -brand-name }“ aus, um { $keep } zu behalten.
sync-here = hier
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · später { $side } geändert
sync-changed-later-on = · später { $side } geändert, am { $date }
sync-not-in-app = Nicht in { -brand-name }. Ersetzen löscht es vom { $maker }.
sync-highlight-stays = Bleibt { $place }; beim Zusammenführen wird nichts gelöscht.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = Abgehakt: { $on }
sync-kept = Durch Zusammenführen behalten: { $kept }
sync-ticked-of = Abgehakt: { $on } von { $all ->
    [one] 1 Änderung
   *[other] { $all } Änderungen
}
sync-left-out-word = Wort · „{ $word }“
sync-left-out-highlight = Markierung · { $title }
sync-left-out-shelf = Regal · „{ $shelf }“
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = { $changes } von { $device } angewendet.
sync-applied-to = { $changes } auf { $device } angewendet.
sync-backed-up-kobo = Die Datenbank des Geräts ist gesichert.
sync-backed-up-kindle = Die Kindle-Dateien sind gesichert.
sync-review-subtitle = { $device } · hake ab, was geändert werden soll. Erst beim Anwenden wird etwas geschrieben.
sync-quote-note = Notiz: „{ $note }“
sync-still-writing = { -brand-name } speichert noch Daten auf dem { $maker }
sync-state-sent-received = { $sent } Bücher gesendet, { $received } Bücher erhalten.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 Buch wurde nicht synchronisiert. { $first }
   *[other] { $count } Bücher wurden nicht synchronisiert. Das erste: { $first }
}
sync-state-ejected = { $name } ausgeworfen. Du kannst das Gerät abziehen.
sync-state-apply-changes = { $count ->
    [one] 1 Änderung anwenden
   *[other] { $count } Änderungen anwenden
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Wähle das Gerät { $name } selbst aus.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· diese werden nicht synchronisiert
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = { -brand-name } Zugriff auf { $name } gewähren
sync-screen-pick-once = macOS bittet dich, das Gerät einmal auszuwählen. { -brand-name } merkt es sich, sodass du dies bei diesem { $maker } nicht noch einmal siehst.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS bittet dich, das Gerät einmal auszuwählen. { -brand-name } merkt es sich, sodass du dies bei diesem Gerät nicht noch einmal siehst.
sync-screen-select = { $name } auswählen …
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Aktuell. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Noch kein Buch ist auf beiden Seiten. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Änderungen werden gezählt. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Keine Änderungen. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 Buch auf { $device } ist nicht in dieser Bibliothek
   *[other] { $count } Bücher auf { $device } sind nicht in dieser Bibliothek
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Änderungen
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = von { $old } auf { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, neu
sync-review-change-changed-spoken = { $field }, geändert
sync-review-change-deleted-spoken = { $field }, wird gelöscht
sync-review-change-kept-spoken = { $field }, behalten
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = etwa Seite { $page }
sync-review-page-spoken = Seite { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 Stern
   *[other] { $count } Sterne
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = seit { $date } mit { -brand-name } synchronisiert
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Bei „Ein“ werden die Markierungen, Notizen und Wörter behalten, die nur die empfangende Seite hat. Bei „Aus“ werden sie ersetzt, sodass jedes Buch am Ende in der Bibliothek und auf dem { $maker } gleich ist.
sync-merge-spoken-from-device = Bei „Ein“ werden die Markierungen, Notizen und Wörter behalten, die nur die Bibliothek hat. Bei „Aus“ werden sie ersetzt, sodass jedes Buch in der Bibliothek am Ende genau so ist wie auf dem { $maker }.
sync-merge-spoken-to-device = Bei „Ein“ werden die Markierungen, Notizen und Wörter behalten, die nur dein { $maker } hat. Bei „Aus“ werden sie ersetzt, sodass jedes Buch auf dem { $maker } am Ende genau so ist wie in der Bibliothek.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Bei „Ein“ bleiben die Bücher, die in der Bibliothek zu 100 % gelesen sind, ausgelesen: Eine Synchronisierung vom { $maker } lässt ihren Status, ihren Fortschritt und ihre Lesezeit weg. Bei „Aus“ werden diese Werte vom { $maker } übernommen, auch für ein ausgelesenes Buch.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Bücher, die nicht in dieser Bibliothek sind
sync-device-book-spoken = { $title }, von { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] Status
   *[other] { $count } Änderungen des Status
}
sync-review-kind-progress = { $count ->
    [one] Fortschritt
   *[other] { $count } Änderungen des Fortschritts
}
sync-review-kind-rating = { $count ->
    [one] Bewertung
   *[other] { $count } Änderungen der Bewertung
}
sync-review-kind-time-read = { $count ->
    [one] Lesezeit
   *[other] { $count } Änderungen der Lesezeit
}
sync-review-kind-highlight = { $count ->
    [one] 1 Markierung
   *[other] { $count } Markierungen
}
sync-review-kind-note = { $count ->
    [one] 1 Notiz
   *[other] { $count } Notizen
}
sync-review-kind-colour = { $count ->
    [one] 1 Farbe
   *[other] { $count } Farben
}
sync-review-kind-date = { $count ->
    [one] 1 Datum
   *[other] { $count } Datumsangaben
}
sync-review-kind-word = { $count ->
    [one] 1 Wort
   *[other] { $count } Wörter
}
sync-review-kind-shelf = { $count ->
    [one] 1 Regal
   *[other] { $count } Regale
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · hake die Änderungen ab, die synchronisiert werden sollen. Erst beim Synchronisieren wird etwas gesendet.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Noch nicht auf { $service }
sync-service-review-removed-on-service = Auf { $service } entfernt
# $date is a short date: "20 Nov".
sync-service-review-changed-on = am { $date } auf { $service } geändert
sync-service-review-ticked-changes = Abgehakt: { $on } von { $all ->
    [one] 1 Änderung
   *[other] { $all } Änderungen
}
sync-service-review-sync-changes = { $count ->
    [one] 1 Änderung synchronisieren
   *[other] { $count } Änderungen synchronisieren
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } nimmt diese Änderungen gemeinsam vor.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Fortschritt
sync-service-review-progress-tail = { "\u00A0" }· nicht Teil der Synchronisierung
sync-service-review-progress-note = Die Synchronisierung sendet keinen Fortschritt. Um den Fortschritt eines Buchs zu senden, wähle „Fortschritt an { $service } senden“ im Menü des Buchs.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent } % · zuletzt gesendet: { $last } % am { $date }
sync-service-review-progress-never = { $percent } % · nie gesendet
sync-service-review-review-date = { $service } datiert eine neue oder geänderte Rezension auf den Tag, an dem der Dienst sie erhält.
sync-service-review-fetching = Deine Regale auf { $service } werden gelesen …
sync-service-review-fetching-note = { $service } nimmt eine Anfrage pro Sekunde an, daher dauert es bei einer großen Bibliothek eine Weile.
sync-service-review-nothing = Nichts zu synchronisieren
sync-service-review-nothing-note = Deine Regale, Bewertungen, Rezensionen und Lesezeiträume sind in { -brand-name } und auf { $service } gleich.
sync-service-review-nothing-left-out-note = Die anderen Bücher sind in { -brand-name } und auf { $service } gleich.
sync-service-review-done = Fertig
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Status
sync-service-field-shelf = Regal
sync-service-field-rating = Bewertung
sync-service-field-review = Rezension
sync-service-field-spoilers = Spoiler
sync-service-field-date-read = Lesedatum
sync-service-spoilers-yes = Enthält Spoiler
sync-service-spoilers-no = Keine Spoiler
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 Buch hat sich nach der Prüfung geändert und wurde weggelassen: Synchronisiere erneut, um es zu sehen.
   *[other] { $count } Bücher haben sich nach der Prüfung geändert und wurden weggelassen: Synchronisiere erneut, um sie zu sehen.
}
sync-service-review-sync-plain = Synchronisieren
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Wird mit { $service } synchronisiert …
sync-service-syncing-changes = { $count ->
    [one] 1 Änderung abgehakt
   *[other] { $count } Änderungen abgehakt
} · sonst ändert sich nichts.
sync-service-syncing-send-take = { $sent ->
    [one] 1 Buch wird gesendet
   *[other] { $sent } Bücher werden gesendet
} und { $taken ->
    [one] 1 Buch wird übernommen
   *[other] { $taken } Bücher werden übernommen
}
sync-service-syncing-send = { $sent ->
    [one] 1 Buch wird gesendet
   *[other] { $sent } Bücher werden gesendet
}
sync-service-syncing-take = { $taken ->
    [one] 1 Buch wird übernommen
   *[other] { $taken } Bücher werden übernommen
}
sync-service-syncing-note = { $service } nimmt eine Anfrage pro Sekunde an, daher dauert jedes Buch einige Sekunden. Lass die App geöffnet, bis die Synchronisierung endet.
sync-service-syncing-button = Wird synchronisiert …
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Mit { $service } synchronisiert
sync-service-done-counts = { $sent ->
    [one] 1 Buch
   *[other] { $sent } Bücher
} gesendet, { $received ->
    [one] 1 Buch
   *[other] { $received } Bücher
} erhalten
sync-service-done-sent-books = { $sent ->
    [one] 1 Buch gesendet
   *[other] { $sent } Bücher gesendet
}
sync-service-done-received-books = { $received ->
    [one] 1 Buch erhalten
   *[other] { $received } Bücher erhalten
}
sync-service-done-nothing = Es wurde nichts gesendet oder erhalten.
sync-service-done-sent = An { $service } gesendet
sync-service-done-received = Von { $service } erhalten
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
sync-service-done-didnt-sync = { " " }· diese wurden nicht synchronisiert
sync-service-done-added = Zu { $service } hinzugefügt
sync-service-left-unticked = Nicht abgehakt. Die nächste Prüfung zeigt es wieder.
sync-service-left-changed = Nach der Prüfung geändert. Synchronisiere erneut, um die Änderung zu sehen.
sync-service-left-while-syncing = Während der Synchronisierung geändert. Die nächste Synchronisierung sendet die Änderung.
