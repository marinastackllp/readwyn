client-server-needs-app = De { -brand-name }-server heeft { -brand-name }.app nodig: macOS start de server vanuit de appbundel.
client-server-did-not-start = De { -brand-name }-server is niet gestart. Probeer het opnieuw.
client-server-stopped = De { -brand-name }-server is gestopt. Stop { -brand-name } en open het opnieuw.
client-bad-answer = { $name } stuurde een antwoord dat deze versie van { -brand-name } niet kan lezen. Werk { -brand-name } op beide apparaten bij.
client-server-did-not-stop = De { -brand-name }-server is niet gestopt. Stop de server in Activiteitenweergave.
client-server-switch-in-the-app = Schakel { -brand-name }-server in of uit in { -brand-name }: readwyn-cli beheert de bibliotheken niet.
client-choose-this-mac-for-server = { $system ->
    [mac] Kies ‘Deze Mac’ bij ‘Toon bibliotheken van’ om de { -brand-name }-server in te schakelen.
   *[other] Kies ‘Deze computer’ bij ‘Toon bibliotheken van’ om de { -brand-name }-server in te schakelen.
}
client-libraries-held = { $system ->
    [mac] Een ander exemplaar van { -brand-name } gebruikt de bibliotheken van deze Mac.
   *[other] Een ander exemplaar van { -brand-name } gebruikt de bibliotheken van deze computer.
}
client-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}

client-enter-address = Voer het adres van het andere apparaat in.
client-cant-reach = Kan { $name } niet bereiken. Controleer of { $name } aanstaat en probeer het opnieuw.
client-cant-reach-address = Kan { $address } niet bereiken. Controleer of beide apparaten op hetzelfde netwerk zitten en of de { -brand-name }-server daar is ingeschakeld.
client-not-readwyn = Het apparaat op { $address } reageerde niet zoals een { -brand-name }-server reageert. Controleer het adres en probeer het opnieuw.
client-socket-of-another-user = Een andere gebruiker van deze computer voert de { -brand-name }-server uit.
client-user-not-recognized = { -brand-name } is al actief, maar kon de gebruiker van dit programma niet controleren. Als dit programma als administrator wordt uitgevoerd, start het dan zonder administratorrechten.
client-stopped-answering = het andere apparaat reageert niet meer
client-queue-newer = Een wijziging die wacht op het andere apparaat, komt van een nieuwere versie van { -brand-name }. Werk { -brand-name } bij om die wijziging en de wijzigingen erna te versturen.
client-other-mac-unreachable = Het andere apparaat is niet bereikbaar. Controleer of het aanstaat en probeer het opnieuw.
client-connect-first = Maak eerst verbinding met het andere apparaat.
client-not-here = { $system ->
    [mac] Deze Mac handelt dit af, niet het apparaat met de bibliotheken. Probeer het opnieuw.
   *[other] Deze computer handelt dit af, niet het apparaat met de bibliotheken. Probeer het opnieuw.
}

client-waiting-to-allow = { $system ->
    [mac] Wachten tot { $name } deze Mac toestaat.
   *[other] Wachten tot { $name } deze computer toestaat.
}
client-needs-to-know = { $system ->
    [mac] { $name } gevonden. Het apparaat moet deze Mac eerst leren kennen.
   *[other] { $name } gevonden. Het apparaat moet deze computer eerst leren kennen.
}
client-did-not-allow = { $name } heeft { $access } niet toegestaan.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } heeft deze Mac geen toegang gegeven.
   *[other] { $name } heeft deze computer geen toegang gegeven.
}
client-removed-this-mac = { $system ->
    [mac] { $name } heeft deze Mac weggehaald. Koppel opnieuw.
   *[other] { $name } heeft deze computer weggehaald. Koppel opnieuw.
}
client-not-the-paired = { $system ->
    [mac] Dit is niet het apparaat { $name } waarmee deze Mac is gekoppeld.
   *[other] Dit is niet het apparaat { $name } waarmee deze computer is gekoppeld.
}
client-not-the-asked = { $system ->
    [mac] Dit is niet het apparaat { $name } waarmee deze Mac wilde koppelen. Controleer het adres en koppel opnieuw.
   *[other] Dit is niet het apparaat { $name } waarmee deze computer wilde koppelen. Controleer het adres en koppel opnieuw.
}
client-code-not-right = De code klopt niet. Controleer de code op { $name }.
client-mac-paired = Het apparaat is gekoppeld.
client-forget-only-another-key = { $system ->
    [mac] Deze Mac kan alleen een apparaat vergeten dat een andere sleutel toonde.
   *[other] Deze computer kan alleen een apparaat vergeten dat een andere sleutel toonde.
}
client-no-access-request-here = { $system ->
    [mac] De bibliotheken van deze Mac hebben geen toegangsverzoek nodig: deze Mac heeft elk niveau.
   *[other] De bibliotheken van deze computer hebben geen toegangsverzoek nodig: deze computer heeft elk niveau.
}
client-guest-needs-read = { $system ->
    [mac] Deze Mac heeft het niveau ‘Gast’ op { $name }. Hiervoor is het niveau ‘Lezen’ nodig.
   *[other] Deze computer heeft het niveau ‘Gast’ op { $name }. Hiervoor is het niveau ‘Lezen’ nodig.
}

client-books-always-available = { $system ->
    [mac] De boeken van deze Mac zijn altijd beschikbaar.
   *[other] De boeken van deze computer zijn altijd beschikbaar.
}
client-not-offline = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
client-book-not-open = Het boek is niet open. Open het boek opnieuw.
client-highlight-cannot-come-back = De markering kan niet worden teruggezet zolang het andere apparaat niet bereikbaar is. Probeer het opnieuw als het weer bereikbaar is.
client-choose-calibre-folder = Kies de map van de calibre-bibliotheek.
client-folder-empty = { $folder } is leeg
client-file-too-large = ‘{ $name }’ is te groot om naar het andere apparaat te versturen: de limiet is { $size } GB.
client-name-not-readable = Een bestand of map heeft een naam met tekens die de { -brand-name }-server niet kan lezen. Wijzig de naam en probeer het opnieuw.
client-no-device = Er is geen apparaat aangesloten.
client-preview-out-of-date = Deze voorvertoning is verouderd. Open de synchronisatie opnieuw.
client-copy-not-uploaded = De kopie van het apparaat is niet geüpload.
client-device-changed = Het apparaat is tijdens de synchronisatie gewijzigd. Open de synchronisatie opnieuw.
client-device-link = Een bestand of map op het apparaat is een link naar een andere plek. { -brand-name } schrijft niet via een link. Haal de link weg en probeer het opnieuw.
client-device-copy-gone = De andere computer heeft de kopie van de e-⁠reader niet meer. Probeer het opnieuw.
client-connect-page-not-web = Het andere apparaat gaf geen webpagina op om toegang toe te staan.
client-device-name-too-long = De naam van het boekbestand op het apparaat is te lang voor een kopie op de andere computer, dus { -brand-name } laat het bestand zoals het is. Sluit het apparaat aan op de computer van de bibliotheek om het hele boek te synchroniseren.
