## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Gast
server-level-read = Lesen
server-level-admin = Admin
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Bücher lesen. Nichts wird gespeichert; jedes Buch öffnet sich privat.
server-level-read-summary = Zusätzlich Fortschritt, Markierungen, Notizen und „Meine Wörter“ behalten, Bücher offline verfügbar halten und einen Kobo synchronisieren.
server-level-admin-summary = Alles, auch Bücher hinzufügen und entfernen sowie Details, Bibliotheken und diese Einstellungen bearbeiten.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Bücher lesen und Fortschritt, Markierungen, Notizen und „Meine Wörter“ behalten, Bücher offline verfügbar halten und einen Kobo synchronisieren.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Nur für ein Gerät, das dir gehört. Es kann Bücher und Bibliotheken für alle Geräte löschen.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = Zugriff „{ $level }“
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = { $access } anfordern …
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = { $access } bei { $name } anfordern …
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Jedes Buch privat lesen. Nichts wird gespeichert.
server-your-access-read = Lesen, deine Lesestelle behalten, markieren, Bücher offline verfügbar halten und einen Kobo synchronisieren.
server-your-access-admin = Alles, auch Bücher hinzufügen und entfernen sowie Details, Bibliotheken und die Einstellungen des Servers bearbeiten.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } kann den gespeicherten Schlüssel dieses Servers nicht lesen, daher können sich andere Geräte nicht verbinden. Vielleicht hat eine neuere Version von { -brand-name } ihn gespeichert, oder der Schlüssel ist beschädigt. { -brand-name } lässt den Schlüssel unverändert.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } kann den gespeicherten Schlüssel dieses Servers jetzt lesen und erstellt daher keinen neuen Schlüssel.
server-devices-connected = { $count ->
    [0] Keine Geräte verbunden
    [one] 1 Gerät verbunden
   *[other] { $count } Geräte verbunden
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] 1 möchte sich verbinden
   *[other] { $count } möchten sich verbinden
}
server-access-requests = { $count ->
    [one] 1 fordert mehr Zugriff an
   *[other] { $count } fordern mehr Zugriff an
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] 1 Gerät möchte sich verbinden
   *[other] { $count } Geräte möchten sich verbinden
}
server-access-requests-spoken = { $count ->
    [one] 1 Gerät fordert mehr Zugriff an
   *[other] { $count } Geräte fordern mehr Zugriff an
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Nur dieser Mac
   *[other] Nur dieser Computer
}
server-listen-all = Alle Netzwerke
# The warning under "Network" while other computers can reach the server.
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

### Pairing.

server-too-many-wrong-codes = Zu viele falsche Codes. Erstelle einen neuen Code.
# The check of a pairing number before Allow.
server-same-number = Erlaube nur, wenn { $name } dieselbe Nummer anzeigt.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } hat die Verbindung getrennt und nichts an dieses Gerät gesendet.
# The heading of the code entry.
server-pair-title-headless = Code eingeben, den { $name } ausgibt
server-pair-title = Code eingeben, den { $name } anzeigt
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Auf { $name } ausführen:
server-pair-hint = Auf { $name }: Einstellungen › Andere Geräte › Gerät koppeln …

### The books and the changes on this computer.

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
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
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
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } und { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } wird an { $name } übertragen, sobald die Verbindung wieder besteht.
server-pending-many = { $list } werden an { $name } übertragen, sobald die Verbindung wieder besteht.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } hat deine Offline-Änderungen an { $title } nicht übernommen. Das Buch zeigt, was { $name } hat.
    [one] { $name } hat deine Offline-Änderungen an { $title } und 1 weiteren Buch nicht übernommen. Die Bücher zeigen, was { $name } hat.
   *[other] { $name } hat deine Offline-Änderungen an { $title } und { $more } weiteren Büchern nicht übernommen. Die Bücher zeigen, was { $name } hat.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } hat deine Offline-Änderungen an 1 Buch nicht übernommen. Das Buch zeigt, was { $name } hat.
   *[other] { $name } hat deine Offline-Änderungen an { $count } Büchern nicht übernommen. Die Bücher zeigen, was { $name } hat.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
# The toast of a book that is not available offline.
server-not-offline = { $title } ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
# The same toast for a book without a known title.
server-not-offline-untitled = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Warten auf { $name } …
# The error of Try Again.
server-cant-reach = { $name } ist nicht erreichbar. Prüfe, ob { $name } eingeschaltet ist, und versuche es dann erneut.
# The status while the app connects again.
server-connecting = Verbindung wird hergestellt

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = WLAN
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Ein anderer Prozess belegt die Bibliotheken dieses Macs.
   *[other] Ein anderer Prozess belegt die Bibliotheken dieses Computers.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = Der { -brand-name }-Server kann den Port { $port } nicht verwenden. Schließe das Programm, das ihn verwendet, oder wähle einen anderen Port.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = Der Katalog kann den Port { $port } nicht verwenden. Schließe das Programm, das ihn verwendet, oder wähle einen anderen Port.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Ein Ordner, den { -brand-name } braucht, ist für einen anderen Benutzer dieses Computers zugänglich. Starte diesen Computer neu.
server-turn-on-to-connect = Aktiviere den { -brand-name }-Server, damit sich andere Geräte verbinden können.
server-not-the-command-host = Dieser Prozess ist nicht der Befehlshost von readwyn-cli. Starte readwyn-cli neu und versuche es dann erneut.
server-command-host-no-network = Der Befehlshost von readwyn-cli verwaltet jetzt die Bibliotheken: Er öffnet keinen Netzwerkport. Öffne { -brand-name }, um den { -brand-name }-Server zu aktivieren.
server-port-range = Der Port muss zwischen 1 und 65535 liegen.
server-not-an-ip = { $ip } ist keine IP-Adresse. Gib eine Adresse wie 192.168.1.20 ein.
server-upload-interrupted = Das Hochladen wurde unterbrochen. Starte es erneut.
server-too-many-uploads = Auf diesem Mac werden gerade { $count } Dateien hochgeladen. Warte, bis sie hinzugefügt sind, und sende dann weitere.
server-answer-not-sent = Der { -brand-name }-Server konnte seine Antwort nicht senden. Versuche es erneut.
server-almost-out-of-space = Auf { $name } ist fast kein Speicherplatz mehr frei.
server-removed-this-mac = { $name } hat diesen Mac entfernt.
server-stopped-sharing = { $name } teilt seine Bibliotheken nicht mehr. Schalte den { -brand-name }-Server auf { $name } ein und versuche es dann erneut.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Nur die App auf { $name } kann das tun.
server-app-has-every-level = Die App auf diesem Mac hat alle Stufen.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Dieser Mac hat auf { $name } die Stufe „{ $level }“. Dafür ist die Stufe „{ $needed }“ nötig. Bitte { $name } um die Stufe „{ $needed }“.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Dieser Mac hat auf { $name } die Stufe „{ $level }“. Eine Anfrage auf dieser Stufe darf höchstens { $size } MiB groß sein. Sende weniger auf einmal.
server-call-too-many-values = Diese Anfrage enthält zu viele Werte für { $name }. Eine Anfrage enthält höchstens { $count } Werte. Sende weniger auf einmal.
server-other-version = Dieser Mac hat eine andere Version von { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } hat eine ältere Version von { -brand-name } und kann das nicht. Aktualisiere { -brand-name } auf { $name }.
server-device-name-too-long = Der Name dieses Geräts ist zu lang. Gib dem Gerät einen kürzeren Namen.
server-device-id-not-valid = Die ID dieses Geräts ist ungültig. Kopple dieses Gerät erneut.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Ein anderer macOS-Benutzer kann diese Bibliotheken nicht verwenden.
    [windows] Ein anderer Windows-Benutzer kann diese Bibliotheken nicht verwenden.
   *[other] Ein anderer Benutzer dieses Computers kann diese Bibliotheken nicht verwenden.
}
server-must-pair-first = Dieser Mac muss zuerst gekoppelt werden.
server-code-not-right-headless = Der Code ist nicht richtig. Führe den Befehl ryn-server code auf { $name } erneut aus.
server-code-not-right = Der Code ist nicht richtig. Prüfe ihn auf { $name }.
server-no-code-headless = { $name } hat keinen Kopplungscode. Führe dort zuerst den Befehl ryn-server code aus.
server-no-code = { $name } zeigt keinen Kopplungscode. Wähle dort zuerst „Gerät koppeln“.
server-blocked-headless = Zu viele falsche Codes von diesem Mac. Führe den Befehl ryn-server code auf { $name } erneut aus.
server-blocked = Zu viele falsche Codes von diesem Mac. Erstelle auf { $name } einen neuen Code.
server-key-did-not-match = Der Schlüssel dieses Macs passte nicht zum Code. Erstelle einen neuen Code und kopple dann erneut.
server-key-not-valid = Der Schlüssel dieses Macs ist ungültig. Kopple diesen Mac erneut.
server-too-many-requests = { $name } hat zu viele Kopplungsanfragen. Kopple die Geräte stattdessen mit einem Code.
server-request-waits = Auf { $name } wartet noch eine andere Anfrage dieses Macs. Beantworte sie zuerst dort.
server-request-not-open = Die Anfrage ist nicht mehr offen. Frage erneut an.
server-request-changed = Die Anfrage hat sich geändert.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Der Mac ist nicht gekoppelt. Kopple ihn zuerst.
   *[other] Der Computer ist nicht gekoppelt. Kopple ihn zuerst.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Dieser Mac hat bereits { $access }.
server-sync-not-previewed = Dieser Mac hat für diese Synchronisierung keine Vorschau erstellt. Öffne die Synchronisierung erneut.
server-only-files-it-sends = Dieser Mac kann nur die Dateien verwenden, die er sendet. Er kann keine Datei von { $name } verwenden.
server-device-of-another-mac = Ein Gerät arbeitet mit dem Computer, mit dem es verbunden ist. Dieser Mac kann kein Gerät von { $name } verwenden.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Diese Kopie des Geräts ist unbekannt.
server-file-does-not-exist = Diese Datei ist nicht mehr in den Bibliotheken. Synchronisiere noch einmal und versuche es dann erneut.
server-not-a-file-of-libraries = Diese Datei ist keine Datei der Bibliotheken, daher sendet der { -brand-name }-Server sie nicht.
server-not-a-plain-file-name = „{ $name }“ ist kein einfacher Dateiname. Verwende einen Namen ohne Ordner.
server-upload-folder-not-valid = Der Upload-Ordner dieser Anfrage ist ungültig. Versuche es erneut.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Gib der Lese-App einen Namen.
server-reader-app-removed = Diese Lese-App wurde entfernt.
server-catalogue-not-found = Diese Seite ist nicht im Katalog. Kehre zum Anfang des Katalogs zurück.
server-catalogue-could-not-answer = Der Katalog konnte diese Anfrage nicht beantworten. Versuche es erneut.
server-catalogue-no-page = Diese Seite ist nicht im Katalog. Kehre zum Anfang des Katalogs zurück.
server-catalogue-sign-in = Dieser Katalog braucht den Benutzernamen und das Passwort einer Lese-App. Diese Daten werden unter „{ -brand-name } › Einstellungen › Andere Geräte › Lese-Apps“ erstellt.
server-catalogue-too-many = Zu viele Verbindungen. Versuche es später erneut.
server-catalogue-bad-request = Der Katalog kennt diese Anfrage nicht. Kehre zum Anfang des Katalogs zurück.
server-catalogue-moved = Der Katalog ist umgezogen. Stelle die Verbindung erneut her.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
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
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, nach Titel.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Suche: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Bibliothek „{ $library }“ auf { $name } durchsuchen
server-catalogue-by-author = Nach Autor
server-catalogue-by-author-summary = Die Bücher jedes Autors.
server-catalogue-by-series = Nach Reihe
server-catalogue-by-series-summary = Die Bücher jeder Reihe, in ihrer Reihenfolge.
server-catalogue-by-shelf = Nach Regal
server-catalogue-by-shelf-summary = Die Bücher jedes Regals.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, Band { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (Original)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Die Bibliotheken auf diesem Mac werden angezeigt.
   *[other] Die Bibliotheken auf diesem Computer werden angezeigt.
}
