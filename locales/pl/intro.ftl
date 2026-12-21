## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Ułatw sobie korzystanie z aplikacji { -brand-name }
intro-choices-lead = Włącz to, co Ci pomaga. Każdą zmianę widać od razu.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Większy tekst w aplikacji i w książkach.
intro-easy-books = Książki otwierają się z czytelną czcionką i większymi odstępami.
intro-stronger-contrast = Wyraźniejsze krawędzie i linie oraz strona o wysokim kontraście.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Grubsze krawędzie i linie oraz strona o wysokim kontraście.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Bez zawijania stron i bez przesunięć, a w bibliotece 3D – przenikanie.
intro-shapes = Status czytania i błędy są oznaczone kształtem lub słowem.
intro-same-choices = Te same opcje są w sekcji Ustawienia › Dostępność.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Pomiń wprowadzenie
intro-next = Dalej
intro-back = Wstecz
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Wstecz · ←
intro-next-tip = Dalej · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Rozpocznij czytanie · →
intro-go-to-library-tip = Przejdź do mojej biblioteki · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Wprowadzenie do aplikacji { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } z { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Rozpocznij czytanie
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Przejdź do mojej biblioteki
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Pomiń
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Pomiń wprowadzenie

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Znajdź książkę
intro-slide-search-sentence = Wpisz tekst w polu „Szukaj”, aby znaleźć książkę, lub poruszaj się po książkach klawiszami strzałek.
intro-slide-book-menu = Karta książki
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = Na karcie książki „Czytaj” otwiera książkę, a przycisk „…” wysyła ją na Twój czytnik.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Czytaj
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = Klawisze strzałek przewracają strony, a „Aa” powiększa słowa.
intro-slide-go-back = Wróć
intro-slide-go-back-sentence = Przycisk powrotu z tytułem książki zamyka książkę, a „Biblioteka” pokazuje wszystkie Twoje książki.
intro-slide-sync-review = Twój czytnik
intro-slide-sync-review-sentence = Podłącz czytnik, a potem przejrzyj każdą zmianę, zanim { -brand-name } ją zsynchronizuje.
intro-slide-start = Rozpocznij
intro-slide-start-sentence = Rozpocznij od „Dodaj książki” lub „Importuj z calibre”, aby skopiować swoją bibliotekę calibre.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Czytaj
intro-picture-send = Wyślij na urządzenie
intro-picture-private = Czytaj prywatnie
intro-picture-edit = Edytuj szczegóły…
intro-picture-size = Rozmiar
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Biblioteka
intro-picture-notebook = Notatnik
intro-picture-review = Przejrzyj zmiany
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Dodaj · Zakreślenie
intro-picture-reading-place = Miejsce w książce: 34%
intro-picture-update-progress = Zaktualizuj · Postęp 18% → 22%
intro-picture-welcome = Witaj w aplikacji { -brand-name }
intro-picture-add-books = Dodaj książki
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = Pliki EPUB, MOBI, AZW3, PDF i OEB oraz komiksy CBZ, CB7 i CBT.
intro-picture-import = Importuj z calibre
intro-picture-import-line = Skopiuj swoją bibliotekę calibre jeden raz.
