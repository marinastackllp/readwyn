## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Hetzelfde bestand
health-match-same-edition = Dezelfde editie
health-match-same-text = Dezelfde tekst
health-match-other-edition = Hetzelfde boek, andere editie
# The groups of the checks.
health-group-details = Gegevens
health-group-series = Series
health-group-names = Namen
health-group-files = Bestanden
# The names of the checks.
health-check-missing-details = Ontbrekende gegevens
health-check-small-cover = Kleine omslag
health-check-invalid-isbn = Ongeldig ISBN
health-check-series-gap = Gat in een serie
health-check-series-same-number = Twee keer hetzelfde nummer
health-check-series-order = Serievolgorde
health-check-series-in-title = Serie in de titel
# The letter case: a text in capitals or in lower case.
health-check-case = Hoofdlettergebruik
health-check-author-spellings = Eén auteur, twee schrijfwijzen
health-check-did-not-convert = Niet geconverteerd
health-check-partly-converted = Deels geconverteerd
health-check-broken-epub = Beschadigde EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Deze boeken hebben geen waarde in een veld dat meetelt.
health-about-small-cover = De omslag is minder dan 870 pixels hoog.
health-about-invalid-isbn = Het ISBN heeft de verkeerde lengte of een verkeerd controlecijfer.
health-about-series-gap = De bibliotheek heeft boeken van de serie vóór en na een ontbrekend nummer.
health-about-series-same-number = Twee boeken van een serie hebben hetzelfde nummer.
health-about-series-order = De volgorde van de serienummers wijkt af van de volgorde van de publicatiedatums.
health-about-series-in-title = Het boek heeft geen serie en de titel bevat serie-informatie.
health-about-case = Een titel of een auteur staat helemaal in hoofdletters of helemaal in kleine letters.
health-about-author-spellings = Twee auteursnamen zijn gelijk na normalisatie.
health-about-did-not-convert = Een bestand kon niet worden geconverteerd. Een latere versie van de converter probeert het opnieuw.
health-about-partly-converted = Een deels geconverteerd bestand: de converter heeft de tekst na een limiet weggelaten. Een latere versie van de converter probeert het opnieuw.
health-about-broken-epub = Het manifest en de bestanden van de EPUB komen niet overeen, of een link in de inhoudsopgave verwijst nergens naar.
health-about-drm = De EPUB bevat een versleuteld bestand dat geen versluierd lettertype is.
# The fields that "Missing details" counts.
health-field-cover = Omslag
health-field-description = Beschrijving
health-field-isbn = ISBN
health-field-publisher = Uitgever
health-field-published = Verschenen
health-field-language = Taal
health-field-genre = Genre
health-field-pages = Pagina’s
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = omslag
health-missing-description = beschrijving
health-missing-isbn = ISBN
health-missing-publisher = uitgever
health-missing-published = publicatiedatum
health-missing-language = taal
health-missing-genre = genre
health-missing-pages = aantal pagina’s
# The fields that a fix changes.
health-fix-title = Titel
health-fix-authors = Auteur
health-fix-series = Serie

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Corrigeer hoofdlettergebruik…
health-panel-use-one-name = Gebruik één naam…
health-panel-move-to-series = Verplaats naar serie…
health-panel-from-the-kept-book = Van het behouden boek
health-panel-from-the-other-book = Van het andere boek
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · het behouden boek heeft het
health-panel-comes-from-another-book = · komt van een ander boek
health-panel-comes-from-other-book = · komt van het andere boek

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formaten
health-rules-size = Grootte
health-rules-added = Toegevoegd
health-rules-status = Status
health-rules-highlights = Markeringen
health-rules-shelves = Planken
health-rules-no-books-look-like-same = Er lijken geen boeken hetzelfde boek te zijn.
health-rules-these-books-look-like-same = Deze boeken lijken hetzelfde boek te zijn. Voeg ze samen tot één boek, of geef aan dat het geen duplicaten zijn.
health-rules-nothing-to-fix = Niets op te lossen.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Niets gevonden in de bestanden die tot nu toe zijn gelezen.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Aangemerkt als geen duplicaten.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Verberg genegeerde
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Geen hogere omslag op Open Library of Google Books. Dit boek verdwijnt uit ‘Kleine omslag’ totdat de omslag verandert.
health-rules-fetch-metadata = Haal gegevens op
health-rules-fetch-a-cover = Haal omslag op
health-rules-edit-details = Wijzig gegevens
health-rules-fix-case = Corrigeer hoofdlettergebruik…
health-rules-move-to-series = Verplaats naar serie…
health-rules-fix-case-2 = Corrigeer hoofdlettergebruik
health-rules-each-title-author-capitals-lower = Elke titel en auteur in hoofdletters of in kleine letters krijgt het hoofdlettergebruik van een titel. Vink aan wat je wilt wijzigen. Er verandert niets totdat je bewaart.
health-rules-use-one-name = Gebruik één naam
health-rules-these-are-two-spellings-one = Dit zijn twee schrijfwijzen van één auteur. Kies de naam die elk boek krijgt.
health-rules-move-to-series-2 = Verplaats naar serie
health-rules-series-information-moves-from-title = De serie-informatie gaat van de titel naar de serie. Vink aan wat je wilt wijzigen. Er verandert niets totdat je bewaart.
health-rules-save = Bewaar
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Leesbeurten
health-rules-identifiers = Identificatiecodes
health-rules-reading-data = Leesgegevens
health-rules-data-status = Status
health-rules-data-progress = Voortgang
health-rules-data-rating = Beoordeling
health-rules-data-review = Recensie
health-rules-data-bookmarks = Bladwijzers
health-rules-data-time-read = Leestijd
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Kies wat je met dit bestand wilt doen.
health-rules-choose-what-do-each-these = Kies wat je met elk van deze bestanden wilt doen.
health-rules-done = Gereed
health-rules-add-to-that-book = Voeg toe aan dat boek
health-rules-add-as-new-book = Voeg toe als nieuw boek
health-rules-skip = Sla over

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Haal ontbrekende gegevens op…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Van Open Library en Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] De bibliotheek ‘{ $library }’ zoekt betere omslagen. Er loopt één zoekopdracht tegelijk: wacht tot die klaar is.
   *[details] De bibliotheek ‘{ $library }’ haalt ontbrekende gegevens op. Er loopt één zoekopdracht tegelijk: wacht tot die klaar is.
}
health-fetch-search-details-stopped-error = De zoekopdracht naar gegevens is gestopt voordat hij klaar was. Start de zoekopdracht opnieuw.
health-fetch-starting-search-covers = Zoekopdracht naar omslagen wordt gestart
health-fetch-starting-search-details = Zoekopdracht naar gegevens wordt gestart
health-fetch-open-library-asks-one-request = Open Library vraagt om één verzoek per seconde, dus dit duurt even. Er verandert niets totdat je de gegevens controleert.
health-fetch-nothing-changes-until-you-review = Er verandert niets totdat je ze controleert.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Er is niets in de bibliotheek gewijzigd.
health-fetch-page-count = Aantal pagina’s
health-fetch-genres = Genres
health-fetch-published-date = Publicatiedatum
health-fetch-no-source-knows-book = Dit boek is bij geen bron bekend.
health-fetch-no-source-has-missing-fields = Geen bron heeft de ontbrekende velden.
health-fetch-save-details = Bewaar gegevens

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Bewaren
health-screen-merging = Samenvoegen
health-screen-fetching-a-cover = Omslag wordt opgehaald
health-screen-adding-books = Boeken worden toegevoegd
health-screen-duplicates = Duplicaten
health-screen-checks = Controles
health-screen-library-health = Opschonen
health-screen-loading = Laden…
health-screen-fields-that-count = Velden die meetellen
health-screen-ignore-for-this-book = Negeer voor dit boek
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Toon opnieuw
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Herstel
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · beide boeken hebben er een. Kies het bestand dat je wilt behouden.
health-screen-files = Bestanden
health-screen-the-kept-book-gets = Het behouden boek krijgt
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Geen leesgegevens van de andere boeken: alleen hun bestanden.
health-screen-status-progress-rating-review-kept = De status, de voortgang, de beoordeling en de recensie van het behouden boek blijven ongewijzigd.
health-screen-compaction-frees-files-removed-book = De bestanden van het weggehaalde boek verdwijnen van de schijf als je in Instellingen › Bibliotheken op ‘Maak ruimte vrij’ klikt.
health-screen-cancel = Annuleer
health-screen-merge = Voeg samen
health-screen-nothing-to-change = Niets te wijzigen.
health-screen-skip-all = Sla alles over
health-screen-not-duplicates = Geen duplicaten
health-screen-merge-2 = Voeg kopieën samen…
health-screen-keep-this-book = Behoud dit boek

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Gegevens worden bewaard
health-fetch-review-details = Controleer gegevens
health-fetch-stop = Stop
health-fetch-review-the-missing-details = Controleer de ontbrekende gegevens

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Kopieën van ‘{ $title }’ samengevoegd.
health-rules-saved-changes = { $count ->
    [one] 1 wijziging bewaard.
   *[other] { $count } wijzigingen bewaard.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] 1 boek toegevoegd.
   *[other] { $books } boeken toegevoegd.
}
health-rules-added-files = { $files ->
    [one] 1 bestand aan het bijbehorende boek toegevoegd.
   *[other] { $files } bestanden aan de bijbehorende boeken toegevoegd.
}
health-rules-added-books-and-files = { $books ->
    [one] 1 boek
   *[other] { $books } boeken
} toegevoegd, { $files ->
    [one] 1 bestand aan het bijbehorende boek
   *[other] { $files } bestanden aan de bijbehorende boeken
} toegevoegd.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = Aan het lezen · { $percent }%
health-rules-duplicates-first = Deze boeken lijken hetzelfde boek te zijn. Voeg ze samen tot één boek, of geef aan dat het geen duplicaten zijn. De eerste { $shown } van { $total } groepen worden getoond.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] 1 boek heeft geen waarde in een veld dat meetelt.
   *[other] { $shown } boeken hebben geen waarde in een veld dat meetelt.
}
health-rules-findings = { $count ->
    [one] 1 bevinding.
   *[other] { $shown } bevindingen.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = { $shown } genegeerd.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Toon { $shown } genegeerde
health-rules-no-taller-covers = { $count ->
    [one] 1 boek heeft geen hogere omslag.
   *[other] { $shown } boeken hebben geen hogere omslag.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = De eerste { $shown } worden getoond.
health-rules-save-changes = { $count ->
    [one] Bewaar 1 wijziging
   *[other] Bewaar { $count } wijzigingen
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Voeg { $count } kopieën samen
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Kies het boek dat je wilt behouden. Het krijgt de bestanden en de leesgegevens van { $others ->
    [one] het andere boek, en het andere boek wordt weggehaald
   *[other] de andere boeken, en de andere boeken worden weggehaald
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 leesbeurt
   *[other] { $count } leesbeurten
}
health-rules-highlights-count = { $count ->
    [one] 1 markering of notitie
   *[other] { $count } markeringen en notities
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · toegevoegd op { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 boek lijkt op een boek dat je al hebt
   *[other] { $count } boeken lijken op boeken die je al hebt
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] 1 ander boek is toegevoegd. { $each }
   *[other] { $count } andere boeken zijn toegevoegd. { $each }
}
health-rules-review-summary = { $adds } toe te voegen · { $skips } over te slaan
health-rules-add-files = { $count ->
    [one] Voeg 1 bestand toe
   *[other] Voeg { $count } bestanden toe
}
health-rules-match-format = · { $format } · lijkt op een boek dat je al hebt:
health-rules-match-authors = door { $authors }
health-rules-match-line = { $formats } · toegevoegd op { $date }
health-rules-add-note = Dat boek heeft al een bestand in het formaat { $format }, dus dit bestand kan er niet aan worden toegevoegd.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Ontbrekende gegevens worden opgehaald · { $done } van { $count ->
    [one] 1 boek
   *[other] { $total } boeken
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $fields ->
    [one] 1 ontbrekend gegeven
   *[other] { $fields_shown } ontbrekende gegevens
} gevonden voor { $books } van { $looked ->
    [one] 1 boek
   *[other] { $looked_shown } boeken
}
health-fetch-kept-not-found = { $count ->
    [one] 1 boek is
   *[other] { $shown } boeken zijn
} bij geen bron bekend.
health-fetch-kept-no-values = Geen bron heeft de ontbrekende velden van { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}.
health-fetch-kept-failed = De bronnen reageerden niet voor { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}.
health-fetch-none = { $count ->
    [one] Geen bron heeft de ontbrekende gegevens van dit boek.
   *[other] Geen bron heeft de ontbrekende gegevens van deze { $shown } boeken.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] De bronnen reageerden niet voor dit boek.
   *[other] De bronnen reageerden niet voor deze { $shown } boeken.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 ontbrekend gegeven
   *[other] { $fields_shown } ontbrekende gegevens
} voor { $books ->
    [one] 1 boek
   *[other] { $books_shown } boeken
} · alleen de velden waarin de boeken geen waarde hebben. Er verandert niets totdat je bewaart.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Lager dan { $height } pixels: ‘Opschonen’ vermeldt de omslag onder ‘Kleine omslag’.
health-fetch-ticked = { $ticked } van { $count ->
    [one] 1 gegeven
   *[other] { $all } gegevens
} aangevinkt
health-fetch-save-count = { $count ->
    [one] Bewaar 1 gegeven
   *[other] Bewaar { $shown } gegevens
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] 1 gegeven bewaard.
   *[other] { $shown } gegevens bewaard.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } 1 veld heeft sinds het ophalen een waarde gekregen en behoudt die.
   *[other] { $saved } { $shown } velden hebben sinds het ophalen een waarde gekregen en behouden die.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = De bestanden van de bibliotheek worden gelezen: nog { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 bestand is nog niet gelezen. De controles laten het weg tot dit paneel op { $name } opengaat.
   *[other] { $shown } bestanden zijn nog niet gelezen. De controles laten ze weg tot dit paneel op { $name } opengaat.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 bestand is nog niet gelezen. De controles laten het weg.
   *[other] { $shown } bestanden zijn nog niet gelezen. De controles laten ze weg.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = Van ‘{ $title }’
