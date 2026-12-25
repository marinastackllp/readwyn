library3d-family-fiction = Belletristik
library3d-family-speculative = Fantastik
library3d-family-young-readers = Junge Leser
library3d-family-poetry-drama-comics = Lyrik, Drama & Comics
library3d-family-nonfiction = Sachbuch
library3d-family-other = Sonstiges
library3d-genre-literary-fiction = Literarische Romane
library3d-genre-historical-fiction = Historische Romane
library3d-genre-mystery-thriller = Krimi & Thriller
library3d-genre-romance = Liebesromane
library3d-genre-myth-legend = Mythen & Sagen
library3d-genre-science-fiction = Science-Fiction
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horror
library3d-genre-young-adult = Jugendbuch
library3d-genre-childrens = Kinderbuch
library3d-genre-poetry = Lyrik
library3d-genre-drama = Drama
library3d-genre-comics = Comics & Graphic Novels
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biografien & Memoiren
library3d-genre-history = Geschichte
library3d-genre-science-technology = Wissenschaft & Technik
library3d-genre-mind-health = Psyche & Gesundheit
library3d-genre-philosophy-religion = Philosophie & Religion
library3d-genre-society-politics = Gesellschaft & Politik
library3d-genre-business-money = Wirtschaft & Finanzen
library3d-genre-arts-culture = Kunst & Kultur
library3d-genre-travel-places = Reisen & Länder
library3d-genre-home-food-hobbies = Wohnen, Essen & Hobbys
library3d-genre-reference-learning = Nachschlagen & Lernen
library3d-genre-other = Sonstiges
library3d-genre-path = { $family } › { $genre }

library3d-short-mystery-thriller = Krimi
library3d-short-myth-legend = Mythen
library3d-short-comics = Comics
library3d-short-biography-memoir = Biografien
library3d-short-science-technology = Wissenschaft
library3d-short-philosophy-religion = Philosophie
library3d-short-society-politics = Gesellschaft
library3d-short-business-money = Wirtschaft
library3d-short-arts-culture = Kunst
library3d-short-travel-places = Reisen
library3d-short-home-food-hobbies = Wohnen & Hobbys
library3d-short-reference-learning = Nachschlagen
library3d-sign-reading-room = Lesesaal
library3d-directory = Wegweiser
library3d-floor = { $floor ->
    [0] Erdgeschoss
    [1] Erste Etage
    [2] Zweite Etage
    [3] Dritte Etage
    [4] Vierte Etage
    [5] Fünfte Etage
    [6] Sechste Etage
    [7] Siebte Etage
    [8] Achte Etage
    [9] Neunte Etage
    [10] Zehnte Etage
   *[other] Etage { $floor }
}
library3d-directory-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] zwei Etagen
    [3] drei Etagen
    [4] vier Etagen
    [5] fünf Etagen
    [6] sechs Etagen
    [7] sieben Etagen
    [8] acht Etagen
    [9] neun Etagen
    [10] zehn Etagen
   *[other] { $floors } Etagen
}
library3d-room = Raum { $number }
library3d-rooms = Räume { $span }
library3d-floor-reading-room = Lesesaal { $span }
library3d-floor-reading-rooms = Lesesäle { $span }
library3d-floor-rooms-reading-room = { $rooms } · Lesesaal { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · Lesesäle { $span }
library3d-directory-reading-room = Lesesaal
library3d-directory-reading-rooms = Lesesäle

library3d-tier-nook = Leseecke
library3d-tier-home = Hausbibliothek
library3d-tier-gallery = Galeriebibliothek
library3d-tier-hall = Große Halle
library3d-tier-grew = Deine Bibliothek ist { $from ->
    [nook] der Leseecke
    [home] der Hausbibliothek
    [gallery] der Galeriebibliothek
   *[hall] der Großen Halle
} entwachsen. Willkommen in { $to ->
    [nook] deiner Leseecke
    [home] deiner Hausbibliothek
    [gallery] der Galeriebibliothek
   *[hall] der Großen Halle
}.
library3d-tier-shrank = Deine Bibliothek kommt jetzt mit weniger Platz aus. Willkommen in { $to ->
    [nook] deiner Leseecke
    [home] deiner Hausbibliothek
    [gallery] der Galeriebibliothek
   *[hall] der Großen Halle
}.

library3d-enter = 3D-Bibliothek betreten
library3d-enter-tip = 3D-Bibliothek betreten: zwischen deinen Regalen umhergehen · { $shortcut }
library3d-empty-tip = Füge Bücher hinzu, um deine Bibliothek zu füllen
library3d-enter-description = Öffnet die 3D-Bibliothek: Gehe durch deine Bücher auf ihren Regalbrettern.
library3d-books = { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}
library3d-opening = Deine Bibliothek wird geöffnet …
library3d-failed-title = Die 3D-Bibliothek konnte nicht geöffnet werden
library3d-failed-renderer = Die Grafik dieses Computers konnte sie nicht darstellen. Deine Bücher sind alle in der Bibliothek.
library3d-failed-load = Die Bücher dieser Bibliothek konnten nicht geladen werden. Deine Bücher sind alle in der Bibliothek.
library3d-screen = 3D-Bibliothek
library3d-back = Zurück zur Bibliothek
library3d-back-label = Bibliothek
library3d-entered = 3D-Bibliothek, { $tier }, { $books }. Die Pfeiltasten führen von Buch zu Buch und von Regalbrett zu Regalbrett. L sagt dir, wo du bist. Esc führt zurück zur Bibliothek.
library3d-entered-card = 3D-Bibliothek, { $tier }, { $books }. Über der Bibliothek erscheint eine Karte: Die Eingabetaste oder Esc schließt sie. Danach führen die Pfeiltasten von Buch zu Buch und von Regalbrett zu Regalbrett, und Esc führt zurück zur Bibliothek.
library3d-entered-question = 3D-Bibliothek, { $tier }, { $books }. Über der Bibliothek erscheint eine Frage. { $question } Tab führt zu den Antworten. Esc bedeutet { $answer }.
library3d-card-closed = Die Karte ist geschlossen. Esc führt zurück zur Bibliothek.
library3d-card-closed-next = Die Karte ist geschlossen. Eine weitere Karte erscheint: Esc schließt sie.
library3d-card-closed-book = Die Karte ist geschlossen. Esc stellt das Buch zurück.
library3d-key-return = { $system ->
    [mac] Eingabe
   *[other] Eingabe
}
library3d-key-esc = Esc

library3d-search = Suchen
library3d-show-controls = Steuerung anzeigen
library3d-got-it = Verstanden
library3d-controls-title = Durch deine Bibliothek gehen
library3d-controls-walk = zum Gehen
library3d-controls-look = Bewege die Maus, um dich umzusehen
library3d-controls-take = Klicke auf ein Buch, um es herauszunehmen
library3d-controls-search = zum Suchen
library3d-controls-note = Die Pfeiltasten führen von Buch zu Buch und von Regalbrett zu Regalbrett, die Tasten „Bild auf“ und „Bild ab“ von Raum zu Raum, und L sagt dir, wo du bist. Mit der Umschalttaste gehst du schneller, mit der Leertaste springst du, mit C gehst du in die Hocke, mit V stellst du dich auf die Zehenspitzen und mit Esc gibst du den Zeiger frei.
library3d-controls-again-before = Mit
library3d-controls-again-after = siehst du das erneut
library3d-settings-moving = Mit W A S D gehst du, mit der Umschalttaste gehst du schneller und mit der Leertaste springst du. Die Pfeiltasten führen von Buch zu Buch und von Regalbrett zu Regalbrett, die Tasten „Bild auf“ und „Bild ab“ von Raum zu Raum. Mit C gehst du für die unteren Regalbretter in die Hocke und mit V stellst du dich für die oberen auf die Zehenspitzen, bis du wieder gehst.

library3d-search-placeholder = Titel, Autor oder Reihe suchen
library3d-search-hint = { $system ->
    [mac] Titel, Autoren und Reihen · ↑ ↓ zum Bewegen · Eingabe führt zum Buch · Esc zum Schließen
   *[other] Titel, Autoren und Reihen · ↑ ↓ zum Bewegen · Eingabe führt zum Buch · Esc zum Schließen
}
library3d-put-back-hint = Esc oder eine Bewegungstaste
library3d-details = Details
library3d-put-back = Zurückstellen
library3d-panel-name = { $title }, von { $authors }
library3d-row-series = Reihe
library3d-row-year = Jahr
library3d-row-pages = Seiten
library3d-row-status = Status

library3d-walk-book = Buch
library3d-walk-shelf = Regalbrett
library3d-walk-take-out = herausnehmen
library3d-walk-where = wo bin ich
library3d-walk-library = Bibliothek
library3d-place-run = Regalreihe { $number }
library3d-place-room = Raum { $number }
library3d-place-upper-bay = oberes Fach { $letter }
library3d-place-bay = Fach { $letter }
library3d-place-shelf = Regalbrett { $number }
library3d-place-book = Buch { $number } von { $of }
library3d-by = , von { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, von { $authors }
library3d-edge-top = Oberstes Regalbrett.
library3d-edge-bottom = Unterstes Regalbrett.
library3d-edge-shelf-end = Ende des Regalbretts.
library3d-edge-run-end = Ende der Regalreihe.
library3d-edge-room-end = Ende des Raums.
library3d-edge-first-run = Erste Regalreihe.
library3d-edge-first-room = Erster Raum.
library3d-edge-last-run = Letzte Regalreihe.
library3d-edge-last-room = Letzter Raum.
library3d-edge-one-room = Diese Bibliothek hat nur einen Raum.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Lesesaal

library3d-tier-automatic = Automatisch · { $tier }
library3d-tier-line = { $books } · „Automatisch“ wählt die { $tier ->
    [nook] Leseecke
    [home] Hausbibliothek
    [gallery] Galeriebibliothek
   *[hall] Große Halle
}
library3d-materials-ask = Holz, Putz und Möbel deiner Bibliothek herunterladen? Bis dahin zeigt sie schlichte Flächen.
library3d-materials-downloading = Materialien werden heruntergeladen · { $bytes }
library3d-materials-downloading-left = Materialien werden heruntergeladen · { $bytes } · { $left }
library3d-materials-not-now = Nicht jetzt
library3d-materials-download = Herunterladen
library3d-materials-retry = Erneut versuchen
library3d-materials-stop = Stoppen
