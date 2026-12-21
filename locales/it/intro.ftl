## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Rendi { -brand-name } facile per te
intro-choices-lead = Attiva ciò che ti aiuta. Ogni modifica si vede subito.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Testo più grande nell’app e nei libri.
intro-easy-books = I libri si aprono con un font nitido e più spazio.
intro-stronger-contrast = Bordi e linee più marcati e una pagina a contrasto elevato.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Bordi e linee più marcati e una pagina a contrasto elevato.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Nessuna piega o scivolamento delle pagine; dissolvenze nella biblioteca 3D.
intro-shapes = Lo stato di lettura e gli errori mostrano una forma o una parola.
intro-same-choices = Trovi le stesse scelte in Impostazioni › Accessibilità.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Salta l’introduzione
intro-next = Avanti
intro-back = Indietro
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Indietro · ←
intro-next-tip = Avanti · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Inizia a leggere · →
intro-go-to-library-tip = Vai alla mia biblioteca · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Introduzione a { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } di { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Inizia a leggere
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Vai alla mia biblioteca
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Salta
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Salta l’introduzione

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Trova un libro
intro-slide-search-sentence = Digita nel campo “Cerca” per trovare un libro, o spostati tra i libri con i tasti freccia.
intro-slide-book-menu = La pagina di un libro
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = Nella pagina di un libro, “Leggi” lo apre e il pulsante “…” lo invia all’e-⁠reader.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Leggi
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = I tasti freccia girano le pagine e “Aa” ingrandisce le parole.
intro-slide-go-back = Torna indietro
intro-slide-go-back-sentence = Il pulsante Indietro con il titolo del libro esce dal libro e “Biblioteca” mostra tutti i libri.
intro-slide-sync-review = Il tuo e-⁠reader
intro-slide-sync-review-sentence = Collega l’e-⁠reader, poi controlla ogni modifica prima che { -brand-name } la sincronizzi.
intro-slide-start = Inizia
intro-slide-start-sentence = Inizia con “Aggiungi libri” o con “Importa da calibre” per copiare la tua biblioteca di calibre.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Leggi
intro-picture-send = Invia al dispositivo
intro-picture-private = Leggi in privato
intro-picture-edit = Modifica dettagli…
intro-picture-size = Dimensione
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Biblioteca
intro-picture-notebook = Quaderno
intro-picture-review = Rivedi le modifiche
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Aggiungi · Evidenziazione
intro-picture-reading-place = Punto di lettura: 34%
intro-picture-update-progress = Aggiorna · Avanzamento 18% → 22%
intro-picture-welcome = Ti diamo il benvenuto in { -brand-name }
intro-picture-add-books = Aggiungi libri
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = File EPUB, MOBI, AZW3, PDF e OEB, e fumetti CBZ, CB7 e CBT.
intro-picture-import = Importa da calibre
intro-picture-import-line = Copia una volta la tua biblioteca di calibre.
