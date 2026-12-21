## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Make { -brand-name } easy for you
intro-choices-lead = Turn on what helps you. Each change shows at once.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Bigger text in the app and in books.
intro-easy-books = Books open in a clear font with more space.
intro-stronger-contrast = Stronger edges and lines, and a high-contrast page.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Bolder edges and lines, and a high-contrast page.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = No page curl, no slides, and fades in the 3D library.
intro-shapes = The reading status and errors show a shape or a word.
intro-same-choices = Settings › Accessibility has the same choices.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Skip introduction
intro-next = Next
intro-back = Back
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Back · ←
intro-next-tip = Next · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Start reading · →
intro-go-to-library-tip = Go to my library · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name } introduction, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } of { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Start reading
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Go to my library
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Skip
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Skip the introduction

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Find a book
intro-slide-search-sentence = Type in “Search” to find a book, or move through your books with the arrow keys.
intro-slide-book-menu = A book’s page
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = On a book’s page, “Read” opens it, and the “…” button sends it to your e-reader.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Read
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = The arrow keys turn the pages, and “Aa” makes the words bigger.
intro-slide-go-back = Go back
intro-slide-go-back-sentence = The back button with the book’s title leaves the book, and “Library” shows all your books.
intro-slide-sync-review = Your e-reader
intro-slide-sync-review-sentence = Plug in your e-reader, then check each change before { -brand-name } syncs it.
intro-slide-start = Start
intro-slide-start-sentence = Start with “Add books”, or “Import from calibre” to copy your calibre library.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Read
intro-picture-send = Send to device
intro-picture-private = Read privately
intro-picture-edit = Edit details…
intro-picture-size = Size
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Library
intro-picture-notebook = Notebook
intro-picture-review = Review changes
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Add · Highlight
intro-picture-reading-place = Reading place: 34 %
intro-picture-update-progress = Update · Progress 18% → 22%
intro-picture-welcome = Welcome to { -brand-name }
intro-picture-add-books = Add books
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB, MOBI, AZW3, PDF and OEB files, and CBZ, CB7 and CBT comics.
intro-picture-import = Import from calibre
intro-picture-import-line = Copy your calibre library once.
