## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = Ficción
library3d-family-speculative = Especulativa
library3d-family-young-readers = Público joven
library3d-family-poetry-drama-comics = Poesía, teatro y cómics
library3d-family-nonfiction = No ficción
library3d-family-other = Otros
library3d-genre-literary-fiction = Ficción literaria
library3d-genre-historical-fiction = Ficción histórica
library3d-genre-mystery-thriller = Misterio e intriga
library3d-genre-romance = Romántica
library3d-genre-myth-legend = Mitos y leyendas
library3d-genre-science-fiction = Ciencia ficción
library3d-genre-fantasy = Fantasía
library3d-genre-horror = Terror
library3d-genre-young-adult = Juvenil
library3d-genre-childrens = Infantil
library3d-genre-poetry = Poesía
library3d-genre-drama = Teatro
library3d-genre-comics = Cómics y novela gráfica
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biografías y memorias
library3d-genre-history = Historia
library3d-genre-science-technology = Ciencia y tecnología
library3d-genre-mind-health = Mente y salud
library3d-genre-philosophy-religion = Filosofía y religión
library3d-genre-society-politics = Sociedad y política
library3d-genre-business-money = Negocios y finanzas
library3d-genre-arts-culture = Arte y cultura
library3d-genre-travel-places = Viajes y lugares
library3d-genre-home-food-hobbies = Hogar, cocina y pasatiempos
library3d-genre-reference-learning = Referencia y aprendizaje
library3d-genre-other = Otros
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = Misterio
library3d-short-myth-legend = Mitos
library3d-short-comics = Cómics
library3d-short-biography-memoir = Biografías
library3d-short-science-technology = Ciencia
library3d-short-philosophy-religion = Filosofía
library3d-short-society-politics = Sociedad
library3d-short-business-money = Negocios
library3d-short-arts-culture = Arte
library3d-short-travel-places = Viajes
library3d-short-home-food-hobbies = Hogar y pasatiempos
library3d-short-reference-learning = Referencia
# The sign of a reading room.
library3d-sign-reading-room = Sala de lectura
# The title of the directory at the entrance of the grand hall.
library3d-directory = Directorio
# The names of the floors.
library3d-floor = { $floor ->
    [0] Planta baja
    [1] Primera planta
    [2] Segunda planta
    [3] Tercera planta
    [4] Cuarta planta
    [5] Quinta planta
    [6] Sexta planta
    [7] Séptima planta
    [8] Octava planta
    [9] Novena planta
    [10] Décima planta
   *[other] Planta { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] dos plantas
    [3] tres plantas
    [4] cuatro plantas
    [5] cinco plantas
    [6] seis plantas
    [7] siete plantas
    [8] ocho plantas
    [9] nueve plantas
    [10] diez plantas
   *[other] { $floors } plantas
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = Sala { $number }
library3d-rooms = Salas { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = Sala de lectura { $span }
library3d-floor-reading-rooms = Salas de lectura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala de lectura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · salas de lectura { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = Sala de lectura
library3d-directory-reading-rooms = Salas de lectura

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = Rincón de lectura
library3d-tier-home = Biblioteca de casa
library3d-tier-gallery = Biblioteca con galería
library3d-tier-hall = Gran salón
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = Tu biblioteca ya no cabe en { $from ->
    [nook] el rincón de lectura
    [home] la biblioteca de casa
    [gallery] la biblioteca con galería
   *[hall] el gran salón
}. Te damos la bienvenida { $to ->
    [nook] a tu rincón de lectura
    [home] a tu biblioteca de casa
    [gallery] a la biblioteca con galería
   *[hall] al gran salón
}.
library3d-tier-shrank = Tu biblioteca ahora cabe en un espacio más pequeño. Te damos la bienvenida { $to ->
    [nook] a tu rincón de lectura
    [home] a tu biblioteca de casa
    [gallery] a la biblioteca con galería
   *[hall] al gran salón
}.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = Entrar en la biblioteca 3D
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = Entrar en la biblioteca 3D: pasea entre tus estantes · { $shortcut }
library3d-empty-tip = Agrega libros para llenar tu biblioteca
# The description of the entry button for a screen reader.
library3d-enter-description = Abre la biblioteca 3D: pasea entre tus libros en sus anaqueles.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
# The text over the first frame.
library3d-opening = Abriendo tu biblioteca…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = No se pudo abrir la biblioteca 3D
# The renderer could not draw the scene.
library3d-failed-renderer = La tarjeta gráfica de este equipo no pudo dibujarla. Todos tus libros están en la biblioteca.
# The books of the visit did not load.
library3d-failed-load = No se pudieron cargar los libros de esta biblioteca. Todos tus libros están en la biblioteca.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = Biblioteca 3D
library3d-back = Volver a la biblioteca
# The label of "‹ Library".
library3d-back-label = Biblioteca
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = Biblioteca 3D, { $tier }, { $books }. Las teclas de flecha van de libro en libro y de anaquel en anaquel. L dice dónde estás. Escape vuelve a la biblioteca.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Sobre la biblioteca se muestra una tarjeta: Retorno o Escape la cierra. Después, las teclas de flecha van de libro en libro y de anaquel en anaquel, y Escape vuelve a la biblioteca.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = La tarjeta está cerrada. Escape vuelve a la biblioteca.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Retorno
   *[other] Intro
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = Buscar
library3d-show-controls = Mostrar los controles
library3d-got-it = Entendido
library3d-controls-title = Recorre tu biblioteca
# After the keys W A S D.
library3d-controls-walk = para caminar
library3d-controls-look = Mueve el mouse para mirar
library3d-controls-take = Haz clic en un libro para sacarlo
# After the key of the search.
library3d-controls-search = para buscar
library3d-controls-note = Las teclas de flecha van de libro en libro y de anaquel en anaquel, Re Pág y Av Pág de sala en sala, y L dice dónde estás. Con Mayúsculas caminas más rápido, con Espacio saltas, con C te agachas, con V te pones de puntillas y con Esc liberas el puntero.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = Presiona
library3d-controls-again-after = para volver a ver esto
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = Con W A S D caminas, con Mayúsculas caminas más rápido y con Espacio saltas. Las teclas de flecha van de libro en libro y de anaquel en anaquel, y Re Pág y Av Pág, de sala en sala. Con C te agachas hacia los anaqueles bajos y con V te pones de puntillas hacia los altos, hasta que vuelvas a caminar.

### The search and the panel of a book.

library3d-search-placeholder = Buscar un título, un autor o una serie
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] Títulos, autores y series · ↑ ↓ para moverte · Retorno para ir al libro · Esc para cerrar
   *[other] Títulos, autores y series · ↑ ↓ para moverte · Intro para ir al libro · Esc para cerrar
}
library3d-put-back-hint = Esc o una tecla de movimiento
library3d-details = Detalles
library3d-put-back = Devolver
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, de { $authors }
# The rows of the panel.
library3d-row-series = Serie
library3d-row-year = Año
library3d-row-pages = Páginas
library3d-row-status = Estado

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = libro
library3d-walk-shelf = anaquel
library3d-walk-take-out = sacar
library3d-walk-where = dónde estoy
library3d-walk-library = biblioteca
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = Hilera { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = módulo superior { $letter }
library3d-place-bay = módulo { $letter }
library3d-place-shelf = anaquel { $number }
library3d-place-book = libro { $number } de { $of }
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , de { $authors }
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, de { $authors }
# The note of an edge that a move met.
library3d-edge-top = Anaquel superior.
library3d-edge-bottom = Anaquel inferior.
library3d-edge-shelf-end = Fin del anaquel.
library3d-edge-run-end = Fin de la hilera.
library3d-edge-room-end = Fin de la sala.
library3d-edge-first-run = Primera hilera.
library3d-edge-first-room = Primera sala.
library3d-edge-last-run = Última hilera.
library3d-edge-last-room = Última sala.
library3d-edge-one-room = Esta biblioteca tiene una sola sala.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala de lectura

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = Automático · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · Automático elige { $tier ->
    [nook] el rincón de lectura
    [home] la biblioteca de casa
    [gallery] la biblioteca con galería
   *[hall] el gran salón
}
library3d-materials-ask = ¿Descargar la madera, el yeso y los muebles de tu biblioteca? Hasta entonces, muestra superficies lisas.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = Descargando los materiales · { $bytes }
library3d-materials-downloading-left = Descargando los materiales · { $bytes } · { $left }
library3d-materials-not-now = Ahora no
library3d-materials-download = Descargar
library3d-materials-retry = Reintentar
library3d-materials-stop = Detener
