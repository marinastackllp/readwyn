## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}

### The selection bar.

many-selected = { $books } geselecteerd
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Acties voor de selectie: { $books }
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-klik op meer boeken en kies daarna … › Voeg samen tot één boek…
   *[other] Ctrl-klik op meer boeken en kies daarna … › Voeg samen tot één boek…
}
many-bar-edit = Wijzig gegevens…
many-bar-shelf = Voeg toe aan plank
many-bar-status = Status
many-bar-remove = Haal weg…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Wis selectie
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Selectie opgeheven
many-status-heading = Status van { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Status van { $books } ingesteld op { $status }
many-no-status = Geen status
many-no-status-line = De boeken verdwijnen uit elk statustabblad. De voortgang blijft.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Boeken op 100% beginnen een nieuwe leesbeurt op 0%
many-shelves-heading = Voeg { $books } toe aan een plank
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } van de { $count } boeken
many-shelf-add = Voeg toe
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Na de planken: Nieuwe plank, een veld voor de naam van een nieuwe plank en daarna Voeg toe. Met de pijltoets omlaag na de laatste plank ga je naar het veld.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } van de { $count } boeken. Na de planken: Nieuwe plank, een veld voor de naam van een nieuwe plank en daarna Voeg toe. Met de pijltoets omlaag na de laatste plank ga je naar het veld.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = { $books } toegevoegd aan { $shelf }
many-cancel = Annuleer

### The alert of "Remove…".

many-remove-title = { $books } weghalen uit { $library }?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = de bibliotheek
# A title of a book in the text of the alert.
many-quoted-title = ‘{ $title }’
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = De kopieën op je { $kind } blijven.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Na het weghalen biedt de melding een paar seconden ‘Herstel’ aan. Daarna kun je ze niet meer terughalen. Hun gegevens verdwijnen van de schijf als je de ruimte van de bibliotheek vrijmaakt.
many-remove-button = Haal { $books } weg
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
} weggehaald.

### The sheet "Edit details of many books".

many-title = Wijzig gegevens van { $books }
# The books after the first covers: "and 7 more".
many-more = en nog { $count }
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } en { $others ->
    [one] 1 andere auteur
   *[other] { $others } andere auteurs
}
# The status while the app reads the details.
many-reading = De gegevens worden gelezen
many-authors = Auteurs
many-genres = Genres
many-tags = Tags
many-series = Serie
many-number = Nummer in serie
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Nummer op volgorde
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = vanaf
many-publisher = Uitgever
many-published = Verschenen
many-language = Taal
many-section = Sectie in de 3D-bibliotheek
# The modes of a list field.
many-mode-replace = Vervang door
many-mode-add = Voeg toe
many-mode-remove = Haal weg
# The placeholders of the fields.
many-mixed = Verschillende waarden
many-add-author = Voeg auteur toe
many-add-genre = Voeg genre toe
many-add-tag = Voeg tag toe
many-not-set = Niet ingesteld
many-automatic = Automatisch
# The second line of Automatic in the section menu.
many-automatic-line = Op basis van de genres en tags
# The line under a changed field: "Was Mixed values · Undo".
many-was = Voorheen:
many-undo = Herstel
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Elk boek behoudt zijn andere auteurs.
    [genres] Elk boek behoudt zijn andere genres.
   *[tags] Elk boek behoudt zijn andere tags.
}
many-was-remove = Elk boek dat deze waarde heeft, verliest die.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } tot en met { $last }, in de volgorde van de bibliotheek: { $order }
many-changes = { $count ->
    [0] Geen wijzigingen.
    [one] 1 wijziging.
   *[other] { $count } wijzigingen.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 van deze boeken staat op je { $kind }. Het behoudt de oude gegevens tot je het opnieuw stuurt.
   *[other] { $count } van deze boeken staan op je { $kind }. Ze behouden de oude gegevens tot je ze opnieuw stuurt.
}
many-save = Bewaar { $books }
# The status while the app saves.
many-saving = De gegevens worden bewaard
many-nothing-changed = Er is niets gewijzigd.
many-saved = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
} bewaard.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] 1 wijziging weggooien?
   *[other] { $count } wijzigingen weggooien?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] krijgt weer de oude waarde.
   *[other] krijgen weer hun oude waarde.
}
many-keep-editing = Ga door met wijzigen
many-discard = Gooi wijzigingen weg

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, verschillende waarden
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Eerste nummer (1 als je het leeg laat)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Maak de wijziging van { $field } ongedaan
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
