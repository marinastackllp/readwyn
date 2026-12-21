## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Haz que { -brand-name } sea fácil para ti
intro-choices-lead = Activa lo que te ayude. Cada cambio se ve al instante.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Texto más grande en la app y en los libros.
intro-easy-books = Los libros se abren con un tipo de letra claro y más espacio.
intro-stronger-contrast = Bordes y líneas más marcados y una página de alto contraste.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Bordes y líneas más marcados y una página de alto contraste.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Sin doblez de página ni deslizamientos, y con fundidos en la biblioteca 3D.
intro-shapes = El estado de lectura y los errores muestran una forma o una palabra.
intro-same-choices = Ajustes › Accesibilidad tiene las mismas opciones.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Omitir la introducción
intro-next = Siguiente
intro-back = Atrás
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Atrás · ←
intro-next-tip = Siguiente · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Empezar a leer · →
intro-go-to-library-tip = Ir a mi biblioteca · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Introducción a { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } de { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books.
intro-start-reading = Empezar a leer
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Ir a mi biblioteca
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Omitir
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Omitir la introducción

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Buscar un libro
intro-slide-search-sentence = Escribe en “Buscar” para encontrar un libro o recorre tus libros con las teclas de flecha.
intro-slide-book-menu = La ficha de un libro
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = En la ficha de un libro, “Leer” lo abre y el botón “…” lo envía a tu lector electrónico.
intro-slide-reader-text = Leer
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = Las teclas de flecha pasan las páginas y “Aa” agranda las palabras.
intro-slide-go-back = Volver
intro-slide-go-back-sentence = El botón de volver con el título del libro te saca del libro y “Biblioteca” muestra todos tus libros.
intro-slide-sync-review = Tu lector electrónico
intro-slide-sync-review-sentence = Conecta tu lector electrónico y revisa cada cambio antes de que { -brand-name } lo sincronice.
intro-slide-start = Empezar
intro-slide-start-sentence = Empieza con “Agregar libros” o con “Importar de calibre” para copiar tu biblioteca de calibre.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Leer
intro-picture-send = Enviar al dispositivo
intro-picture-private = Leer en privado
intro-picture-edit = Editar detalles…
intro-picture-size = Tamaño
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Biblioteca
intro-picture-notebook = Cuaderno
intro-picture-review = Revisar cambios
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Agregar · Resaltado
intro-picture-reading-place = Punto de lectura: 34 %
intro-picture-update-progress = Actualizar · Progreso 18 % → 22 %
intro-picture-welcome = Te damos la bienvenida a { -brand-name }
intro-picture-add-books = Agregar libros
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = Archivos EPUB, MOBI, AZW3, PDF y OEB, y cómics CBZ, CB7 y CBT.
intro-picture-import = Importar de calibre
intro-picture-import-line = Copia tu biblioteca de calibre una sola vez.
