server-level-guest = Gast
server-level-read = Lezen
server-level-admin = Beheerder
server-level-guest-summary = Boeken lezen. Er wordt niets bewaard; elk boek opent privé.
server-level-read-summary = Ook voortgang, markeringen, notities en Mijn woorden bewaren, boeken offline beschikbaar houden en een e-⁠reader synchroniseren.
server-level-admin-summary = Alles, ook boeken toevoegen en weghalen, gegevens, bibliotheken en deze instellingen wijzigen.
server-level-read-summary-spoken = Boeken lezen, en voortgang, markeringen, notities en Mijn woorden bewaren, boeken offline beschikbaar houden en een e-⁠reader synchroniseren.
server-level-admin-caution = Alleen voor een apparaat dat van jou is. Het kan voor elk apparaat boeken en bibliotheken verwijderen.
server-access = toegang ‘{ $level }’
server-ask-for = Vraag om { $access }…
server-ask-name-for = Vraag { $name } om { $access }…
server-your-access-guest = Elk boek privé lezen. Er wordt niets bewaard.
server-your-access-read = Lezen, je leespositie behouden, markeren, boeken offline beschikbaar houden en een e-⁠reader synchroniseren.
server-your-access-admin = Alles, ook boeken toevoegen en weghalen, gegevens, bibliotheken en de instellingen van de server wijzigen.

server-key-unreadable = { -brand-name } kan de bewaarde sleutel van deze server niet lezen, dus andere apparaten kunnen geen verbinding maken. Misschien heeft een nieuwere versie van { -brand-name } de sleutel bewaard, of de sleutel is beschadigd. { -brand-name } laat de sleutel zoals hij is.
server-key-not-stored = { -brand-name } kan de sleutel van deze server niet lezen of bewaren, dus andere apparaten kunnen geen verbinding maken. { $reason }
server-key-reset-reads = { -brand-name } kan de bewaarde sleutel van deze server nu lezen en maakt daarom geen nieuwe sleutel.
server-devices-connected = { $count ->
    [0] Geen apparaten verbonden
    [one] 1 apparaat verbonden
   *[other] { $count } apparaten verbonden
}
server-requests = { $count ->
    [one] 1 vraagt om verbinding
   *[other] { $count } vragen om verbinding
}
server-access-requests = { $count ->
    [one] 1 vraagt om meer toegang
   *[other] { $count } vragen om meer toegang
}
server-requests-spoken = { $count ->
    [one] 1 apparaat vraagt om verbinding
   *[other] { $count } apparaten vragen om verbinding
}
server-access-requests-spoken = { $count ->
    [one] 1 apparaat vraagt om meer toegang
   *[other] { $count } apparaten vragen om meer toegang
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Alleen deze Mac
   *[other] Alleen deze computer
}
server-listen-all = Alle netwerken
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

server-too-many-wrong-codes = Te veel verkeerde codes. Maak een nieuwe code aan.
server-same-number = Sta alleen toe als { $name } hetzelfde nummer toont.
server-sent-nothing = { -brand-name } heeft de verbinding gesloten en niets verstuurd.
server-pair-title-headless = Typ de code die { $name } geeft
server-pair-title = Typ de code die { $name } toont
server-pair-hint-headless = Voer op { $name } deze opdracht uit:
server-pair-hint = Op { $name }: Instellingen › Andere apparaten › Koppel apparaat…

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
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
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
server-list-and = { $rest } en { $last }
server-pending-one = { $list } gaat naar { $name } zodra die weer bereikbaar is.
server-pending-many = { $list } gaan naar { $name } zodra die weer bereikbaar is.
server-offline-refused = { $more ->
    [0] { $name } heeft je offline wijzigingen aan { $title } niet overgenomen. Het boek toont wat { $name } heeft.
    [one] { $name } heeft je offline wijzigingen aan { $title } en nog 1 boek niet overgenomen. De boeken tonen wat { $name } heeft.
   *[other] { $name } heeft je offline wijzigingen aan { $title } en nog { $more } boeken niet overgenomen. De boeken tonen wat { $name } heeft.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } heeft je offline wijzigingen aan 1 boek niet overgenomen. Het boek toont wat { $name } heeft.
   *[other] { $name } heeft je offline wijzigingen aan { $count } boeken niet overgenomen. De boeken tonen wat { $name } heeft.
}
server-note-refused = { $name } heeft de notitie die je offline in { $title } hebt geschreven niet overgenomen. De notitie blijft hier tot je deze kopieert of sluit.
server-notes-refused = { $count ->
    [one] { $name } heeft 1 notitie die je offline hebt geschreven niet overgenomen. De notitie blijft hier tot je deze kopieert of sluit.
   *[other] { $name } heeft { $count } notities die je offline hebt geschreven niet overgenomen. De notities blijven hier tot je ze kopieert of sluit.
}
server-note-refused-copy = Kopiëren

server-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
server-not-offline = { $title } is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
server-not-offline-untitled = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
server-waiting-for = Wachten op { $name }…
server-cant-reach = Kan { $name } niet bereiken. Controleer of { $name } aanstaat en probeer het opnieuw.
server-connecting = Verbinden

server-fallback-name = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Een ander exemplaar van { -brand-name } gebruikt de bibliotheken van deze Mac.
   *[other] Een ander exemplaar van { -brand-name } gebruikt de bibliotheken van deze computer.
}
server-cannot-listen = De { -brand-name }-server kan poort { $port } niet gebruiken. Sluit het programma dat de poort gebruikt, of kies een andere poort.
server-catalogue-cannot-listen = De catalogus kan poort { $port } niet gebruiken. Sluit het programma dat de poort gebruikt, of kies een andere poort.
server-socket-folder-not-private = Een map die { -brand-name } nodig heeft, is toegankelijk voor een andere gebruiker van deze computer. Start deze computer opnieuw op.
server-turn-on-to-connect = Schakel de { -brand-name }-server in om andere apparaten verbinding te laten maken.
server-sharing-paused = { $system ->
    [mac] Delen is gepauzeerd: deze Mac zit op een netwerk waarop je niet hebt gedeeld. Klik eerst op ‘Deel op dit netwerk’ in Instellingen › Andere apparaten om een apparaat te koppelen.
   *[other] Delen is gepauzeerd: deze computer zit op een netwerk waarop je niet hebt gedeeld. Klik eerst op ‘Deel op dit netwerk’ in Instellingen › Andere apparaten om een apparaat te koppelen.
}
server-not-the-command-host = Dit proces is niet de opdrachthost van readwyn-cli. Start readwyn-cli opnieuw en probeer het dan opnieuw.
server-command-host-no-network = De opdrachthost van readwyn-cli beheert nu de bibliotheken: die opent geen netwerkpoort. Open { -brand-name } om { -brand-name }-server in te schakelen.
server-port-range = De poort moet tussen 1 en 65535 liggen.
server-not-an-ip = { $ip } is geen IP-adres. Voer een adres in zoals 192.168.1.20.
server-upload-interrupted = De upload is onderbroken. Start de upload opnieuw.
server-too-many-uploads = Dit apparaat heeft { $count } uploads die nog bezig zijn. Wacht tot ze zijn toegevoegd en stuur er dan meer.
server-answer-not-sent = De { -brand-name }-server kon zijn antwoord niet versturen. Probeer het opnieuw.
server-almost-out-of-space = { $name } heeft bijna geen opslagruimte meer.
server-removed-this-mac = { $name } heeft dit apparaat weggehaald.
server-stopped-sharing = { $name } deelt de bibliotheken niet meer. Schakel de { -brand-name }-server op { $name } in en probeer het opnieuw.
server-only-the-app = Alleen de app op { $name } kan dit doen.
server-app-has-every-level = De app van dit apparaat heeft elk niveau.
server-level-too-low = Dit apparaat heeft het niveau ‘{ $level }’ op { $name }. Hiervoor is het niveau ‘{ $needed }’ nodig. Vraag { $name } om het niveau ‘{ $needed }’.
server-call-too-large = Dit apparaat heeft het niveau ‘{ $level }’ op { $name }. Een aanroep op dit niveau is maximaal { $size } MiB. Stuur minder tegelijk.
server-call-too-many-values = Deze aanroep bevat te veel waarden voor { $name }. Een aanroep bevat maximaal { $count } waarden. Stuur minder tegelijk.
server-other-version = Dit apparaat heeft een andere versie van { -brand-name }.
server-call-unknown = { $name } heeft een oudere versie van { -brand-name } en kan dit niet. Werk { -brand-name } bij op { $name }.
server-device-name-too-long = De naam van dit apparaat is te lang. Geef het apparaat een kortere naam.
server-device-id-not-valid = De ID van dit apparaat is ongeldig. Koppel dit apparaat opnieuw.
server-other-macos-user = { $system ->
    [mac] Een andere macOS-gebruiker kan deze bibliotheken niet gebruiken.
    [windows] Een andere Windows-gebruiker kan deze bibliotheken niet gebruiken.
   *[other] Een andere gebruiker van deze computer kan deze bibliotheken niet gebruiken.
}
server-must-pair-first = Dit apparaat moet eerst koppelen.
server-code-not-right-headless = De code klopt niet. Voer ryn-server code opnieuw uit op { $name }.
server-code-not-right = De code klopt niet. Controleer de code op { $name }.
server-no-code-headless = { $name } heeft geen koppelcode. Voer daar eerst ryn-server code uit.
server-no-code = { $name } toont geen koppelcode. Kies daar eerst ‘Koppel apparaat’.
server-blocked-headless = Te veel verkeerde codes van dit apparaat. Voer ryn-server code opnieuw uit op { $name }.
server-blocked = Te veel verkeerde codes van dit apparaat. Maak een nieuwe code aan op { $name }.
server-key-did-not-match = De sleutel van dit apparaat kwam niet overeen met de code. Maak een nieuwe code en koppel opnieuw.
server-key-not-valid = De sleutel van dit apparaat is ongeldig. Koppel dit apparaat opnieuw.
server-too-many-requests = { $name } heeft te veel verzoeken om te koppelen. Koppel in plaats daarvan met een code.
server-request-waits = Een ander verzoek van dit apparaat wacht op { $name }. Beantwoord het verzoek daar eerst.
server-request-not-open = Het verzoek is niet meer open. Vraag het opnieuw.
server-request-changed = Het verzoek is gewijzigd.
server-mac-not-paired = Het apparaat is niet gekoppeld. Koppel het eerst.
server-has-access-already = Dit apparaat heeft al { $access }.
server-sync-not-previewed = Dit apparaat heeft geen voorvertoning van deze synchronisatie gemaakt. Open de synchronisatie opnieuw.
server-only-files-it-sends = Dit apparaat kan alleen de bestanden gebruiken die het zelf stuurt. Het kan geen bestand van { $name } gebruiken.
server-device-of-another-mac = Een apparaat werkt met de computer waarop het is aangesloten. Deze computer kan geen apparaat van { $name } gebruiken.
server-device-copy-unknown = Deze kopie van het apparaat is onbekend.
server-file-does-not-exist = Dit bestand staat niet meer in de bibliotheken. Synchroniseer opnieuw en probeer het dan opnieuw.
server-not-a-file-of-libraries = Dit bestand is geen bestand van de bibliotheken, dus de { -brand-name }-server verstuurt het niet.
server-not-a-plain-file-name = ‘{ $name }’ is geen gewone bestandsnaam. Gebruik een naam zonder map.
server-file-name-too-long = De bestandsnaam ‘{ $name }’ is te lang. Geef het bestand een kortere naam en probeer het opnieuw.
server-upload-folder-not-valid = De uploadmap van dit verzoek is ongeldig. Probeer het opnieuw.

server-reader-app-needs-name = Geef de leesapp een naam.
server-reader-app-removed = Deze leesapp is weggehaald.
server-catalogue-not-found = Deze pagina staat niet in de catalogus. Ga terug naar het begin van de catalogus.
server-catalogue-could-not-answer = De catalogus kon niet op dit verzoek reageren. Probeer het opnieuw.
server-catalogue-no-page = Deze pagina staat niet in de catalogus. Ga terug naar het begin van de catalogus.
server-catalogue-sign-in = Deze catalogus vraagt om de gebruikersnaam en het wachtwoord van een leesapp. Je maakt ze aan in { -brand-name } › Instellingen › Andere apparaten › Leesapps.
server-catalogue-too-many = Te veel verbindingen. Probeer het later opnieuw.
server-catalogue-bad-request = De catalogus kent dit verzoek niet. Ga terug naar het begin van de catalogus.
server-catalogue-moved = De catalogus is verplaatst. Verbind opnieuw.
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
server-catalogue-all-summary = { $books }, op titel.
server-catalogue-search = Zoekopdracht: { $words }
server-catalogue-search-library = Zoek in { $library } op { $name }
server-catalogue-by-author = Op auteur
server-catalogue-by-author-summary = De boeken van elke auteur.
server-catalogue-by-series = Op serie
server-catalogue-by-series-summary = De boeken van elke serie, in hun volgorde.
server-catalogue-by-shelf = Op plank
server-catalogue-by-shelf-summary = De boeken van elke plank.
server-catalogue-series-book = { $series }, deel { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (origineel)
server-showing-this-device-libraries = { $system ->
    [mac] De bibliotheken op deze Mac worden getoond.
   *[other] De bibliotheken op deze computer worden getoond.
}
server-code-not-made = De code is niet gemaakt. { $reason }
server-connection-not-changed = De verbinding is niet gewijzigd. { $reason }
server-not-connected = { -brand-name } heeft geen verbinding gemaakt. { $reason }
server-not-loaded = { -brand-name } kon de verbinding niet controleren. { $reason }
server-request-not-answered = Het verzoek is niet beantwoord. { $reason }
server-request-not-sent = Het verzoek is niet verstuurd. { $reason }
