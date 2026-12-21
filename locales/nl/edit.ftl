## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Wijzig gegevens
edit-fetch-metadata = Haal gegevens op
# The status while the app fetches.
edit-fetching-metadata = Gegevens worden opgehaald
edit-cancel = Annuleer
# The status while the app saves.
edit-saving = Gegevens worden bewaard

### The labels and the placeholders of the fields.

edit-label-title = Titel
edit-authors = Auteurs
edit-genres = Genres
edit-tags = Tags
edit-label-series = Serie
edit-label-number = Nummer in serie
edit-label-publisher = Uitgever
edit-label-published = Verschenen
edit-label-language = Taal
edit-label-pages = Pagina’s
edit-label-voice = Stem
edit-label-section = Sectie in de 3D-bibliotheek
edit-label-description = Beschrijving
edit-identifiers = Identificatiecodes
edit-identifiers-none = Geen identificatiecodes
edit-add-identifier = Voeg identificatiecode toe
edit-placeholder-title = Titel
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Niet ingesteld
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Tel eerst de woorden
edit-placeholder-description = Geen beschrijving
edit-placeholder-author = Voeg auteur toe
edit-placeholder-genre = Voeg genre toe
edit-placeholder-tag = Voeg tag toe
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Met de Return-toets voeg je de naam toe. Met de Tab-toets voeg je hem ook toe en ga je verder.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Haal { $name } weg
edit-not-set = Niet ingesteld
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatisch
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatisch ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Op basis van de genres en tags
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } op basis van het aantal woorden
# The note under the page count.
edit-note-word-count = Op basis van het aantal woorden

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Meer gegevens
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Meer gegevens · { $count ->
    [one] 1 wijziging
   *[other] { $count } wijzigingen
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Meer gegevens, { $count ->
    [one] 1 wijziging
   *[other] { $count } wijzigingen
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Voorheen:
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = { $names } toegevoegd
edit-undo = Herstel

### The voice.

edit-voice-note = Leest het boek voor en spreekt opgezochte woorden uit.
edit-system-voice = Systeemstem
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = Australië
edit-region-gb = VK
edit-region-us = VS
edit-region-ca = Canada
edit-region-in = India
edit-region-ie = Ierland
edit-region-nz = Nieuw-Zeeland
edit-region-za = Zuid-Afrika
edit-region-fr = Frankrijk
edit-region-be = België
edit-region-ch = Zwitserland
edit-region-es = Spanje
edit-region-mx = Mexico
edit-region-br = Brazilië
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatisch · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = via de plaats van het verhaal
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = via de spelling
edit-voice-from-isbn = via het ISBN
edit-voice-from-publisher = via de uitgever
edit-voice-from-language-tag = via de taalcode
edit-voice-from-settings = Automatisch · via Instellingen
edit-voice-automatic-none = { $system ->
    [mac] Automatisch · nog geen stem in het { $language } op deze Mac
   *[other] Automatisch · nog geen stem in het { $language } op deze computer
}
edit-voice-chosen = Door jou gekozen
edit-voice-chosen-lookup = Door jou gekozen · alleen voor opgezochte woorden
# The items of the Voice menu.
edit-voice-automatic = Automatisch · { $voice }
edit-voice-line-settings = De stem in het { $language } uit Instellingen
edit-voice-line-accent = Het accent dat het best bij het boek past
edit-voice-line-none = { $system ->
    [mac] Nog geen stem in het { $language } op deze Mac
   *[other] Nog geen stem in het { $language } op deze computer
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Alleen voor opgezochte woorden · { $accent }

### The cover and the spine.

edit-change-cover = Wijzig omslag
edit-choose-image = Kies afbeelding…
# The button of the file dialog.
edit-choose-prompt = Kies
edit-paste-image = Plak afbeelding
edit-clipboard-no-image = Er staat geen afbeelding op het klembord.
edit-cover-from-file = Gebruik de omslag uit het boekbestand
edit-fetch-cover = Haal omslag op
edit-cover-from-open-library = Van Open Library
edit-cover-from-google = Van Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Omslag wordt opgehaald
edit-remove-cover = Haal omslag weg
edit-no-cover = Geen omslag
edit-new-cover = Nieuwe omslag
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = Nieuwe omslag · { $source }
edit-spine = Rug
edit-change-spine = Wijzig rug
edit-spine-from-file = Gebruik de rug uit het boekbestand
edit-remove-spine = Haal rug weg
edit-no-spine = Geen afbeelding van de rug
edit-new-spine = Nieuwe rug
edit-spine-chosen = Gekozen afbeelding
edit-spine-book-file = Uit het boekbestand
edit-spine-from-cover = Gemaakt van de omslag

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Niets nieuws van { $sources }.
edit-fetch-nothing-new-line = De velden behouden hun waarden.
edit-fetched = Opgehaald van { $sources }. { $count ->
    [one] 1 veld gewijzigd
   *[other] { $count } velden gewijzigd
}.
edit-fetched-line = Controleer ze, maak ongedaan wat je niet wilt en bewaar daarna. Tags worden nooit gewijzigd bij het ophalen.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Geen wijzigingen
    [one] 1 wijziging
   *[other] { $count } wijzigingen
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] 1 wijziging
   *[other] { $count } wijzigingen
} · je { $kind } behoudt de oude gegevens tot je het boek opnieuw stuurt
edit-save = { $count ->
    [0] Bewaar
    [one] Bewaar 1 wijziging
   *[other] Bewaar { $count } wijzigingen
}
edit-changes = { $count ->
    [0] Geen wijzigingen.
    [one] 1 wijziging.
   *[other] { $count } wijzigingen.
}
edit-device-keeps = Je { $kind } behoudt de oude gegevens tot je het boek opnieuw stuurt.
edit-saved = { $count ->
    [0] Niets gewijzigd.
    [one] 1 wijziging bewaard.
   *[other] { $count } wijzigingen bewaard.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] 1 wijziging weggooien?
   *[other] { $count } wijzigingen weggooien?
}
# The fields in the text of the alert.
edit-field-title = de titel
edit-field-authors = de auteurs
edit-field-series = de serie
edit-field-number = het nummer in de serie
edit-field-publisher = de uitgever
edit-field-published = de publicatiedatum
edit-field-language = de taal
edit-field-pages = het aantal pagina’s
edit-field-voice = de stem
edit-field-genres = de genres
edit-field-tags = de tags
edit-field-section = de sectie in de 3D-bibliotheek
edit-field-description = de beschrijving
edit-field-cover = de omslag
edit-field-spine = de rug
edit-field-isbn = het ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = de identificatiecode { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identificatiecode, { $scheme }
edit-fields-others = { $first }, { $second } en { $others ->
    [one] 1 ander veld
   *[other] { $others } andere velden
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] wordt teruggezet.
   *[other] worden teruggezet.
}
edit-keep-editing = Ga door met wijzigen
edit-discard = Gooi wijzigingen weg

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Maak de wijziging van { $field } ongedaan
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Voorheen: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = { $names } toegevoegd
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = { $name } toegevoegd aan { $field }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $name } weggehaald uit { $field }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Auteur
    [genres] Genre
   *[tags] Tag
} { $index } van { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 als je het leeg laat
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } Het nummer in de serie is { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Wijzig gegevens van { $title }, door { $authors }
edit-dialog-spoken-no-author = Wijzig gegevens van { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = De leesweergave is gesloten. ‘Wijzig gegevens’ opent over het boekoverzicht.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Met de Return-toets in een veld bewaar je de gegevens. ‘Meer gegevens’, na de beschrijving, toont de andere velden. Na ‘Bewaar’ ga je met de Tab-toets verder naar ‘Haal gegevens op’ en de omslag.
