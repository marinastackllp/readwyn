## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Status
sync-field-progress = Voortgang
sync-field-rating = Beoordeling
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Leestijd
# What a row of the preview does.
sync-action-add = Toevoegen
sync-action-update = Bijwerken
sync-action-delete = Verwijderen
sync-action-keep = Behouden
sync-action-set = Instellen
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Toevoegen
sync-change-update = Bijwerken
sync-change-delete = Verwijderen
sync-change-keep = Behouden
# The thing that a change changes: "Add · Note".
sync-item-note = Notitie
sync-item-highlight = Markering
sync-item-colour = Kleur
sync-item-date = Datum
sync-item-word = Woord
sync-item-shelf = Plank

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Model
sync-feature-firmware = Firmwareversie
sync-feature-progress = Voortgang
sync-feature-status = Leesstatus
sync-feature-rating = Beoordeling
sync-feature-time-read = Leestijd
sync-feature-progress-to-device = Voortgang naar het apparaat
sync-feature-reading-to-device = Leesstatus, beoordeling en leestijd naar het apparaat
sync-feature-highlight-colours = Markeringskleuren
sync-feature-highlight-deletions = Verwijderde markeringen
sync-feature-highlights-to-device = Markeringen en notities naar het apparaat
sync-feature-my-words = Mijn woorden
sync-feature-my-words-to-device = Mijn woorden naar het apparaat
sync-feature-collections = Planken als collecties
sync-feature-collections-to-device = Planken naar het apparaat
# The title of a sync in the history.
sync-record-from-device = Apparaat → { -brand-name }
sync-record-to-device = { -brand-name } → Apparaat
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Bestand
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = voortgang
sync-carries-highlights = markeringen
sync-carries-notes = notities
sync-carries-status = status
sync-carries-rating = beoordeling
# How long the reader read the book.
sync-carries-time-read = leestijd
sync-carries-shelves = planken
sync-carries-my-words = Mijn woorden

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Apparaat → { -brand-name }
sync-rules-app-device = { -brand-name } → Apparaat
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Controleer opnieuw
sync-rules-review = Controleer
sync-rules-counted-again-after-last-sync = Opnieuw geteld na de laatste synchronisatie.
sync-rules-connected = Aangesloten
sync-rules-app-can-see-model-books = { -brand-name } kan het model en je boeken zien nadat je toegang geeft.
sync-rules-not-yet-added-by-device = nog niet toegevoegd door het apparaat
sync-rules-not-opened = niet geopend
sync-rules-on-the-sd-card = op de SD-kaart
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Planken, beoordelingen, recensies en leesdatums
sync-rules-convert-epub-kepub-when-sending = Converteer EPUB naar KEPUB bij het versturen
sync-rules-kobos-own-format-better-page = Het eigen formaat van Kobo: betere paginanummers en leesstatistieken. De tekst blijft hetzelfde.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Boeken sturen als persoonlijke documenten
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = De Kindle toont ze onder Documenten, niet onder Boeken.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Behoud uitgelezen boeken
sync-rules-device-app-leaves-out-status = ‘Apparaat → { -brand-name }’ wijzigt de status, voortgang of leestijd niet van een boek dat in { -brand-name } voor 100% gelezen is.
sync-rules-merge-highlights-notes-words = Voeg markeringen, notities en woorden samen
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Als dit uit staat, worden ze vervangen, zodat elk boek op het doel precies gelijk wordt aan de bron.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Sta toegang toe in de browser en voltooi daarna de verbinding.
sync-rules-not-connected = Niet verbonden
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Ontwikkelaarssleutel nodig · Instellingen › Leesdiensten
sync-rules-connected-needs-access = Aangesloten · toegang nodig
sync-rules-connected-up-to-date = Aangesloten · bijgewerkt
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Aangesloten · bezet
sync-rules-connected-in-use = Aangesloten · in gebruik
sync-rules-connected-no-permission = Aangesloten · geen toestemming
sync-rules-connect-kobo-kindle-usb-cable = Sluit een Kobo of Kindle aan met een USB-kabel
sync-rules-in-app = in { -brand-name }
sync-rules-on-the-device = op het apparaat
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Geen
sync-rules-no-note = Geen notitie
sync-rules-a-shelf-in-app = een plank in { -brand-name }
sync-rules-not-device-replacing-deletes-here = Niet op het apparaat. Bij vervangen wordt dit hier verwijderd.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = niet aangevinkt

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Verbonden.
sync-state-allow-access-browser-then-click = Sta toegang toe in de browser en klik daarna op ‘Voltooi verbinding’.
sync-state-disconnected = Verbinding verbroken.
sync-state-apply = Pas toe

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Synchronisatie
sync-screen-eject-device = Werp apparaat uit
sync-screen-no-device-connected = Geen apparaat aangesloten
sync-screen-connect-kobo-kindle-sync-reads = Sluit je Kobo of Kindle aan met een USB-kabel. Tik op het scherm van een Kobo op ‘Verbinden’. Een synchronisatie leest het apparaat alleen uit, tot je die controleert.
sync-screen-options = Opties
sync-screen-your-devices = Je e-⁠readers
sync-screen-finder-window-opens-at-device = Er opent een Finder-venster met het apparaat. Klik op ‘Sta toe’.
sync-screen-choose-what-to-sync = Kies wat je wilt synchroniseren
sync-screen-run-either-direction-first-only = Voer eerst een van beide richtingen uit, of maar één. Je ziet elke wijziging voordat er iets wordt geschreven.
sync-screen-where-two-differ-target-takes = Waar de twee verschillen, krijgt het doel de waarde van de bron.
sync-screen-so-order-matters-after-you = De volgorde is dus belangrijk: nadat je één richting toepast, telt de andere richting de wijzigingen opnieuw.
sync-screen-up-to-date = Bijgewerkt
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Er staat nog geen boek aan beide kanten
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Stuur eerst een boek naar je { $maker }
sync-screen-how-to-send = Een synchronisatie kopieert geen boeken. Wijs in de bibliotheek een omslag aan en klik op ‘{ $button }’.
# The button of the notice: it shows the library.
sync-screen-open-library = Open bibliotheek
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Geen wijzigingen
sync-screen-counting-changes = Wijzigingen worden geteld…
sync-screen-hide = Verberg
sync-screen-show = Toon
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] De synchronisatie slaat het over. Een synchronisatie voegt nooit boeken toe aan het apparaat en haalt er nooit boeken van weg: stuur of haal een boek weg vanuit zijn boekoverzicht.
   *[other] De synchronisatie slaat ze over. Een synchronisatie voegt nooit boeken toe aan het apparaat en haalt er nooit boeken van weg: stuur of haal een boek weg vanuit zijn boekoverzicht.
}
sync-screen-keep-one-app-add-its = Om er een in { -brand-name } te behouden, voeg je het bestand toe met ‘Voeg boeken toe’. De volgende synchronisatie neemt het boek dan mee.
sync-screen-app-leaves-these-out-every = { -brand-name } laat deze weg uit elke synchronisatie met dit apparaat.
sync-screen-options-for-this-device = Opties voor dit apparaat
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Tot de eerste synchronisatie van dit apparaat of het eerste boek dat je ernaartoe stuurt, wijzigen deze schakelaars de standaardwaarden van Instellingen › E-⁠readers, voor elke e-⁠reader zonder eigen opties.
sync-screen-reading-services = Leesdiensten
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Verbreek verbinding…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Annuleer
sync-screen-recent-syncs = Recente synchronisaties
sync-screen-wait = Wacht
sync-screen-stop-and-eject = Stop en werp uit
sync-screen-wait-sync-finish-before-you = Wacht tot de synchronisatie klaar is voordat je het apparaat loskoppelt, anders kan het apparaat zijn markeringen kwijtraken.
sync-screen-ejecting-the-device = Het apparaat wordt uitgeworpen
sync-screen-allow = Sta toe
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Wijzig naam…
sync-screen-rename-spoken = Wijzig naam van { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Naam van het apparaat
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Bewaar

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Voeg markeringen, notities en woorden samen
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Behoud uitgelezen boeken
sync-review-review-the-sync = Controleer de synchronisatie
sync-review-nothing-change-device-app-agree = Niets te wijzigen: het apparaat en { -brand-name } komen overeen.
sync-review-left-out = Weggelaten

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Experimenteel

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Het apparaat wordt gelezen
sync-ui-actions-syncing = Synchroniseren
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Verbinden

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = apparaat
sync-not-available = Niet beschikbaar op je { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Niet beschikbaar op je apparaat
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = De { $maker } is bezet
sync-blocked-held = Een ander programma gebruikt de { $maker }
sync-blocked-no-permission = { -brand-name } kan de { $maker } niet openen
sync-try-again = Probeer opnieuw
sync-changes = { $count ->
    [one] 1 wijziging
   *[other] { $count } wijzigingen
}
sync-in-books = { $count ->
    [one] in 1 boek
   *[other] in { $count } boeken
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Controleer { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Opnieuw geteld na de laatste synchronisatie: { $books } wordt niet meer teruggezet.
sync-counted-again-many = Opnieuw geteld na de laatste synchronisatie: { $books } worden niet meer teruggezet.
sync-nothing-goes = Er gaat niets van de bibliotheek naar je { $maker }. De lijst hieronder vertelt waarom.
# The same text for a device without a model name.
sync-nothing-goes-device = Er gaat niets van de bibliotheek naar je apparaat. De lijst hieronder vertelt waarom.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Stuur boeken en haal ze weg vanuit hun boekoverzicht: EPUB, PDF en TXT gaan naar de map Books, en een boek van een plank gaat naar een map van de plank. Verder gaat er niets naar deze Tolino. De lijst hieronder vertelt waarom.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } en { $last }
# $library is the name of the open library.
sync-bring = Breng { $list } over van je { $maker } naar { $library }.
sync-send = Stuur { $list } van { $library } naar je { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = Je { $maker } voegt de boeken die je hebt gestuurd toe bij het uitwerpen. Werp het apparaat uit, wacht tot het klaar is en sluit het opnieuw aan om deze wijzigingen te sturen.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $changes } { $when } toegepast.
sync-applied-unticked = { $applied } { $count } niet aangevinkt.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 boek op het apparaat
   *[other] { $count } boeken op het apparaat
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 gestuurd, wordt toegevoegd na het uitwerpen
   *[other] { $count } gestuurd, worden toegevoegd na het uitwerpen
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Werp uit om 1 boek toe te voegen
   *[other] Werp uit om { $count } boeken toe te voegen
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] Er is nog 1 e-⁠reader aangesloten
   *[other] Er zijn nog { $count } e-⁠readers aangesloten
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } vrij
sync-firmware = firmware { $version }
sync-since = synchroniseert sinds { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 boek gesynchroniseerd
   *[other] { $count } boeken gesynchroniseerd
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Kies wat je synchroniseert · { $changes }
sync-menu-sync-up-to-date = Kies wat je synchroniseert · bijgewerkt
sync-connected-over = Aangesloten via { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = deze bibliotheek
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } op { $device } staat niet in { $library }
   *[other] { $books } op { $device } staan niet in { $library }
}
sync-read-on-device = { $percent } gelezen op het apparaat
# A time of a sync: "Today, 14:02".
sync-today-at = Vandaag, { $time }
sync-yesterday-at = Gisteren, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = vandaag, { $time }
sync-yesterday-at-in-line = gisteren, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = vandaag
sync-yesterday = gisteren
sync-last-synced = laatst gesynchroniseerd { $when }
sync-service-line = { $what } · laatst gesynchroniseerd { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Voltooi verbinding met { $name }
sync-connect = Verbind met { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Voeg sleutel toe…
# The result of a sync in the list of recent syncs.
sync-applied = Toegepast: { $changes }
sync-applied-left-out = Toegepast: { $changes } · weggelaten: { $left_out }
sync-books-changed = { $count ->
    [one] 1 boek gewijzigd
   *[other] { $count } boeken gewijzigd
}
sync-connected-changes = Aangesloten · { $changes } te controleren
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Aangesloten · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 wijziging van je { $maker }
   *[other] { $count } wijzigingen van je { $maker }
}
sync-changes-to-maker = { $count ->
    [one] 1 wijziging naar je { $maker }
   *[other] { $count } wijzigingen naar je { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Aangesloten · 1 boek niet in deze bibliotheek
   *[other] Aangesloten · { $count } boeken niet in deze bibliotheek
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Laatst: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = ‘{ $word }’ blijft { $place }; samenvoegen verwijdert niets.
sync-on-maker = op je { $maker }
sync-shelf-stays = Het boek blijft in ‘{ $shelf }’ { $place }; samenvoegen verwijdert niets.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = het boek verdwijnt uit { $place }
sync-collection-on = een collectie op je { $maker }
sync-moves-back = Je { $maker } is verder. Dit zet het apparaat terug naar { $to }. Voer eerst ‘Apparaat → { -brand-name }’ uit om { $keep } te behouden.
sync-here = hier
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · later { $side } gewijzigd
sync-changed-later-on = · later { $side } gewijzigd, op { $date }
sync-not-in-app = Niet in { -brand-name }. Bij vervangen wordt dit verwijderd van je { $maker }.
sync-highlight-stays = Blijft { $place }; samenvoegen verwijdert niets.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = aangevinkt: { $on }
sync-kept = behouden door samenvoegen: { $kept }
sync-ticked-of = { $on } van { $all ->
    [one] 1 wijziging
   *[other] { $all } wijzigingen
} aangevinkt
sync-left-out-word = Woord · ‘{ $word }’
sync-left-out-highlight = Markering · { $title }
sync-left-out-shelf = Plank · ‘{ $shelf }’
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = { $changes } toegepast vanaf { $device }.
sync-applied-to = { $changes } toegepast op { $device }.
sync-backed-up-kobo = Er is een reservekopie gemaakt van de database van het apparaat.
sync-backed-up-kindle = Er is een reservekopie gemaakt van de bestanden van de Kindle.
sync-review-subtitle = { $device } · vink aan wat je wilt wijzigen. Er wordt niets geschreven totdat je de wijzigingen toepast.
sync-quote-note = Notitie: ‘{ $note }’
sync-still-writing = { -brand-name } schrijft nog naar je { $maker }
sync-state-sent-received = { $sent } boeken verstuurd, { $received } boeken ontvangen.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 boek is niet gesynchroniseerd. { $first }
   *[other] { $count } boeken zijn niet gesynchroniseerd. Het eerste: { $first }
}
sync-state-ejected = { $name } is uitgeworpen. Je kunt het apparaat loskoppelen.
sync-state-apply-changes = { $count ->
    [one] Pas 1 wijziging toe
   *[other] Pas { $count } wijzigingen toe
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Selecteer het apparaat { $name } zelf.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· deze worden niet gesynchroniseerd
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Geef { -brand-name } toegang tot { $name }
sync-screen-pick-once = macOS vraagt je om het apparaat één keer te kiezen. { -brand-name } onthoudt het, dus je ziet dit niet meer voor je { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS vraagt je om het apparaat één keer te kiezen. { -brand-name } onthoudt het, dus je ziet dit niet meer voor dit apparaat.
sync-screen-select = Selecteer { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Bijgewerkt. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Er staat nog geen boek aan beide kanten. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Wijzigingen worden geteld. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Geen wijzigingen. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 boek op { $device } staat niet in deze bibliotheek
   *[other] { $count } boeken op { $device } staan niet in deze bibliotheek
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Wijzigingen
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = { $old } naar { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, nieuw
sync-review-change-changed-spoken = { $field }, gewijzigd
sync-review-change-deleted-spoken = { $field }, wordt verwijderd
sync-review-change-kept-spoken = { $field }, behouden
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = ongeveer pagina { $page }
sync-review-page-spoken = pagina { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 ster
   *[other] { $count } sterren
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = gesynchroniseerd met { -brand-name } sinds { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Als dit aan staat, blijven de markeringen, notities en woorden behouden die alleen de ontvangende kant heeft. Als dit uit staat, worden ze vervangen, zodat elk boek in de bibliotheek en op je { $maker } hetzelfde wordt.
sync-merge-spoken-from-device = Als dit aan staat, blijven de markeringen, notities en woorden behouden die alleen de bibliotheek heeft. Als dit uit staat, worden ze vervangen, zodat elk boek in de bibliotheek precies gelijk wordt aan het boek op je { $maker }.
sync-merge-spoken-to-device = Als dit aan staat, blijven de markeringen, notities en woorden behouden die alleen je { $maker } heeft. Als dit uit staat, worden ze vervangen, zodat elk boek op het apparaat precies gelijk wordt aan het boek in de bibliotheek.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Als dit aan staat, blijven de boeken die in de bibliotheek voor 100% gelezen zijn, uitgelezen: een synchronisatie vanaf je { $maker } laat hun status, voortgang en leestijd weg. Als dit uit staat, worden die van het apparaat overgenomen, ook voor een uitgelezen boek.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Boeken die niet in deze bibliotheek staan
sync-device-book-spoken = { $title }, door { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] status
   *[other] { $count } wijzigingen van de status
}
sync-review-kind-progress = { $count ->
    [one] voortgang
   *[other] { $count } wijzigingen van de voortgang
}
sync-review-kind-rating = { $count ->
    [one] beoordeling
   *[other] { $count } wijzigingen van de beoordeling
}
sync-review-kind-time-read = { $count ->
    [one] leestijd
   *[other] { $count } wijzigingen van de leestijd
}
sync-review-kind-highlight = { $count ->
    [one] 1 markering
   *[other] { $count } markeringen
}
sync-review-kind-note = { $count ->
    [one] 1 notitie
   *[other] { $count } notities
}
sync-review-kind-colour = { $count ->
    [one] 1 kleur
   *[other] { $count } kleuren
}
sync-review-kind-date = { $count ->
    [one] 1 datum
   *[other] { $count } datums
}
sync-review-kind-word = { $count ->
    [one] 1 woord
   *[other] { $count } woorden
}
sync-review-kind-shelf = { $count ->
    [one] 1 plank
   *[other] { $count } planken
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · vink de wijzigingen aan die je wilt synchroniseren. Er wordt niets verstuurd totdat je synchroniseert.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Nog niet op { $service }
sync-service-review-removed-on-service = Van { $service } weggehaald
# $date is a short date: "20 Nov".
sync-service-review-changed-on = op { $date } gewijzigd op { $service }
sync-service-review-ticked-changes = { $on } van { $all ->
    [one] 1 wijziging
   *[other] { $all } wijzigingen
} aangevinkt
sync-service-review-sync-changes = { $count ->
    [one] Synchroniseer 1 wijziging
   *[other] Synchroniseer { $count } wijzigingen
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } wijzigt deze samen.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Voortgang
sync-service-review-progress-tail = { "\u00A0" }· valt buiten de synchronisatie
sync-service-review-progress-note = De synchronisatie verstuurt geen voortgang. Gebruik ‘Stuur voortgang naar { $service }’ in het menu van het boek om de voortgang van een boek te versturen.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · laatst verstuurd: { $last }% op { $date }
sync-service-review-progress-never = { $percent }% · nooit verstuurd
sync-service-review-review-date = { $service } geeft een nieuwe of gewijzigde recensie de datum van de dag waarop de recensie binnenkomt.
sync-service-review-fetching = Je planken op { $service } worden gelezen…
sync-service-review-fetching-note = { $service } verwerkt één verzoek per seconde, dus een grote bibliotheek duurt even.
sync-service-review-nothing = Niets te synchroniseren
sync-service-review-nothing-note = Je planken, beoordelingen, recensies en leesdatums zijn hetzelfde in { -brand-name } en op { $service }.
sync-service-review-nothing-left-out-note = De andere boeken zijn hetzelfde in { -brand-name } en op { $service }.
sync-service-review-done = Gereed
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Status
sync-service-field-shelf = Plank
sync-service-field-rating = Beoordeling
sync-service-field-review = Recensie
sync-service-field-spoilers = Spoilers
sync-service-field-date-read = Leesdatum
sync-service-spoilers-yes = Bevat spoilers
sync-service-spoilers-no = Geen spoilers
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 boek is na de controle gewijzigd en is weggelaten: synchroniseer opnieuw om het te zien.
   *[other] { $count } boeken zijn na de controle gewijzigd en zijn weggelaten: synchroniseer opnieuw om ze te zien.
}
sync-service-review-sync-plain = Synchroniseer
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Synchroniseren met { $service }…
sync-service-syncing-changes = { $count ->
    [one] 1 wijziging aangevinkt
   *[other] { $count } wijzigingen aangevinkt
} · verder verandert er niets.
sync-service-syncing-send-take = { $sent ->
    [one] 1 boek wordt verstuurd
   *[other] { $sent } boeken worden verstuurd
} en { $taken ->
    [one] 1 boek wordt ontvangen
   *[other] { $taken } boeken worden ontvangen
}
sync-service-syncing-send = { $sent ->
    [one] 1 boek wordt verstuurd
   *[other] { $sent } boeken worden verstuurd
}
sync-service-syncing-take = { $taken ->
    [one] 1 boek wordt ontvangen
   *[other] { $taken } boeken worden ontvangen
}
sync-service-syncing-note = { $service } verwerkt één verzoek per seconde, dus elk boek duurt een paar seconden. Houd de app open tot de synchronisatie klaar is.
sync-service-syncing-button = Synchroniseren…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Gesynchroniseerd met { $service }
sync-service-done-counts = { $sent ->
    [one] 1 boek
   *[other] { $sent } boeken
} verstuurd, { $received ->
    [one] 1 boek
   *[other] { $received } boeken
} ontvangen
sync-service-done-sent-books = { $sent ->
    [one] 1 boek
   *[other] { $sent } boeken
} verstuurd
sync-service-done-received-books = { $received ->
    [one] 1 boek
   *[other] { $received } boeken
} ontvangen
sync-service-done-nothing = Er is niets verstuurd of ontvangen.
sync-service-done-sent = Verstuurd naar { $service }
sync-service-done-received = Ontvangen van { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
sync-service-done-didnt-sync = { " " }· deze zijn niet gesynchroniseerd
sync-service-done-added = Toegevoegd aan { $service }
sync-service-left-unticked = Niet aangevinkt. De volgende controle toont dit opnieuw.
sync-service-left-changed = Gewijzigd na de controle. Synchroniseer opnieuw om de wijziging te zien.
sync-service-left-while-syncing = Gewijzigd tijdens de synchronisatie. De volgende synchronisatie verstuurt de wijziging.
