## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Status
smart-field-pages = Pagina’s
smart-field-language = Taal
smart-field-author = Auteur
smart-field-genre = Genre
smart-field-rating = Beoordeling
smart-field-last-read = Laatst gelezen
smart-field-date-added = Datum toegevoegd
smart-field-tag = Tag
smart-field-shelf = Plank
smart-field-series = Serie
smart-field-format = Formaat
# The conditions follow the field: "Rating is over 3".
smart-condition-is = is
smart-condition-is-not = is niet
smart-condition-contains = bevat
smart-condition-is-under = is minder dan
smart-condition-is-over = is meer dan
smart-condition-in-last-days = in de laatste
smart-condition-not-in-last-days = niet in de laatste
smart-condition-not-rated = is niet beoordeeld
smart-condition-never = nooit

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nieuwe slimme plank
smart-title-edit = Wijzig slimme plank
# The line under the title.
smart-sheet-line = Boeken verschijnen en verdwijnen vanzelf op deze plank.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Wijzig plank
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Je hebt de boeken zelf op deze plank gezet.
smart-name = Naam
smart-name-placeholder = Geef deze plank een naam
smart-name-taken = Er is al een plank met deze naam. Kies een andere naam.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Boeken die overeenkomen met
smart-matching-after = van deze regels
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = Boeken die overeenkomen met { $matching } van deze regels
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Regel { $number }, veld: { $value }
smart-rule-condition-spoken = Regel { $number }, voorwaarde: { $value }
smart-rule-value-spoken = Regel { $number }, waarde: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Opent een menu met de keuzes
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Regel { $number }, waarde
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Haal regel { $number } weg
smart-add-rule = Voeg regel toe
# A rule that this version cannot read.
smart-rule-unknown = Een nieuwere versie van { -brand-name } heeft deze regel gemaakt. De regel komt hier met geen enkel boek overeen.
# The menu of the values of a rule without a value.
smart-value-none = Nog geen
# The status "none" in the values of a Status rule.
smart-no-status = Geen status
# The placeholders of the value of a rule.
smart-placeholder-days = Aantal
smart-placeholder-pages = Aantal pagina’s
smart-placeholder-status = Kies status
smart-placeholder-language = Kies taal
smart-placeholder-genre = Kies genre
smart-placeholder-rating = Kies beoordeling
smart-placeholder-shelf = Kies plank
smart-placeholder-format = Kies formaat
smart-placeholder-author = Naam
smart-placeholder-tag = Tag
smart-placeholder-series = Serie
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } ster
   *[other] { $stars } sterren
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } ster
    [one] { $stars } ster
   *[other] { $stars } sterren
}
smart-save = Bewaar
smart-create = Maak plank aan
smart-cancel = Annuleer
smart-delete = Verwijder plank…

### The panel of the books that match.

smart-panel-no-rules = Nog geen regels
smart-panel-no-rules-line = Voeg een regel toe om te zien welke boeken overeenkomen.
smart-panel-none-complete = Nog geen enkele regel is volledig
smart-panel-none-complete-line = Voltooi een regel om te zien welke boeken overeenkomen.
smart-panel-counting = Tellen…
smart-panel-failed = De boeken kunnen nu niet worden geteld.
smart-panel-failed-line = Probeer het zo opnieuw.
smart-panel-no-match = Geen boeken komen overeen
smart-panel-match = { $count ->
    [one] 1 boek komt overeen
   *[other] { $shown } boeken komen overeen
}
smart-panel-not-complete = { $count ->
    [one] Eén regel is niet volledig. Die telt nog niet mee.
   *[other] { $count } regels zijn niet volledig. Die tellen nog niet mee.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Lees er een uit en dat boek verdwijnt van deze plank.
# Why no book matches.
smart-no-match = Een boek komt op deze plank zodra het overeenkomt.
smart-no-match-unknown = { $system ->
    [mac] Een boek moet aan elke regel van deze plank voldoen, en deze Mac kan een van de regels niet lezen. Werk { -brand-name } bij of wijzig de regel.
   *[other] Een boek moet aan elke regel van deze plank voldoen, en deze computer kan een van de regels niet lezen. Werk { -brand-name } bij of wijzig de regel.
}

### The alert of "Delete shelf…".

smart-delete-title = ‘{ $name }’ verwijderen?
smart-delete-message = { $count ->
    [0] Je boeken blijven in je bibliotheek.
    [one] Het boek blijft in je bibliotheek.
   *[other] De { $shown } boeken blijven in je bibliotheek.
} { $system ->
    [mac] Alleen deze plank verdwijnt, op elke Mac.
   *[other] Alleen deze plank verdwijnt, op elke computer.
} Dit kan niet ongedaan worden gemaakt.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] Je boeken blijven in je bibliotheek en verdwijnen van deze plank
    [one] Het boek blijft in je bibliotheek en verdwijnt van deze plank
   *[other] De { $shown } boeken blijven in je bibliotheek en verdwijnen van deze plank
}, { $system ->
    [mac] op elke Mac
   *[other] op elke computer
}. Dit kan niet ongedaan worden gemaakt.
smart-delete-confirm = Verwijder plank
