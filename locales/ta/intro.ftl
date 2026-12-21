## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = { -brand-name }-ஐ உங்களுக்கு எளிதாக்கவும்
intro-choices-lead = உங்களுக்கு உதவுவதை இயக்கவும். ஒவ்வொரு மாற்றமும் உடனே தெரியும்.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = ஆப்பிலும் புத்தகங்களிலும் பெரிய உரை.
intro-easy-books = புத்தகங்கள் தெளிவான எழுத்துருவில், அதிக இடைவெளியுடன் திறக்கும்.
intro-stronger-contrast = வலுவான விளிம்புகளும் கோடுகளும், உயர் மாறுபாட்டுப் பக்கமும்.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = தடித்த விளிம்புகளும் கோடுகளும், உயர் மாறுபாட்டுப் பக்கமும்.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = பக்கச் சுருட்டல் இல்லை, நழுவல் இல்லை, 3D நூலகத்தில் மங்கல்கள்.
intro-shapes = வாசிப்பு நிலையும் பிழைகளும் ஒரு வடிவத்தையோ சொல்லையோ காட்டும்.
intro-same-choices = அமைப்புகள் › அணுகல்தன்மை என்பதில் இதே தேர்வுகள் உள்ளன.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = அறிமுகத்தைத் தவிர்
intro-next = அடுத்து
intro-back = பின்செல்
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = பின்செல் · ←
intro-next-tip = அடுத்து · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = படிக்கத் தொடங்கு · →
intro-go-to-library-tip = என் நூலகத்துக்குச் செல் · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name } அறிமுகம், { $place }
# The place of a slide: "3 of 6".
intro-place = { $total }-இல் { $place }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = படிக்கத் தொடங்கு
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = என் நூலகத்துக்குச் செல்
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = தவிர்
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = அறிமுகத்தைத் தவிர்

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = புத்தகத்தைக் கண்டுபிடி
intro-slide-search-sentence = புத்தகத்தைக் கண்டுபிடிக்க “தேடல்” என்பதில் தட்டச்சு செய்யவும், அல்லது அம்புக்குறி விசைகளால் உங்கள் புத்தகங்களுக்கு இடையே நகரவும்.
intro-slide-book-menu = புத்தகப் பக்கம்
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = புத்தகப் பக்கத்தில், “படி” அதைத் திறக்கும், “…” பொத்தான் அதை உங்கள் இ-ரீடருக்கு அனுப்பும்.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = படி
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = அம்புக்குறி விசைகள் பக்கங்களைப் புரட்டும், “Aa” சொற்களைப் பெரிதாக்கும்.
intro-slide-go-back = திரும்பிச் செல்
intro-slide-go-back-sentence = புத்தகத்தின் தலைப்புடன் உள்ள பின்செல் பொத்தான் புத்தகத்திலிருந்து வெளியேறும், “நூலகம்” உங்கள் எல்லாப் புத்தகங்களையும் காட்டும்.
intro-slide-sync-review = உங்கள் இ-ரீடர்
intro-slide-sync-review-sentence = உங்கள் இ-ரீடரை இணைக்கவும், பின்னர் { -brand-name } ஒவ்வொரு மாற்றத்தையும் ஒத்திசைக்கும் முன் அதைச் சரிபார்க்கவும்.
intro-slide-start = தொடங்கு
intro-slide-start-sentence = “புத்தகங்களைச் சேர்” மூலம் தொடங்கவும், அல்லது உங்கள் calibre நூலகத்தை நகலெடுக்க “calibre-இலிருந்து இறக்குமதிசெய்” மூலம் தொடங்கவும்.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = படி
intro-picture-send = சாதனத்துக்கு அனுப்பு
intro-picture-private = தனிப்பட்ட முறையில் படி
intro-picture-edit = விவரங்களைத் திருத்து…
intro-picture-size = அளவு
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = நூலகம்
intro-picture-notebook = குறிப்பேடு
intro-picture-review = மதிப்பாய்வுசெய்
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = சேர் · ஹைலைட்
intro-picture-reading-place = படித்த இடம்: 34%
intro-picture-update-progress = புதுப்பி · முன்னேற்றம் 18% → 22%
intro-picture-welcome = { -brand-name }-க்கு வரவேற்கிறோம்
intro-picture-add-books = புத்தகங்களைச் சேர்
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB, MOBI, AZW3, PDF, OEB கோப்புகள், CBZ, CB7, CBT காமிக்ஸ்.
intro-picture-import = calibre-இலிருந்து இறக்குமதிசெய்
intro-picture-import-line = உங்கள் calibre நூலகத்தை ஒருமுறை நகலெடுக்கவும்.
