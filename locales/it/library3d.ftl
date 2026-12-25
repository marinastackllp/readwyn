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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = Sala di lettura
library3d-directory = Guida ai piani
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
library3d-room = Sala { $number }
library3d-rooms = Sale { $span }
library3d-floor-reading-room = Sala di lettura { $span }
library3d-floor-reading-rooms = Sale di lettura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala di lettura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · sale di lettura { $span }
library3d-directory-reading-room = Sala di lettura
library3d-directory-reading-rooms = Sale di lettura

library3d-tier-nook = Angolo lettura
library3d-tier-home = Biblioteca di casa
library3d-tier-gallery = Biblioteca con galleria
library3d-tier-hall = Grande salone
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

library3d-enter = Entra nella biblioteca 3D
library3d-enter-tip = Entra nella biblioteca 3D: cammina tra i tuoi scaffali · { $shortcut }
library3d-empty-tip = Aggiungi libri per riempire la biblioteca
library3d-enter-description = Apre la biblioteca 3D: cammina tra i tuoi libri sui loro ripiani.
library3d-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
library3d-opening = Apertura della biblioteca…
library3d-failed-title = Impossibile aprire la biblioteca 3D
library3d-failed-renderer = La grafica di questo computer non è riuscita a disegnarla. I tuoi libri sono tutti nella biblioteca.
library3d-failed-load = Impossibile caricare i libri di questa biblioteca. I tuoi libri sono tutti nella biblioteca.
library3d-screen = Biblioteca 3D
library3d-back = Torna alla biblioteca
library3d-back-label = Biblioteca
library3d-entered = Biblioteca 3D, { $tier }, { $books }. I tasti freccia passano da un libro all’altro e da un ripiano all’altro. L dice dove ti trovi. Esc torna alla biblioteca.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Sopra la biblioteca c’è una scheda: A capo o Esc la chiude. Poi i tasti freccia passano da un libro all’altro e da un ripiano all’altro, ed Esc torna alla biblioteca.
library3d-entered-question = Biblioteca 3D, { $tier }, { $books }. Sopra la biblioteca c’è una domanda. { $question } Tab porta alle risposte. Esc significa { $answer }.
library3d-card-closed = La scheda è chiusa. Esc torna alla biblioteca.
library3d-card-closed-next = La scheda è chiusa. C’è un’altra scheda: Esc la chiude.
library3d-card-closed-book = La scheda è chiusa. Esc rimette a posto il libro.
library3d-key-return = { $system ->
    [mac] A capo
   *[other] Invio
}
library3d-key-esc = Esc

library3d-search = Cerca
library3d-show-controls = Mostra i comandi
library3d-got-it = Ho capito
library3d-controls-title = Cammina nella tua biblioteca
library3d-controls-walk = per camminare
library3d-controls-look = Muovi il mouse per guardarti intorno
library3d-controls-take = Fai clic su un libro per prenderlo
library3d-controls-search = per cercare
library3d-controls-note = I tasti freccia passano da un libro all’altro e da un ripiano all’altro, Pag su e Pag giù da una sala all’altra e L dice dove ti trovi. Con Maiuscole cammini più veloce, con Spazio salti, con C ti accovacci, con V ti metti in punta di piedi e con Esc liberi il puntatore.
library3d-controls-again-before = Premi
library3d-controls-again-after = per rivedere questi comandi
library3d-settings-moving = Con W A S D cammini, con Maiuscole vai più veloce e con Spazio salti. I tasti freccia passano da un libro all’altro e da un ripiano all’altro, Pag su e Pag giù da una sala all’altra. Con C ti accovacci verso i ripiani bassi e con V ti metti in punta di piedi per quelli alti, finché non cammini.

library3d-search-placeholder = Cerca un titolo, un autore o una serie
library3d-search-hint = { $system ->
    [mac] Titoli, autori e serie · ↑ ↓ per spostarti · A capo per andare al libro · Esc per chiudere
   *[other] Titoli, autori e serie · ↑ ↓ per spostarti · Invio per andare al libro · Esc per chiudere
}
library3d-put-back-hint = Esc o un tasto di movimento
library3d-details = Dettagli
library3d-put-back = Rimetti a posto
library3d-panel-name = { $title }, di { $authors }
library3d-row-series = Serie
library3d-row-year = Anno
library3d-row-pages = Pagine
library3d-row-status = Stato

library3d-walk-book = libro
library3d-walk-shelf = ripiano
library3d-walk-take-out = prendi
library3d-walk-where = dove sono
library3d-walk-library = biblioteca
library3d-place-run = Fila { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = campata superiore { $letter }
library3d-place-bay = campata { $letter }
library3d-place-shelf = ripiano { $number }
library3d-place-book = libro { $number } di { $of }
library3d-by = , di { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, di { $authors }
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala di lettura

library3d-tier-automatic = Automatico · { $tier }
library3d-tier-line = { $books } · Automatico sceglie { $tier ->
    [nook] l’angolo lettura
    [home] la biblioteca di casa
    [gallery] la biblioteca con galleria
   *[hall] il grande salone
}
library3d-materials-ask = Vuoi scaricare il legno, l’intonaco e i mobili della tua biblioteca? Fino ad allora, la biblioteca mostra superfici semplici.
library3d-materials-downloading = Download dei materiali in corso · { $bytes }
library3d-materials-downloading-left = Download dei materiali in corso · { $bytes } · { $left }
library3d-materials-not-now = Non ora
library3d-materials-download = Scarica
library3d-materials-retry = Riprova
library3d-materials-stop = Interrompi
