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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = Leeszaal
library3d-directory = Wegwijzer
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
library3d-room = Zaal { $number }
library3d-rooms = Zalen { $span }
library3d-floor-reading-room = Leeszaal { $span }
library3d-floor-reading-rooms = Leeszalen { $span }
library3d-floor-rooms-reading-room = { $rooms } · leeszaal { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · leeszalen { $span }
library3d-directory-reading-room = Leeszaal
library3d-directory-reading-rooms = Leeszalen

library3d-tier-nook = Leeshoek
library3d-tier-home = Thuisbibliotheek
library3d-tier-gallery = Galerijbibliotheek
library3d-tier-hall = Grote hal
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

library3d-enter = Betreed de 3D-bibliotheek
library3d-enter-tip = Betreed de 3D-bibliotheek: wandel tussen je planken · { $shortcut }
library3d-empty-tip = Voeg boeken toe om je bibliotheek te vullen
library3d-enter-description = Opent de 3D-bibliotheek: loop langs je boeken op hun legplanken.
library3d-books = { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}
library3d-opening = Je bibliotheek wordt geopend…
library3d-failed-title = De 3D-bibliotheek kon niet worden geopend
library3d-failed-renderer = De grafische hardware van deze computer kon de 3D-bibliotheek niet tekenen. Al je boeken staan in de bibliotheek.
library3d-failed-load = De boeken van deze bibliotheek konden niet worden geladen. Al je boeken staan in de bibliotheek.
library3d-screen = 3D-bibliotheek
library3d-back = Terug naar de bibliotheek
library3d-back-label = Bibliotheek
library3d-entered = 3D-bibliotheek, { $tier }, { $books }. Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank. De L-toets zegt waar je bent. Met de Esc-toets ga je terug naar de bibliotheek.
library3d-entered-card = 3D-bibliotheek, { $tier }, { $books }. Er staat een kaart over de bibliotheek: de Return-toets of de Esc-toets sluit die. Daarna ga je met de pijltoetsen van boek naar boek en van legplank naar legplank, en met de Esc-toets ga je terug naar de bibliotheek.
library3d-entered-question = 3D-bibliotheek, { $tier }, { $books }. Er staat een vraag over de bibliotheek. { $question } Met de Tab-toets ga je naar de antwoorden. De Esc-toets betekent { $answer }.
library3d-card-closed = De kaart is gesloten. Met de Esc-toets ga je terug naar de bibliotheek.
library3d-card-closed-next = De kaart is gesloten. Er staat nog een kaart: de Esc-toets sluit die.
library3d-card-closed-book = De kaart is gesloten. Met de Esc-toets zet je het boek terug.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = Zoek
library3d-show-controls = Toon de bediening
library3d-got-it = Begrepen
library3d-controls-title = Loop door je bibliotheek
library3d-controls-walk = om te lopen
library3d-controls-look = Beweeg de muis om rond te kijken
library3d-controls-take = Klik op een boek om het te pakken
library3d-controls-search = om te zoeken
library3d-controls-note = Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank, met de toetsen Page Up en Page Down van zaal naar zaal, en de L-toets zegt waar je bent. Met de Shift-toets loop je sneller, met de spatiebalk spring je, met de C-toets buk je, met de V-toets ga je op je tenen staan en met de Esc-toets maak je de aanwijzer vrij.
library3d-controls-again-before = Druk op
library3d-controls-again-after = om dit weer te zien
library3d-settings-moving = Met W A S D loop je, met de Shift-toets loop je sneller en met de spatiebalk spring je. Met de pijltoetsen ga je van boek naar boek en van legplank naar legplank, en met de toetsen Page Up en Page Down van zaal naar zaal. Met de C-toets buk je naar de lage legplanken en met de V-toets ga je op je tenen staan voor de hoge, tot je weer loopt.

library3d-search-placeholder = Zoek titel, auteur of serie
library3d-search-hint = { $system ->
    [mac] Titels, auteurs en series · ↑ ↓ om te bewegen · Return om naar het boek te gaan · Esc om te sluiten
   *[other] Titels, auteurs en series · ↑ ↓ om te bewegen · Enter om naar het boek te gaan · Esc om te sluiten
}
library3d-put-back-hint = Esc of een bewegingstoets
library3d-details = Gegevens
library3d-put-back = Zet terug
library3d-panel-name = { $title }, door { $authors }
library3d-row-series = Serie
library3d-row-year = Jaar
library3d-row-pages = Pagina’s
library3d-row-status = Status

library3d-walk-book = boek
library3d-walk-shelf = legplank
library3d-walk-take-out = pak
library3d-walk-where = waar ben ik
library3d-walk-library = bibliotheek
library3d-place-run = Rij { $number }
library3d-place-room = Zaal { $number }
library3d-place-upper-bay = bovenkast { $letter }
library3d-place-bay = kast { $letter }
library3d-place-shelf = legplank { $number }
library3d-place-book = boek { $number } van { $of }
library3d-by = , door { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, door { $authors }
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Leeszaal

library3d-tier-automatic = Automatisch · { $tier }
library3d-tier-line = { $books } · ‘Automatisch’ kiest de { $tier ->
    [nook] leeshoek
    [home] thuisbibliotheek
    [gallery] galerijbibliotheek
   *[hall] grote hal
}
library3d-materials-ask = Het hout, het pleisterwerk en de meubels van je bibliotheek downloaden? Tot die tijd toont de bibliotheek effen oppervlakken.
library3d-materials-downloading = De materialen worden gedownload · { $bytes }
library3d-materials-downloading-left = De materialen worden gedownload · { $bytes } · { $left }
library3d-materials-not-now = Niet nu
library3d-materials-download = Download
library3d-materials-retry = Probeer opnieuw
library3d-materials-stop = Stop
