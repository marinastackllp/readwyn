## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Maak { -brand-name } makkelijk voor jou
intro-choices-lead = Schakel in wat je helpt. Elke wijziging is meteen zichtbaar.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Grotere tekst in de app en in boeken.
intro-easy-books = Boeken openen in een duidelijk lettertype met meer ruimte.
intro-stronger-contrast = Sterkere randen en lijnen, en een pagina met hoog contrast.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Dikkere randen en lijnen, en een pagina met hoog contrast.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Pagina’s krullen niet om en schuiven niet, en de 3D-bibliotheek vervaagt in plaats van te glijden.
intro-shapes = De leesstatus en fouten tonen een vorm of een woord.
intro-same-choices = In Instellingen › Toegankelijkheid vind je dezelfde keuzes.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Sla de introductie over
intro-next = Volgende
intro-back = Terug
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Terug · ←
intro-next-tip = Volgende · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Begin met lezen · →
intro-go-to-library-tip = Ga naar mijn bibliotheek · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Introductie van { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } van { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Begin met lezen
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Ga naar mijn bibliotheek
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Sla over
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Sla de introductie over

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Zoek een boek
intro-slide-search-sentence = Typ in ‘Zoek’ om een boek te vinden, of ga met de pijltoetsen door je boeken.
intro-slide-book-menu = Het boekoverzicht
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = In het boekoverzicht opent ‘Lees’ het boek, en de knop ‘…’ stuurt het naar je e-⁠reader.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Lees
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = De pijltoetsen slaan de pagina’s om, en ‘Aa’ maakt de woorden groter.
intro-slide-go-back = Ga terug
intro-slide-go-back-sentence = De terugknop met de titel van het boek verlaat het boek, en ‘Bibliotheek’ toont al je boeken.
intro-slide-sync-review = Je e-⁠reader
intro-slide-sync-review-sentence = Sluit je e-⁠reader aan en controleer elke wijziging voordat { -brand-name } die synchroniseert.
intro-slide-start = Start
intro-slide-start-sentence = Begin met ‘Voeg boeken toe’, of met ‘Importeer uit calibre’ om je calibre-bibliotheek te kopiëren.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Lees
intro-picture-send = Stuur naar apparaat
intro-picture-private = Lees privé
intro-picture-edit = Wijzig gegevens…
intro-picture-size = Grootte
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Bibliotheek
intro-picture-notebook = Notitieboek
intro-picture-review = Controleer wijzigingen
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Toevoegen · Markering
intro-picture-reading-place = Leespositie: 34%
intro-picture-update-progress = Bijwerken · Voortgang 18% → 22%
intro-picture-welcome = Welkom bij { -brand-name }
intro-picture-add-books = Voeg boeken toe
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB-, MOBI-, AZW3-, PDF- en OEB-bestanden en CBZ-, CB7- en CBT-strips.
intro-picture-import = Importeer uit calibre
intro-picture-import-line = Kopieer je calibre-bibliotheek eenmalig.
