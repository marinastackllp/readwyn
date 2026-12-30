many-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}

many-selected = { $books } geselecteerd
many-bar-spoken = Acties voor de selectie: { $books }
many-merge-hint = { $system ->
    [mac] ⌘-klik op meer boeken en kies daarna … › Voeg samen tot één boek…
   *[other] Ctrl-klik op meer boeken en kies daarna … › Voeg samen tot één boek…
}
many-bar-edit = Wijzig gegevens…
many-bar-shelf = Voeg toe aan plank
many-bar-status = Status
many-bar-remove = Haal weg…
many-bar-clear = Wis selectie
many-key-esc = Esc
many-selection-cleared = Selectie opgeheven
many-status-heading = Status van { $books }
many-status-set = Status van { $books } ingesteld op { $status }
many-no-status = Geen status
many-no-status-line = De boeken verdwijnen uit elk statustabblad. De voortgang blijft.
many-reread-line = Boeken op 100% beginnen een nieuwe leesbeurt op 0%
many-shelves-heading = Voeg { $books } toe aan een plank
many-shelf-share = { $on } van de { $count } boeken
many-shelf-add = Voeg toe
many-shelves-after = Na de planken: Nieuwe plank, een veld voor de naam van een nieuwe plank en daarna Voeg toe. Met de pijltoets omlaag na de laatste plank ga je naar het veld.
many-shelf-first-share = { $on } van de { $count } boeken. Na de planken: Nieuwe plank, een veld voor de naam van een nieuwe plank en daarna Voeg toe. Met de pijltoets omlaag na de laatste plank ga je naar het veld.
many-shelf-added = { $books } toegevoegd aan { $shelf }
many-cancel = Annuleer

many-remove-title = { $books } weghalen uit { $library }?
many-the-library = de bibliotheek
many-quoted-title = ‘{ $title }’
many-remove-others = { $named } en { $others ->
    [one] 1 ander boek
   *[other] { $others } andere boeken
}
many-remove-go = { $subject } verdwijnen, samen met hun bestanden.
many-remove-go-highlights = { $subject } verdwijnen, samen met hun bestanden en { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
}.
many-remove-go-reviews = { $subject } verdwijnen, samen met hun bestanden en { $reviews ->
    [one] je recensie
   *[other] je recensies
}.
many-remove-go-highlights-reviews = { $subject } verdwijnen, samen met hun bestanden, { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
} en { $reviews ->
    [one] je recensie
   *[other] je recensies
}.
many-remove-copies-stay = De kopieën op je { $kind } blijven.
many-remove-cant-undo = Na het weghalen biedt de melding een paar seconden ‘Herstel’ aan. Daarna kun je ze niet meer terughalen. Hun gegevens verdwijnen van de schijf als je de ruimte van de bibliotheek vrijmaakt.
many-remove-button = Haal { $books } weg
many-removed = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
} weggehaald.

many-title = Wijzig gegevens van { $books }
many-more = en nog { $count }
many-authors-others = { $first }, { $second } en { $others ->
    [one] 1 andere auteur
   *[other] { $others } andere auteurs
}
many-reading = De gegevens worden gelezen
many-authors = Auteurs
many-genres = Genres
many-tags = Tags
many-series = Serie
many-number = Nummer in serie
many-number-in-order = Nummer op volgorde
many-number-from = vanaf
many-publisher = Uitgever
many-published = Verschenen
many-language = Taal
many-section = Sectie in de 3D-bibliotheek
many-mode-replace = Vervang door
many-mode-add = Voeg toe
many-mode-remove = Haal weg
many-mixed = Verschillende waarden
many-add-author = Voeg auteur toe
many-add-genre = Voeg genre toe
many-add-tag = Voeg tag toe
many-not-set = Niet ingesteld
many-automatic = Automatisch
many-automatic-line = Op basis van de genres en tags
many-was = Voorheen:
many-undo = Herstel
many-was-add = { $field ->
    [authors] Elk boek behoudt zijn andere auteurs.
    [genres] Elk boek behoudt zijn andere genres.
   *[tags] Elk boek behoudt zijn andere tags.
}
many-was-remove = Elk boek dat deze waarde heeft, verliest die.
many-was-number = { $from } tot en met { $last }, in de volgorde van de bibliotheek: { $order }
many-changes = { $count ->
    [0] Geen wijzigingen.
    [one] 1 wijziging.
   *[other] { $count } wijzigingen.
}
many-on-device = { $count ->
    [one] 1 van deze boeken staat op je { $kind }. Het behoudt de oude gegevens tot je het opnieuw stuurt.
   *[other] { $count } van deze boeken staan op je { $kind }. Ze behouden de oude gegevens tot je ze opnieuw stuurt.
}
many-save = Bewaar { $books }
many-saving = De gegevens worden bewaard
many-nothing-changed = Er is niets gewijzigd.
many-saved = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
} bewaard.

many-discard-title = { $count ->
    [one] 1 wijziging weggooien?
   *[other] { $count } wijzigingen weggooien?
}
many-field-authors = de auteurs
many-field-series = de serie
many-field-number = de nummers in de serie
many-field-publisher = de uitgever
many-field-published = de publicatiedatum
many-field-language = de taal
many-field-genres = de genres
many-field-tags = de tags
many-field-section = de sectie in de 3D-bibliotheek
many-fields-others = { $first }, { $second } en { $others ->
    [one] 1 ander veld
   *[other] { $others } andere velden
}
many-discard-text = { $fields } { $number ->
    [one] krijgt weer de oude waarde.
   *[other] krijgen weer hun oude waarde.
}
many-keep-editing = Ga door met wijzigen
many-discard = Gooi wijzigingen weg

many-field-mixed-spoken = { $label }, verschillende waarden
many-from-spoken = Eerste nummer (1 als je het leeg laat)
many-undo-spoken = Maak de wijziging van { $field } ongedaan
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = De status van de boeken is niet bewaard. { $reason }
many-shelf-on-not-saved = De boeken zijn niet toegevoegd aan de plank ‘{ $shelf }’. { $reason }
many-shelf-off-not-saved = De boeken zijn niet weggehaald van de plank ‘{ $shelf }’. { $reason }
many-details-not-loaded = De gegevens van de boeken konden niet worden geladen. { $reason }
many-not-removed = De boeken zijn niet weggehaald. { $reason }
