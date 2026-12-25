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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = Sala de lectura
library3d-directory = Directorio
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
library3d-room = Sala { $number }
library3d-rooms = Salas { $span }
library3d-floor-reading-room = Sala de lectura { $span }
library3d-floor-reading-rooms = Salas de lectura { $span }
library3d-floor-rooms-reading-room = { $rooms } · sala de lectura { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · salas de lectura { $span }
library3d-directory-reading-room = Sala de lectura
library3d-directory-reading-rooms = Salas de lectura

library3d-tier-nook = Rincón de lectura
library3d-tier-home = Biblioteca de casa
library3d-tier-gallery = Biblioteca con galería
library3d-tier-hall = Gran salón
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

library3d-enter = Entrar en la biblioteca 3D
library3d-enter-tip = Entrar en la biblioteca 3D: pasea entre tus estantes · { $shortcut }
library3d-empty-tip = Agrega libros para llenar tu biblioteca
library3d-enter-description = Abre la biblioteca 3D: pasea entre tus libros en sus anaqueles.
library3d-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
library3d-opening = Abriendo tu biblioteca…
library3d-failed-title = No se pudo abrir la biblioteca 3D
library3d-failed-renderer = La tarjeta gráfica de este equipo no pudo dibujarla. Todos tus libros están en la biblioteca.
library3d-failed-load = No se pudieron cargar los libros de esta biblioteca. Todos tus libros están en la biblioteca.
library3d-screen = Biblioteca 3D
library3d-back = Volver a la biblioteca
library3d-back-label = Biblioteca
library3d-entered = Biblioteca 3D, { $tier }, { $books }. Las teclas de flecha van de libro en libro y de anaquel en anaquel. L dice dónde estás. Escape vuelve a la biblioteca.
library3d-entered-card = Biblioteca 3D, { $tier }, { $books }. Sobre la biblioteca se muestra una tarjeta: Retorno o Escape la cierra. Después, las teclas de flecha van de libro en libro y de anaquel en anaquel, y Escape vuelve a la biblioteca.
library3d-entered-question = Biblioteca 3D, { $tier }, { $books }. Sobre la biblioteca se muestra una pregunta. { $question } Tab va a las respuestas. Escape significa { $answer }.
library3d-card-closed = La tarjeta está cerrada. Escape vuelve a la biblioteca.
library3d-card-closed-next = La tarjeta está cerrada. Se muestra otra tarjeta: Escape la cierra.
library3d-card-closed-book = La tarjeta está cerrada. Escape devuelve el libro a su sitio.
library3d-key-return = { $system ->
    [mac] Retorno
   *[other] Intro
}
library3d-key-esc = Esc

library3d-search = Buscar
library3d-show-controls = Mostrar los controles
library3d-got-it = Entendido
library3d-controls-title = Recorre tu biblioteca
library3d-controls-walk = para caminar
library3d-controls-look = Mueve el mouse para mirar
library3d-controls-take = Haz clic en un libro para sacarlo
library3d-controls-search = para buscar
library3d-controls-note = Las teclas de flecha van de libro en libro y de anaquel en anaquel, Re Pág y Av Pág de sala en sala, y L dice dónde estás. Con Mayúsculas caminas más rápido, con Espacio saltas, con C te agachas, con V te pones de puntillas y con Esc liberas el puntero.
library3d-controls-again-before = Presiona
library3d-controls-again-after = para volver a ver esto
library3d-settings-moving = Con W A S D caminas, con Mayúsculas caminas más rápido y con Espacio saltas. Las teclas de flecha van de libro en libro y de anaquel en anaquel, y Re Pág y Av Pág, de sala en sala. Con C te agachas hacia los anaqueles bajos y con V te pones de puntillas hacia los altos, hasta que vuelvas a caminar.

library3d-search-placeholder = Buscar un título, un autor o una serie
library3d-search-hint = { $system ->
    [mac] Títulos, autores y series · ↑ ↓ para moverte · Retorno para ir al libro · Esc para cerrar
   *[other] Títulos, autores y series · ↑ ↓ para moverte · Intro para ir al libro · Esc para cerrar
}
library3d-put-back-hint = Esc o una tecla de movimiento
library3d-details = Detalles
library3d-put-back = Devolver
library3d-panel-name = { $title }, de { $authors }
library3d-row-series = Serie
library3d-row-year = Año
library3d-row-pages = Páginas
library3d-row-status = Estado

library3d-walk-book = libro
library3d-walk-shelf = anaquel
library3d-walk-take-out = sacar
library3d-walk-where = dónde estoy
library3d-walk-library = biblioteca
library3d-place-run = Hilera { $number }
library3d-place-room = Sala { $number }
library3d-place-upper-bay = módulo superior { $letter }
library3d-place-bay = módulo { $letter }
library3d-place-shelf = anaquel { $number }
library3d-place-book = libro { $number } de { $of }
library3d-by = , de { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, de { $authors }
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Sala de lectura

library3d-tier-automatic = Automático · { $tier }
library3d-tier-line = { $books } · Automático elige { $tier ->
    [nook] el rincón de lectura
    [home] la biblioteca de casa
    [gallery] la biblioteca con galería
   *[hall] el gran salón
}
library3d-materials-ask = ¿Descargar la madera, el yeso y los muebles de tu biblioteca? Hasta entonces, muestra superficies lisas.
library3d-materials-downloading = Descargando los materiales · { $bytes }
library3d-materials-downloading-left = Descargando los materiales · { $bytes } · { $left }
library3d-materials-not-now = Ahora no
library3d-materials-download = Descargar
library3d-materials-retry = Reintentar
library3d-materials-stop = Detener
