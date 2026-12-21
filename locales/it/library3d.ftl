## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = Narrativa
library3d-family-speculative = Narrativa speculativa
library3d-family-young-readers = Giovani lettori
library3d-family-poetry-drama-comics = Poesia, teatro e fumetti
library3d-family-nonfiction = Saggistica
library3d-family-other = Altro
library3d-genre-literary-fiction = Narrativa letteraria
library3d-genre-historical-fiction = Narrativa storica
library3d-genre-mystery-thriller = Gialli e thriller
library3d-genre-romance = Romanzi rosa
library3d-genre-myth-legend = Miti e leggende
library3d-genre-science-fiction = Fantascienza
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horror
library3d-genre-young-adult = Giovani adulti
library3d-genre-childrens = Per bambini
library3d-genre-poetry = Poesia
library3d-genre-drama = Teatro
library3d-genre-comics = Fumetti e graphic novel
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biografie e memorie
library3d-genre-history = Storia
library3d-genre-science-technology = Scienza e tecnologia
library3d-genre-mind-health = Mente e salute
library3d-genre-philosophy-religion = Filosofia e religione
library3d-genre-society-politics = Società e politica
library3d-genre-business-money = Economia e finanza
library3d-genre-arts-culture = Arte e cultura
library3d-genre-travel-places = Viaggi e luoghi
library3d-genre-home-food-hobbies = Casa, cucina e hobby
library3d-genre-reference-learning = Consultazione e studio
library3d-genre-other = Altro
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = Gialli
library3d-short-myth-legend = Miti
library3d-short-comics = Fumetti
library3d-short-biography-memoir = Biografie
library3d-short-science-technology = Scienza
library3d-short-philosophy-religion = Filosofia
library3d-short-society-politics = Società
library3d-short-business-money = Economia
library3d-short-arts-culture = Arte
library3d-short-travel-places = Viaggi
library3d-short-home-food-hobbies = Casa e hobby
library3d-short-reference-learning = Consultazione
# The sign of a reading room.
library3d-sign-reading-room = Sala di lettura
# The title of the directory at the entrance of the grand hall.
library3d-directory = Guida ai piani
# The names of the floors.
library3d-floor = { $floor ->
    [0] Piano terra
    [1] Primo piano
    [2] Secondo piano
    [3] Terzo piano
    [4] Quarto piano
    [5] Quinto piano
    [6] Sesto piano
    [7] Settimo piano
    [8] Ottavo piano
    [9] Nono piano
    [10] Decimo piano
   *[other] Piano { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] due piani
    [3] tre piani
    [4] quattro piani
    [5] cinque piani
    [6] sei piani
    [7] sette piani
    [8] otto piani
    [9] nove piani
    [10] dieci piani
   *[other] { $floors } piani
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = Sala { $number }
library3d-rooms = Sale { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = Sala di lettura { $span }
library3d-floor-reading-rooms = Sale di lettura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala di lettura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · sale di lettura { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = Sala di lettura
library3d-directory-reading-rooms = Sale di lettura

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = Angolo lettura
library3d-tier-home = Biblioteca di casa
library3d-tier-gallery = Biblioteca con galleria
library3d-tier-hall = Grande salone
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = La tua biblioteca è diventata troppo grande per { $from ->
    [nook] l’angolo lettura
    [home] la biblioteca di casa
    [gallery] la biblioteca con galleria
   *[hall] il grande salone
}. Ti diamo il benvenuto { $to ->
    [nook] nel tuo angolo lettura
    [home] nella tua biblioteca di casa
    [gallery] nella biblioteca con galleria
   *[hall] nel grande salone
}.
library3d-tier-shrank = La tua biblioteca ora sta in uno spazio più piccolo. Ti diamo il benvenuto { $to ->
    [nook] nel tuo angolo lettura
    [home] nella tua biblioteca di casa
    [gallery] nella biblioteca con galleria
   *[hall] nel grande salone
}.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = Entra nella biblioteca 3D
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = Entra nella biblioteca 3D: cammina tra i tuoi scaffali · { $shortcut }
library3d-empty-tip = Aggiungi libri per riempire la biblioteca
# The description of the entry button for a screen reader.
library3d-enter-description = Apre la biblioteca 3D: cammina tra i tuoi libri sui loro ripiani.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
# The text over the first frame.
library3d-opening = Apertura della biblioteca…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = Impossibile aprire la biblioteca 3D
# The renderer could not draw the scene.
library3d-failed-renderer = La grafica di questo computer non è riuscita a disegnarla. I tuoi libri sono tutti nella biblioteca.
# The books of the visit did not load.
library3d-failed-load = Impossibile caricare i libri di questa biblioteca. I tuoi libri sono tutti nella biblioteca.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = Biblioteca 3D
library3d-back = Torna alla biblioteca
# The label of "‹ Library".
library3d-back-label = Biblioteca
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = Biblioteca 3D, { $tier }, { $books }. I tasti freccia passano da un libro all’altro e da un ripiano all’altro. L dice dove ti trovi. Esc torna alla biblioteca.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Sopra la biblioteca c’è una scheda: A capo o Esc la chiude. Poi i tasti freccia passano da un libro all’altro e da un ripiano all’altro, ed Esc torna alla biblioteca.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = La scheda è chiusa. Esc torna alla biblioteca.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] A capo
   *[other] Invio
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = Cerca
library3d-show-controls = Mostra i comandi
library3d-got-it = Ho capito
library3d-controls-title = Cammina nella tua biblioteca
# After the keys W A S D.
library3d-controls-walk = per camminare
library3d-controls-look = Muovi il mouse per guardarti intorno
library3d-controls-take = Fai clic su un libro per prenderlo
# After the key of the search.
library3d-controls-search = per cercare
library3d-controls-note = I tasti freccia passano da un libro all’altro e da un ripiano all’altro, Pag su e Pag giù da una sala all’altra e L dice dove ti trovi. Con Maiuscole cammini più veloce, con Spazio salti, con C ti accovacci, con V ti metti in punta di piedi e con Esc liberi il puntatore.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = Premi
library3d-controls-again-after = per rivedere questi comandi
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = Con W A S D cammini, con Maiuscole vai più veloce e con Spazio salti. I tasti freccia passano da un libro all’altro e da un ripiano all’altro, Pag su e Pag giù da una sala all’altra. Con C ti accovacci verso i ripiani bassi e con V ti metti in punta di piedi per quelli alti, finché non cammini.

### The search and the panel of a book.

library3d-search-placeholder = Cerca un titolo, un autore o una serie
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] Titoli, autori e serie · ↑ ↓ per spostarti · A capo per andare al libro · Esc per chiudere
   *[other] Titoli, autori e serie · ↑ ↓ per spostarti · Invio per andare al libro · Esc per chiudere
}
library3d-put-back-hint = Esc o un tasto di movimento
# The button of the panel of a book that opens the book page of that book.
library3d-details = Dettagli
library3d-put-back = Rimetti a posto
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, di { $authors }
# The rows of the panel.
library3d-row-series = Serie
library3d-row-year = Anno
library3d-row-pages = Pagine
library3d-row-status = Stato

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = libro
library3d-walk-shelf = ripiano
library3d-walk-take-out = prendi
library3d-walk-where = dove sono
library3d-walk-library = biblioteca
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = Fila { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = campata superiore { $letter }
library3d-place-bay = campata { $letter }
library3d-place-shelf = ripiano { $number }
library3d-place-book = libro { $number } di { $of }
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , di { $authors }
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, di { $authors }
# The note of an edge that a move met.
library3d-edge-top = Ripiano superiore.
library3d-edge-bottom = Ripiano inferiore.
library3d-edge-shelf-end = Fine del ripiano.
library3d-edge-run-end = Fine della fila.
library3d-edge-room-end = Fine della sala.
library3d-edge-first-run = Prima fila.
library3d-edge-first-room = Prima sala.
library3d-edge-last-run = Ultima fila.
library3d-edge-last-room = Ultima sala.
library3d-edge-one-room = Questa biblioteca ha una sola sala.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala di lettura

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = Automatico · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · Automatico sceglie { $tier ->
    [nook] l’angolo lettura
    [home] la biblioteca di casa
    [gallery] la biblioteca con galleria
   *[hall] il grande salone
}
library3d-materials-ask = Vuoi scaricare il legno, l’intonaco e i mobili della tua biblioteca? Fino ad allora, la biblioteca mostra superfici semplici.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = Download dei materiali in corso · { $bytes }
library3d-materials-downloading-left = Download dei materiali in corso · { $bytes } · { $left }
library3d-materials-not-now = Non ora
library3d-materials-download = Scarica
library3d-materials-retry = Riprova
library3d-materials-stop = Interrompi
