## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = Fictie
library3d-family-speculative = Speculatief
library3d-family-young-readers = Jonge lezers
library3d-family-poetry-drama-comics = Poëzie, toneel & strips
library3d-family-nonfiction = Non-fictie
library3d-family-other = Overig
library3d-genre-literary-fiction = Literaire fictie
library3d-genre-historical-fiction = Historische fictie
library3d-genre-mystery-thriller = Detective & thriller
library3d-genre-romance = Romantiek
library3d-genre-myth-legend = Mythen & sagen
library3d-genre-science-fiction = Sciencefiction
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horror
library3d-genre-young-adult = Young adult
library3d-genre-childrens = Kinderboeken
library3d-genre-poetry = Poëzie
library3d-genre-drama = Toneel
library3d-genre-comics = Strips & graphic novels
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biografie & memoires
library3d-genre-history = Geschiedenis
library3d-genre-science-technology = Wetenschap & techniek
library3d-genre-mind-health = Psyche & gezondheid
library3d-genre-philosophy-religion = Filosofie & religie
library3d-genre-society-politics = Maatschappij & politiek
library3d-genre-business-money = Economie & geld
library3d-genre-arts-culture = Kunst & cultuur
library3d-genre-travel-places = Reizen & plaatsen
library3d-genre-home-food-hobbies = Huis, eten & hobby’s
library3d-genre-reference-learning = Naslag & leren
library3d-genre-other = Overig
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = Detective
library3d-short-myth-legend = Mythen
library3d-short-comics = Strips
library3d-short-biography-memoir = Biografie
library3d-short-science-technology = Wetenschap
library3d-short-philosophy-religion = Filosofie
library3d-short-society-politics = Maatschappij
library3d-short-business-money = Economie
library3d-short-arts-culture = Kunst
library3d-short-travel-places = Reizen
library3d-short-home-food-hobbies = Huis & hobby’s
library3d-short-reference-learning = Naslag
# The sign of a reading room.
library3d-sign-reading-room = Leeszaal
# The title of the directory at the entrance of the grand hall.
library3d-directory = Wegwijzer
# The names of the floors.
library3d-floor = { $floor ->
    [0] Begane grond
    [1] 1e verdieping
    [2] 2e verdieping
    [3] 3e verdieping
    [4] 4e verdieping
    [5] 5e verdieping
    [6] 6e verdieping
    [7] 7e verdieping
    [8] 8e verdieping
    [9] 9e verdieping
    [10] 10e verdieping
   *[other] Verdieping { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] twee verdiepingen
    [3] drie verdiepingen
    [4] vier verdiepingen
    [5] vijf verdiepingen
    [6] zes verdiepingen
    [7] zeven verdiepingen
    [8] acht verdiepingen
    [9] negen verdiepingen
    [10] tien verdiepingen
   *[other] { $floors } verdiepingen
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = Zaal { $number }
library3d-rooms = Zalen { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = Leeszaal { $span }
library3d-floor-reading-rooms = Leeszalen { $span }
library3d-floor-rooms-reading-room = { $rooms } · leeszaal { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · leeszalen { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = Leeszaal
library3d-directory-reading-rooms = Leeszalen

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = Leeshoek
library3d-tier-home = Thuisbibliotheek
library3d-tier-gallery = Galerijbibliotheek
library3d-tier-hall = Grote hal
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = Je bibliotheek is { $from ->
    [nook] de leeshoek
    [home] de thuisbibliotheek
    [gallery] de galerijbibliotheek
   *[hall] de grote hal
} ontgroeid. Welkom in { $to ->
    [nook] je leeshoek
    [home] je thuisbibliotheek
    [gallery] de galerijbibliotheek
   *[hall] de grote hal
}.
library3d-tier-shrank = Je bibliotheek past nu in een kleinere ruimte. Welkom in { $to ->
    [nook] je leeshoek
    [home] je thuisbibliotheek
    [gallery] de galerijbibliotheek
   *[hall] de grote hal
}.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = Betreed de 3D-bibliotheek
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = Betreed de 3D-bibliotheek: wandel tussen je planken · { $shortcut }
library3d-empty-tip = Voeg boeken toe om je bibliotheek te vullen
# The description of the entry button for a screen reader.
library3d-enter-description = Opent de 3D-bibliotheek: loop langs je boeken op hun legplanken.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
# The text over the first frame.
library3d-opening = Je bibliotheek wordt geopend…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = De 3D-bibliotheek kon niet worden geopend
# The renderer could not draw the scene.
library3d-failed-renderer = De grafische hardware van deze computer kon de 3D-bibliotheek niet tekenen. Al je boeken staan in de bibliotheek.
# The books of the visit did not load.
library3d-failed-load = De boeken van deze bibliotheek konden niet worden geladen. Al je boeken staan in de bibliotheek.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = 3D-bibliotheek
library3d-back = Terug naar de bibliotheek
# The label of "‹ Library".
library3d-back-label = Bibliotheek
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = 3D-bibliotheek, { $tier }, { $books }. Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank. De L-toets zegt waar je bent. Met de Esc-toets ga je terug naar de bibliotheek.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = 3D-bibliotheek, { $tier }, { $books }. Er staat een kaart over de bibliotheek: de Return-toets of de Esc-toets sluit die. Daarna ga je met de pijltoetsen van boek naar boek en van legplank naar legplank, en met de Esc-toets ga je terug naar de bibliotheek.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = De kaart is gesloten. Met de Esc-toets ga je terug naar de bibliotheek.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = Zoek
library3d-show-controls = Toon de bediening
library3d-got-it = Begrepen
library3d-controls-title = Loop door je bibliotheek
# After the keys W A S D.
library3d-controls-walk = om te lopen
library3d-controls-look = Beweeg de muis om rond te kijken
library3d-controls-take = Klik op een boek om het te pakken
# After the key of the search.
library3d-controls-search = om te zoeken
library3d-controls-note = Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank, met de toetsen Page Up en Page Down van zaal naar zaal, en de L-toets zegt waar je bent. Met de Shift-toets loop je sneller, met de spatiebalk spring je, met de C-toets buk je, met de V-toets ga je op je tenen staan en met de Esc-toets maak je de aanwijzer vrij.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = Druk op
library3d-controls-again-after = om dit weer te zien
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = Met W A S D loop je, met de Shift-toets loop je sneller en met de spatiebalk spring je. Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank, en met de toetsen Page Up en Page Down van zaal naar zaal. Met de C-toets buk je naar de lage legplanken en met de V-toets ga je op je tenen staan voor de hoge, tot je weer loopt.

### The search and the panel of a book.

library3d-search-placeholder = Zoek titel, auteur of serie
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] Titels, auteurs en series · ↑ ↓ om te bewegen · Return om naar het boek te gaan · Esc om te sluiten
   *[other] Titels, auteurs en series · ↑ ↓ om te bewegen · Enter om naar het boek te gaan · Esc om te sluiten
}
library3d-put-back-hint = Esc of een bewegingstoets
# The button of the panel of a book that opens the book page of that book.
library3d-details = Gegevens
library3d-put-back = Zet terug
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, door { $authors }
# The rows of the panel.
library3d-row-series = Serie
library3d-row-year = Jaar
library3d-row-pages = Pagina’s
library3d-row-status = Status

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = boek
library3d-walk-shelf = legplank
library3d-walk-take-out = pak
library3d-walk-where = waar ben ik
library3d-walk-library = bibliotheek
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = Rij { $number }
library3d-place-room = Zaal { $number }
library3d-place-upper-bay = bovenkast { $letter }
library3d-place-bay = kast { $letter }
library3d-place-shelf = legplank { $number }
library3d-place-book = boek { $number } van { $of }
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , door { $authors }
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, door { $authors }
# The note of an edge that a move met.
library3d-edge-top = Bovenste legplank.
library3d-edge-bottom = Onderste legplank.
library3d-edge-shelf-end = Einde van de legplank.
library3d-edge-run-end = Einde van de rij.
library3d-edge-room-end = Einde van de zaal.
library3d-edge-first-run = Eerste rij.
library3d-edge-first-room = Eerste zaal.
library3d-edge-last-run = Laatste rij.
library3d-edge-last-room = Laatste zaal.
library3d-edge-one-room = Deze bibliotheek heeft één zaal.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Leeszaal

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = Automatisch · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · ‘Automatisch’ kiest de { $tier ->
    [nook] leeshoek
    [home] thuisbibliotheek
    [gallery] galerijbibliotheek
   *[hall] grote hal
}
library3d-materials-ask = Het hout, het pleisterwerk en de meubels van je bibliotheek downloaden? Tot die tijd toont de bibliotheek effen oppervlakken.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = De materialen worden gedownload · { $bytes }
library3d-materials-downloading-left = De materialen worden gedownload · { $bytes } · { $left }
library3d-materials-not-now = Niet nu
library3d-materials-download = Download
library3d-materials-retry = Probeer opnieuw
library3d-materials-stop = Stop
