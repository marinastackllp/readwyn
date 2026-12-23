## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = Der Download ist abgebrochen: { $reason }.
core-download-unreachable = { $system ->
    [mac] dieser Mac konnte den Server nicht erreichen
   *[other] dieser Computer konnte den Server nicht erreichen
}
core-download-busy = der Server ist ausgelastet. Versuche es in einer Minute erneut
core-download-server-answered = der Server hat die Datei nicht geliefert. Versuche es später erneut
core-download-not-written = die Datei kann auf diesem Computer nicht geschrieben werden
core-download-not-read = eine heruntergeladene Datei kann nicht gelesen werden
core-download-not-kept = eine heruntergeladene Datei kann nicht gespeichert werden
core-download-lost = die Verbindung ging verloren
core-download-too-large = { $what ->
    [icon] der Server hat mehr als die Größe des Symbols gesendet
    [materials] der Server hat mehr als die Größe der Materialien gesendet
    [font] der Server hat mehr als die Größe der Schrift gesendet
    [voice] der Server hat mehr als die Größe der Stimme gesendet
   *[dictionary] der Server hat mehr als die Größe des Wörterbuchs gesendet
}
core-download-not-expected = Eine heruntergeladene Datei ist nicht die erwartete. Versuche erneut, sie herunterzuladen.
core-download-cannot-start = Der Download konnte nicht starten. Beende andere Apps und versuche es dann erneut.
core-icon-gone = Der Server hat dieses Symbol nicht mehr. Aktualisiere { -brand-name } und versuche es dann erneut.
core-materials-gone = Der Server hat diese Materialien nicht mehr. Aktualisiere { -brand-name } und versuche es dann erneut.
core-script-font-gone = Der Server hat diese Schrift nicht mehr. Aktualisiere { -brand-name } und versuche es dann erneut.
core-voice-gone = Der Server hat diese Stimme nicht mehr. Aktualisiere { -brand-name } und versuche es dann erneut.
core-dictionary-gone = Der Server hat dieses Wörterbuch nicht mehr. Aktualisiere { -brand-name } und versuche es dann erneut.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = Das Symbol dieser Akzentfarbe konnte nicht eingerichtet werden. Versuche es erneut.
core-icon-no-program = Ein Teil von { -brand-name } fehlt, daher kann das Symbol dieser Akzentfarbe nicht eingerichtet werden. Installiere { -brand-name } erneut.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = er wurde gestoppt
core-icon-of-the-app = Für { $accent } gibt es kein Symbol zum Herunterladen: Es ist das Symbol der App.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] Auf diesem Mac gibt es kein Wörterbuch „{ $name }“. Wähle ein anderes Wörterbuch.
   *[other] Auf diesem Computer gibt es kein Wörterbuch „{ $name }“. Wähle ein anderes Wörterbuch.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } ist auf diesem Mac vorhanden und muss nicht heruntergeladen werden.
   *[other] { $name } ist auf diesem Computer vorhanden und muss nicht heruntergeladen werden.
}
core-dictionary-not-removed = { $name } wurde nicht entfernt. Versuche es erneut.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = Es gibt keine Größe „{ $id }“.
core-materials-not-removed = Die Materialien wurden nicht entfernt. Versuche es erneut.
core-script-font-not-removed = Die Schrift wurde nicht entfernt. Versuche es erneut.

### The voices and Listen.

core-voice-not-found = Es gibt keine Stimme „{ $voice }“. Wähle eine andere Stimme.
core-voice-language-needed = Eine Sprache wird benötigt.
core-voice-other-language = { $voice } spricht diese Sprache nicht.
core-voices-not-removed = Die Stimmen wurden nicht entfernt. Versuche es erneut.
core-voice-did-not-load = Die Stimme wurde nicht geladen. Wähle eine andere Stimme.
core-voice-no-sample = { $voice } hat noch keine Hörprobe.
core-voice-none-for-book = Auf diesem Computer gibt es keine Stimme in der Sprache des Buchs.
core-audiobook-cannot-start = „Hörbuch erstellen“ konnte nicht starten. Beende andere Apps und versuche es dann erneut.
core-audiobook-not-removed = Das Hörbuch wurde nicht entfernt. Versuche es erneut.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = keine EPUB-, MOBI-, PDF-, OEB- oder Comic-Datei
core-file-does-not-read = die Datei ist beschädigt oder kein vollständiges Buch
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = die Datei hat einen Kopierschutz, und { -brand-name } öffnet sie nicht
core-file-changed-while-added = die Datei hat sich beim Hinzufügen geändert; füge die Datei erneut hinzu
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = die Datei lässt sich nicht lesen: Das Einlesen ist bei dieser Datei fehlgeschlagen
# The book has a file of this format: "The book has a PDF file already."
core-format-already = Das Buch hat bereits eine Datei im Format { $format }.
core-no-book-file = { $title } hat keine Buchdatei
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = Das Buch hat keinen Text zum Zählen. Seine Wortanzahl und seine Seitenanzahl bleiben, wie sie waren.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = Das Buch ist nicht mehr in der Bibliothek. Wähle ein anderes Buch.
core-page-too-large = Die Seite ist zu groß zum Anzeigen: { $width } x { $height } Pixel. Blättere um, um weiterzulesen.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = Die Seite ist beschädigt oder kein Bild. Blättere um, um weiterzulesen.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = Die Seite ist zu komplex, um sie anzuzeigen. Blättere um, um weiterzulesen.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = Die Seite verwendet Dateien von außerhalb des Comics und wird daher nicht angezeigt. Blättere um, um weiterzulesen.
core-book-needs-title = Ein Buch braucht einen Titel.
core-cover-not-image = Das Cover ist kein JPEG-, PNG- oder GIF-Bild. Wähle ein anderes Bild.
core-file-has-no-cover = Die Buchdatei hat kein Cover.
core-bookmark-too-long = Der Text des Lesezeichens ist zu lang. Verwende einen kürzeren Text.

### Find better covers and Fetch missing details.

core-covers-select-books = Wähle die Bücher aus, für die Cover gesucht werden sollen.
core-covers-wait = Warte, bis die Cover gefunden sind.
core-no-metadata-source = Es gibt keine Quelle für Metadaten.
core-details-wait = Warte, bis die Details gefunden sind.

### The access of the app to a folder.

core-no-access = macOS hat { -brand-name } keinen Zugriff auf { $folder } gewährt. Wähle den Ordner erneut.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } hat keinen Zugriff auf { $folder }. Erlaube den Ordner unter „Einstellungen › Bibliotheken › Befehlszeile“ und versuche es dann erneut.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } kann die ID dieses E-⁠Readers in der Datei .readwyn/device-id nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } sie geschrieben, oder die Datei ist beschädigt. { -brand-name } behält die Datei und schreibt nicht auf den E-⁠Reader. Aktualisiere { -brand-name }, oder entferne die Datei, damit der E-⁠Reader als neues Gerät gilt.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Ungelesen
core-sync-state-reading = Wird gelesen
core-sync-state-finished = Ausgelesen
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } Min.
core-sync-hours = { $hours } Std.
core-sync-hours-minutes = { $hours } Std. { $minutes } Min.
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } Sek.
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · gelesen am { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (Produkt { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = Keine Stelle in der Kopie auf dem Gerät ({ $reason }).
core-sync-progress-stays = Der Fortschritt bleibt in { -brand-name }. { $reason }
core-sync-no-epub = das Buch hat kein EPUB in der Bibliothek
core-sync-no-highlights-kindle = Markierungen werden nicht auf einen Kindle übertragen
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: Markierungen können nicht auf das Gerät übertragen werden: { $reason }
core-sync-out-of-date = Diese Vorschau ist veraltet. Öffne die Synchronisierung erneut.
core-sync-other-device = Jetzt ist ein anderes Gerät verbunden. Öffne die Synchronisierung erneut.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] Der Kobo fügt noch das Buch { $files } hinzu. Wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut.
   *[other] Der Kobo fügt noch { $count } Bücher ({ $files }) hinzu. Wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = Nicht auf dem Gerät. Sende das Buch zuerst aus seiner Buchansicht.
core-sync-not-in-library = Nicht in dieser Bibliothek.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = Die Wörter von „Meine Wörter“ auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = Die Markierungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-ratings-left-out = Die Bewertungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-collections-left-out = Die Sammlungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = Die Markierungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-ratings-not-written = Die Bewertungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-reading-not-written = Der Lesefortschritt auf dem Gerät kann nicht sicher geändert werden, daher lässt diese Synchronisierung seine Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-collections-not-written = Die Sammlungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-words-not-written = Die Wörter von „Meine Wörter“ auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = Eine Markierung oder Notiz auf dem Gerät ist zu lang für eine Synchronisierung, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-device-not-ejected = Das Gerät konnte nicht ausgeworfen werden. Warte einen Moment und versuche es dann erneut.
core-device-in-use = Das Gerät konnte nicht ausgeworfen werden: Ein anderes Programm verwendet es. Schließe dieses Programm und versuche es dann erneut.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = Das Gerät konnte nicht rechtzeitig ausgeworfen werden. Versuche es erneut.
core-device-unknown = Keine Bibliothek kennt dieses Gerät.
# The name of a device that has no name.
core-device-name = Gerät
core-device-book-not-there = Dieses Buch ist nicht auf dem Gerät. Synchronisiere erneut, um die Bücher des Geräts zu sehen.
core-device-not-connected = Das Gerät ist nicht verbunden. Verbinde es und versuche es dann erneut.
core-device-still-writing = { -brand-name } schreibt noch auf das Gerät. Versuche es erneut, wenn die Synchronisierung beendet ist.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = Es gibt keine Sicherung mit diesem Namen. Wähle eine andere Sicherung.
core-backup-other-kind = Diese Sicherung stammt von einer anderen Art von E-⁠Reader. Wähle eine Sicherung dieses E-Readers.
core-backup-other-device = Diese Sicherung stammt von einem anderen E-⁠Reader. Wähle eine Sicherung dieses E-Readers.
core-kindle-converter-failed = der Konverter ist bei diesem Buch fehlgeschlagen
core-kindle-no-comics = ein Kindle liest keine Comics
core-book-no-epub = das Buch hat keine EPUB-Datei
core-kindle-link-out = der Ordner des Buchs auf dem Gerät ist ein Link, der aus dem Gerät hinausführt
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = ein Tolino liest keine Comics
core-tolino-no-file = ein Tolino liest EPUB, PDF und TXT, und das Buch hat keine EPUB- oder PDF-Datei
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] Der markierte Text von 1 Markierung steht nicht genau einmal im Buch, daher wird die Markierung ohne Stelle im Buch übernommen.
   *[other] Der markierte Text von { $count } Markierungen steht nicht genau einmal im Buch, daher werden die Markierungen ohne Stelle im Buch übernommen.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 Eintrag in notes.txt hat eine Form, die { -brand-name } nicht kennt, daher lässt diese Synchronisierung ihn aus.
   *[other] { $count } Einträge in notes.txt haben eine Form, die { -brand-name } nicht kennt, daher lässt diese Synchronisierung sie aus.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Der Speicher eines Tolino nennt sein Modell nicht.
core-tolino-lacks-firmware = Dieser Tolino schreibt seine Firmwareversion nicht in seinen Speicher.
core-tolino-lacks-progress = Ein Tolino speichert seinen Fortschritt in einer Datenbank im Gerät, die ein Computer nicht erreichen kann.
core-tolino-lacks-status = Ein Tolino speichert seinen Lesestatus im Gerät, wo ein Computer ihn nicht erreichen kann.
core-tolino-lacks-rating = Ein Tolino speichert keine Bewertung, die ein Computer erreichen kann.
core-tolino-lacks-time = Ein Tolino speichert keine Lesezeit, die ein Computer erreichen kann.
core-tolino-lacks-colours = Die Datei notes.txt eines Tolino hat keine Farben. Markierungen werden gelb übernommen, und eine in { -brand-name } festgelegte Farbe bleibt erhalten.
core-tolino-lacks-deletions = Die Datei notes.txt wächst nur: Eine Markierung, die du auf dem Tolino löschst, bleibt in der Datei und damit auch in { -brand-name }.
core-tolino-lacks-highlights-to-device = Ein Tolino speichert seine Markierungen im Gerät. Ein Computer kann nur ihre Kopie in notes.txt lesen.
core-tolino-lacks-words = Ein Tolino speichert keine Liste gespeicherter Wörter, die ein Computer erreichen kann.
core-tolino-lacks-collections = Ein Tolino speichert seine Sammlungen im Gerät. Wenn du ein Buch eines Regals sendest, kommt es in einen Ordner des Regals, und der Tolino macht aus dem Ordner eine Sammlung.
core-tolino-lacks-collections-old = Ein Tolino speichert seine Sammlungen im Gerät, und diese Firmware macht aus einem Ordner keine Sammlung. Ein Buch, das du sendest, kommt in den Ordner Books.
core-tolino-lacks-collections-unknown = Ein Tolino speichert seine Sammlungen im Gerät. Dieser Tolino nennt seine Firmwareversion nicht, daher kommt ein Buch, das du sendest, in den Ordner Books, wo jede Firmware es findet.

### My Words on a device.

core-word-not-in-library = Sein Buch, „{ $title }“, ist nicht in dieser Bibliothek.
core-word-book-not-on-device = Sein Buch ist nicht auf dem Gerät.
core-word-other-library = Sein Buch ist in einer anderen Bibliothek.
core-word-title-not-on-device = Sein Buch, „{ $title }“, ist nicht auf dem Gerät.
core-word-no-book = Es hat kein Buch in { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = Fehlt: { $fields }
core-health-small-cover = Das Cover ist { $height } Pixel hoch
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } hat eine falsche Prüfziffer
   *[length] ISBN { $isbn } hat die falsche Länge
}
core-health-series-in-title = „{ $part }“ im Titel
core-health-title-case = { $case ->
    [upper] Titel in Großbuchstaben
   *[lower] Titel in Kleinbuchstaben
}
core-health-author-case = { $case ->
    [upper] Autor in Großbuchstaben: { $author }
   *[lower] Autor in Kleinbuchstaben: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } Und 1 weiteres Problem.
   *[other] { $first } Und { $more } weitere Probleme.
}
core-health-drm = Das EPUB enthält eine verschlüsselte Datei, die keine Schrift ist
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = Die ausgewählten Bücher haben alle Details, die „Aufräumen“ zählt.
core-health-series-gap-one = { $series }: kein Band { $number }
core-health-series-gap = { $series }: keine Bände { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Band { $number } von { $series }, als „{ $title }“
core-health-series-order = Band { $number } erschien { $year }, vor Band { $before } ({ $before_year })
core-health-spelling = „{ $name }“, auch „{ $main }“ geschrieben
core-health-epub-not-open = Das EPUB lässt sich nicht öffnen: Die Datei ist beschädigt.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = Die Buchdatei ist ein Link, eine Pipe oder ein Gerät, keine Datei. { -brand-name } liest sie nicht. Füge das Buch erneut aus seiner Datei hinzu.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Ausgabe { $id } bei Open Library
core-health-same-text = Der Text der Bücher stimmt überein
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Gleiche Reihe, Nummer und Band
core-health-same-work = Werk { $id } bei Open Library
core-health-same-title = Gleicher Titel und Autor
core-health-same-file = Gleiche Datei
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, Band { $number }
core-health-changed-since-preview = „{ $title }“ hat sich seit der Vorschau geändert. Öffne die Prüfung erneut.
core-health-title-needed = ein Buch braucht einen Titel

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = Meine Bibliothek
core-library-exists = Es gibt bereits eine Bibliothek mit dem Namen „{ $name }“.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = Eine neuere Version von { -brand-name } hat diese Bibliothek erstellt. Aktualisiere { -brand-name }, um sie zu öffnen.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } kann { $what ->
    [server] die Datei mit den Einstellungen des { -brand-name }-Servers
    [access] die Liste der Ordner, die readwyn-cli verwenden kann,
    [tasks] die Liste der Aufgaben, die { -brand-name } fortsetzt,
    [connection] die Datei der Verbindung zum anderen Gerät
   *[other] eine Datei seiner Einstellungen
} nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } sie geschrieben, oder sie ist beschädigt. { -brand-name } lässt sie unverändert.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } kann { $what ->
    [server] die Datei mit den Einstellungen des { -brand-name }-Servers
    [access] die Liste der Ordner, die readwyn-cli verwenden kann,
    [tasks] die Liste der Aufgaben, die { -brand-name } fortsetzt,
    [connection] die Datei der Verbindung zum anderen Gerät
   *[other] diese Datei
} jetzt lesen und setzt sie daher nicht zurück.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = Die einzige Bibliothek kann nicht gelöscht werden. Erstelle zuerst eine andere Bibliothek.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = Die Bibliothek ist gelöscht, aber ihr Ordner bleibt: { $folder }. Lösche den Ordner selbst.
core-jobs-busy = In der Bibliothek läuft ein Import, eine Freigabe von Speicherplatz oder eine Suche nach Covern oder Details. Warte, bis der Vorgang beendet ist.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } ist auf ein unerwartetes Problem gestoßen. Starte den Vorgang erneut.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = Buch { $book }: Das Original bleibt ohne konvertiertes EPUB 3: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] 1 weitere Warnung wird nicht angezeigt
   *[other] { $count } weitere Warnungen werden nicht angezeigt
}
core-calibre-choose-folder = Wähle den Ordner der calibre-Bibliothek.
core-calibre-not-a-library = { $folder } ist keine calibre-Bibliothek: Der Ordner hat keine Datei metadata.db. Wähle den Ordner deiner calibre-Bibliothek.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = calibre-Bibliothek
core-import-stopped = Der Import ist vorzeitig abgebrochen. Starte ihn erneut.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = Die Bibliotheken sind zu einem anderen Prozess gewechselt, bevor der Aufruf lief. Versuche es gleich noch einmal.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = Die Bibliotheken werden gerade zum oder vom { -brand-name }-Server verschoben. Versuche es gleich noch einmal.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] Der Buchrücken ist kein JPEG-, PNG- oder GIF-Bild. Wähle ein anderes Bild.
   *[cover] Das Cover ist kein JPEG-, PNG- oder GIF-Bild. Wähle ein anderes Bild.
}
core-image-too-large = { $what ->
    [spine] Das Bild des Buchrückens ist größer als { $size } MB. Wähle ein kleineres Bild.
   *[cover] Das Bild des Covers ist größer als { $size } MB. Wähle ein kleineres Bild.
}
core-no-device = Es ist kein Gerät verbunden.
core-no-source-cover = Keine Quelle hat ein Cover für dieses Buch.
core-source-no-cover = { $source } hat kein Cover für dieses Buch.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } ist ausgelastet. Versuche es in ein paar Minuten erneut.
# The request did not reach the source.
core-source-unreachable = { -brand-name } konnte { $source } nicht erreichen. Prüfe die Internetverbindung.
# The source answered with an error of its own.
core-source-failed = { $source } konnte gerade nicht antworten. Versuche es später erneut.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } hat eine Antwort gegeben, die { -brand-name } nicht lesen konnte. Versuche es später erneut.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = Das Cover von { $source } ist kein Bild, das { -brand-name } verwenden kann. Wähle ein Cover einer anderen Quelle.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } kennt dieses Buch nicht. Prüfe Titel und Autor oder versuche eine andere Quelle.
core-connect-account-first = Verbinde zuerst dein Konto bei { $service }.
# The request did not reach the service.
core-service-unreachable = { -brand-name } konnte { $service } nicht erreichen. Prüfe die Internetverbindung.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } ist ausgelastet. Versuche es in ein paar Minuten erneut.
# The service answered with an error of its own.
core-service-failed = { $service } konnte gerade nicht antworten. Versuche es später erneut.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } hat eine Antwort gegeben, die { -brand-name } nicht lesen konnte. Versuche es später erneut.
core-service-another-book = Ein anderes Buch in dieser Bibliothek wird bereits mit diesem Buch auf { $service } synchronisiert.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } hat den Zugriff verweigert. Verbinde dein Konto bei { $service } erneut.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Füge zuerst unter „Einstellungen › Lesedienste“ einen Entwicklerschlüssel für { $service } hinzu.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Gib den Schlüssel und das Secret ein.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = Dieser Schlüssel oder dieses Secret ist zu lang für { $service }. Prüfe beide und speichere dann erneut.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } hat diesen Schlüssel und dieses Secret nicht akzeptiert. Prüfe beides und speichere dann erneut.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = Diese Datei ist kein Goodreads-Bibliotheksexport: Die Spalte „{ $column }“ fehlt. Wähle die Datei, die „Export Library“ liefert.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = Diese Datei ist kein Goodreads-Bibliotheksexport: Es ist keine CSV-Datei. Wähle die Datei, die „Export Library“ liefert.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = Diese Datei ist zu groß für einen Import: { -brand-name } liest bis zu { $size } MB und 100.000 Bücher. Es wurde nichts importiert. Teile die Datei und importiere dann jeden Teil.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = Dieses Buch war bei der letzten Synchronisierung auf { $service } nicht im Regal „currently-reading“. Synchronisiere zuerst seinen Status mit { $service }.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } konnte den Schlüsselbund dieses Macs nicht verwenden. Entsperre den Schlüsselbund und versuche es dann erneut.
   *[other] { -brand-name } konnte den Passwortspeicher dieses Computers nicht verwenden. Entsperre ihn und versuche es dann erneut.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } kann „{ $name }“ nicht öffnen. Die Datei ist beschädigt oder sie ist kein Buch. Öffne eine andere Kopie des Buchs.
core-open-gone = „{ $name }“ ist nicht mehr vorhanden. Suche die Datei und öffne sie dann erneut.
core-open-no-access = { -brand-name } hat keinen Zugriff auf „{ $name }“. Wähle die Datei erneut, um { -brand-name } Zugriff zu geben.
core-open-cannot-read = { -brand-name } kann „{ $name }“ nicht lesen. Kopiere die Datei erneut und öffne dann die Kopie.
core-open-folder = „{ $name }“ ist ein Ordner, keine Buchdatei. Wähle eine Buchdatei.
core-open-not-a-book = „{ $name }“ ist keine Buchdatei. Wähle eine Buchdatei.
core-open-too-large = „{ $name }“ ist zu groß zum Öffnen: Die Grenze liegt bei { $size } GB.
core-reader-no-epub = { $title } hat keine EPUB-Datei
core-narration-no-part = Dieser Teil der Vertonung ist nicht im Buch. Höre an einer anderen Stelle weiter.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = Das Audio dieses Buchs ist beschädigt und wird daher nicht abgespielt.

### Merge and split of books.

core-omnibus-comic = „{ $title }“ ist ein Comic. Comics lassen sich nicht zusammenführen oder aufteilen.
core-omnibus-no-epub = „{ $title }“ hat kein EPUB.
core-omnibus-two-books = Eine Zusammenführung braucht zwei oder mehr Bücher.
core-omnibus-check-entry = Hake einen Eintrag ab, um ein neues Buch zu beginnen.

### The fonts of the reader.

core-font-unreadable = { -brand-name } konnte diese Datei nicht lesen. Wähle die Schriftdatei erneut.
core-font-damaged = Diese Schriftdatei ist beschädigt. Wähle eine andere Schriftdatei.
core-font-exists = { -brand-name } hat bereits eine Schrift mit dem Namen „{ $family }“.
core-font-too-many = { -brand-name } kann keine weiteren Schriften speichern. Entferne zuerst eine Schrift.
core-font-not-kept = { -brand-name } konnte die Schrift nicht speichern. Versuche es erneut.
core-font-not-removed = { -brand-name } konnte die Schrift nicht entfernen. Versuche es erneut.

### Smart shelves.

core-smart-shelf-exists = Es gibt bereits ein Regal mit diesem Namen.
core-smart-needs-name = Ein intelligentes Regal braucht einen Namen.
core-smart-name-too-long = Der Name des Regals ist zu lang. Verwende einen kürzeren Namen.
core-smart-rules-too-long = Diese Regeln sind zu lang. Entferne einige Regeln.
core-smart-needs-rule = Ein intelligentes Regal braucht mindestens eine Regel, und jede Regel muss vollständig sein.
core-smart-gone = Dieses intelligente Regal gibt es nicht mehr. Erstelle ein neues intelligentes Regal.
core-smart-too-many = Diese Bibliothek hat zu viele intelligente Regale. Entferne zuerst ein intelligentes Regal.
core-smart-name-taken = Es gibt bereits ein intelligentes Regal mit diesem Namen.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = Die Buchdatei hat kein Bild für den Buchrücken.
core-spine-not-image = Der Buchrücken ist kein JPEG-, PNG-, GIF-, TIFF-, WebP- oder BMP-Bild. Wähle ein anderes Bild.
core-word-none = Es gibt kein Wort zum Speichern.
core-notebook-search-too-long = Die Suche ist zu lang: Sie darf höchstens { $max } Zeichen haben.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = Amerikanisch
core-accent-brazilian = Brasilianisch
core-accent-british = Britisch
core-accent-british-scottish = Britisch · Schottisch
core-accent-chinese = Chinesisch
core-accent-czech = Tschechisch
core-accent-dutch = Niederländisch
core-accent-finnish = Finnisch
core-accent-flemish = Flämisch
core-accent-french = Französisch
core-accent-german = Deutsch
core-accent-italian = Italienisch
core-accent-polish = Polnisch
core-accent-russian = Russisch
core-accent-spanish = Spanisch

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } konnte readwyn-cli nicht installieren. Versuche es erneut, oder kopiere den Befehl und führe ihn im Terminal aus.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli ist Teil von { -brand-name }.app. Installiere es aus der App.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } kann readwyn-cli nicht selbst installieren. Kopiere den Befehl und führe ihn im Terminal aus.
