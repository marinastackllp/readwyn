## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = எளிய உரை
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - ஹைலைட்டுகள்.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = தலைப்பில்லாதது
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , { $title }-இல்

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = குறிப்பேடு
# The tabs of the head.
notebook-tab-highlights = ஹைலைட்டுகள்
notebook-tab-words = என் சொற்கள்
# The placeholders of the search fields.
notebook-search-highlights = தேடல்: ஹைலைட்டுகள், குறிப்புகள்
notebook-search-words = தேடல்: என் சொற்கள்
notebook-export = ஏற்றுமதிசெய்
notebook-exported = ஏற்றுமதிசெய்யப்பட்டது.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = “{ $file }” ஏற்றுமதிசெய்யப்பட்டது.
notebook-show-in-folder = { $system ->
    [mac] Finder-இல் காட்டு
    [windows] கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] கோப்புறையில் காட்டு
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = “{ $file }” { $folder }-இல் சேமிக்கப்பட்டது.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = { $folder }-இல் கோப்புத் தேர்வியைத் திறக்கிறது…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = கோப்பு சேமிக்கப்படவில்லை. வேறொரு கோப்புறையைத் தேர்வுசெய்துவிட்டு, மீண்டும் முயலவும்.
notebook-copy-all-highlights = அனைத்தையும் நகலெடு
notebook-open-book = புத்தகத்தைத் திற
# The status while the app opens the book.
notebook-opening-book = புத்தகத்தைத் திறக்கிறது
notebook-not-offline = இந்தப் புத்தகம் ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 ஹைலைட்
   *[other] { $highlights } ஹைலைட்டுகள்
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 ஹைலைட்
   *[other] { $highlights } ஹைலைட்டுகள்
} · { $notes ->
    [one] 1 குறிப்பு
   *[other] { $notes } குறிப்புகள்
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = அனைத்தும் { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
notebook-from-a-kobo = ஒரு Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] இந்த ஹைலைட்டுகள் { $from }-இலிருந்து வந்தன. இந்த Mac-இல் உள்ள நகல் வேறொரு பதிப்பு, அதில் இவற்றின் உரை இல்லை, எனவே இவற்றுக்குப் பக்கமோ சூழலோ இல்லை. இவை குறிப்பேட்டிலும் சாதனத்திலும் இருக்கும்.
   *[other] இந்த ஹைலைட்டுகள் { $from }-இலிருந்து வந்தன. இந்தக் கணினியில் உள்ள நகல் வேறொரு பதிப்பு, அதில் இவற்றின் உரை இல்லை, எனவே இவற்றுக்குப் பக்கமோ சூழலோ இல்லை. இவை குறிப்பேட்டிலும் சாதனத்திலும் இருக்கும்.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = இந்த ஹைலைட்டுகள் ஒரு Tolino-இலிருந்து வந்தவை. notes.txt கோப்பு புத்தகத்தில் இருப்பிடம் எதையும் தருவதில்லை, அவற்றின் குறிக்கப்பட்ட உரை புத்தகத்தில் சரியாக ஒருமுறை இல்லை, எனவே அவற்றுக்குப் பக்கமும் சூழலும் இல்லை. அவை குறிப்பேட்டில் அப்படியே இருக்கும்.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 பொருத்தம்
   *[other] { $count } பொருத்தங்கள்
}
notebook-no-hits = “{ $query }”-ஐக் கொண்ட ஹைலைட்டுகளோ குறிப்புகளோ இல்லை.
notebook-no-highlights-yet = இன்னும் ஹைலைட்டுகள் இல்லை. ரீடரில் ஹைலைட் செய்யவும், அல்லது ஒரு சாதனத்தை ஒத்திசைக்கவும்.
notebook-loading = ஏற்றுகிறது…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour } ஹைலைட்
notebook-highlight-spoken-page = { $colour } ஹைலைட், { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. குறிப்பு: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = பக்கம் { $page }
notebook-page-estimated-spoken = சுமார் பக்கம் { $page }
notebook-percent-spoken = சுமார் { $percent }%-இல்
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = மேல், கீழ் அம்புக்குறி விசைகள் ஹைலைட்டிலிருந்து ஹைலைட்டுக்குச் செல்லும், Return அதன் செயல்களுக்குச் செல்லும்.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: “{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] 1 ஹைலைட்டை ஏற்றுமதிசெய்
   *[other] { $count } ஹைலைட்டுகளை ஏற்றுமதிசெய்
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = நிறம்: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = நிறம்
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tab குறிப்பேட்டில் திற, ஏற்றுமதிசெய், அனைத்தையும் நகலெடு ஆகியவற்றுக்குச் செல்லும்.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 சொல்
   *[other] { $count } சொற்கள்
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 சொல்
   *[other] { $count } சொற்கள்
} · அனைத்து நூலகங்களும்
notebook-all-books = அனைத்துப் புத்தகங்கள்
notebook-words-loading = ஏற்றுகிறது…
notebook-no-words-yet = இன்னும் சொற்கள் இல்லை
notebook-no-words-help = பொருள் பார்க்க, ரீடரில் ஒரு சொல்லை அழுத்திப் பிடிக்கவும், பின்னர் அதை என் சொற்களில் சேமிக்கவும்.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = பொருள் பார்க்க, ரீடரில் ஒரு சொல்லை அழுத்திப் பிடிக்கவும், பின்னர் அதை என் சொற்களில் சேமிக்கவும். Kobo அல்லது Kindle-இல் சேமித்த சொற்கள் ஒத்திசைவின் மூலம் வரும்: ஒத்திசைவுப் பக்கத்தில் சாதனம் → { -brand-name }-ஐ மதிப்பாய்வுசெய்யவும்.
notebook-go-to-sync = ஒத்திசைவுக்குச் செல்
notebook-no-words-hold = “{ $query }”-ஐக் கொண்ட சொற்கள் இல்லை.
notebook-words-order = புதியவை முதலில் · ஒரு சொல்லின் முழுப் பதிவைப் பார்க்க அதைக் கிளிக் செய்யவும்
notebook-copy-all-words = அனைத்தையும் நகலெடு
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = புத்தகம்: { $title }
notebook-no-entry = { $system ->
    [mac] இந்த Mac-இல் உள்ள அகராதிகளில் பதிவு இல்லை.
   *[other] இந்தக் கணினியில் உள்ள அகராதிகளில் பதிவு இல்லை.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = எந்த அகராதியும் தயாராக இல்லை. அமைப்புகள் › வாசிப்பு › பொருள் பார் என்பதில் ஒன்றைப் பதிவிறக்கவும்.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] அகற்று
    [one] அகற்று
   *[other] { $count } சொற்களை அகற்று
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] { $word }-ஐ அகற்று
    [one] { $word }-ஐ அகற்று
   *[other] { $word }-இன் { $count } சொற்களை அகற்று
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab { $remove } பொத்தானுக்குச் செல்லும்.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] { $word } என் சொற்களிலிருந்து அகற்றப்பட்டது.
   *[other] { $word }-இன் { $count } சொற்கள் என் சொற்களிலிருந்து அகற்றப்பட்டன.
}
