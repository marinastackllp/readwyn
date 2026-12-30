import-add-prompt = Voeg toe
import-adding-books = Boeken worden toegevoegd
import-adding-progress = Boek { $current } van { $total } wordt toegevoegd
import-converting-progress = Boek { $current } van { $total } wordt naar EPUB 3 geconverteerd
import-uploading-progress = Boek { $current } van { $total } wordt geüpload
import-added = { $count ->
    [0] Geen boeken toegevoegd.
    [one] 1 boek toegevoegd.
   *[other] { $count } boeken toegevoegd.
}
import-added-to = { $count ->
    [0] Geen boeken toegevoegd.
    [one] 1 boek toegevoegd aan { $library }.
   *[other] { $count } boeken toegevoegd aan { $library }.
}
import-files-skipped = { $count ->
    [one] 1 bestand overgeslagen.
   *[other] { $count } bestanden overgeslagen.
}
import-already = { $count } al in de bibliotheek.
import-no-pages = ‘{ $name }’ overgeslagen: er staan geen pagina-afbeeldingen in.
import-failed = { $name } kon niet worden toegevoegd: { $reason }
import-more-failed = Nog { $count } mislukt.
import-not-reviewed = { $count ->
    [one] 1 bestand lijkt op een boek dat je al hebt en is daarom niet toegevoegd.
   *[other] { $count } bestanden lijken op boeken die je al hebt en zijn daarom niet toegevoegd.
}
import-the-library = de bibliotheek

import-drop-accepted = { -brand-name } voegt EPUB-, MOBI-, AZW3-, PDF- en OEB-bestanden en CBZ-, CB7- en CBT-strips toe en converteert MOBI, AZW3, PDF en OEB naar EPUB 3.
import-drop-unsaved = Bewaar of annuleer eerst je wijzigingen
import-drop-no-library = Open een bibliotheek om boeken toe te voegen
import-drop-no-library-note = Maak eerst een bibliotheek aan of importeer er een uit calibre.
import-drop-cant-add = { -brand-name } kan deze bestanden niet toevoegen
import-drop-cant-add-books = { $system ->
    [mac] Deze Mac kan geen boeken toevoegen
   *[other] Deze computer kan geen boeken toevoegen
}
import-drop-needs-admin = Voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $name }.
import-drop-add = Zet neer om { $count ->
    [one] 1 boek
   *[other] { $count } boeken
} toe te voegen aan { $library }
import-drop-skipped = { $count ->
    [one] 1 bestand wordt overgeslagen.
   *[other] { $count } bestanden worden overgeslagen.
}
import-drop-details = { $files ->
    [one] { -brand-name } leest de gegevens van het boek.
   *[other] { -brand-name } leest de gegevens van de boeken.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } leest de gegevens van het boek en converteert { $formats } naar EPUB 3.
   *[other] { -brand-name } leest de gegevens van de boeken en converteert { $formats } naar EPUB 3.
}
import-drop-list-and = { $rest } en { $last }
import-drop-row-skipped = Overgeslagen
import-drop-folder = Map
import-drop-file = Bestand
import-drop-more = en nog { $count }

import-title = Importeer uit calibre
import-subtitle = { -brand-name } kopieert je calibre-bibliotheek één keer. calibre blijft precies zoals het is.
import-field-source = calibre-bibliotheek
import-field-into = Importeer in
import-field-keeps = Wat er meekomt
import-keeps-spoken = Wat er meekomt: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Titels, auteurs, series en tags
import-keep-files = Boekbestanden en omslagen
import-keep-ids = Boek-ID’s en identificatiecodes
import-keep-ratings = Beoordelingen en recensies
import-keep-kobo = Leesgegevens van Kobo
import-keep-goodreads = Planken en datums van Goodreads
import-keep-converted = MOBI, AZW3 en PDF geconverteerd naar EPUB 3
import-choose = Kies…
import-choose-name = Kies andere calibre-bibliotheek…
import-choose-spoken = Huidige calibre-bibliotheek: { $folder }
import-scan-spoken = { $line } in { $folder }
import-scan-renamed-spoken = { $found }. De nieuwe bibliotheek heet nu { $name }.
import-choose-prompt = Kies
import-reading = De bibliotheek wordt gelezen…
import-new-library = Nieuwe bibliotheek
import-into-new-spoken = Importeer in een nieuwe bibliotheek
import-name-placeholder = Naam van bibliotheek
import-empty = Leeg
import-into-empty-spoken = { $name }, leeg
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } van { $count }
import-keep-identifiers = Identificatiecodes
import-field-books = Boeken
import-books-comparing = Zoeken naar de boeken die { $library } heeft…
import-books-new = { $new ->
    [0] { $library } heeft elk boek van deze calibre-bibliotheek.
    [one] 1 boek staat nog niet in { $library }.
   *[other] { $new } boeken staan nog niet in { $library }.
}
import-books-have-note = Vink onderaan een boek aan om nog een kopie te importeren.
import-books-have = Al in { $library } · { $count }
import-time-after-choose = De duur verschijnt zodra je de bibliotheek kiest.
import-keep-using = Je kunt { -brand-name } blijven gebruiken terwijl de import loopt. Boeken verschijnen zodra ze binnenkomen.
import-cancel = Annuleer
import-starting = De import wordt gestart
import-window-shows-library = Het venster toont nu de bibliotheek waar de boeken naartoe gaan.
import-sandbox-choose = Kies de map van je calibre-bibliotheek.
import-sandbox-note = { $system ->
    [mac] { -brand-name } kan alleen een map openen die je kiest. De Finder opent in { $default }.
   *[other] { -brand-name } kan alleen een map openen die je kiest. Het venster om de map te kiezen opent in { $default }.
}
import-sandbox-button = Kies calibre-bibliotheek…

import-device-title = Importeer van { $device }
import-device-menu = Importeer van { $device }…
import-device-welcome-line = Kopieert de boeken naar deze bibliotheek. De e-⁠reader blijft zoals hij is.
import-device-subtitle = { -brand-name } kopieert de boeken. De e-⁠reader blijft zoals hij is.
import-device-books = Boeken
import-device-reading = De e-⁠reader wordt gelezen…
import-device-new = { $count ->
    [one] 1 boek op de e-⁠reader staat niet in { $library }.
   *[other] { $count } boeken op de e-⁠reader staan niet in { $library }.
}
import-device-have = { $count ->
    [one] Nog 1 boek staat er al in.
   *[other] Nog { $count } boeken staan er al in.
}
import-device-all = Alle boeken
import-device-chosen = { $chosen } van { $total } gekozen
import-device-cannot = Deze boeken kunnen niet worden geïmporteerd · { $count }
import-device-protected = Heeft een kopieerbeveiliging
import-device-needs-password = Heeft een wachtwoord nodig
import-device-cloud = Alleen in de cloud, niet op de e-⁠reader
import-device-format = { -brand-name } leest geen { $format }-bestanden
import-device-gone = Het bestand staat niet meer op de e-⁠reader
import-device-damaged = Het bestand is beschadigd
import-device-read = { $percent } gelezen
import-device-finished = uitgelezen
import-device-not-opened = niet geopend
import-device-row-spoken = door { $author }. { $facts }
import-device-sync = Je voortgang, markeringen en notities komen mee met een synchronisatie.
import-device-sync-offer = Als de boeken binnen zijn, biedt { -brand-name } die aan.
import-device-none = Elk boek op { $device } staat al in { $library }.
import-device-no-books = Er staan geen boeken op { $device }.
import-device-cancel = Annuleer
import-device-done = Gereed
import-device-running = Importeren van { $device }
import-device-note = Houd { $device } aangesloten. Je kunt lezen terwijl de import loopt.
import-device-imported = { $books } van { $device } geïmporteerd in { $library }.
import-device-imported-none = Er zijn geen nieuwe boeken van { $device } gekomen.
import-device-left-out = { $count ->
    [one] 1 boek is niet geïmporteerd.
   *[other] { $count } boeken zijn niet geïmporteerd.
}
import-device-why-protected = { $title }: heeft een kopieerbeveiliging
import-device-why-needs-password = { $title }: heeft een wachtwoord nodig
import-device-why-cloud = { $title }: alleen in de cloud, niet op de e-⁠reader
import-device-why-format = { $title }: { -brand-name } leest geen { $format }-bestanden
import-device-why-gone = { $title }: het bestand staat niet meer op de e-⁠reader
import-device-why-damaged = { $title }: het bestand is beschadigd
import-device-more = { $count ->
    [one] Nog 1 boek is niet geïmporteerd.
   *[other] Nog { $count } boeken zijn niet geïmporteerd.
}
import-device-show = Toon de nieuwe boeken
import-device-bring = Haal voortgang en markeringen op…
import-device-unplugged = De import is gestopt: de verbinding met de e-⁠reader is verbroken.
import-device-stopped = De import is gestopt.
import-device-connect-again = { $done } van { $books } staan in { $library }. Sluit de e-⁠reader aan en importeer opnieuw om de rest op te halen.
import-device-again = { $done } van { $books } staan in { $library }. Importeer opnieuw om de rest op te halen.

import-goodreads-title = Importeer uit Goodreads
import-goodreads-subtitle = Je planken, beoordelingen, recensies en leesdatums, uit een export van Goodreads.
import-goodreads-step-open = Open op goodreads.com { $books } en daarna { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Klik op { $button }. Download de export zodra die klaar is.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Kies hier het bestand. Het heet { $file }.
import-goodreads-notice = Alleen boeken die al in { $library } staan, veranderen.
import-goodreads-notice-note = Je ziet eerst elke wijziging. Recensies komen volledig binnen, ook de lange.
import-goodreads-choose = Kies bestand…
import-goodreads-prompt = Kies
import-goodreads-not-read = { -brand-name } kon dit bestand niet lezen. Kies het bestand dat je met Export Library krijgt.
import-goodreads-too-large = Dit bestand is te groot voor een import: { -brand-name } leest tot { $size } MB. Er is niets geïmporteerd. Splits het bestand en importeer elk deel.
import-goodreads-not-text = Dit bestand is geen bibliotheekexport van Goodreads: het is geen tekstbestand. Kies het bestand dat Export Library oplevert.
import-goodreads-reading = De export wordt gelezen…
import-goodreads-reading-note = { -brand-name } zoekt elk boek van de export in { $library }.
import-goodreads-review-subtitle = { $file } · vink de wijzigingen aan die je wilt importeren. Er verandert niets totdat je importeert.
import-goodreads-found-by-id = gevonden via Goodreads-ID
import-goodreads-found-by-isbn = gevonden via ISBN
import-goodreads-found-by-title = gevonden via titel en auteur
import-goodreads-whole-review = De hele recensie, { $length } tekens. { $library } heeft de eerste { $start }: meer geeft een synchronisatie met Goodreads niet.
import-goodreads-linked = Deze komen samen binnen.
import-goodreads-import-changes = { $count ->
    [one] Importeer 1 wijziging
   *[other] Importeer { $count } wijzigingen
}
import-goodreads-import = Importeer
import-goodreads-importing = Importeren…
import-goodreads-not-imported = Niet geïmporteerd
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 boek van de export
   *[other] { $count } boeken van de export
}
import-goodreads-not-in-library = Niet in { $library }
import-goodreads-several-books = Komt overeen met { $count } boeken in { $library }
import-goodreads-another-edition = Een andere editie in de export hoort bij dit boek
import-goodreads-same = { $count ->
    [one] 1 ander boek van de export is hetzelfde in { $library }.
   *[other] { $count } andere boeken van de export zijn hetzelfde in { $library }.
}
import-goodreads-nothing = Niets te importeren
import-goodreads-nothing-other-same = { $count ->
    [one] Het andere boek van de export is hetzelfde in { $library }.
   *[other] De andere { $count } boeken van de export zijn hetzelfde in { $library }.
}
import-goodreads-nothing-all-same = { $count ->
    [one] Het boek van de export is hetzelfde in { $library }.
   *[other] De { $count } boeken van de export zijn hetzelfde in { $library }.
}
import-goodreads-nothing-none = Geen enkel boek van de export staat in { $library }.
import-goodreads-nothing-reasons = Geen enkel boek van de export kan in { $library } worden geïmporteerd. De lijst geeft de redenen.
import-goodreads-done-title = Geïmporteerd uit Goodreads
import-goodreads-done-changed = { $count ->
    [one] 1 boek gewijzigd in { $library }
   *[other] { $count } boeken gewijzigd in { $library }
}
import-goodreads-done-nothing = Er is niets gewijzigd in { $library }.
import-goodreads-done-didnt-come = { " " }· deze zijn niet binnengekomen
import-goodreads-left-unticked = Niet aangevinkt.
import-goodreads-state-imported = { $count ->
    [one] De wijzigingen van 1 boek zijn geïmporteerd uit Goodreads.
   *[other] De wijzigingen van { $count } boeken zijn geïmporteerd uit Goodreads.
}
import-device-not-loaded = De boeken van het apparaat konden niet worden geladen. { $reason }
import-goodreads-not-complete = De import uit Goodreads is niet voltooid. { $reason }
import-library-not-read = De calibre-bibliotheek is niet gelezen. { $reason }
import-not-compared = De boeken zijn niet met de bibliotheek vergeleken. { $reason }
import-not-started = De import is niet gestart. { $reason }
import-not-stopped = De import is niet gestopt. { $reason }
