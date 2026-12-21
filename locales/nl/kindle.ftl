## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = Start de Kindle opnieuw op om de collecties te zien
kindle-restart-steps = Werp de Kindle na het toepassen uit en koppel hem los. Druk op de Kindle op Start, dan op Menu, kies Instellingen, druk weer op Menu en kies Opnieuw opstarten. Met de aan/uit-knop worden de collecties niet geladen. { -brand-name } maakt eerst een reservekopie van het oude collectiebestand.
# The toast after a sync that wrote collections.
kindle-restart-toast = Start de Kindle opnieuw op om de collecties te zien.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Een collectie in het bestand van de Kindle heeft een indeling die { -brand-name } niet wijzigt.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Het collectiebestand van de Kindle heeft een indeling die { -brand-name } niet wijzigt.
kindle-collections-classic-only = Alleen Kindle-firmware 1 tot en met 4 bewaart de collecties in een bestand.
kindle-collections-unreadable = Het collectiebestand van de Kindle kan niet worden gelezen: het is geen gewoon bestand, of het is te groot. { -brand-name } laat de collecties zoals ze zijn.
kindle-collections-book-missing = { $path }: het boekbestand staat niet op de Kindle
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = De collecties waren na het schrijven niet terug te lezen, dus het oude bestand is teruggezet. Synchroniseer opnieuw.

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Een Kindle noemt het model alleen in het serienummer, en dat leest { -brand-name } niet.
kindle-lacks-firmware = Deze Kindle schrijft de firmwareversie niet naar de opslag.
kindle-lacks-status = Een Kindle bewaart geen leesstatus in de bestanden die { -brand-name } via USB kan bereiken.
kindle-lacks-rating = Een Kindle bewaart geen beoordeling in de opslag.
kindle-lacks-time = Een Kindle bewaart geen leestijd in de opslag.
kindle-lacks-colours = Markeringen van een Kindle hebben geen kleur die { -brand-name } kan lezen. Ze worden als geel overgenomen, en een kleur die in { -brand-name } is ingesteld, blijft behouden.
kindle-lacks-modern-colours = Een Kindle bewaart de kleur van een markering vanaf software 5.18.1. Gele, roze, blauwe en groene markeringen worden met hun kleur overgenomen. Andere markeringen worden als geel overgenomen, een kleur die in { -brand-name } is ingesteld, blijft behouden, en er gaat geen kleur naar de Kindle.
kindle-lacks-classic-highlights = Voor het annotatiebestand van Kindle-firmware 1 tot en met 4 is niet openbaar beschreven hoe een item wordt toegevoegd, en bij een beschadigd bestand gaan de eigen notities van de Kindle verloren.
kindle-lacks-classic-words = Kindle-firmware 1 tot en met 4 heeft geen Vocabulary Builder.
kindle-lacks-unknown = Deze Kindle heeft nog geen boek geopend, dus { -brand-name } kan niet zien welke bestanden hij bewaart.
kindle-lacks-modern-highlights = De posities van Kindle-firmware 5 in MOBI-boeken zijn niet openbaar beschreven, en de Kindle stuurt de eigen annotaties naar Amazon.
kindle-lacks-modern-words = Voor de Vocabulary Builder van de Kindle is niet openbaar beschreven hoe een woord wordt toegevoegd.
kindle-lacks-modern-collections = Kindle-firmware 5 en later bewaart collecties in een eigen database, die de USB-modus niet toont.
kindle-lacks-modern-progress = De laatste leespositie van Kindle-firmware 5 in een MOBI-boek is niet openbaar beschreven.
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = Deze Kindle verbergt de systeemmap via USB (MTP), en de firmwareversie staat in die map.
kindle-mtp-lacks-words = Deze Kindle verbergt de systeemmap via USB (MTP), en de Vocabulary Builder staat in die map.

### The reading position of a book on a classic Kindle.

kindle-book-not-there = Het boekbestand staat niet op de Kindle. Stuur het boek opnieuw.
kindle-no-position = De Kindle bewaart geen leespositie voor een boek in dit formaat.
kindle-not-opened = De Kindle heeft dit boek nog niet geopend. Open het boek één keer op de Kindle.
kindle-file-unreadable = Het bestand van de Kindle voor dit boek kan niet worden gelezen. { -brand-name } laat het zoals het is.
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Het bestand van de Kindle voor dit boek heeft een indeling die { -brand-name } niet wijzigt.
kindle-position-unreadable = { $path }: het bestand van de Kindle voor dit boek kan niet worden gelezen
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }: de leespositie is na het schrijven niet terug te lezen; het oude bestand is teruggezet
