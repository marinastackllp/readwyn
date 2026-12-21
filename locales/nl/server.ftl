## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Gast
server-level-read = Lezen
server-level-admin = Beheerder
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Boeken lezen. Er wordt niets bewaard; elk boek opent privé.
server-level-read-summary = Ook voortgang, markeringen, notities en Mijn woorden bewaren, boeken offline beschikbaar houden en een Kobo synchroniseren.
server-level-admin-summary = Alles, ook boeken toevoegen en weghalen, gegevens, bibliotheken en deze instellingen wijzigen.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Boeken lezen, en voortgang, markeringen, notities en Mijn woorden bewaren, boeken offline beschikbaar houden en een Kobo synchroniseren.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Alleen voor een apparaat dat van jou is. Het kan voor elk apparaat boeken en bibliotheken verwijderen.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = toegang ‘{ $level }’
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Vraag om { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Vraag { $name } om { $access }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Elk boek privé lezen. Er wordt niets bewaard.
server-your-access-read = Lezen, je leespositie behouden, markeren, boeken offline beschikbaar houden en een Kobo synchroniseren.
server-your-access-admin = Alles, ook boeken toevoegen en weghalen, gegevens, bibliotheken en de instellingen van de server wijzigen.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } kan de bewaarde sleutel van deze server niet lezen, dus andere apparaten kunnen geen verbinding maken. Misschien heeft een nieuwere versie van { -brand-name } de sleutel bewaard, of de sleutel is beschadigd. { -brand-name } laat de sleutel zoals hij is.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } kan de bewaarde sleutel van deze server nu lezen en maakt daarom geen nieuwe sleutel.
server-devices-connected = { $count ->
    [0] Geen apparaten verbonden
    [one] 1 apparaat verbonden
   *[other] { $count } apparaten verbonden
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] 1 vraagt om verbinding
   *[other] { $count } vragen om verbinding
}
server-access-requests = { $count ->
    [one] 1 vraagt om meer toegang
   *[other] { $count } vragen om meer toegang
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] 1 apparaat vraagt om verbinding
   *[other] { $count } apparaten vragen om verbinding
}
server-access-requests-spoken = { $count ->
    [one] 1 apparaat vraagt om meer toegang
   *[other] { $count } apparaten vragen om meer toegang
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Alleen deze Mac
   *[other] Alleen deze computer
}
server-listen-all = Alle netwerken
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] Alles op je netwerken kan deze Mac bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
   *[other] Alles op je netwerken kan deze computer bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
}
server-listen-warning-network = { $system ->
    [mac] Alles op je { $network } kan deze Mac bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
   *[other] Alles op je { $network } kan deze computer bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
}
server-listen-warning-address = { $system ->
    [mac] Alles op het netwerk van { $address } kan deze Mac bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
   *[other] Alles op het netwerk van { $address } kan deze computer bereiken. Alleen gekoppelde apparaten kunnen de bibliotheken openen.
}

### Pairing.

server-too-many-wrong-codes = Te veel verkeerde codes. Maak een nieuwe code aan.
# The check of a pairing number before Allow.
server-same-number = Sta alleen toe als { $name } hetzelfde nummer toont.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } heeft de verbinding gesloten en niets verstuurd.
# The heading of the code entry.
server-pair-title-headless = Typ de code die { $name } geeft
server-pair-title = Typ de code die { $name } toont
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Voer op { $name } deze opdracht uit:
server-pair-hint = Op { $name }: Instellingen › Andere apparaten › Koppel apparaat…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Geen boeken bewaard op deze Mac
       *[other] Geen boeken bewaard op deze computer
    }
    [one] { $system ->
        [mac] 1 boek bewaard op deze Mac · { $size }
       *[other] 1 boek bewaard op deze computer · { $size }
    }
   *[other] { $system ->
        [mac] { $count } boeken bewaard op deze Mac · { $size }
       *[other] { $count } boeken bewaard op deze computer · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
    [one] Voortgang in 1 boek
   *[other] Voortgang in { $count } boeken
}
server-pending-highlights = { $count ->
    [one] 1 markering
   *[other] { $count } markeringen
}
server-pending-bookmarks = { $count ->
    [one] 1 bladwijzer
   *[other] { $count } bladwijzers
}
server-pending-words = { $count ->
    [one] 1 bewaard woord
   *[other] { $count } bewaarde woorden
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } en { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } gaat naar { $name } zodra die weer bereikbaar is.
server-pending-many = { $list } gaan naar { $name } zodra die weer bereikbaar is.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } heeft je offline wijzigingen aan { $title } niet overgenomen. Het boek toont wat { $name } heeft.
    [one] { $name } heeft je offline wijzigingen aan { $title } en nog 1 boek niet overgenomen. De boeken tonen wat { $name } heeft.
   *[other] { $name } heeft je offline wijzigingen aan { $title } en nog { $more } boeken niet overgenomen. De boeken tonen wat { $name } heeft.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } heeft je offline wijzigingen aan 1 boek niet overgenomen. Het boek toont wat { $name } heeft.
   *[other] { $name } heeft je offline wijzigingen aan { $count } boeken niet overgenomen. De boeken tonen wat { $name } heeft.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
# The toast of a book that is not available offline.
server-not-offline = { $title } is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
# The same toast for a book without a known title.
server-not-offline-untitled = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Wachten op { $name }…
# The error of Try Again.
server-cant-reach = Kan { $name } niet bereiken. Controleer of { $name } aanstaat en probeer het opnieuw.
# The status while the app connects again.
server-connecting = Verbinden

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Een ander proces houdt de bibliotheken van deze Mac in gebruik.
   *[other] Een ander proces houdt de bibliotheken van deze computer in gebruik.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = De { -brand-name }-server kan poort { $port } niet gebruiken. Sluit het programma dat de poort gebruikt, of kies een andere poort.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = De catalogus kan poort { $port } niet gebruiken. Sluit het programma dat de poort gebruikt, of kies een andere poort.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Een map die { -brand-name } nodig heeft, is toegankelijk voor een andere gebruiker van deze computer. Start deze computer opnieuw op.
server-turn-on-to-connect = Schakel de { -brand-name }-server in om andere apparaten verbinding te laten maken.
server-not-the-command-host = Dit proces is niet de opdrachthost van readwyn-cli. Start readwyn-cli opnieuw en probeer het dan opnieuw.
server-command-host-no-network = De opdrachthost van readwyn-cli beheert nu de bibliotheken: die opent geen netwerkpoort. Open { -brand-name } om { -brand-name }-server in te schakelen.
server-port-range = De poort moet tussen 1 en 65535 liggen.
server-not-an-ip = { $ip } is geen IP-adres. Voer een adres in zoals 192.168.1.20.
server-upload-interrupted = De upload is onderbroken. Start de upload opnieuw.
server-too-many-uploads = Deze Mac heeft { $count } uploads die nog bezig zijn. Wacht tot ze zijn toegevoegd en stuur er dan meer.
server-answer-not-sent = De { -brand-name }-server kon zijn antwoord niet versturen. Probeer het opnieuw.
server-almost-out-of-space = { $name } heeft bijna geen opslagruimte meer.
server-removed-this-mac = { $name } heeft deze Mac weggehaald.
server-stopped-sharing = { $name } deelt de bibliotheken niet meer. Schakel de { -brand-name }-server op { $name } in en probeer het opnieuw.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Alleen de app op { $name } kan dit doen.
server-app-has-every-level = De app van deze Mac heeft elk niveau.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Deze Mac heeft het niveau ‘{ $level }’ op { $name }. Hiervoor is het niveau ‘{ $needed }’ nodig. Vraag { $name } om het niveau ‘{ $needed }’.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Deze Mac heeft het niveau ‘{ $level }’ op { $name }. Een aanroep op dit niveau is maximaal { $size } MiB. Stuur minder tegelijk.
server-call-too-many-values = Deze aanroep bevat te veel waarden voor { $name }. Een aanroep bevat maximaal { $count } waarden. Stuur minder tegelijk.
server-other-version = Deze Mac heeft een andere versie van { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } heeft een oudere versie van { -brand-name } en kan dit niet. Werk { -brand-name } bij op { $name }.
server-device-name-too-long = De naam van dit apparaat is te lang. Geef het apparaat een kortere naam.
server-device-id-not-valid = De ID van dit apparaat is ongeldig. Koppel dit apparaat opnieuw.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Een andere macOS-gebruiker kan deze bibliotheken niet gebruiken.
    [windows] Een andere Windows-gebruiker kan deze bibliotheken niet gebruiken.
   *[other] Een andere gebruiker van deze computer kan deze bibliotheken niet gebruiken.
}
server-must-pair-first = Deze Mac moet eerst koppelen.
server-code-not-right-headless = De code klopt niet. Voer ryn-server code opnieuw uit op { $name }.
server-code-not-right = De code klopt niet. Controleer de code op { $name }.
server-no-code-headless = { $name } heeft geen koppelcode. Voer daar eerst ryn-server code uit.
server-no-code = { $name } toont geen koppelcode. Kies daar eerst ‘Koppel apparaat’.
server-blocked-headless = Te veel verkeerde codes van deze Mac. Voer ryn-server code opnieuw uit op { $name }.
server-blocked = Te veel verkeerde codes van deze Mac. Maak een nieuwe code aan op { $name }.
server-key-did-not-match = De sleutel van deze Mac kwam niet overeen met de code. Maak een nieuwe code en koppel opnieuw.
server-key-not-valid = De sleutel van deze Mac is ongeldig. Koppel deze Mac opnieuw.
server-too-many-requests = { $name } heeft te veel verzoeken om te koppelen. Koppel in plaats daarvan met een code.
server-request-waits = Een ander verzoek van deze Mac wacht op { $name }. Beantwoord het verzoek daar eerst.
server-request-not-open = Het verzoek is niet meer open. Vraag het opnieuw.
server-request-changed = Het verzoek is gewijzigd.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] De Mac is niet gekoppeld. Koppel hem eerst.
   *[other] De computer is niet gekoppeld. Koppel hem eerst.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Deze Mac heeft al { $access }.
server-sync-not-previewed = Deze Mac heeft geen voorvertoning van deze synchronisatie gemaakt. Open de synchronisatie opnieuw.
server-only-files-it-sends = Deze Mac kan alleen de bestanden gebruiken die de Mac zelf stuurt. Deze Mac kan geen bestand van { $name } gebruiken.
server-device-of-another-mac = Een apparaat werkt met de computer waarop het is aangesloten. Deze Mac kan geen apparaat van { $name } gebruiken.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Deze kopie van het apparaat is onbekend.
server-file-does-not-exist = Dit bestand staat niet meer in de bibliotheken. Synchroniseer opnieuw en probeer het dan opnieuw.
server-not-a-file-of-libraries = Dit bestand is geen bestand van de bibliotheken, dus de { -brand-name }-server verstuurt het niet.
server-not-a-plain-file-name = ‘{ $name }’ is geen gewone bestandsnaam. Gebruik een naam zonder map.
server-upload-folder-not-valid = De uploadmap van dit verzoek is ongeldig. Probeer het opnieuw.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Geef de leesapp een naam.
server-reader-app-removed = Deze leesapp is weggehaald.
server-catalogue-not-found = Deze pagina staat niet in de catalogus. Ga terug naar het begin van de catalogus.
server-catalogue-could-not-answer = De catalogus kon niet op dit verzoek reageren. Probeer het opnieuw.
server-catalogue-no-page = Deze pagina staat niet in de catalogus. Ga terug naar het begin van de catalogus.
server-catalogue-sign-in = Deze catalogus vraagt om de gebruikersnaam en het wachtwoord van een leesapp. Je maakt ze aan in { -brand-name } › Instellingen › Andere apparaten › Leesapps.
server-catalogue-too-many = Te veel verbindingen. Probeer het later opnieuw.
server-catalogue-bad-request = De catalogus kent dit verzoek niet. Ga terug naar het begin van de catalogus.
server-catalogue-moved = De catalogus is verplaatst. Verbind opnieuw.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] Deze Mac biedt de catalogus niet aan onder deze naam. Gebruik het adres van de Mac of voeg de naam toe in { -brand-name } › Instellingen › Andere apparaten › Leesapps › Andere namen.
   *[other] Deze computer biedt de catalogus niet aan onder deze naam. Gebruik het adres van de computer of voeg de naam toe in { -brand-name } › Instellingen › Andere apparaten › Leesapps › Andere namen.
}
server-catalogue-name-bad = ‘{ $name }’ is geen naam van een computer. Een naam bestaat uit letters, cijfers en koppeltekens, met punten tussen de delen, bijvoorbeeld mac.home.
server-catalogue-names-too-many = De lijst kan maximaal { $count } namen bevatten.
server-catalogue-off = De catalogus staat uit.
server-catalogue-read-only = De catalogus is alleen-lezen.
server-catalogue-other-site = De catalogus is er voor leesapps, niet voor de pagina’s van een website.
server-catalogue-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
server-catalogue-recent = Onlangs toegevoegd
server-catalogue-recent-summary = De laatst toegevoegde boeken.
server-catalogue-reading = Nu aan het lezen
server-catalogue-all = Alle boeken
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, op titel.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Zoekopdracht: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Zoek in { $library } op { $name }
server-catalogue-by-author = Op auteur
server-catalogue-by-author-summary = De boeken van elke auteur.
server-catalogue-by-series = Op serie
server-catalogue-by-series-summary = De boeken van elke serie, in hun volgorde.
server-catalogue-by-shelf = Op plank
server-catalogue-by-shelf-summary = De boeken van elke plank.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, deel { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (origineel)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] De bibliotheken op deze Mac worden getoond.
   *[other] De bibliotheken op deze computer worden getoond.
}
