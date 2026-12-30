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
smart-condition-is = is
smart-condition-is-not = is niet
smart-condition-contains = bevat
smart-condition-is-under = is minder dan
smart-condition-is-over = is meer dan
smart-condition-in-last-days = in de laatste
smart-condition-not-in-last-days = niet in de laatste
smart-condition-not-rated = is niet beoordeeld
smart-condition-never = nooit

smart-title-new = Nieuwe slimme plank
smart-title-edit = Wijzig slimme plank
smart-sheet-line = Boeken verschijnen en verdwijnen vanzelf op deze plank.
smart-title-shelf = Wijzig plank
smart-sheet-line-hand = Je hebt de boeken zelf op deze plank gezet.
smart-name = Naam
smart-name-placeholder = Geef deze plank een naam
smart-name-taken = Er is al een plank met deze naam. Kies een andere naam.
smart-matching-before = Boeken die overeenkomen met
smart-matching-after = regels
smart-match-all = al deze
smart-match-any = minstens één van deze
smart-matching-spoken =
    Boeken die overeenkomen met { $matching ->
        [all] al deze
        [any] minstens één van deze
       *[other] { $matching }
    } regels
smart-rule-field-spoken = Regel { $number }, veld: { $value }
smart-rule-condition-spoken = Regel { $number }, voorwaarde: { $value }
smart-rule-value-spoken = Regel { $number }, waarde: { $value }
smart-choice-description = Opent een menu met de keuzes
smart-rule-value-field-spoken = Regel { $number }, waarde
smart-remove-rule-spoken = Haal regel { $number } weg
smart-add-rule = Voeg regel toe
smart-rule-unknown = Een nieuwere versie van { -brand-name } heeft deze regel gemaakt. De regel komt hier met geen enkel boek overeen.
smart-rule-days-unit = { $count ->
    [one] dag
   *[other] dagen
}
smart-value-none = Nog geen
smart-no-status = Geen status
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
smart-rating-stars = { $count ->
    [one] { $stars } ster
   *[other] { $stars } sterren
}
smart-rating-stars-half = { $whole ->
    [0] { $stars } ster
    [one] { $stars } ster
   *[other] { $stars } sterren
}
smart-save = Bewaar
smart-create = Maak plank aan
smart-cancel = Annuleer
smart-delete = Verwijder plank…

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
smart-panel-finishing-leaves = Lees er een uit en dat boek verdwijnt van deze plank.
smart-no-match = Een boek komt op deze plank zodra het overeenkomt.
smart-no-match-unknown = { $system ->
    [mac] Een boek moet aan elke regel van deze plank voldoen, en deze Mac kan een van de regels niet lezen. Werk { -brand-name } bij of wijzig de regel.
   *[other] Een boek moet aan elke regel van deze plank voldoen, en deze computer kan een van de regels niet lezen. Werk { -brand-name } bij of wijzig de regel.
}

smart-delete-title = ‘{ $name }’ verwijderen?
smart-delete-message = { $count ->
    [0] Je boeken blijven in je bibliotheek.
    [one] Het boek blijft in je bibliotheek.
   *[other] De { $shown } boeken blijven in je bibliotheek.
} { $system ->
    [mac] Alleen deze plank verdwijnt, op elke Mac.
   *[other] Alleen deze plank verdwijnt, op elke computer.
} Dit kan niet ongedaan worden gemaakt.
smart-delete-hand-message = { $count ->
    [0] Je boeken blijven in je bibliotheek en verdwijnen van deze plank
    [one] Het boek blijft in je bibliotheek en verdwijnt van deze plank
   *[other] De { $shown } boeken blijven in je bibliotheek en verdwijnen van deze plank
}, { $system ->
    [mac] op elke Mac
   *[other] op elke computer
}. Dit kan niet ongedaan worden gemaakt.
smart-delete-confirm = Verwijder plank
smart-not-saved = De plank is niet bewaard. { $reason }
smart-not-deleted = De plank is niet verwijderd. { $reason }
