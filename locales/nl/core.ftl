core-download-stopped = De download is gestopt: { $reason }.
core-download-unreachable = { $system ->
    [mac] deze Mac kon de server niet bereiken
   *[other] deze computer kon de server niet bereiken
}
core-download-busy = de server heeft het te druk. Probeer het over een minuut opnieuw
core-download-server-answered = de server heeft het bestand niet geleverd. Probeer het later opnieuw
core-download-not-written = het bestand kan niet op deze computer worden geschreven
core-download-not-read = een gedownload bestand kan niet worden gelezen
core-download-not-kept = een gedownload bestand kan niet worden bewaard
core-download-lost = de verbinding is verbroken
core-download-too-large = { $what ->
    [icon] de server stuurde meer dan de grootte van het symbool
    [materials] de server stuurde meer dan de grootte van de materialen
    [font] de server stuurde meer dan de grootte van het lettertype
    [voice] de server stuurde meer dan de grootte van de stem
   *[dictionary] de server stuurde meer dan de grootte van het woordenboek
}
core-download-not-expected = Een gedownload bestand is niet het verwachte bestand. Probeer het opnieuw te downloaden.
core-download-cannot-start = De download kon niet starten. Stop andere apps en probeer het opnieuw.
core-icon-gone = De server heeft dit symbool niet meer. Werk { -brand-name } bij en probeer het opnieuw.
core-materials-gone = De server heeft deze materialen niet meer. Werk { -brand-name } bij en probeer het opnieuw.
core-script-font-gone = De server heeft dit lettertype niet meer. Werk { -brand-name } bij en probeer het opnieuw.
core-voice-gone = De server heeft deze stem niet meer. Werk { -brand-name } bij en probeer het opnieuw.
core-dictionary-gone = De server heeft dit woordenboek niet meer. Werk { -brand-name } bij en probeer het opnieuw.

core-icon-helper-not-made = Het symbool van dit accent kon niet worden ingesteld. Probeer het opnieuw.
core-icon-no-program = Er ontbreekt een deel van { -brand-name }, dus het symbool van dit accent kan niet worden ingesteld. Installeer { -brand-name } opnieuw.
core-icon-stopped = hij werd gestopt
core-icon-of-the-app = Voor { $accent } is er geen symbool om te downloaden: dat is het symbool van de app.

core-dictionary-not-found = { $system ->
    [mac] Er is geen woordenboek ‘{ $name }’ op deze Mac. Kies een ander woordenboek.
   *[other] Er is geen woordenboek ‘{ $name }’ op deze computer. Kies een ander woordenboek.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } staat op deze Mac en hoeft niet te worden gedownload.
   *[other] { $name } staat op deze computer en hoeft niet te worden gedownload.
}
core-dictionary-not-removed = { $name } is niet weggehaald. Probeer het opnieuw.

core-materials-no-tier = Er is geen grootte ‘{ $id }’.
core-materials-not-removed = De materialen zijn niet weggehaald. Probeer het opnieuw.
core-script-font-not-removed = Het lettertype is niet weggehaald. Probeer het opnieuw.

core-voice-not-found = Er is geen stem ‘{ $voice }’. Kies een andere stem.
core-voice-language-needed = Er is een taal nodig.
core-voice-other-language = { $voice } spreekt deze taal niet.
core-voices-not-removed = De stemmen zijn niet weggehaald. Probeer het opnieuw.
core-voice-did-not-load = De stem kon niet worden geladen. Kies een andere stem.
core-voice-no-sample = { $voice } heeft nog geen fragment.
core-voice-none-for-book = Er staat geen stem in de taal van het boek op deze computer.
core-audiobook-cannot-start = Het maken van het luisterboek kon niet starten. Stop andere apps en probeer het opnieuw.
core-audiobook-not-removed = Het luisterboek is niet weggehaald. Probeer het opnieuw.

core-not-a-book-file = geen EPUB-, MOBI-, PDF-, OEB- of stripbestand
core-file-does-not-read = het bestand is beschadigd, of het is geen volledig boek
core-file-protected = het bestand heeft een kopieerbeveiliging, en { -brand-name } opent het niet
core-file-needs-password = het bestand heeft een wachtwoord nodig, en { -brand-name } opent het niet
core-file-changed-while-added = het bestand is gewijzigd tijdens het toevoegen; voeg het bestand opnieuw toe
core-reader-failed = het bestand kan niet worden gelezen: het inlezen van dit bestand is mislukt
core-format-already = Het boek heeft al een { $format }-bestand.
core-no-book-file = { $title } heeft geen boekbestand
core-no-text-to-count = Het boek heeft geen tekst om te tellen. Het aantal woorden en het aantal pagina’s blijven zoals ze waren.
core-book-gone = Het boek staat niet meer in de bibliotheek. Kies een ander boek.
core-highlight-gone = De markering staat niet meer in het boek. Kies een andere markering.
core-page-too-large = De pagina is te groot om te tonen: { $width } x { $height } pixels. Blader om verder te lezen.
core-page-damaged = De pagina is beschadigd of is geen afbeelding. Blader om verder te lezen.
core-page-too-complex = De pagina is te complex om te tonen. Blader om verder te lezen.
core-page-names-files = De pagina gebruikt bestanden van buiten de strip en wordt daarom niet getoond. Blader om verder te lezen.
core-book-needs-title = Een boek heeft een titel nodig.
core-cover-not-image = De omslag is geen JPEG-, PNG- of GIF-afbeelding. Kies een andere afbeelding.
core-cover-no-font = { -brand-name } heeft geen lettertype gevonden voor de tekst van de omslag. Kies een andere afbeelding.
core-file-has-no-cover = Het boekbestand heeft geen omslag.
core-bookmark-too-long = De tekst van de bladwijzer is te lang. Gebruik een kortere tekst.

core-covers-select-books = Selecteer de boeken waarvoor je omslagen wilt zoeken.
core-covers-wait = Wacht tot de omslagen zijn gevonden.
core-no-metadata-source = Er is geen metadatabron.
core-details-wait = Wacht tot de gegevens zijn gevonden.

core-no-access = macOS heeft { -brand-name } geen toegang gegeven tot { $folder }. Kies de map opnieuw.
core-command-line-no-access = { -brand-name } heeft geen toegang tot { $folder }. Sta de map toe in Instellingen › Bibliotheken › Opdrachtregel en probeer het opnieuw.

core-device-id-unreadable = { -brand-name } kan de ID van deze e-⁠reader in het bestand .readwyn/device-id niet lezen. Misschien heeft een nieuwere versie van { -brand-name } het geschreven, of het bestand is beschadigd. { -brand-name } behoudt het bestand en schrijft niet naar de e-⁠reader. Werk { -brand-name } bij, of verwijder het bestand om van de e-⁠reader een nieuw apparaat te maken.
core-sync-state-unread = Ongelezen
core-sync-state-reading = Aan het lezen
core-sync-state-finished = Uitgelezen
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } u
core-sync-hours-minutes = { $hours } u { $minutes } min
core-sync-time-and-seconds = { $time } { $seconds } s
core-sync-progress-read-on = { $progress } · gelezen op { $date }
core-sync-kobo-product = Kobo (product { $product })
core-sync-no-place = Heeft geen positie in de kopie op het apparaat ({ $reason }).
core-sync-progress-stays = De voortgang blijft in { -brand-name }. { $reason }
core-sync-no-epub = het boek heeft geen EPUB in de bibliotheek
core-sync-highlight-in-another-copy = de markering staat in een andere kopie op het apparaat
core-sync-no-highlights-kindle = markeringen gaan niet naar een Kindle
core-sync-out-of-date = Deze voorvertoning is verouderd. Open de synchronisatie opnieuw.
core-sync-other-device = Er is nu een ander apparaat aangesloten. Open de synchronisatie opnieuw.
core-sync-kobo-adding-files = { $count ->
    [one] De { $maker } voegt het boek { $files } nog toe. Werp de { $maker } uit, wacht tot hij klaar is en sluit hem opnieuw aan.
   *[other] De { $maker } voegt nog { $count } boeken ({ $files }) toe. Werp de { $maker } uit, wacht tot hij klaar is en sluit hem opnieuw aan.
}
core-sync-send-first = Niet op het apparaat. Stuur het boek eerst vanuit het boekoverzicht.
core-sync-not-in-library = Niet in deze bibliotheek.
core-sync-words-left-out = De woorden van Mijn woorden op het apparaat kunnen niet worden gelezen, dus deze synchronisatie laat ze weg. De rest van de synchronisatie gaat door.
core-sync-highlights-left-out = De markeringen op het apparaat kunnen niet worden gelezen, dus deze synchronisatie laat ze weg. De rest van de synchronisatie gaat door.
core-sync-ratings-left-out = De beoordelingen op het apparaat kunnen niet worden gelezen, dus deze synchronisatie laat ze weg. De rest van de synchronisatie gaat door.
core-sync-collections-left-out = De collecties op het apparaat kunnen niet worden gelezen, dus deze synchronisatie laat ze weg. De rest van de synchronisatie gaat door.
core-sync-highlights-of-another-book = Sommige markeringen op het apparaat kunnen van dit boek of van een ander boek zijn, dus deze synchronisatie laat ze weg. De rest van de synchronisatie gaat door.
core-sync-highlights-not-written = De markeringen op het apparaat kunnen niet veilig worden gewijzigd, dus deze synchronisatie laat de wijzigingen ervan weg. De rest van de synchronisatie gaat door.
core-sync-ratings-not-written = De beoordelingen op het apparaat kunnen niet veilig worden gewijzigd, dus deze synchronisatie laat de wijzigingen ervan weg. De rest van de synchronisatie gaat door.
core-sync-reading-not-written = De leesvoortgang op het apparaat kan niet veilig worden gewijzigd, dus deze synchronisatie laat de wijzigingen ervan weg. De rest van de synchronisatie gaat door.
core-sync-collections-not-written = De collecties op het apparaat kunnen niet veilig worden gewijzigd, dus deze synchronisatie laat de wijzigingen ervan weg. De rest van de synchronisatie gaat door.
core-sync-words-not-written = De woorden van Mijn woorden op het apparaat kunnen niet veilig worden gewijzigd, dus deze synchronisatie laat de wijzigingen ervan weg. De rest van de synchronisatie gaat door.
core-sync-highlight-too-long = Een markering of notitie op het apparaat is te lang om te synchroniseren, dus deze synchronisatie laat die weg. De rest van de synchronisatie gaat door.
core-device-not-ejected = Het apparaat kon niet worden uitgeworpen. Wacht even en probeer het opnieuw.
core-device-in-use = Het apparaat kon niet worden uitgeworpen: een ander programma gebruikt het. Sluit dat programma en probeer het opnieuw.
core-device-eject-timed-out = Het apparaat kon niet op tijd worden uitgeworpen. Probeer het opnieuw.
core-device-unknown = Geen enkele bibliotheek kent dit apparaat.
core-device-not-renamed = De naam van de e-⁠reader is niet gewijzigd, omdat de bibliotheek ‘{ $library }’ de wijziging niet kan bewaren. { $reason }
core-device-not-forgotten = De e-⁠reader is niet vergeten, omdat de bibliotheek ‘{ $library }’ de wijziging niet kan bewaren. { $reason }
core-device-name = Apparaat
core-device-book-not-there = Dit boek staat niet op het apparaat. Synchroniseer opnieuw om de boeken van het apparaat te zien.
core-device-not-connected = Het apparaat is niet aangesloten. Sluit het aan en probeer het opnieuw.
core-backup-not-found = Er is geen reservekopie met deze naam. Kies een andere reservekopie.
core-backup-other-kind = Deze reservekopie is van een ander soort e-⁠reader. Kies een reservekopie van deze e-⁠reader.
core-backup-other-device = Deze reservekopie is van een andere e-⁠reader. Kies een reservekopie van deze e-⁠reader.
core-kindle-converter-failed = de converter kon dit boek niet verwerken
core-kindle-no-comics = een Kindle leest geen strips
core-book-no-epub = het boek heeft geen EPUB-bestand
core-kindle-link-out = de map van het boek op het apparaat is een link naar buiten het apparaat
core-tolino-no-comics = een Tolino leest geen strips
core-tolino-no-file = een Tolino leest EPUB, PDF en TXT, en het boek heeft geen EPUB- of PDF-bestand
core-sync-tolino-no-place = { $count ->
    [one] De gemarkeerde tekst van 1 markering staat niet precies één keer in het boek, dus de markering komt binnen zonder plek in het boek.
   *[other] De gemarkeerde tekst van { $count } markeringen staat niet precies één keer in het boek, dus de markeringen komen binnen zonder plek in het boek.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 item van notes.txt heeft een indeling die { -brand-name } niet kent, dus deze synchronisatie laat het weg.
   *[other] { $count } items van notes.txt hebben een indeling die { -brand-name } niet kent, dus deze synchronisatie laat ze weg.
}
core-sync-tolino-no-book = { $count ->
    [one] 1 markering in notes.txt hoort bij een boek dat { -brand-name } niet op de Tolino vindt, dus deze synchronisatie laat haar weg.
   *[other] { $count } markeringen in notes.txt horen bij boeken die { -brand-name } niet op de Tolino vindt, dus deze synchronisatie laat ze weg.
}

core-tolino-lacks-model = De opslag van een Tolino noemt het model niet.
core-tolino-lacks-firmware = Deze Tolino schrijft de firmwareversie niet naar de opslag.
core-tolino-lacks-progress = Een Tolino bewaart de voortgang in een database in het apparaat, waar een computer niet bij kan.
core-tolino-lacks-status = Een Tolino bewaart de leesstatus in het apparaat, waar een computer niet bij kan.
core-tolino-lacks-rating = Een Tolino bewaart geen beoordeling waar een computer bij kan.
core-tolino-lacks-time = Een Tolino bewaart geen leestijd waar een computer bij kan.
core-tolino-lacks-colours = Het bestand notes.txt van een Tolino heeft geen kleuren. Markeringen worden als geel overgenomen, en een kleur die in { -brand-name } is ingesteld, blijft behouden.
core-tolino-lacks-deletions = Het bestand notes.txt groeit alleen maar: een markering die je op de Tolino verwijdert, blijft in het bestand staan, dus blijft ze ook in { -brand-name }.
core-tolino-lacks-highlights-to-device = Een Tolino bewaart de markeringen in het apparaat. Een computer kan alleen de kopie ervan in notes.txt lezen.
core-tolino-lacks-words = Een Tolino bewaart geen lijst met bewaarde woorden waar een computer bij kan.
core-tolino-lacks-collections = Een Tolino bewaart de collecties in het apparaat. Als je een boek van een plank stuurt, gaat het naar een map van de plank, en de Tolino maakt een collectie van de map.
core-tolino-lacks-collections-old = Een Tolino bewaart de collecties in het apparaat, en deze firmware maakt geen collectie van een map. Een boek dat je stuurt, gaat naar de map Books.
core-tolino-lacks-collections-unknown = Een Tolino bewaart de collecties in het apparaat. Deze Tolino geeft de firmwareversie niet door, dus een boek dat je stuurt, gaat naar de map Books, waar elke firmware het vindt.

core-word-not-in-library = Het bijbehorende boek, ‘{ $title }’, staat niet in deze bibliotheek.
core-word-book-not-on-device = Het bijbehorende boek staat niet op het apparaat.
core-word-book-no-readable-file = Het bijbehorende boek, ‘{ $title }’, heeft op het apparaat geen bestand dat { -brand-name } kan lezen.
core-word-other-library = Het bijbehorende boek staat in een andere bibliotheek.
core-word-title-not-on-device = Het bijbehorende boek, ‘{ $title }’, staat niet op het apparaat.
core-word-no-book = Het woord heeft geen boek in { -brand-name }.

core-health-missing = Geen { $fields }
core-health-small-cover = De omslag is { $height } pixels hoog
core-health-isbn = { $why ->
    [digit] ISBN { $isbn } heeft een verkeerd controlecijfer
    [number] Geen enkel boek heeft ISBN { $isbn }
   *[length] ISBN { $isbn } heeft de verkeerde lengte
}
core-health-series-in-title = ‘{ $part }’ in de titel
core-health-title-case = { $case ->
    [upper] Titel in hoofdletters
   *[lower] Titel in kleine letters
}
core-health-author-case = { $case ->
    [upper] Auteur in hoofdletters: { $author }
   *[lower] Auteur in kleine letters: { $author }
}
core-health-more-problems = { $more ->
    [one] { $first } En nog 1 probleem.
   *[other] { $first } En nog { $more } problemen.
}
core-health-drm = De EPUB heeft een versleuteld bestand dat geen lettertype is
core-selection-nothing-missing = De geselecteerde boeken hebben alle gegevens die ‘Opschonen’ telt.
core-health-series-gap-one = { $series }: geen deel { $number }
core-health-series-gap = { $series }: geen delen { $first }–{ $last }
core-health-series-same = Deel { $number } van { $series }, net als ‘{ $title }’
core-health-series-order = Deel { $number } verscheen in { $year }, vóór deel { $before } ({ $before_year })
core-health-spelling = ‘{ $name }’, ook geschreven als ‘{ $main }’
core-health-epub-not-open = De EPUB kan niet worden geopend: het bestand is beschadigd.
core-blob-not-a-file = Het boekbestand is een link, een pipe of een apparaat, geen bestand. { -brand-name } leest het niet. Voeg het boek opnieuw toe vanuit het bestand.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Editie { $id } op Open Library
core-health-same-text = De tekst van de boeken komt overeen
core-health-same-volume = Dezelfde serie, hetzelfde nummer en hetzelfde deel
core-health-same-work = Werk { $id } op Open Library
core-health-same-title = Dezelfde titel en auteur
core-health-same-file = Hetzelfde bestand
core-health-merge-progress-changed = De voortgang van een kopie is gewijzigd sinds de voorvertoning. Open ‘Voeg kopieën samen…’ opnieuw.
core-health-merge-comic-and-text = Een strip en een boek met tekst kunnen niet worden samengevoegd: het blijven twee aparte boeken. Voeg alleen strips samen, of alleen boeken met tekst.
core-health-series-book = { $series }, deel { $number }
core-health-changed-since-preview = ‘{ $title }’ is gewijzigd sinds de voorvertoning. Open de controle opnieuw.
core-health-title-needed = een boek heeft een titel nodig

core-first-library = Mijn bibliotheek
core-library-exists = Er bestaat al een bibliotheek met de naam ‘{ $name }’.
core-library-newer = Een nieuwere versie van { -brand-name } heeft deze bibliotheek gemaakt. Werk { -brand-name } bij om de bibliotheek te openen.
core-library-damaged = Deze bibliotheek is beschadigd en { -brand-name } kan deze niet lezen. Zet de map van de bibliotheek terug vanuit een reservekopie, of open een andere bibliotheek.
core-library-unread = { -brand-name } kan de bibliotheek ‘{ $name }’ in zijn lijst met bibliotheken niet lezen. Misschien heeft een nieuwere versie van { -brand-name } het item geschreven, of de lijst is beschadigd. { -brand-name } laat het item zoals het is en opent de andere bibliotheken.
core-library-unread-nameless = { -brand-name } kan een bibliotheek in zijn lijst met bibliotheken niet lezen. Misschien heeft een nieuwere versie van { -brand-name } het item geschreven, of de lijst is beschadigd. { -brand-name } laat het item zoals het is en opent de andere bibliotheken.
core-file-unreadable = { -brand-name } kan { $what ->
    [server] de instellingen van de { -brand-name }-server
    [access] de lijst met mappen die readwyn-cli mag gebruiken
    [tasks] de lijst met taken die { -brand-name } voortzet
    [connection] het bestand van de verbinding met het andere apparaat
    [devices] de lijst met gekoppelde apparaten
    [apps] de lijst met leesapps
   *[other] een bestand met zijn instellingen
} niet lezen. Misschien heeft een nieuwere versie van { -brand-name } het geschreven, of het is beschadigd. { -brand-name } laat het zoals het is.
core-reset-file-reads = { -brand-name } kan { $what ->
    [server] de instellingen van de { -brand-name }-server
    [access] de lijst met mappen die readwyn-cli mag gebruiken
    [tasks] de lijst met taken die { -brand-name } voortzet
    [connection] het bestand van de verbinding met het andere apparaat
    [devices] de lijst met gekoppelde apparaten
    [apps] de lijst met leesapps
   *[other] dit bestand
} nu lezen en reset het daarom niet.
core-library-last = De enige bibliotheek kan niet worden verwijderd. Maak eerst een andere bibliotheek aan.
core-library-folder-stays = De bibliotheek is verwijderd, maar de map blijft: { $folder }. Verwijder de map zelf.
core-jobs-busy = De bibliotheek voert een import uit, maakt ruimte vrij of zoekt naar omslagen of gegevens. Wacht tot dat klaar is.
core-job-stopped-unexpectedly = { -brand-name } liep tegen een onverwacht probleem aan. Start de taak opnieuw.
core-job-no-converted-epub = boek { $book }: het origineel blijft zonder geconverteerde EPUB 3: { $reason }
core-job-more-warnings = { $count ->
    [one] Nog 1 waarschuwing wordt niet getoond
   *[other] Nog { $count } waarschuwingen worden niet getoond
}
core-calibre-choose-folder = Kies de map van de calibre-bibliotheek.
core-calibre-not-a-library = { $folder } is geen calibre-bibliotheek: de map heeft geen bestand metadata.db. Kies de map van je calibre-bibliotheek.
core-calibre-not-read = { $folder } kan niet worden gelezen: het bestand metadata.db is beschadigd of is geen calibre-database. Open de bibliotheek in calibre om deze te controleren, of kies een andere map.
core-calibre-too-large = { $folder } kan niet worden geïmporteerd: het bestand metadata.db bevat meer gegevens dan { -brand-name } kan lezen. Open de bibliotheek in calibre om deze te controleren, of kies een andere map.
core-calibre-library-name = calibre-bibliotheek
core-import-stopped = De import is gestopt voordat hij klaar was. Start de import opnieuw.
core-call-not-run = De bibliotheken waren even bezet. Probeer het opnieuw.
core-libraries-moving = De bibliotheken worden verplaatst naar of van { -brand-name }-server. Probeer het zo opnieuw.
core-image-not-image = { $what ->
    [spine] De rug is geen JPEG-, PNG- of GIF-afbeelding. Kies een andere afbeelding.
   *[cover] De omslag is geen JPEG-, PNG- of GIF-afbeelding. Kies een andere afbeelding.
}
core-image-too-large = { $what ->
    [spine] De rugafbeelding is groter dan { $size } MB. Kies een kleinere afbeelding.
   *[cover] De omslagafbeelding is groter dan { $size } MB. Kies een kleinere afbeelding.
}
core-no-device = Er is geen apparaat aangesloten.
core-no-source-cover = Geen enkele bron heeft een omslag voor dit boek.
core-source-no-cover = { $source } heeft geen omslag voor dit boek.
core-source-busy = { $source } heeft het te druk. Probeer het over een paar minuten opnieuw.
core-source-unreachable = { -brand-name } kon { $source } niet bereiken. Controleer de internetverbinding.
core-source-failed = { $source } kon nu niet reageren. Probeer het later opnieuw.
core-source-unreadable = { $source } gaf een antwoord dat { -brand-name } niet kon lezen. Probeer het later opnieuw.
core-source-cover-unreadable = De omslag van { $source } is geen afbeelding die { -brand-name } kan gebruiken. Kies een omslag van een andere bron.
core-source-not-found = { $source } kent dit boek niet. Controleer de titel en de auteur, of probeer een andere bron.
core-connect-account-first = Verbind eerst je account bij { $service }.
core-service-unreachable = { -brand-name } kon { $service } niet bereiken. Controleer de internetverbinding.
core-service-busy = { $service } heeft het te druk. Probeer het over een paar minuten opnieuw.
core-service-failed = { $service } kon nu niet reageren. Probeer het later opnieuw.
core-service-unreadable = { $service } gaf een antwoord dat { -brand-name } niet kon lezen. Probeer het later opnieuw.
core-service-another-book = Een ander boek in deze bibliotheek synchroniseert al met dit boek op { $service }.
core-service-access-refused = { $service } heeft de toegang geweigerd. Verbind je account bij { $service } opnieuw.
core-service-needs-key = Voeg eerst een ontwikkelaarssleutel voor { $service } toe in Instellingen › Leesdiensten.
core-service-key-blank = Voer de sleutel en het geheim in.
core-service-key-too-long = Deze sleutel of dit geheim is te lang voor { $service }. Controleer beide en bewaar opnieuw.
core-service-key-refused = { $service } heeft deze sleutel en dit geheim niet geaccepteerd. Controleer beide en bewaar opnieuw.
core-goodreads-export-no-column = Dit bestand is geen bibliotheekexport van Goodreads: de kolom ‘{ $column }’ ontbreekt. Kies het bestand dat Export Library oplevert.
core-goodreads-export-not-csv = Dit bestand is geen bibliotheekexport van Goodreads: het is geen CSV-bestand. Kies het bestand dat Export Library oplevert.
core-goodreads-export-too-large = Dit bestand is te groot voor een import: { -brand-name } leest tot { $size } MB en 100.000 boeken. Er is niets geïmporteerd. Splits het bestand en importeer elk deel.
core-service-progress-not-reading = Dit boek stond bij de laatste synchronisatie niet op de plank ‘currently-reading’ van { $service }. Synchroniseer eerst de status van dit boek met { $service }.
core-secret-store-failed = { $system ->
    [mac] { -brand-name } kon de sleutelhanger van deze Mac niet gebruiken. Ontgrendel de sleutelhanger of sta de toegang toe en probeer het opnieuw.
   *[other] { -brand-name } kon de sleutelopslag van deze computer niet gebruiken. Ontgrendel de sleutelopslag en probeer het opnieuw.
}
core-secret-refused = macOS liet { -brand-name } geen sleutel of aanmelding in de sleutelhanger lezen. Sta de toegang toe en probeer het opnieuw.
core-secret-not-decrypted = { -brand-name } kon een sleutel of aanmelding die op deze computer is bewaard, niet ontsleutelen. { -brand-name } laat de bewaarde gegevens zoals ze zijn.
core-this-mac = { $system ->
    [mac] Deze Mac
   *[other] Deze computer
}

core-open-unreadable = { -brand-name } kan ‘{ $name }’ niet openen. Het bestand is beschadigd of het is geen boek. Open een andere kopie van het boek.
core-open-protected = { -brand-name } kan ‘{ $name }’ niet openen. Het bestand heeft een kopieerbeveiliging. Open het in een app die deze beveiliging ondersteunt, bijvoorbeeld de app van de winkel die het heeft verkocht.
core-open-needs-password = { -brand-name } kan ‘{ $name }’ niet openen. Het bestand heeft een wachtwoord nodig. Open het in een app die om het wachtwoord vraagt, bijvoorbeeld een PDF-lezer.
core-open-gone = ‘{ $name }’ is er niet meer. Zoek het bestand en open het opnieuw.
core-open-no-access = { -brand-name } heeft geen toegang tot ‘{ $name }’. Kies het bestand opnieuw om { -brand-name } toegang te geven.
core-open-cannot-read = { -brand-name } kan ‘{ $name }’ niet lezen. Kopieer het bestand opnieuw en open de kopie.
core-open-folder = ‘{ $name }’ is een map, geen boekbestand. Kies een boekbestand.
core-open-not-a-book = ‘{ $name }’ is geen boekbestand. Kies een boekbestand.
core-open-too-large = ‘{ $name }’ is te groot om te openen: de limiet is { $size } GB.
core-reader-no-epub = { $title } heeft geen EPUB-bestand
core-narration-no-part = Dit deel van de ingesproken audio staat niet in het boek. Luister vanaf een andere plek.
core-narration-audio = De audio van dit boek is beschadigd en wordt daarom niet afgespeeld.

core-omnibus-comic = ‘{ $title }’ is een strip. Strips kunnen niet worden samengevoegd of gesplitst.
core-omnibus-no-epub = ‘{ $title }’ heeft geen EPUB.
core-omnibus-two-books = Voor een samenvoeging zijn twee of meer boeken nodig.
core-omnibus-check-entry = Vink een item aan om een nieuw boek te beginnen.

core-font-unreadable = { -brand-name } kon dit bestand niet lezen. Kies het lettertypebestand opnieuw.
core-font-damaged = Dit lettertypebestand is beschadigd. Kies een ander lettertypebestand.
core-font-exists = { -brand-name } heeft al een lettertype met de naam ‘{ $family }’.
core-font-too-many = { -brand-name } kan niet meer lettertypen bewaren. Haal eerst een lettertype weg.
core-font-not-kept = { -brand-name } kon het lettertype niet bewaren. Probeer het opnieuw.
core-font-not-removed = { -brand-name } kon het lettertype niet weghalen. Probeer het opnieuw.

core-smart-shelf-exists = Er is al een plank met deze naam.
core-smart-needs-name = Een slimme plank heeft een naam nodig.
core-smart-name-too-long = De naam van de plank is te lang. Gebruik een kortere naam.
core-smart-rules-too-long = Deze regels zijn te lang. Haal enkele regels weg.
core-smart-needs-rule = Een slimme plank heeft ten minste één regel nodig, en elke regel moet volledig zijn.
core-smart-gone = Deze slimme plank bestaat niet meer. Maak een nieuwe slimme plank.
core-smart-too-many = Deze bibliotheek heeft te veel slimme planken. Haal eerst een slimme plank weg.
core-smart-name-taken = Er is al een slimme plank met deze naam.

core-spine-none = Het boekbestand heeft geen rugafbeelding.
core-spine-not-image = De rug is geen JPEG-, PNG-, GIF-, TIFF-, WebP- of BMP-afbeelding. Kies een andere afbeelding.
core-word-none = Er is geen woord om te bewaren.
core-notebook-search-too-long = De zoekopdracht is te lang: die mag hoogstens { $max } tekens hebben.
core-service-book-error = { $title }: { $reason }

core-accent-american = Amerikaans
core-accent-brazilian = Braziliaans
core-accent-british = Brits
core-accent-british-scottish = Brits · Schots
core-accent-chinese = Chinees
core-accent-czech = Tsjechisch
core-accent-dutch = Nederlands
core-accent-finnish = Fins
core-accent-flemish = Vlaams
core-accent-french = Frans
core-accent-german = Duits
core-accent-italian = Italiaans
core-accent-polish = Pools
core-accent-russian = Russisch
core-accent-spanish = Spaans

core-command-line-install-failed = { -brand-name } kon readwyn-cli niet installeren. Probeer het opnieuw, of kopieer de opdracht en voer die uit in Terminal.
core-command-line-not-in-app = readwyn-cli is onderdeel van { -brand-name }.app. Installeer het vanuit de app.
core-command-line-sandboxed = { -brand-name } kan readwyn-cli niet zelf installeren. Kopieer de opdracht en voer die uit in Terminal.
