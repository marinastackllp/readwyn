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

core-icon-helper-not-made = Das Symbol dieser Akzentfarbe konnte nicht eingerichtet werden. Versuche es erneut.
core-icon-no-program = Ein Teil von { -brand-name } fehlt, daher kann das Symbol dieser Akzentfarbe nicht eingerichtet werden. Installiere { -brand-name } erneut.
core-icon-stopped = er wurde gestoppt
core-icon-of-the-app = Für { $accent } gibt es kein Symbol zum Herunterladen: Es ist das Symbol der App.

core-dictionary-not-found = { $system ->
    [mac] Auf diesem Mac gibt es kein Wörterbuch „{ $name }“. Wähle ein anderes Wörterbuch.
   *[other] Auf diesem Computer gibt es kein Wörterbuch „{ $name }“. Wähle ein anderes Wörterbuch.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } ist auf diesem Mac vorhanden und muss nicht heruntergeladen werden.
   *[other] { $name } ist auf diesem Computer vorhanden und muss nicht heruntergeladen werden.
}
core-dictionary-not-removed = { $name } wurde nicht entfernt. Versuche es erneut.

core-materials-no-tier = Es gibt keine Größe „{ $id }“.
core-materials-not-removed = Die Materialien wurden nicht entfernt. Versuche es erneut.
core-script-font-not-removed = Die Schrift wurde nicht entfernt. Versuche es erneut.

core-voice-not-found = Es gibt keine Stimme „{ $voice }“. Wähle eine andere Stimme.
core-voice-language-needed = Eine Sprache wird benötigt.
core-voice-other-language = { $voice } spricht diese Sprache nicht.
core-voices-not-removed = Die Stimmen wurden nicht entfernt. Versuche es erneut.
core-voice-did-not-load = Die Stimme wurde nicht geladen. Wähle eine andere Stimme.
core-voice-no-sample = { $voice } hat noch keine Hörprobe.
core-voice-none-for-book = Auf diesem Computer gibt es keine Stimme in der Sprache des Buchs.
core-audiobook-cannot-start = „Hörbuch erstellen“ konnte nicht starten. Beende andere Apps und versuche es dann erneut.
core-audiobook-not-removed = Das Hörbuch wurde nicht entfernt. Versuche es erneut.

core-not-a-book-file = keine EPUB-, MOBI-, PDF-, OEB- oder Comic-Datei
core-file-does-not-read = die Datei ist beschädigt oder kein vollständiges Buch
core-file-protected = die Datei hat einen Kopierschutz, und { -brand-name } öffnet sie nicht
core-file-needs-password = die Datei braucht ein Passwort, und { -brand-name } öffnet sie nicht
core-file-changed-while-added = die Datei hat sich beim Hinzufügen geändert; füge die Datei erneut hinzu
core-reader-failed = die Datei lässt sich nicht lesen: Das Einlesen ist bei dieser Datei fehlgeschlagen
core-format-already = Das Buch hat bereits eine Datei im Format { $format }.
core-no-book-file = { $title } hat keine Buchdatei
core-no-text-to-count = Das Buch hat keinen Text zum Zählen. Seine Wortanzahl und seine Seitenanzahl bleiben, wie sie waren.
core-book-gone = Das Buch ist nicht mehr in der Bibliothek. Wähle ein anderes Buch.
core-highlight-gone = Die Markierung ist nicht mehr im Buch. Wähle eine andere Markierung.
core-page-too-large = Die Seite ist zu groß zum Anzeigen: { $width } x { $height } Pixel. Blättere um, um weiterzulesen.
core-page-damaged = Die Seite ist beschädigt oder kein Bild. Blättere um, um weiterzulesen.
core-page-too-complex = Die Seite ist zu komplex, um sie anzuzeigen. Blättere um, um weiterzulesen.
core-page-names-files = Die Seite verwendet Dateien von außerhalb des Comics und wird daher nicht angezeigt. Blättere um, um weiterzulesen.
core-book-needs-title = Ein Buch braucht einen Titel.
core-cover-not-image = Das Cover ist kein JPEG-, PNG- oder GIF-Bild. Wähle ein anderes Bild.
core-cover-no-font = { -brand-name } hat keine Schrift für den Text des Covers gefunden. Wähle ein anderes Bild.
core-file-has-no-cover = Die Buchdatei hat kein Cover.
core-bookmark-too-long = Der Text des Lesezeichens ist zu lang. Verwende einen kürzeren Text.

core-covers-select-books = Wähle die Bücher aus, für die Cover gesucht werden sollen.
core-covers-wait = Warte, bis die Cover gefunden sind.
core-no-metadata-source = Es gibt keine Quelle für Metadaten.
core-details-wait = Warte, bis die Details gefunden sind.

core-no-access = macOS hat { -brand-name } keinen Zugriff auf { $folder } gewährt. Wähle den Ordner erneut.
core-command-line-no-access = { -brand-name } hat keinen Zugriff auf { $folder }. Erlaube den Ordner unter „Einstellungen › Bibliotheken › Befehlszeile“ und versuche es dann erneut.

core-device-id-unreadable = { -brand-name } kann die ID dieses E-⁠Readers in der Datei .readwyn/device-id nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } sie geschrieben, oder die Datei ist beschädigt. { -brand-name } behält die Datei und schreibt nicht auf den E-⁠Reader. Aktualisiere { -brand-name }, oder entferne die Datei, damit der E-⁠Reader als neues Gerät gilt.
core-sync-state-unread = Ungelesen
core-sync-state-reading = Wird gelesen
core-sync-state-finished = Ausgelesen
core-sync-minutes = { $minutes } Min.
core-sync-hours = { $hours } Std.
core-sync-hours-minutes = { $hours } Std. { $minutes } Min.
core-sync-time-and-seconds = { $time } { $seconds } Sek.
core-sync-progress-read-on = { $progress } · gelesen am { $date }
core-sync-kobo-product = Kobo (Produkt { $product })
core-sync-no-place = Keine Stelle in der Kopie auf dem Gerät ({ $reason }).
core-sync-progress-stays = Der Fortschritt bleibt in { -brand-name }. { $reason }
core-sync-no-epub = das Buch hat kein EPUB in der Bibliothek
core-sync-highlight-in-another-copy = die Markierung ist in einer anderen Kopie auf dem Gerät
core-sync-no-highlights-kindle = Markierungen werden nicht auf einen Kindle übertragen
core-sync-out-of-date = Diese Vorschau ist veraltet. Öffne die Synchronisierung erneut.
core-sync-other-device = Jetzt ist ein anderes Gerät verbunden. Öffne die Synchronisierung erneut.
core-sync-kobo-adding-files = { $count ->
    [one] Der { $maker } fügt noch das Buch { $files } hinzu. Wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut.
   *[other] Der { $maker } fügt noch { $count } Bücher ({ $files }) hinzu. Wirf ihn aus, lass ihn fertig werden und verbinde ihn erneut.
}
core-sync-send-first = Nicht auf dem Gerät. Sende das Buch zuerst aus seiner Buchansicht.
core-sync-not-in-library = Nicht in dieser Bibliothek.
core-sync-words-left-out = Die Wörter von „Meine Wörter“ auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-highlights-left-out = Die Markierungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-ratings-left-out = Die Bewertungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-collections-left-out = Die Sammlungen auf dem Gerät können nicht gelesen werden, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-highlights-of-another-book = Einige Markierungen auf dem Gerät können zu diesem oder zu einem anderen Buch gehören, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-sync-highlights-not-written = Die Markierungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-ratings-not-written = Die Bewertungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-reading-not-written = Der Lesefortschritt auf dem Gerät kann nicht sicher geändert werden, daher lässt diese Synchronisierung seine Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-collections-not-written = Die Sammlungen auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-words-not-written = Die Wörter von „Meine Wörter“ auf dem Gerät können nicht sicher geändert werden, daher lässt diese Synchronisierung ihre Änderungen weg. Der Rest der Synchronisierung läuft weiter.
core-sync-highlight-too-long = Eine Markierung oder Notiz auf dem Gerät ist zu lang für eine Synchronisierung, daher lässt diese Synchronisierung sie weg. Der Rest der Synchronisierung läuft weiter.
core-device-not-ejected = Das Gerät konnte nicht ausgeworfen werden. Warte einen Moment und versuche es dann erneut.
core-device-in-use = Das Gerät konnte nicht ausgeworfen werden: Ein anderes Programm verwendet es. Schließe dieses Programm und versuche es dann erneut.
core-device-eject-timed-out = Das Gerät konnte nicht rechtzeitig ausgeworfen werden. Versuche es erneut.
core-device-unknown = Keine Bibliothek kennt dieses Gerät.
core-device-not-renamed = Der E-⁠Reader wurde nicht umbenannt, weil die Bibliothek „{ $library }“ die Änderung nicht aufnehmen kann. { $reason }
core-device-not-forgotten = Der E-⁠Reader wurde nicht vergessen, weil die Bibliothek „{ $library }“ die Änderung nicht aufnehmen kann. { $reason }
core-device-name = Gerät
core-device-book-not-there = Dieses Buch ist nicht auf dem Gerät. Synchronisiere erneut, um die Bücher des Geräts zu sehen.
core-device-not-connected = Das Gerät ist nicht verbunden. Verbinde es und versuche es dann erneut.
core-backup-not-found = Es gibt keine Sicherung mit diesem Namen. Wähle eine andere Sicherung.
core-backup-other-kind = Diese Sicherung stammt von einer anderen Art von E-⁠Reader. Wähle eine Sicherung dieses E-Readers.
core-backup-other-device = Diese Sicherung stammt von einem anderen E-⁠Reader. Wähle eine Sicherung dieses E-Readers.
core-kindle-converter-failed = der Konverter ist bei diesem Buch fehlgeschlagen
core-kindle-no-comics = ein Kindle liest keine Comics
core-book-no-epub = das Buch hat keine EPUB-Datei
core-kindle-link-out = der Ordner des Buchs auf dem Gerät ist ein Link, der aus dem Gerät hinausführt
core-tolino-no-comics = ein Tolino liest keine Comics
core-tolino-no-file = ein Tolino liest EPUB, PDF und TXT, und das Buch hat keine EPUB- oder PDF-Datei
core-sync-tolino-no-place = { $count ->
    [one] Der markierte Text von 1 Markierung steht nicht genau einmal im Buch, daher wird die Markierung ohne Stelle im Buch übernommen.
   *[other] Der markierte Text von { $count } Markierungen steht nicht genau einmal im Buch, daher werden die Markierungen ohne Stelle im Buch übernommen.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 Eintrag in notes.txt hat eine Form, die { -brand-name } nicht kennt, daher lässt diese Synchronisierung ihn aus.
   *[other] { $count } Einträge in notes.txt haben eine Form, die { -brand-name } nicht kennt, daher lässt diese Synchronisierung sie aus.
}
core-sync-tolino-no-book = { $count ->
    [one] 1 Markierung in notes.txt gehört zu einem Buch, das { -brand-name } auf dem Tolino nicht findet, daher lässt diese Synchronisierung sie aus.
   *[other] { $count } Markierungen in notes.txt gehören zu Büchern, die { -brand-name } auf dem Tolino nicht findet, daher lässt diese Synchronisierung sie aus.
}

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

core-word-not-in-library = Sein Buch, „{ $title }“, ist nicht in dieser Bibliothek.
core-word-book-not-on-device = Sein Buch ist nicht auf dem Gerät.
core-word-book-no-readable-file = Von seinem Buch, „{ $title }“, gibt es auf dem Gerät keine Datei, die { -brand-name } lesen kann.
core-word-other-library = Sein Buch ist in einer anderen Bibliothek.
core-word-title-not-on-device = Sein Buch, „{ $title }“, ist nicht auf dem Gerät.
core-word-no-book = Es hat kein Buch in { -brand-name }.

core-health-missing = Fehlt: { $fields }
core-health-small-cover = Das Cover ist { $height } Pixel hoch
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } hat eine falsche Prüfziffer
    [number] Kein Buch hat die ISBN { $isbn }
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
core-health-more-problems = { $more ->
    [one] { $first } Und 1 weiteres Problem.
   *[other] { $first } Und { $more } weitere Probleme.
}
core-health-drm = Das EPUB enthält eine verschlüsselte Datei, die keine Schrift ist
core-selection-nothing-missing = Die ausgewählten Bücher haben alle Details, die „Aufräumen“ zählt.
core-health-series-gap-one = { $series }: kein Band { $number }
core-health-series-gap = { $series }: keine Bände { $first }–{ $last }
core-health-series-same = Band { $number } von { $series }, als „{ $title }“
core-health-series-order = Band { $number } erschien { $year }, vor Band { $before } ({ $before_year })
core-health-spelling = „{ $name }“, auch „{ $main }“ geschrieben
core-health-epub-not-open = Das EPUB lässt sich nicht öffnen: Die Datei ist beschädigt.
core-blob-not-a-file = Die Buchdatei ist ein Link, eine Pipe oder ein Gerät, keine Datei. { -brand-name } liest sie nicht. Füge das Buch erneut aus seiner Datei hinzu.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Ausgabe { $id } bei Open Library
core-health-same-text = Der Text der Bücher stimmt überein
core-health-same-volume = Gleiche Reihe, Nummer und Band
core-health-same-work = Werk { $id } bei Open Library
core-health-same-title = Gleicher Titel und Autor
core-health-same-file = Gleiche Datei
core-health-merge-progress-changed = Der Fortschritt einer Kopie hat sich seit der Vorschau geändert. Öffne „Kopien zusammenlegen …“ erneut.
core-health-merge-comic-and-text = Ein Comic und ein Buch mit Text lassen sich nicht zusammenlegen: Beide bleiben eigene Bücher. Lege nur Comics oder nur Bücher mit Text zusammen.
core-health-series-book = { $series }, Band { $number }
core-health-changed-since-preview = „{ $title }“ hat sich seit der Vorschau geändert. Öffne die Prüfung erneut.
core-health-title-needed = ein Buch braucht einen Titel

core-first-library = Meine Bibliothek
core-library-exists = Es gibt bereits eine Bibliothek mit dem Namen „{ $name }“.
core-library-newer = Eine neuere Version von { -brand-name } hat diese Bibliothek erstellt. Aktualisiere { -brand-name }, um sie zu öffnen.
core-library-damaged = Diese Bibliothek ist beschädigt, und { -brand-name } kann sie nicht lesen. Stelle ihren Ordner aus einer Sicherung wieder her, oder öffne eine andere Bibliothek.
core-library-unread = { -brand-name } kann die Bibliothek „{ $name }“ in seiner Liste der Bibliotheken nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } den Eintrag geschrieben, oder die Liste ist beschädigt. { -brand-name } lässt den Eintrag unverändert und öffnet die anderen Bibliotheken.
core-library-unread-nameless = { -brand-name } kann eine Bibliothek in seiner Liste der Bibliotheken nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } den Eintrag geschrieben, oder die Liste ist beschädigt. { -brand-name } lässt den Eintrag unverändert und öffnet die anderen Bibliotheken.
core-file-unreadable = { -brand-name } kann { $what ->
    [server] die Datei mit den Einstellungen des { -brand-name }-Servers
    [access] die Liste der Ordner, die readwyn-cli verwenden kann,
    [tasks] die Liste der Aufgaben, die { -brand-name } fortsetzt,
    [connection] die Datei der Verbindung zum anderen Gerät
    [devices] die Liste der gekoppelten Geräte
    [apps] die Liste der Lese-Apps
   *[other] eine Datei seiner Einstellungen
} nicht lesen. Vielleicht hat eine neuere Version von { -brand-name } sie geschrieben, oder sie ist beschädigt. { -brand-name } lässt sie unverändert.
core-reset-file-reads = { -brand-name } kann { $what ->
    [server] die Datei mit den Einstellungen des { -brand-name }-Servers
    [access] die Liste der Ordner, die readwyn-cli verwenden kann,
    [tasks] die Liste der Aufgaben, die { -brand-name } fortsetzt,
    [connection] die Datei der Verbindung zum anderen Gerät
    [devices] die Liste der gekoppelten Geräte
    [apps] die Liste der Lese-Apps
   *[other] diese Datei
} jetzt lesen und setzt sie daher nicht zurück.
core-library-last = Die einzige Bibliothek kann nicht gelöscht werden. Erstelle zuerst eine andere Bibliothek.
core-library-folder-stays = Die Bibliothek ist gelöscht, aber ihr Ordner bleibt: { $folder }. Lösche den Ordner selbst.
core-jobs-busy = In der Bibliothek läuft ein Import, eine Freigabe von Speicherplatz oder eine Suche nach Covern oder Details. Warte, bis der Vorgang beendet ist.
core-job-stopped-unexpectedly = { -brand-name } ist auf ein unerwartetes Problem gestoßen. Starte den Vorgang erneut.
core-job-no-converted-epub = Buch { $book }: Das Original bleibt ohne konvertiertes EPUB 3: { $reason }
core-job-more-warnings = { $count ->
    [one] 1 weitere Warnung wird nicht angezeigt
   *[other] { $count } weitere Warnungen werden nicht angezeigt
}
core-calibre-choose-folder = Wähle den Ordner der calibre-Bibliothek.
core-calibre-not-a-library = { $folder } ist keine calibre-Bibliothek: Der Ordner hat keine Datei metadata.db. Wähle den Ordner deiner calibre-Bibliothek.
core-calibre-not-read = { $folder } kann nicht gelesen werden: Die Datei metadata.db ist beschädigt oder keine calibre-Datenbank. Öffne die Bibliothek in calibre, um sie zu prüfen, oder wähle einen anderen Ordner.
core-calibre-too-large = { $folder } kann nicht importiert werden: Die Datei metadata.db enthält mehr Daten, als { -brand-name } lesen kann. Öffne die Bibliothek in calibre, um sie zu prüfen, oder wähle einen anderen Ordner.
core-calibre-library-name = calibre-Bibliothek
core-import-stopped = Der Import ist vorzeitig abgebrochen. Starte ihn erneut.
core-call-not-run = Die Bibliotheken waren kurz beschäftigt. Versuche es erneut.
core-libraries-moving = Die Bibliotheken werden gerade zum oder vom { -brand-name }-Server verschoben. Versuche es gleich noch einmal.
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
core-source-busy = { $source } ist ausgelastet. Versuche es in ein paar Minuten erneut.
core-source-unreachable = { -brand-name } konnte { $source } nicht erreichen. Prüfe die Internetverbindung.
core-source-failed = { $source } konnte gerade nicht antworten. Versuche es später erneut.
core-source-unreadable = { $source } hat eine Antwort gegeben, die { -brand-name } nicht lesen konnte. Versuche es später erneut.
core-source-cover-unreadable = Das Cover von { $source } ist kein Bild, das { -brand-name } verwenden kann. Wähle ein Cover einer anderen Quelle.
core-source-not-found = { $source } kennt dieses Buch nicht. Prüfe Titel und Autor oder versuche eine andere Quelle.
core-connect-account-first = Verbinde zuerst dein Konto bei { $service }.
core-service-unreachable = { -brand-name } konnte { $service } nicht erreichen. Prüfe die Internetverbindung.
core-service-busy = { $service } ist ausgelastet. Versuche es in ein paar Minuten erneut.
core-service-failed = { $service } konnte gerade nicht antworten. Versuche es später erneut.
core-service-unreadable = { $service } hat eine Antwort gegeben, die { -brand-name } nicht lesen konnte. Versuche es später erneut.
core-service-another-book = Ein anderes Buch in dieser Bibliothek wird bereits mit diesem Buch auf { $service } synchronisiert.
core-service-access-refused = { $service } hat den Zugriff verweigert. Verbinde dein Konto bei { $service } erneut.
core-service-needs-key = Füge zuerst unter „Einstellungen › Lesedienste“ einen Entwicklerschlüssel für { $service } hinzu.
core-service-key-blank = Gib den Schlüssel und das Secret ein.
core-service-key-too-long = Dieser Schlüssel oder dieses Secret ist zu lang für { $service }. Prüfe beide und speichere dann erneut.
core-service-key-refused = { $service } hat diesen Schlüssel und dieses Secret nicht akzeptiert. Prüfe beides und speichere dann erneut.
core-goodreads-export-no-column = Diese Datei ist kein Goodreads-Bibliotheksexport: Die Spalte „{ $column }“ fehlt. Wähle die Datei, die „Export Library“ liefert.
core-goodreads-export-not-csv = Diese Datei ist kein Goodreads-Bibliotheksexport: Es ist keine CSV-Datei. Wähle die Datei, die „Export Library“ liefert.
core-goodreads-export-too-large = Diese Datei ist zu groß für einen Import: { -brand-name } liest bis zu { $size } MB und 100.000 Bücher. Es wurde nichts importiert. Teile die Datei und importiere dann jeden Teil.
core-service-progress-not-reading = Dieses Buch war bei der letzten Synchronisierung auf { $service } nicht im Regal „currently-reading“. Synchronisiere zuerst seinen Status mit { $service }.
core-secret-store-failed = { $system ->
    [mac] { -brand-name } konnte den Schlüsselbund dieses Macs nicht verwenden. Entsperre den Schlüsselbund oder erlaube den Zugriff und versuche es dann erneut.
   *[other] { -brand-name } konnte den Passwortspeicher dieses Computers nicht verwenden. Entsperre ihn und versuche es dann erneut.
}
core-secret-refused = macOS hat { -brand-name } nicht erlaubt, einen Schlüssel oder eine Anmeldung im Schlüsselbund zu lesen. Erlaube den Zugriff und versuche es dann erneut.
core-secret-not-decrypted = { -brand-name } konnte einen auf diesem Computer gespeicherten Schlüssel oder eine dort gespeicherte Anmeldung nicht entschlüsseln. { -brand-name } lässt die gespeicherten Daten unverändert.
core-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}

core-open-unreadable = { -brand-name } kann „{ $name }“ nicht öffnen. Die Datei ist beschädigt oder sie ist kein Buch. Öffne eine andere Kopie des Buchs.
core-open-protected = { -brand-name } kann „{ $name }“ nicht öffnen. Die Datei hat einen Kopierschutz. Öffne sie in einer App, die diesen Schutz unterstützt, zum Beispiel in der App des Shops, der sie verkauft hat.
core-open-needs-password = { -brand-name } kann „{ $name }“ nicht öffnen. Die Datei braucht ein Passwort. Öffne sie in einer App, die nach dem Passwort fragt, zum Beispiel in einem PDF-Betrachter.
core-open-gone = „{ $name }“ ist nicht mehr vorhanden. Suche die Datei und öffne sie dann erneut.
core-open-no-access = { -brand-name } hat keinen Zugriff auf „{ $name }“. Wähle die Datei erneut, um { -brand-name } Zugriff zu geben.
core-open-cannot-read = { -brand-name } kann „{ $name }“ nicht lesen. Kopiere die Datei erneut und öffne dann die Kopie.
core-open-folder = „{ $name }“ ist ein Ordner, keine Buchdatei. Wähle eine Buchdatei.
core-open-not-a-book = „{ $name }“ ist keine Buchdatei. Wähle eine Buchdatei.
core-open-too-large = „{ $name }“ ist zu groß zum Öffnen: Die Grenze liegt bei { $size } GB.
core-reader-no-epub = { $title } hat keine EPUB-Datei
core-narration-no-part = Dieser Teil der Vertonung ist nicht im Buch. Höre an einer anderen Stelle weiter.
core-narration-audio = Das Audio dieses Buchs ist beschädigt und wird daher nicht abgespielt.

core-omnibus-comic = „{ $title }“ ist ein Comic. Comics lassen sich nicht zusammenführen oder aufteilen.
core-omnibus-no-epub = „{ $title }“ hat kein EPUB.
core-omnibus-two-books = Eine Zusammenführung braucht zwei oder mehr Bücher.
core-omnibus-check-entry = Hake einen Eintrag ab, um ein neues Buch zu beginnen.

core-font-unreadable = { -brand-name } konnte diese Datei nicht lesen. Wähle die Schriftdatei erneut.
core-font-damaged = Diese Schriftdatei ist beschädigt. Wähle eine andere Schriftdatei.
core-font-exists = { -brand-name } hat bereits eine Schrift mit dem Namen „{ $family }“.
core-font-too-many = { -brand-name } kann keine weiteren Schriften speichern. Entferne zuerst eine Schrift.
core-font-not-kept = { -brand-name } konnte die Schrift nicht speichern. Versuche es erneut.
core-font-not-removed = { -brand-name } konnte die Schrift nicht entfernen. Versuche es erneut.

core-smart-shelf-exists = Es gibt bereits ein Regal mit diesem Namen.
core-smart-needs-name = Ein intelligentes Regal braucht einen Namen.
core-smart-name-too-long = Der Name des Regals ist zu lang. Verwende einen kürzeren Namen.
core-smart-rules-too-long = Diese Regeln sind zu lang. Entferne einige Regeln.
core-smart-needs-rule = Ein intelligentes Regal braucht mindestens eine Regel, und jede Regel muss vollständig sein.
core-smart-gone = Dieses intelligente Regal gibt es nicht mehr. Erstelle ein neues intelligentes Regal.
core-smart-too-many = Diese Bibliothek hat zu viele intelligente Regale. Entferne zuerst ein intelligentes Regal.
core-smart-name-taken = Es gibt bereits ein intelligentes Regal mit diesem Namen.

core-spine-none = Die Buchdatei hat kein Bild für den Buchrücken.
core-spine-not-image = Der Buchrücken ist kein JPEG-, PNG-, GIF-, TIFF-, WebP- oder BMP-Bild. Wähle ein anderes Bild.
core-word-none = Es gibt kein Wort zum Speichern.
core-notebook-search-too-long = Die Suche ist zu lang: Sie darf höchstens { $max } Zeichen haben.
core-service-book-error = { $title }: { $reason }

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

core-command-line-install-failed = { -brand-name } konnte readwyn-cli nicht installieren. Versuche es erneut, oder kopiere den Befehl und führe ihn im Terminal aus.
core-command-line-not-in-app = readwyn-cli ist Teil von { -brand-name }.app. Installiere es aus der App.
core-command-line-sandboxed = { -brand-name } kann readwyn-cli nicht selbst installieren. Kopiere den Befehl und führe ihn im Terminal aus.
