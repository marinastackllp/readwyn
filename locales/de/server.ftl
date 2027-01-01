server-level-guest = Gast
server-level-read = Lesen
server-level-admin = Admin
server-level-guest-summary = Bücher lesen. Nichts wird gespeichert; jedes Buch öffnet sich privat.
server-level-read-summary = Zusätzlich Fortschritt, Markierungen, Notizen und „Meine Wörter“ behalten, Bücher offline verfügbar halten und einen E-⁠Reader synchronisieren.
server-level-admin-summary = Alles, auch Bücher hinzufügen und entfernen sowie Details, Bibliotheken und diese Einstellungen bearbeiten.
server-level-read-summary-spoken = Bücher lesen und Fortschritt, Markierungen, Notizen und „Meine Wörter“ behalten, Bücher offline verfügbar halten und einen E-⁠Reader synchronisieren.
server-level-admin-caution = Nur für ein Gerät, das dir gehört. Es kann Bücher und Bibliotheken für alle Geräte löschen.
server-access = Zugriff „{ $level }“
server-ask-for = { $access } anfordern …
server-ask-name-for = { $access } bei { $name } anfordern …
server-your-access-guest = Jedes Buch privat lesen. Nichts wird gespeichert.
server-your-access-read = Lesen, deine Lesestelle behalten, markieren, Bücher offline verfügbar halten und einen E-⁠Reader synchronisieren.
server-your-access-admin = Alles, auch Bücher hinzufügen und entfernen sowie Details, Bibliotheken und die Einstellungen des Servers bearbeiten.

server-key-unreadable = { -brand-name } kann den gespeicherten Schlüssel dieses Servers nicht lesen, daher können sich andere Geräte nicht verbinden. Vielleicht hat eine neuere Version von { -brand-name } ihn gespeichert, oder der Schlüssel ist beschädigt. { -brand-name } lässt den Schlüssel unverändert.
server-key-not-stored = { -brand-name } kann den Schlüssel dieses Servers nicht lesen oder speichern, daher können sich andere Geräte nicht verbinden. { $reason }
server-key-reset-reads = { -brand-name } kann den gespeicherten Schlüssel dieses Servers jetzt lesen und erstellt daher keinen neuen Schlüssel.
server-devices-connected = { $count ->
    [0] Keine Geräte verbunden
    [one] 1 Gerät verbunden
   *[other] { $count } Geräte verbunden
}
server-requests = { $count ->
    [one] 1 möchte sich verbinden
   *[other] { $count } möchten sich verbinden
}
server-access-requests = { $count ->
    [one] 1 fordert mehr Zugriff an
   *[other] { $count } fordern mehr Zugriff an
}
server-requests-spoken = { $count ->
    [one] 1 Gerät möchte sich verbinden
   *[other] { $count } Geräte möchten sich verbinden
}
server-access-requests-spoken = { $count ->
    [one] 1 Gerät fordert mehr Zugriff an
   *[other] { $count } Geräte fordern mehr Zugriff an
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Nur dieser Mac
   *[other] Nur dieser Computer
}
server-listen-all = Alle Netzwerke
server-listen-warning-all = { $system ->
    [mac] Jedes Gerät in deinen Netzwerken kann diesen Mac erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
   *[other] Jedes Gerät in deinen Netzwerken kann diesen Computer erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
}
server-listen-warning-network = { $system ->
    [mac] Jedes Gerät in deinem Netzwerk ({ $network }) kann diesen Mac erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
   *[other] Jedes Gerät in deinem Netzwerk ({ $network }) kann diesen Computer erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
}
server-listen-warning-address = { $system ->
    [mac] Jedes Gerät im Netzwerk von { $address } kann diesen Mac erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
   *[other] Jedes Gerät im Netzwerk von { $address } kann diesen Computer erreichen. Nur gekoppelte Geräte können die Bibliotheken öffnen.
}

server-too-many-wrong-codes = Zu viele falsche Codes. Erstelle einen neuen Code.
server-same-number = Erlaube nur, wenn { $name } dieselbe Nummer anzeigt.
server-sent-nothing = { -brand-name } hat die Verbindung getrennt und nichts an dieses Gerät gesendet.
server-pair-title-headless = Code eingeben, den { $name } ausgibt
server-pair-title = Code eingeben, den { $name } anzeigt
server-pair-hint-headless = Auf { $name } ausführen:
server-pair-hint = Auf { $name }: Einstellungen › Andere Geräte › Gerät koppeln …

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Keine Bücher auf diesem Mac gespeichert
       *[other] Keine Bücher auf diesem Computer gespeichert
    }
    [one] { $system ->
        [mac] 1 Buch auf diesem Mac gespeichert · { $size }
       *[other] 1 Buch auf diesem Computer gespeichert · { $size }
    }
   *[other] { $system ->
        [mac] { $count } Bücher auf diesem Mac gespeichert · { $size }
       *[other] { $count } Bücher auf diesem Computer gespeichert · { $size }
    }
}
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
server-pending-books = { $count ->
    [one] Fortschritt in 1 Buch
   *[other] Fortschritt in { $count } Büchern
}
server-pending-highlights = { $count ->
    [one] 1 Markierung
   *[other] { $count } Markierungen
}
server-pending-bookmarks = { $count ->
    [one] 1 Lesezeichen
   *[other] { $count } Lesezeichen
}
server-pending-words = { $count ->
    [one] 1 gespeichertes Wort
   *[other] { $count } gespeicherte Wörter
}
server-list-and = { $rest } und { $last }
server-pending-one = { $list } wird an { $name } übertragen, sobald die Verbindung wieder besteht.
server-pending-many = { $list } werden an { $name } übertragen, sobald die Verbindung wieder besteht.
server-offline-refused = { $more ->
    [0] { $name } hat deine Offline-Änderungen an { $title } nicht übernommen. Das Buch zeigt, was { $name } hat.
    [one] { $name } hat deine Offline-Änderungen an { $title } und 1 weiteren Buch nicht übernommen. Die Bücher zeigen, was { $name } hat.
   *[other] { $name } hat deine Offline-Änderungen an { $title } und { $more } weiteren Büchern nicht übernommen. Die Bücher zeigen, was { $name } hat.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } hat deine Offline-Änderungen an 1 Buch nicht übernommen. Das Buch zeigt, was { $name } hat.
   *[other] { $name } hat deine Offline-Änderungen an { $count } Büchern nicht übernommen. Die Bücher zeigen, was { $name } hat.
}
server-note-refused = { $name } hat die Notiz nicht übernommen, die du offline zu { $title } geschrieben hast. Sie bleibt hier, bis du sie kopierst oder schließt.
server-notes-refused = { $count ->
    [one] { $name } hat 1 Notiz nicht übernommen, die du offline geschrieben hast. Sie bleibt hier, bis du sie kopierst oder schließt.
   *[other] { $name } hat { $count } Notizen nicht übernommen, die du offline geschrieben hast. Sie bleiben hier, bis du sie kopierst oder schließt.
}
server-note-refused-copy = Kopieren

server-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
server-not-offline = { $title } ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
server-not-offline-untitled = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
server-waiting-for = Warten auf { $name } …
server-cant-reach = { $name } ist nicht erreichbar. Prüfe, ob { $name } eingeschaltet ist, und versuche es dann erneut.
server-connecting = Verbindung wird hergestellt

server-fallback-name = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
server-network-wifi = WLAN
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Eine andere Kopie von { -brand-name } verwendet die Bibliotheken dieses Macs.
   *[other] Eine andere Kopie von { -brand-name } verwendet die Bibliotheken dieses Computers.
}
server-cannot-listen = Der { -brand-name }-Server kann den Port { $port } nicht verwenden. Schließe das Programm, das ihn verwendet, oder wähle einen anderen Port.
server-catalogue-cannot-listen = Der Katalog kann den Port { $port } nicht verwenden. Schließe das Programm, das ihn verwendet, oder wähle einen anderen Port.
server-socket-folder-not-private = Ein Ordner, den { -brand-name } braucht, ist für einen anderen Benutzer dieses Computers zugänglich. Starte diesen Computer neu.
server-turn-on-to-connect = Aktiviere den { -brand-name }-Server, damit sich andere Geräte verbinden können.
server-sharing-paused = { $system ->
    [mac] Das Teilen ist pausiert: Dieser Mac ist in einem Netzwerk, in dem du nicht teilst. Um ein Gerät zu koppeln, klicke zuerst unter „Einstellungen › Andere Geräte“ auf „In diesem Netzwerk teilen“.
   *[other] Das Teilen ist pausiert: Dieser Computer ist in einem Netzwerk, in dem du nicht teilst. Um ein Gerät zu koppeln, klicke zuerst unter „Einstellungen › Andere Geräte“ auf „In diesem Netzwerk teilen“.
}
server-not-the-command-host = Dieser Prozess ist nicht der Befehlshost von readwyn-cli. Starte readwyn-cli neu und versuche es dann erneut.
server-command-host-no-network = Der Befehlshost von readwyn-cli verwaltet jetzt die Bibliotheken: Er öffnet keinen Netzwerkport. Öffne { -brand-name }, um den { -brand-name }-Server zu aktivieren.
server-port-range = Der Port muss zwischen 1 und 65535 liegen.
server-not-an-ip = { $ip } ist keine IP-Adresse. Gib eine Adresse wie 192.168.1.20 ein.
server-upload-interrupted = Das Hochladen wurde unterbrochen. Starte es erneut.
server-too-many-uploads = Auf diesem Gerät werden gerade { $count } Dateien hochgeladen. Warte, bis sie hinzugefügt sind, und sende dann weitere.
server-answer-not-sent = Der { -brand-name }-Server konnte seine Antwort nicht senden. Versuche es erneut.
server-almost-out-of-space = Auf { $name } ist fast kein Speicherplatz mehr frei.
server-removed-this-mac = { $name } hat dieses Gerät entfernt.
server-stopped-sharing = { $name } teilt seine Bibliotheken nicht mehr. Schalte den { -brand-name }-Server auf { $name } ein und versuche es dann erneut.
server-only-the-app = Nur die App auf { $name } kann das tun.
server-app-has-every-level = Die App auf diesem Gerät hat alle Stufen.
server-level-too-low = Dieses Gerät hat auf { $name } die Stufe „{ $level }“. Dafür ist die Stufe „{ $needed }“ nötig. Bitte { $name } um die Stufe „{ $needed }“.
server-call-too-large = Dieses Gerät hat auf { $name } die Stufe „{ $level }“. Eine Anfrage auf dieser Stufe darf höchstens { $size } MiB groß sein. Sende weniger auf einmal.
server-call-too-many-values = Diese Anfrage enthält zu viele Werte für { $name }. Eine Anfrage enthält höchstens { $count } Werte. Sende weniger auf einmal.
server-other-version = Dieses Gerät hat eine andere Version von { -brand-name }.
server-call-unknown = { $name } hat eine ältere Version von { -brand-name } und kann das nicht. Aktualisiere { -brand-name } auf { $name }.
server-device-name-too-long = Der Name dieses Geräts ist zu lang. Gib dem Gerät einen kürzeren Namen.
server-device-id-not-valid = Die ID dieses Geräts ist ungültig. Kopple dieses Gerät erneut.
server-other-macos-user = { $system ->
    [mac] Ein anderer macOS-Benutzer kann diese Bibliotheken nicht verwenden.
    [windows] Ein anderer Windows-Benutzer kann diese Bibliotheken nicht verwenden.
   *[other] Ein anderer Benutzer dieses Computers kann diese Bibliotheken nicht verwenden.
}
server-must-pair-first = Dieses Gerät muss zuerst gekoppelt werden.
server-code-not-right-headless = Der Code ist nicht richtig. Führe den Befehl ryn-server code auf { $name } erneut aus.
server-code-not-right = Der Code ist nicht richtig. Prüfe ihn auf { $name }.
server-no-code-headless = { $name } hat keinen Kopplungscode. Führe dort zuerst den Befehl ryn-server code aus.
server-no-code = { $name } zeigt keinen Kopplungscode. Wähle dort zuerst „Gerät koppeln“.
server-blocked-headless = Zu viele falsche Codes von diesem Gerät. Führe den Befehl ryn-server code auf { $name } erneut aus.
server-blocked = Zu viele falsche Codes von diesem Gerät. Erstelle auf { $name } einen neuen Code.
server-key-did-not-match = Der Schlüssel dieses Geräts passte nicht zum Code. Erstelle einen neuen Code und kopple dann erneut.
server-key-not-valid = Der Schlüssel dieses Geräts ist ungültig. Kopple dieses Gerät erneut.
server-too-many-requests = { $name } hat zu viele Kopplungsanfragen. Kopple die Geräte stattdessen mit einem Code.
server-request-waits = Auf { $name } wartet noch eine andere Anfrage dieses Geräts. Beantworte sie zuerst dort.
server-request-not-open = Die Anfrage ist nicht mehr offen. Frage erneut an.
server-request-changed = Die Anfrage hat sich geändert.
server-mac-not-paired = Das Gerät ist nicht gekoppelt. Kopple es zuerst.
server-has-access-already = Dieses Gerät hat bereits { $access }.
server-sync-not-previewed = Dieses Gerät hat für diese Synchronisierung keine Vorschau erstellt. Öffne die Synchronisierung erneut.
server-only-files-it-sends = Dieses Gerät kann nur die Dateien verwenden, die es sendet. Es kann keine Datei von { $name } verwenden.
server-device-of-another-mac = Ein Gerät arbeitet mit dem Computer, mit dem es verbunden ist. Dieser Computer kann kein Gerät von { $name } verwenden.
server-device-copy-unknown = Diese Kopie des Geräts ist unbekannt.
server-file-does-not-exist = Diese Datei ist nicht mehr in den Bibliotheken. Synchronisiere noch einmal und versuche es dann erneut.
server-not-a-file-of-libraries = Diese Datei ist keine Datei der Bibliotheken, daher sendet der { -brand-name }-Server sie nicht.
server-not-a-plain-file-name = „{ $name }“ ist kein einfacher Dateiname. Verwende einen Namen ohne Ordner.
server-file-name-too-long = Der Dateiname „{ $name }“ ist zu lang. Gib der Datei einen kürzeren Namen und versuche es dann erneut.
server-upload-folder-not-valid = Der Upload-Ordner dieser Anfrage ist ungültig. Versuche es erneut.

server-reader-app-needs-name = Gib der Lese-App einen Namen.
server-reader-app-removed = Diese Lese-App wurde entfernt.
server-catalogue-not-found = Diese Seite ist nicht im Katalog. Kehre zum Anfang des Katalogs zurück.
server-catalogue-could-not-answer = Der Katalog konnte diese Anfrage nicht beantworten. Versuche es erneut.
server-catalogue-no-page = Diese Seite ist nicht im Katalog. Kehre zum Anfang des Katalogs zurück.
server-catalogue-sign-in = Dieser Katalog braucht den Benutzernamen und das Passwort einer Lese-App. Diese Daten werden unter „{ -brand-name } › Einstellungen › Andere Geräte › Lese-Apps“ erstellt.
server-catalogue-too-many = Zu viele Verbindungen. Versuche es später erneut.
server-catalogue-bad-request = Der Katalog kennt diese Anfrage nicht. Kehre zum Anfang des Katalogs zurück.
server-catalogue-moved = Der Katalog ist umgezogen. Stelle die Verbindung erneut her.
server-catalogue-other-name = { $system ->
    [mac] Unter diesem Namen stellt dieser Mac den Katalog nicht bereit. Verwende seine Adresse oder füge den Namen unter „{ -brand-name } › Einstellungen › Andere Geräte › Lese-Apps › Andere Namen“ hinzu.
   *[other] Unter diesem Namen stellt dieser Computer den Katalog nicht bereit. Verwende seine Adresse oder füge den Namen unter „{ -brand-name } › Einstellungen › Andere Geräte › Lese-Apps › Andere Namen“ hinzu.
}
server-catalogue-name-bad = „{ $name }“ ist kein Computername. Ein Name besteht aus Buchstaben, Ziffern und Bindestrichen, mit Punkten zwischen seinen Teilen, zum Beispiel mac.home.
server-catalogue-names-too-many = Die Liste kann höchstens { $count } Namen enthalten.
server-catalogue-off = Der Katalog ist deaktiviert.
server-catalogue-read-only = Der Katalog ist schreibgeschützt.
server-catalogue-other-site = Der Katalog beantwortet Anfragen von Lese-Apps, nicht von Webseiten.
server-catalogue-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
server-catalogue-recent = Zuletzt hinzugefügt
server-catalogue-recent-summary = Die zuletzt hinzugefügten Bücher.
server-catalogue-reading = Aktuelle Lektüre
server-catalogue-all = Alle Bücher
server-catalogue-all-summary = { $books }, nach Titel.
server-catalogue-search = Suche: { $words }
server-catalogue-search-library = Bibliothek „{ $library }“ auf { $name } durchsuchen
server-catalogue-by-author = Nach Autor
server-catalogue-by-author-summary = Die Bücher jedes Autors.
server-catalogue-by-series = Nach Reihe
server-catalogue-by-series-summary = Die Bücher jeder Reihe, in ihrer Reihenfolge.
server-catalogue-by-shelf = Nach Regal
server-catalogue-by-shelf-summary = Die Bücher jedes Regals.
server-catalogue-series-book = { $series }, Band { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (Original)
server-showing-this-device-libraries = { $system ->
    [mac] Die Bibliotheken auf diesem Mac werden angezeigt.
   *[other] Die Bibliotheken auf diesem Computer werden angezeigt.
}
server-code-not-made = Der Code wurde nicht erstellt. { $reason }
server-connection-not-changed = Die Verbindung wurde nicht geändert. { $reason }
server-not-connected = { -brand-name } hat keine Verbindung hergestellt. { $reason }
server-not-loaded = { -brand-name } konnte die Verbindung nicht prüfen. { $reason }
server-request-not-answered = Die Anfrage wurde nicht beantwortet. { $reason }
server-request-not-sent = Die Anfrage wurde nicht gesendet. { $reason }
