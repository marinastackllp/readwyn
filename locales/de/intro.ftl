## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Mach es dir mit { -brand-name } leicht
intro-choices-lead = Aktiviere, was dir hilft. Jede Änderung ist sofort sichtbar.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Größerer Text in der App und in Büchern.
intro-easy-books = Bücher öffnen sich in einer klaren Schrift mit mehr Abstand.
intro-stronger-contrast = Stärkere Kanten und Linien und eine Seite mit hohem Kontrast.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Kräftigere Kanten und Linien und eine Seite mit hohem Kontrast.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Kein Einrollen der Seiten und kein Schieben, dafür Überblenden in der 3D-Bibliothek.
intro-shapes = Der Lesestatus und Fehler zeigen eine Form oder ein Wort.
intro-same-choices = „Einstellungen › Bedienungshilfen“ bietet dieselben Optionen.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Einführung überspringen
intro-next = Weiter
intro-back = Zurück
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Zurück · ←
intro-next-tip = Weiter · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Lesen starten · →
intro-go-to-library-tip = Zu meiner Bibliothek springen · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Einführung in { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } von { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Lesen starten
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Zu meiner Bibliothek springen
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Überspringen
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Einführung überspringen

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Buch suchen
intro-slide-search-sentence = Gib etwas in „Suchen“ ein, um ein Buch zu finden, oder bewege dich mit den Pfeiltasten durch deine Bücher.
intro-slide-book-menu = Die Buchansicht
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = In der Buchansicht öffnet „Lesen“ das Buch, und die Schaltfläche „…“ sendet es an deinen E-⁠Reader.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Lesen
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = Die Pfeiltasten blättern die Seiten um, und „Aa“ macht die Wörter größer.
intro-slide-go-back = Zurückgehen
intro-slide-go-back-sentence = Die Zurück-Schaltfläche mit dem Titel des Buchs verlässt das Buch, und „Bibliothek“ zeigt alle deine Bücher.
intro-slide-sync-review = Dein E-⁠Reader
intro-slide-sync-review-sentence = Schließe deinen E-⁠Reader an und prüfe dann jede Änderung, bevor { -brand-name } sie synchronisiert.
intro-slide-start = Start
intro-slide-start-sentence = Beginne mit „Bücher hinzufügen“ oder mit „Aus calibre importieren“, um deine calibre-Bibliothek zu kopieren.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Lesen
intro-picture-send = An Gerät senden
intro-picture-private = Privat lesen
intro-picture-edit = Details bearbeiten …
intro-picture-size = Größe
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Bibliothek
intro-picture-notebook = Notizbuch
intro-picture-review = Änderungen prüfen
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Hinzufügen · Markierung
intro-picture-reading-place = Lesestelle: 34 %
intro-picture-update-progress = Aktualisieren · Fortschritt 18 % → 22 %
intro-picture-welcome = Willkommen bei { -brand-name }
intro-picture-add-books = Bücher hinzufügen
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB-, MOBI-, AZW3-, PDF- und OEB-Dateien sowie CBZ-, CB7- und CBT-Comics.
intro-picture-import = Aus calibre importieren
intro-picture-import-line = Kopiere deine calibre-Bibliothek einmalig.
