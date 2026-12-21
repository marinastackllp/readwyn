## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = De { -brand-name }-server heeft { -brand-name }.app nodig: macOS start de server vanuit de appbundel.
client-server-did-not-start = De { -brand-name }-server is niet gestart. Probeer het opnieuw.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } stuurde een antwoord dat deze versie van { -brand-name } niet kan lezen. Werk { -brand-name } op beide apparaten bij.
client-server-did-not-stop = De { -brand-name }-server is niet gestopt. Stop de server in Activiteitenweergave.
client-server-switch-in-the-app = Schakel { -brand-name }-server in of uit in { -brand-name }: readwyn-cli beheert de bibliotheken niet.
client-choose-this-mac-for-server = { $system ->
    [mac] Kies ‘Deze Mac’ bij ‘Toon bibliotheken van’ om de { -brand-name }-server in te schakelen.
   *[other] Kies ‘Deze computer’ bij ‘Toon bibliotheken van’ om de { -brand-name }-server in te schakelen.
}
client-libraries-held = { $system ->
    [mac] Een ander proces houdt de bibliotheken van deze Mac in gebruik.
   *[other] Een ander proces houdt de bibliotheken van deze computer in gebruik.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Voer het adres van de andere Mac in.
   *[other] Voer het adres van de andere computer in.
}
client-cant-reach = Kan { $name } niet bereiken. Controleer of { $name } aanstaat en probeer het opnieuw.
client-cant-reach-address = Kan { $address } niet bereiken. Controleer of beide apparaten op hetzelfde netwerk zitten en of de { -brand-name }-server daar is ingeschakeld.
client-not-readwyn = Het apparaat op { $address } reageerde niet zoals een { -brand-name }-server reageert. Controleer het adres en probeer het opnieuw.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: de socket is van een andere gebruiker
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = het andere apparaat reageert niet meer
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Een wijziging die wacht op het andere apparaat, komt van een nieuwere versie van { -brand-name }. Werk { -brand-name } bij om die wijziging en de wijzigingen erna te versturen.
client-other-mac-unreachable = { $system ->
    [mac] De andere Mac is niet bereikbaar. Controleer of hij aanstaat en probeer het opnieuw.
   *[other] De andere computer is niet bereikbaar. Controleer of hij aanstaat en probeer het opnieuw.
}
client-connect-first = { $system ->
    [mac] Maak eerst verbinding met de andere Mac.
   *[other] Maak eerst verbinding met de andere computer.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] Deze Mac handelt dit af, niet de Mac met de bibliotheken. Probeer het opnieuw.
   *[other] Deze computer handelt dit af, niet de computer met de bibliotheken. Probeer het opnieuw.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Wachten tot { $name } deze Mac toestaat.
   *[other] Wachten tot { $name } deze computer toestaat.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] { $name } gevonden. Het apparaat moet deze Mac eerst leren kennen.
   *[other] { $name } gevonden. Het apparaat moet deze computer eerst leren kennen.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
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
client-mac-paired = De Mac is gekoppeld.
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

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] De boeken van deze Mac zijn altijd beschikbaar.
   *[other] De boeken van deze computer zijn altijd beschikbaar.
}
client-not-offline = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
client-book-not-open = Het boek is niet open. Open het boek opnieuw.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] De markering kan niet worden teruggezet zolang de andere Mac niet bereikbaar is. Probeer het opnieuw als hij weer bereikbaar is.
   *[other] De markering kan niet worden teruggezet zolang de andere computer niet bereikbaar is. Probeer het opnieuw als hij weer bereikbaar is.
}
client-choose-calibre-folder = Kies de map van de calibre-bibliotheek.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } is leeg
client-no-device = Er is geen apparaat aangesloten.
client-preview-out-of-date = Deze voorvertoning is verouderd. Open de synchronisatie opnieuw.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = De kopie van het apparaat is niet geüpload.
client-device-changed = Het apparaat is tijdens de synchronisatie gewijzigd. Open de synchronisatie opnieuw.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Een bestand of map op het apparaat is een link naar een andere plek. { -brand-name } schrijft niet via een link. Haal de link weg en probeer het opnieuw.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] De andere Mac heeft de kopie van de e-⁠reader niet meer. Probeer het opnieuw.
   *[other] De andere computer heeft de kopie van de e-⁠reader niet meer. Probeer het opnieuw.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = Het andere apparaat gaf geen webpagina op om toegang toe te staan.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] De naam van het boekbestand op het apparaat is te lang voor een kopie op de andere Mac, dus { -brand-name } laat het bestand zoals het is. Sluit het apparaat aan op de Mac van de bibliotheek om het hele boek te synchroniseren.
   *[other] De naam van het boekbestand op het apparaat is te lang voor een kopie op de andere computer, dus { -brand-name } laat het bestand zoals het is. Sluit het apparaat aan op de computer van de bibliotheek om het hele boek te synchroniseren.
}
