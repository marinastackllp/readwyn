## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = படிக்க வேண்டியது
book-status-next-up = அடுத்துப் படிப்பது
book-status-reading = தற்போது படிப்பது
book-status-read = படித்தது
book-status-did-not-finish = பாதியில் விட்டது
# The first button of the book page.
book-action-read = படி
book-action-continue = தொடர்ந்து படி
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = மீண்டும் படி
book-action-read-privately = தனிப்பட்ட முறையில் படி
book-action-open = திற
# The kinds of book in the filter of the library.
book-kind-ebooks = மின்னூல்கள்
book-kind-comics = காமிக்ஸ்

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = அணுகல்தன்மை
# The line at the top of the tab.
book-accessibility-lead = இந்தப் புத்தகக் கோப்பின் பதிப்பகம் அதன் அணுகல்தன்மை பற்றிக் கூறுவது.
# The tab while the metadata loads.
book-accessibility-loading = ஏற்றுகிறது…
# A group or a statement without metadata.
book-accessibility-no-information = தகவல் எதுவும் கிடைக்கவில்லை

## The titles of the groups.

book-accessibility-ways-of-reading = படிக்கும் வழிகள்
book-accessibility-conformance = இணக்கம்
book-accessibility-navigation = வழிசெலுத்தல்
book-accessibility-rich-content = செறிவான உள்ளடக்கம்
book-accessibility-hazards = அபாயங்கள்
book-accessibility-summary = அணுகல்தன்மைச் சுருக்கம்
book-accessibility-legal = சட்டக் கருத்துகள்
book-accessibility-additional = கூடுதல் அணுகல்தன்மைத் தகவல்
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = விரிவான இணக்கத் தகவல்

## Ways of reading.

book-accessibility-visual-modifiable = தோற்றத்தை மாற்றலாம்
book-accessibility-visual-unmodifiable = தோற்றத்தை மாற்ற முடியாது
book-accessibility-visual-unknown = தோற்றத்தை மாற்றும் வசதி பற்றிய தகவல் எதுவும் கிடைக்கவில்லை
book-accessibility-nonvisual-readable = உரக்கப் படித்தலில் அல்லது டைனமிக் பிரெய்லியில் படிக்கலாம்
book-accessibility-nonvisual-not-fully = உரக்கப் படித்தலில் அல்லது டைனமிக் பிரெய்லியில் முழுமையாகப் படிக்க முடியாது
book-accessibility-nonvisual-none = உரக்கப் படித்தலில் அல்லது டைனமிக் பிரெய்லியில் படிக்க முடியாது
book-accessibility-nonvisual-unknown = பார்வை சாராத வாசிப்பு பற்றிய தகவல் எதுவும் கிடைக்கவில்லை
book-accessibility-alt-text = மாற்று உரை உள்ளது
book-accessibility-audio-synchronized = உரையுடன் ஒத்திசைக்கப்பட்ட, முன்பே பதிவுசெய்த ஒலி
book-accessibility-audio-only = முன்பே பதிவுசெய்த ஒலி மட்டும்
book-accessibility-audio-clips = முன்பே பதிவுசெய்த ஒலித் துணுக்குகள்

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = இந்த வெளியீடு குறைந்தபட்ச அணுகல்தன்மைத் தரநிலைகளைப் பூர்த்திசெய்கிறது
book-accessibility-conformance-aa = இந்த வெளியீடு ஏற்கப்பட்ட அணுகல்தன்மைத் தரநிலைகளைப் பூர்த்திசெய்கிறது
book-accessibility-conformance-aaa = இந்த வெளியீடு ஏற்கப்பட்ட அணுகல்தன்மைத் தரநிலைகளை விஞ்சுகிறது
book-accessibility-conformance-unknown = இந்த வெளியீடு ஏற்கப்பட்ட அணுகல்தன்மைத் தரநிலைகளுக்கு இணங்குகிறதா என்பதைத் தீர்மானிக்க முடியாது
book-accessibility-certifier = இந்த வெளியீடு { $certifier }-ஆல் சான்றளிக்கப்பட்டது
book-accessibility-credential = சான்றளிப்பவரின் நற்சான்று: { $credential }
book-accessibility-claim = இந்த வெளியீடு EPUB Accessibility { $epub }, WCAG { $wcag }, நிலை { $level }-ஐப் பூர்த்திசெய்வதாகக் கூறுகிறது
book-accessibility-certified-on = இந்த வெளியீடு { $date } அன்று சான்றளிக்கப்பட்டது
# A link that opens the report of the certifier in the browser.
book-accessibility-report = மேலும் தகவலுக்குச் சான்றளிப்பவரின் அறிக்கையைப் பார்க்கவும்

## Navigation.

book-accessibility-toc = பொருளடக்கம்
book-accessibility-index = சொல்லடைவு
book-accessibility-headings = பகுதித் தலைப்புகள்
book-accessibility-page-navigation = பக்கத்துக்குச் செல்

## Rich content.

book-accessibility-math-mathml = கணிதம் MathML வடிவில்
book-accessibility-math-latex = கணிதம் LaTeX வடிவில்
book-accessibility-math-described = கணிதத்துக்கு உரை விளக்கங்கள் வழங்கப்பட்டுள்ளன
book-accessibility-chemistry-mathml = வேதியியல் சூத்திரங்கள் MathML வடிவில்
book-accessibility-chemistry-latex = வேதியியல் சூத்திரங்கள் LaTeX வடிவில்
book-accessibility-extended-descriptions = தகவல் நிறைந்த படங்களுக்கு விரிவான விளக்கங்கள் உள்ளன
book-accessibility-closed-captions = வீடியோக்களில் மறைக்கக்கூடிய வசனங்கள் உள்ளன
book-accessibility-open-captions = வீடியோக்களில் எப்போதும் தெரியும் வசனங்கள் உள்ளன
book-accessibility-transcript = எழுத்துப்படி(கள்) வழங்கப்பட்டுள்ளன

## Hazards.

book-accessibility-hazards-none = அபாயங்கள் இல்லை
book-accessibility-hazards-unknown = அபாயங்கள் உள்ளனவா என்பது தெரியவில்லை
book-accessibility-flashing = மின்னும் உள்ளடக்கம்
book-accessibility-motion = அசைவு உருவகப்படுத்தல்
book-accessibility-sound = ஒலிகள்
book-accessibility-flashing-unknown = மின்னுதல் அபாயங்கள் தெரியவில்லை
book-accessibility-motion-unknown = அசைவு உருவகப்படுத்தல் அபாயங்கள் தெரியவில்லை
book-accessibility-sound-unknown = ஒலி அபாயங்கள் தெரியவில்லை
book-accessibility-flashing-none = மின்னுதல் அபாயங்கள் இல்லை
book-accessibility-motion-none = அசைவு உருவகப்படுத்தல் அபாயங்கள் இல்லை
book-accessibility-sound-none = ஒலி அபாயங்கள் இல்லை

## Legal considerations.

book-accessibility-exemption = சில அதிகார வரம்புகளில் அணுகல்தன்மை விலக்கைக் கோருகிறது

## Additional accessibility information.

book-accessibility-page-breaks = பக்க முறிவுகள் சேர்க்கப்பட்டுள்ளன
book-accessibility-aria = ARIA பங்குகள் சேர்க்கப்பட்டுள்ளன
book-accessibility-audio-descriptions = ஒலி விளக்கங்கள்
book-accessibility-braille = பிரெய்லி
book-accessibility-full-ruby = முழுமையான ரூபி குறிப்புரைகள்
book-accessibility-high-contrast-audio = முன்புல ஒலிக்கும் பின்னணி ஒலிக்கும் இடையே உயர் மாறுபாடு
book-accessibility-high-contrast-display = முன்புல உரைக்கும் பின்னணிக்கும் இடையே உயர் மாறுபாடு
book-accessibility-large-print = பெரிய அச்சு
book-accessibility-some-ruby = சில ரூபி குறிப்புரைகள்
book-accessibility-sign-language = சைகை மொழி
book-accessibility-tactile-graphics = தொட்டுணரக்கூடிய வரைகலைகள் சேர்க்கப்பட்டுள்ளன
book-accessibility-tactile-objects = தொட்டுணரக்கூடிய 3D பொருள்கள்
book-accessibility-tts-hinting = உரையிலிருந்து பேச்சுக்கான குறிப்புகள் வழங்கப்பட்டுள்ளன

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } மற்றும் { $last }
# The status while the app loads.
book-loading = ஏற்றுகிறது…
# The back button.
book-back-library = நூலகம்
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = நூலகத்துக்குத் திரும்பு
book-back-stats-spoken = புள்ளிவிவரங்களுக்குத் திரும்பு
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = புத்தகப் பக்கம்: { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, நிலை { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = { $title }-ஐப் படி
book-action-continue-spoken = { $title }-ஐத் தொடர்ந்து படி
book-action-read-privately-spoken = { $title }-ஐத் தனிப்பட்ட முறையில் படி
book-action-open-spoken = { $title }-ஐத் திற
book-action-read-again-spoken = { $title }-ஐ மீண்டும் படி
# What an author of the page does, for a screen reader.
book-author-description = இந்த ஆசிரியரின் புத்தகங்களை நூலகத்தில் காட்டும்
book-more-actions = கூடுதல் செயல்கள்
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = { $title }-க்கான கூடுதல் செயல்கள்
book-edit-details = விவரங்களைத் திருத்து
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = தலைப்பு, ஆசிரியர்கள், தொடர், அட்டைப்படம், பிற விவரங்கள் ஆகியவற்றையும், புத்தகத்தை உரக்கப் படிக்கும் குரலையும் திருத்தும்.
book-cancel = ரத்துசெய்
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = நூலகம்

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = அறியப்படாத ஆசிரியர்
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = படித்தது
book-stat-of = மொத்தம் { $pages }
book-stat-time-read = படித்த நேரம்
book-stat-left = மீதம்
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = சுமார் { $hours } ம.நே.
book-about-minutes = சுமார் { $minutes } நிமி.
# The place of a comic: "p. 12".
book-comic-page = பக். { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $pages }-இல் { $page }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = அச்சிட்ட புத்தகத்தின் பக்கங்கள், தோராயமாக
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = EPUB 3 ஆகப் படிக்கப்படுகிறது
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = நிலை: { $status }
book-set-status = நிலையை அமை
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = நிலையை அமை, நிலை இல்லை
# What a screen reader hears once the book has no status any more.
book-said-no-status = நிலை இல்லை
book-status-heading = நிலை
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = இன்று படித்து முடிக்கப்பட்டது, { $date } · முன்னேற்றம் 100% ஆகும்
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = புத்தகத்தைப் படித்ததாகக் குறிக்கும், இன்று படித்து முடிக்கப்பட்டது, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = புதிய வாசிப்பைத் தொடங்கும் · முன்னேற்றம் 0% ஆகும்
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = நீங்கள் எப்போதாவது படிக்க நினைக்கும் புத்தகத்துக்கு.
book-status-next-up-spoken = அடுத்து நீங்கள் படிக்கும் புத்தகத்துக்கு.
book-status-reading-spoken = நீங்கள் இப்போது படித்துக்கொண்டிருக்கும் புத்தகத்துக்கு.
book-status-read-spoken = நீங்கள் படித்து முடித்த புத்தகத்துக்கு.
book-status-did-not-finish-spoken = நீங்கள் நிறுத்திவிட்ட, முடிக்க நினைக்காத புத்தகத்துக்கு.
book-no-status = நிலை இல்லை
book-no-status-line = புத்தகம் எல்லா நிலைத் தாவல்களிலிருந்தும் நீங்கும். முன்னேற்றம் அப்படியே இருக்கும்.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = { $date } அன்று படித்து முடிக்கப்பட்டது
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = புதிய வாசிப்பைத் தொடங்கும். { $date } அன்று நீங்கள் படித்து முடித்தது அப்படியே இருக்கும்.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = { $title }-இன் புதிய வாசிப்பு தொடங்கப்பட்டது. { $date } அன்று நீங்கள் படித்து முடித்தது வாசிப்பு வரலாற்றில் அப்படியே இருக்கும்.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = { $title }-இன் மதிப்பீடு சேமிக்கப்படவில்லை. { $reason }
book-status-not-saved = { $title }-இன் நிலை சேமிக்கப்படவில்லை. { $reason }
book-shelf-on-not-saved = { $title } { $shelf }-இல் சேர்க்கப்படவில்லை. { $reason }
book-shelf-off-not-saved = { $title } { $shelf }-இலிருந்து அகற்றப்படவில்லை. { $reason }
book-progress-not-saved = { $title }-இன் முன்னேற்றம் சேமிக்கப்படவில்லை. { $reason }
# The words under the stars.
book-your-rating-small = உங்கள் மதிப்பீடு
book-your-rating = உங்கள் மதிப்பீடு
# The name of the stars for a screen reader.
book-your-rating-spoken = உங்கள் மதிப்பீடு
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = உங்கள் மதிப்பீடு: { $rating }
book-well-rating-description = மதிப்புரை தாவலைத் திறக்கும், அங்கே அம்புக்குறி விசைகள் மதிப்பீட்டை அமைக்கும்
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = விவரங்கள் தாவலைத் திறக்கும், அங்கே நீங்கள் முன்னேற்றத்தை அமைக்கலாம்
book-clear-rating = மதிப்பீட்டை அழி
book-not-rated = மதிப்பிடப்படவில்லை
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = 5-இல் { $stars }½
book-rating-quarter = 5-இல் { $stars }¼
book-rating-three-quarters = 5-இல் { $stars }¾
book-rating-whole = 5-இல் { $stars }
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = { $date } அன்று நீங்கள் படித்து முடித்த வாசிப்பின் மதிப்பீடும் இதுவே.
# The same line for a finished read without a date.
book-rating-of-last-read = உங்கள் கடைசி வாசிப்பின் மதிப்பீடும் இதுவே.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = நீங்கள் அடுத்து முடிக்கும் வாசிப்புக்கும் இந்த மதிப்பீடு கிடைக்கும்.

### The "More actions" menu.

book-read-privately = தனிப்பட்ட முறையில் படி
book-available-offline = ஆஃப்லைனில் கிடைக்கும்
book-offline-kept = { $system ->
    [mac] இந்த Mac-இல் வைக்கப்பட்டுள்ளது
   *[other] இந்தக் கணினியில் வைக்கப்பட்டுள்ளது
}
book-offline-kept-size = { $system ->
    [mac] இந்த Mac-இல் வைக்கப்பட்டுள்ளது · { $size }
   *[other] இந்தக் கணினியில் வைக்கப்பட்டுள்ளது · { $size }
}
book-offline-keeps = { $system ->
    [mac] இந்த Mac-இல் ஒரு நகலை வைத்திருக்கும்
   *[other] இந்தக் கணினியில் ஒரு நகலை வைத்திருக்கும்
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] இந்த Mac-இல் புத்தகத்தை வைக்கிறது
   *[other] இந்தக் கணினியில் புத்தகத்தை வைக்கிறது
}
book-edit-details-menu = விவரங்களைத் திருத்து…
book-fetch-metadata = விவரங்களைப் பெறு
book-fetch-again = மீண்டும் பெறு
book-fetch-metadata-line = Open Library மற்றும் Google Books-இலிருந்து
# The status while the app fetches.
book-fetching-metadata = விவரங்களைப் பெறுகிறது
book-metadata-up-to-date = விவரங்கள் புதுப்பித்த நிலையில் உள்ளன ({ $sources }).
book-metadata-updated = புதுப்பிக்கப்பட்டவை: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = தலைப்பு
book-field-authors = ஆசிரியர்கள்
book-field-series = தொடர்
book-field-publisher = பதிப்பகம்
book-field-published = வெளியீடு
book-field-language = மொழி
book-field-voice = குரல்
book-field-section = பிரிவு
book-field-pages = பக்கங்கள்
book-field-page-count = பக்க எண்ணிக்கை
book-field-genres = வகைகள்
book-field-tags = குறிச்சொற்கள்
book-field-description = விளக்கம்
book-field-cover = அட்டைப்படம்
# An identifier of the book: "isbn identifier".
book-field-identifier = { $scheme } அடையாளங்காட்டி
book-count-words = சொற்களை எண்ணு
# The status while the app counts.
book-counting-words = சொற்களை எண்ணுகிறது
book-words-counted-toast = { $words } சொற்கள், சுமார் { $pages } பக்கங்கள்.
book-split = புத்தகங்களாகப் பிரி…
book-split-line = ஒவ்வொரு பகுதிக்கும் ஒரு புதிய புத்தகம்
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = பிற புத்தகங்களுடன் ஒன்றிணை…
book-send = சாதனத்துக்கு அனுப்பு
book-send-again = மீண்டும் சாதனத்துக்கு அனுப்பு
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. புத்தகம் Kobo-இன் வடிவமான KEPUB ஆகச் செல்லும். ஒத்திசைவுப் பக்கத்தில் உள்ள “இந்தச் சாதனத்துக்கான விருப்பங்கள்” இதை மாற்றும்.
book-send-as-epub = { $device }. புத்தகம் EPUB ஆகச் செல்லும். ஒத்திசைவுப் பக்கத்தில் உள்ள “இந்தச் சாதனத்துக்கான விருப்பங்கள்” இதை மாற்றும்.
book-send-as-either = { $device }. ஒத்திசைவுப் பக்கத்தில் உள்ள “இந்தச் சாதனத்துக்கான விருப்பங்கள்” அமைப்பதைப் பொறுத்து, புத்தகம் KEPUB அல்லது EPUB ஆகச் செல்லும்.
# The status while the app copies.
book-copying-to-device = சாதனத்துக்கு நகலெடுக்கிறது
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = நகலெடுக்கப்படவில்லை: { $reason }. சாதனம் மாறவில்லை.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = நகலெடுக்கப்படவில்லை: { $reason } சாதனம் மாறவில்லை.
book-send-already = புத்தகம் ஏற்கெனவே சாதனத்தில் உள்ளது.
book-send-copied = சாதனத்துக்கு நகலெடுக்கப்பட்டது. சாதனம் புத்தகத்தைச் சேர்க்க, அதை வெளியேற்றவும்.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = { $service }-க்கு முன்னேற்றத்தை அனுப்பு
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · கடைசியாக { $date } அன்று { $last }% அனுப்பப்பட்டது
book-send-progress-never = { $percent }% · ஒருபோதும் அனுப்பப்படவில்லை
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = முதலில் { $service }-உடன் நிலையை ஒத்திசைக்கவும்
# The status while the app sends the progress.
book-sending-progress = முன்னேற்றத்தை அனுப்புகிறது
book-progress-sent = { $percent }% { $service }-க்கு அனுப்பப்பட்டது.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Finder-இல் காட்டு
    [windows] கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] கோப்புறையில் காட்டு
}
book-open-in = { $app }-இல் திற
book-open-in-default = இயல்புநிலை ஆப்பில் திற
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = { $format } கோப்புகளுக்கான இயல்புநிலை ஆப்
book-default-app = புத்தகக் கோப்புகளுக்கான இயல்புநிலை ஆப்
book-remove-menu = நூலகத்திலிருந்து அகற்று…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = கேள்
book-menu-set-progress = முன்னேற்றத்தை அமை…
book-menu-highlights = ஹைலைட்டுகள்
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = மதிப்புரையைப் பகிர்…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = உங்கள் மதிப்பீடு: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } படித்தது · விவரங்கள் தாவலில்
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] இன்னும் எதுவுமில்லை · ஹைலைட்டுகள் தாவலில்
    [one] 1 ஹைலைட் · ஹைலைட்டுகள் தாவலில்
   *[other] { $count } ஹைலைட்டுகள் · ஹைலைட்டுகள் தாவலில்
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · நூலகத்தில் அப்படியே இருக்கும்
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = வலது அம்புக்குறி தேர்வுகளைத் திறக்கும். இடது அம்புக்குறி அல்லது Escape திரும்பிச் செல்லும்.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = { $title }-இன் நிலை
book-menu-shelves-spoken = { $title }-இன் அலமாரிகள்
book-menu-rating-spoken = { $title }-க்கான உங்கள் மதிப்பீடு
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = உங்கள் மதிப்பீடு
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 நட்சத்திரம்
   *[other] { $count } நட்சத்திரங்கள்
}
book-menu-clear-rating = மதிப்பீட்டை அழி

### The alert of "Remove from library…".

book-remove-title = “{ $title }”-ஐ { $library }-இலிருந்து அகற்றவா?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = அதன் கோப்புகள்
book-remove-highlights = { $count ->
    [one] 1 ஹைலைட்
   *[other] { $count } ஹைலைட்டுகள்
}
book-remove-review = உங்கள் மதிப்புரை
book-remove-go-too = இவையும் அகற்றப்படும்: { $items }.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = உங்கள் { $kind } வைத்திருக்கும் நகல் அப்படியே இருக்கும்.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = அகற்றிய பிறகு தோன்றும் அறிவிப்பு சில வினாடிகளுக்கு “செயல்தவிர்” என்பதை வழங்கும். அதன் பிறகு இதை மீண்டும் கொண்டுவர முடியாது. நூலகத்தின் இடத்தை நீங்கள் விடுவிக்கும்போது அதன் தரவு வட்டிலிருந்து நீக்கப்படும்.
book-remove-button = புத்தகத்தை அகற்று
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = “{ $title }” அகற்றப்பட்டது.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = “{ $title }”-ஐ { $device }-இலிருந்து அகற்றவா?
book-remove-device-text = இந்தப் புத்தகத்தின் ஹைலைட்டுகள், குறிப்புகள், வாசிப்பு முன்னேற்றம் ஆகியவற்றில் { -brand-name }-இடம் இன்னும் இல்லாதவற்றை { $device } இழக்கும். அவற்றை வைத்திருக்க, முதலில் சாதனம் → { -brand-name } என்பதை ஒத்திசைக்கவும். புத்தகம் உங்கள் நூலகத்தில் அப்படியே இருக்கும்.
book-remove-device-sync-first = முதலில் ஒத்திசை, பிறகு அகற்று
book-remove-device-now = ஒத்திசைக்காமல் அகற்று
book-send-again-title = “{ $title }”-ஐ { $device }-க்கு மீண்டும் அனுப்பவா?
book-send-again-text = புதிய நகல் { $device }-இல் உள்ள புத்தகத்துக்குப் பதிலாக இடம்பெறும். இந்தப் புத்தகத்தின் ஹைலைட்டுகள், குறிப்புகள், வாசிப்பு முன்னேற்றம் ஆகியவற்றில் { -brand-name }-இடம் இன்னும் இல்லாதவற்றைச் சாதனம் இழக்கக்கூடும். அவற்றை வைத்திருக்க, முதலில் சாதனம் → { -brand-name } என்பதை ஒத்திசைக்கவும்.
book-send-again-sync-first = முதலில் ஒத்திசை, பிறகு அனுப்பு
book-send-again-now = ஒத்திசைக்காமல் அனுப்பு
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = சாதனத்திலிருந்து ஒத்திசைக்கிறது
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = சாதனம் → { -brand-name } ஒத்திசைவு முடியவில்லை, எனவே { $device } மாறவில்லை. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = சாதனத்தில் உள்ள சில ஹைலைட்டுகளை அல்லது குறிப்புகளைப் படிக்க முடியாது, அல்லது அவை ஒத்திசைக்க முடியாத அளவுக்கு நீளமானவை. அவை இல்லாமல் தொடர, ஒத்திசைக்காமல் மீண்டும் முயலவும்.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = { $service }-க்கு முன்னேற்றத்தை அனுப்பவா?
book-send-progress-text = { -brand-name } “{ $title }”-இன் முன்னேற்றமாக { $percent }% அனுப்பும். கடைசியாக அனுப்பிய முன்னேற்றம் { $date } அன்று { $last }%. { $service } அதை உங்கள் ஃபீடில் வெளியிடும்.
book-send-progress-text-first = { -brand-name } “{ $title }”-இன் முன்னேற்றமாக { $percent }% அனுப்பும். { $service } அதை உங்கள் ஃபீடில் வெளியிடும்.
book-send-progress-button = { $percent }% அனுப்பு

### The Overview tab.

book-shelves = அலமாரிகள்
book-shelves-menu = அலமாரிகள்
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = இந்தப் புத்தகத்தின் அலமாரிகள்
book-add-to-shelf = அலமாரியில் சேர்
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = இந்த அலமாரியின் புத்தகங்களை நூலகத்தில் காட்டும்
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = மேலும்
book-description-less = குறைவாக
book-shelf-add = சேர்
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = அலமாரிகளுக்குப் பிறகு: புதிய அலமாரி, புதிய அலமாரியின் பெயருக்கான புலம், பின்னர் சேர். கடைசி அலமாரிக்குப் பிறகு கீழ் அம்புக்குறி புலத்துக்குச் செல்லும்.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = { $shelf }-இல் சேர்க்கப்பட்டது
book-said-shelf-off = { $shelf }-இலிருந்து அகற்றப்பட்டது
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = முன்னேற்றம்: { $percent }%
book-reading-history = வாசிப்பு வரலாறு
book-read-since = { $date } முதல்
book-read-in-progress = இப்போது படிக்கப்படுகிறது
book-read-finished = படித்து முடிக்கப்பட்டது
book-read-abandoned = பாதியில் விடப்பட்டது
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = புதிய வாசிப்பு
book-words = { $count ->
    [one] 1 சொல்
   *[other] { $shown } சொற்கள்
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = புத்தகத்தின் பிரிவுகள்
book-tab-overview = மேலோட்டம்
book-tab-highlights = ஹைலைட்டுகள்
book-tab-review = மதிப்புரை
book-tab-details = விவரங்கள்

### The Highlights tab.

book-highlights-loading = ஏற்றுகிறது…
book-no-highlights = இன்னும் ஹைலைட்டுகள் இல்லை. ரீடரில் ஹைலைட் செய்யவும், அல்லது ஒரு சாதனத்தை ஒத்திசைக்கவும்.
book-copy-all = அனைத்தையும் நகலெடு
book-open-in-notebook = குறிப்பேட்டில் திற
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Return அதன் செயல்களுக்குச் செல்லும்.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = இந்த நகலில் கிடைக்கவில்லை
# The label of such a highlight: "From Kobo".
book-unplaced-from = { $source }-இலிருந்து
book-editing-note = குறிப்பைத் திருத்துகிறது
# The label above a highlight while the text around it shows.
book-in-context = சூழலில்
book-copy = நகலெடு
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = நகலெடுக்கப்பட்டது.
book-hide-context = சூழலை மறை
book-show-context = சூழலைக் காட்டு
book-show-in-book = புத்தகத்தில் காட்டு
book-edit-note = குறிப்பைத் திருத்து
book-add-note = குறிப்பைச் சேர்
book-note-placeholder = குறிப்பை எழுதவும்.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } சேமிக்கும் · புதிய வரிக்கு { $new_line } · வெற்றுக் குறிப்பு அகற்றப்படும்
book-save-note = குறிப்பைச் சேமி
# The status while the app saves the note.
book-saving-note = குறிப்பைச் சேமிக்கிறது
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = குறிப்பு சேமிக்கப்பட்டது.
book-note-removed = குறிப்பு அகற்றப்பட்டது.
book-delete-highlight = ஹைலைட்டை நீக்கு
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = ஹைலைட்டையும் அதன் குறிப்பையும் நீக்கு
# The status while the app deletes the highlight.
book-deleting-highlight = ஹைலைட்டை நீக்குகிறது
book-highlight-deleted = ஹைலைட் நீக்கப்பட்டது.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = ஹைலைட்டும் அதன் குறிப்பும் நீக்கப்பட்டன.
book-undo = செயல்தவிர்
# The status while the app restores the highlight.
book-restoring-highlight = ஹைலைட்டை மீட்டெடுக்கிறது

### The Review tab.

book-your-review = உங்கள் மதிப்புரை
book-spoilers = ஸ்பாய்லர்கள் உள்ளன
book-review-saving = சேமிக்கிறது…
book-review-saved = நீங்கள் தட்டச்சு செய்யும்போதே சேமிக்கப்படுகிறது

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = மதிப்புரையைப் பகிர்…
# The head of the sheet.
book-share-title = உங்கள் மதிப்புரையைப் பகிர்
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = படத்தின் வடிவம்
book-share-portrait = நீளவாக்கு
book-share-wide = அகலவாக்கு
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = { $title } பற்றிய உங்கள் மதிப்புரையின் படம்
book-share-copy = படத்தை நகலெடு
book-share-save = படமாகச் சேமி…
book-share-close = மூடு
# The toasts after "Copy image" and "Save as image…".
book-share-copied = படம் நகலெடுக்கப்பட்டது.
book-share-saved = படம் சேமிக்கப்பட்டது.
book-share-not-copied = படம் நகலெடுக்கப்படவில்லை. மீண்டும் முயலவும்.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = படம் சேமிக்கப்படவில்லை. { $reason }
# The kicker of the card, above the title.
book-share-kicker = மதிப்புரை
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = ஸ்பாய்லர்கள் உள்ளன
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = { $date } அன்று முடித்தது
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – மதிப்புரை.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = புத்தக மதிப்புரை.png
book-sync-now = இப்போது ஒத்திசை
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = அடுத்த { -brand-name } ⇄ { $name } ஒத்திசைவில் { $name }-க்குச் செல்லும்.
book-review-sync-shows = எதையும் மாற்றுவதற்கு முன் ஒத்திசைவு இரண்டையும் காட்டும்.
book-review-updated = { $name } மதிப்புரை கடைசியாக { $date } அன்று புதுப்பிக்கப்பட்டது. எதையும் மாற்றுவதற்கு முன் ஒத்திசைவு இரண்டையும் காட்டும்.

### The Details tab.

book-your-reading = உங்கள் வாசிப்பு
book-row-progress = முன்னேற்றம்
# The name of the progress field for a screen reader.
book-progress-spoken = முன்னேற்றம், சதவீதத்தில்
# The button that sets the progress.
book-set-progress = அமை
book-progress-note = புத்தகத்தைத் திறக்காமலே நீங்கள் படித்த இடத்தை நகர்த்தும். ரீடர் அந்தப் பக்கத்தின் தொடக்கத்தில் திறக்கும்.
book-progress-note-comic = காமிக்கைத் திறக்காமலே நீங்கள் படித்த இடத்தை நகர்த்தும். ரீடர் அந்தப் பக்கத்தில் திறக்கும்.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = அடுத்த { -brand-name } → சாதனம் ஒத்திசைவில் உங்கள் { $device } இதைப் பெறும்.
book-files = கோப்புகள்
book-file-for-reading = படிப்பதற்கு
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = அசல்
book-file = கோப்பு
book-file-converted = மாற்றப்பட்டது
book-file-converted-from = { $format }-இலிருந்து மாற்றப்பட்டது
book-file-on-device = சாதனத்தில்
book-file-sent = · { $date } அன்று அனுப்பப்பட்டது
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = { $devices }-இல்
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Finder-இல் காட்டு
    [windows] கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] கோப்புறையில் காட்டு
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } ஒவ்வொரு கோப்புக்கும் தனக்கென ஒரு நகலை வைத்திருக்கிறது. உங்கள் கோப்பு இருந்த இடத்திலேயே இருக்கும்.
book-remove-from-device = சாதனத்திலிருந்து அகற்று
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = { $title }-ஐ { $device }-இலிருந்து அகற்று ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = சாதனத்திலிருந்து புத்தகத்தை அகற்றுகிறது
book-removed-from-device = { $device }-இலிருந்து புத்தகம் அகற்றப்பட்டது.
book-about-edition = இந்தப் பதிப்பைப் பற்றி
book-row-publisher = பதிப்பகம்
book-row-published = வெளியீடு
book-row-series = தொடர்
book-row-language = மொழி
book-row-pages = பக்கங்கள்
# The row of the reading direction of a comic.
book-row-reading = வாசிப்புத் திசை
book-row-words = சொற்கள்
book-row-genres = வகைகள்
book-row-tags = குறிச்சொற்கள்
book-row-section = 3D நூலகத்தில்
book-row-details-from = விவரங்களின் மூலம்
book-row-in-library = நூலகத்தில்
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = அமைக்கப்படவில்லை
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = குறிச்சொற்களிலிருந்து: { $genre }
book-count-again = மீண்டும் எண்ணு
book-section-change = மாற்று…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = 3D நூலகத்தில் பிரிவை மாற்று…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = இடமிருந்து வலம்
book-right-to-left = வலமிருந்து இடம்
book-from-comicinfo = ComicInfo.xml-இலிருந்து
# The notes of the values.
book-voice = குரல்: { $voice }
book-voice-chosen = குரல்: { $voice }, நீங்கள் தேர்வுசெய்தது
# "source" is a text of edit-voice-from-*.
book-voice-from = குரல்: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = காப்பகத்திலிருந்து
book-pages-from-word-count = சொல் எண்ணிக்கையிலிருந்து
book-words-counted = { $date } அன்று எண்ணப்பட்டது
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = தானியங்கு
book-identifiers = அடையாளங்காட்டிகளும் மூலங்களும்
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = { $site }-இல் திற
book-identifier-copy = நகலெடு
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = { $label } அடையாளங்காட்டியை நகலெடு
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = { $date } அன்று பெறப்பட்டது
book-metadata-sources = மெட்டாடேட்டா மூலங்கள்
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = இன்னும் பெறப்படவில்லை
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = { $date } முதல்
book-origin-added = சேர்க்கப்பட்டது
book-origin-calibre = calibre-இலிருந்து இறக்குமதிசெய்யப்பட்டது, புத்தகம் { $book }
