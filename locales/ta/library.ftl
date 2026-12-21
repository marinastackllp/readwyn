## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = நூலகம்
library-add-books = புத்தகங்களைச் சேர்
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = புத்தகங்களைச் சேர்க்க மேலும் வழிகள்
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = கோப்புகளைத் தேர்வுசெய்…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = calibre-இலிருந்து இறக்குமதிசெய்…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Goodreads-இலிருந்து இறக்குமதிசெய்…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = திற
library-loading = ஏற்றுகிறது…
# The button of the 3D library, for a screen reader.
library-enter-3d = 3D நூலகத்துக்குள் நுழை
library-try-again = மீண்டும் முயல்
library-empty = எந்தப் புத்தகமும் பொருந்தவில்லை.
library-empty-on-device = இந்தப் பட்டியலில் உள்ள எந்தப் புத்தகமும் சாதனத்தில் இல்லை.

### The toolbar, the sort, and the layout.

library-filter = வடிகட்டி
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] வடிகட்டி
    [one] வடிகட்டி, 1 வடிகட்டி செயலில்
   *[other] வடிகட்டி, { $count } வடிகட்டிகள் செயலில்
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = அலமாரிகள், ஸ்மார்ட் அலமாரிகள், வகைகள், குறிச்சொற்கள், ஆசிரியர்கள், தொடர்கள், மொழிகள், வடிவங்கள்
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = வரிசை: { $key }
library-sort-by = இதன்படி வரிசைப்படுத்து
library-sort-newest = புதியவை முதலில்
library-sort-oldest = பழையவை முதலில்
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = அதிகம் படித்தவை முதலில்
library-sort-least-read = குறைவாகப் படித்தவை முதலில்
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = அதிகமானவை முதலில்
library-sort-lowest = குறைவானவை முதலில்
library-sort-z-a = Z முதல் A வரை
library-sort-a-z = A முதல் Z வரை
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = சேர்த்த தேதியின்படி வரிசைப்படுத்தப்பட்டது, புதியவை முதலில்
library-group-series = தொடர்களைக் குழுவாக்கு
library-group-series-line = ஒவ்வொரு தொடருக்கும் ஒரு டைல்
library-layout-grid = கட்டம்
library-layout-list = பட்டியல்
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = வாசிப்பு நிலை
library-tab-all = அனைத்தும்
library-tab-reading = தற்போது படிப்பவை
library-tab-next-up = அடுத்துப் படிப்பவை
library-tab-to-read = படிக்க வேண்டியவை
library-tab-read = படித்தவை
library-tab-did-not-finish = பாதியில் விட்டவை
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, வடிகட்டிகளுடன் { $books }
# The tabs of the library of another device.
library-offline-all = அனைத்தும்
library-offline-only = ஆஃப்லைனில் கிடைக்கும்
# The columns of the list.
library-column-title = தலைப்பு
library-column-author = ஆசிரியர்
library-column-status = நிலை
library-column-progress = முன்னேற்றம்
library-column-rating = மதிப்பீடு
library-column-last-read = கடைசியாகப் படித்தது
library-column-added = சேர்த்தது
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = வரிசைப்படுத்தப்பட்டது, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = காட்சி
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = புத்தகங்களின் வரிசையையும், ஒரு தொடரின் புத்தகங்கள் ஒரே குழுவாகக் காட்டப்பட வேண்டுமா என்பதையும் தேர்வுசெய்யும்

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = வாசிப்பு நிலை இல்லை
# The language of a book: "in Tamil".
library-book-language = { $language } மொழியில்
library-book-comic = காமிக்
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = { $series } தொடரில் எண் { $number }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, நிலை { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = தேர்ந்தெடுக்கப்பட்டது
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = { $count }-இல் { $index }-ஆவது
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = இதன் { $size ->
    [one] { $size } புத்தகத்தில்
   *[other] { $size } புத்தகங்களில்
} { $books } இங்கே
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, படித்தவை: { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = ஆஃப்லைனில் கிடைக்கும்
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = { $device }-இல் மட்டும்
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = ஒலிப்புத்தகம் உருவாக்கப்படுகிறது
library-book-audiobook-ready = ஒலிப்புத்தகம் தயார்
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Return புத்தகப் பக்கத்தைத் திறக்கும்
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Return தொடரின் பக்கத்தைத் திறக்கும்
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series } தொடர்
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = கடைசியாகப் படித்தது { $date }
library-book-not-read = இன்னும் படிக்கவில்லை
library-book-added = சேர்த்தது { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = தேடலை அழி
library-search-books = புத்தகங்கள்
library-search-authors = ஆசிரியர்கள்
library-search-series = தொடர்கள்
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] நகர ↑ ↓ · திறக்க Return · மூட Esc
   *[other] நகர ↑ ↓ · திறக்க Enter · மூட Esc
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = தலைப்புகள், ஆசிரியர்கள், தொடர்களில் “{ $query }”-உடன் { $count ->
    [0] எந்தப் புத்தகமும் பொருந்தவில்லை
    [one] 1 புத்தகம் பொருந்துகிறது
   *[other] { $shown } புத்தகங்கள் பொருந்துகின்றன
}
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · இவற்றை மட்டும் காட்டு
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, { $tab } தாவலில். { $all ->
    [0] “அனைத்தும்” தாவலிலும் எந்தப் புத்தகமும் பொருந்தவில்லை.
    [one] “அனைத்தும்” தாவலில் 1 புத்தகம் பொருந்துகிறது.
   *[other] “அனைத்தும்” தாவலில் { $shown } புத்தகங்கள் பொருந்துகின்றன.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, முடிவு { $count }-இல் { $place }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. கீழ், மேல் அம்புக்குறி விசைகள் முடிவுகளுக்கு இடையே நகரும், Return புத்தகப் பக்கத்தைத் திறக்கும்
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. கீழ், மேல் அம்புக்குறி விசைகள் முடிவுகளுக்கு இடையே நகரும், Return இந்தப் புத்தகங்களை மட்டும் காட்டும்
library-search-spoken-book = { $title }, புத்தகம்
library-search-spoken-book-sub = { $title }, { $sub }, புத்தகம்
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] ஆசிரியர்
   *[series] தொடர்
}, { $books }

### The Filter panel.

library-filter-title = வடிகட்டி
# The count of the filters that are on: "2 on".
library-filters-on = { $count } செயலில்
library-clear-all = அனைத்தையும் அழி
library-new-smart-shelf = புதிய ஸ்மார்ட் அலமாரி
library-filter-shelf = அலமாரி
library-filter-genre = வகை
library-filter-tag = குறிச்சொல்
library-filter-author = ஆசிரியர்
library-filter-series = தொடர்
library-filter-language = மொழி
library-filter-format = வடிவம்
library-filter-no-tag = இந்தப் பெயரில் குறிச்சொல் இல்லை.
library-filter-no-author = இந்தப் பெயரில் ஆசிரியர் இல்லை.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. { $total } ஆசிரியர்களில் காட்டப்படுபவை: { $shown }. மற்றவற்றைக் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. { $total } குறிச்சொற்களில் காட்டப்படுபவை: { $shown }. மற்றவற்றைக் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $count }-இல் { $index }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = { $count }-இல் 1, இடது, வலது அம்புக்குறி விசைகள் மற்றவற்றுக்குச் செல்லும்
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = { $count }-இல் 1, மேல், கீழ் அம்புக்குறி விசைகள் மற்றவற்றுக்குச் செல்லும்
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = குறியிட்ட { $kind ->
    [shelf] அலமாரிகள்
    [tag] குறிச்சொற்கள்
   *[author] ஆசிரியர்கள்
} முதலில் வரும்
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = ஸ்மார்ட் அலமாரி
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 தேர்வுசெய்யப்பட்டது
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = எதுவும் தேர்வுசெய்யப்படவில்லை
library-filter-any-series = எந்தத் தொடரும்
library-show-all-shelves = அனைத்து { $count } அலமாரிகளையும் காட்டு
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = { $name } ஸ்மார்ட் அலமாரியைத் திருத்து
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] 1 குறிச்சொல்லில் { $shown } · மேலும் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்
   *[other] { $total } குறிச்சொற்களில் { $shown } · மேலும் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்
}
library-filter-more-authors = { $count ->
    [one] 1 ஆசிரியரில் { $shown } · மேலும் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்
   *[other] { $total } ஆசிரியர்களில் { $shown } · மேலும் கண்டுபிடிக்கத் தட்டச்சு செய்யவும்
}
# The button that shows every genre: "All 14".
library-all-genres = அனைத்தும் { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = { $name }-இல் உள்ள புத்தகங்கள் மட்டும்
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = { $name }-இல்
library-on-the-device = சாதனத்தில்
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = { $maker }-க்கு அனுப்பு
library-send-to-device = சாதனத்துக்கு அனுப்பு
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = அனுப்பு
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = அலமாரி: { $value }
library-chip-author = ஆசிரியர்: { $value }
library-chip-series = தொடர்: { $value }
library-chip-language = மொழி: { $value }
library-chip-format = வடிவம்: { $value }
library-chip-genre = வகை: { $value }
library-chip-tag = குறிச்சொல்: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = மொத்தம் { $books }, காட்டப்படுபவை { $shown }:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab } தாவல்
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = இந்த வடிகட்டியை அகற்றும்

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $size }-இல் { $books }
library-with-read = { $count } · படித்தவை: { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $size } புத்தகங்களில் { $books } இங்கே
library-series-page-here = { $books } இங்கே
library-series-start = { $title }-ஐப் படிக்கத் தொடங்கு
library-series-continue = { $title }-ஐத் தொடர்ந்து படி
library-series-read-again = { $title }-ஐ மீண்டும் படி
# The books of a series that the library does not have.
library-series-gap-book = புத்தகம் { $number }
library-series-gap-books = புத்தகங்கள் { $from } முதல் { $to } வரை

### The welcome screen.

library-welcome = { -brand-name }-க்கு வரவேற்கிறோம்
library-welcome-lead = உங்கள் புத்தகங்கள், உங்கள் ஹைலைட்டுகள், உங்கள் இ-ரீடர், அனைத்தும் ஓரிடத்தில். உங்களிடம் ஏற்கெனவே உள்ள புத்தகங்களுடன் தொடங்கவும்.
library-welcome-add = புத்தகங்களைச் சேர்
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB, MOBI, AZW3, PDF, OEB கோப்புகள், CBZ, CB7, CBT காமிக்ஸ். பழைய வடிவங்களுக்குப் படிப்பதற்காக ஒரு EPUB 3 நகல் கிடைக்கும்.
library-welcome-choose = கோப்புகளைத் தேர்வுசெய்…
library-welcome-import = calibre-இலிருந்து இறக்குமதிசெய்
library-welcome-import-line = அட்டைப்படங்கள், தொடர்கள், குறிச்சொற்கள், மதிப்பீடுகள், மதிப்புரைகள், Goodreads அலமாரிகள், உங்கள் Kobo தரவு ஆகியவை அப்படியே இருக்கும். ஒருமுறை மட்டும், calibre மாறாமல் இருக்கும்.
library-welcome-remote = மற்றொரு சாதனத்தில் உள்ள நூலகங்களைப் பயன்படுத்து
library-welcome-remote-line = { $system ->
    [mac] உங்கள் புத்தகங்கள் மற்றொரு சாதனத்தில் உள்ளன; அவற்றை இந்த Mac-இலும் படிக்கலாம்.
   *[other] உங்கள் புத்தகங்கள் மற்றொரு சாதனத்தில் உள்ளன; அவற்றை இந்தக் கணினியிலும் படிக்கலாம்.
}
library-welcome-drop = அல்லது புத்தகக் கோப்புகளை இந்தச் சாளரத்தில் எங்கு வேண்டுமானாலும் விடவும்.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = புத்தகங்கள் எதுவும் கண்டறியப்படவில்லை
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = கண்டறிந்தவை: { $books }, { $size }
library-estimate-short = இந்த நூலகத்துக்கு ஒரு நிமிடத்துக்கும் குறைவு.
library-estimate-minutes = { $minutes ->
    [one] இந்த நூலகத்துக்குச் சுமார் 1 நிமிடம்.
   *[other] இந்த நூலகத்துக்குச் சுமார் { $minutes } நிமிடங்கள்.
}
library-estimate-hours = { $hours ->
    [one] இந்த நூலகத்துக்குச் சுமார் 1 மணிநேரம்.
   *[other] இந்த நூலகத்துக்குச் சுமார் { $hours } மணிநேரங்கள்.
}
library-estimate-hours-minutes = இந்த நூலகத்துக்குச் சுமார் { $hours ->
    [one] 1 மணிநேரம்
   *[other] { $hours } மணிநேரங்கள்
} { $minutes ->
    [one] 1 நிமிடம்.
   *[other] { $minutes } நிமிடங்கள்.
}
# The button that starts the import from calibre, without a count. A verb.
library-import = இறக்குமதிசெய்
# The same button with the count: "Import 1,204 books".
library-import-books = இறக்குமதிசெய்: { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $total }-இல் { $done }
library-import-headline = { $total } { $count ->
    [one] புத்தகத்தில்
   *[other] புத்தகங்களில்
} { $done }-ஐ இறக்குமதிசெய்கிறது
# The book that the import copies now.
library-import-now = இப்போது: { $title }
library-import-now-copying = இப்போது: { $title }, நகலெடுக்கிறது
library-import-now-converting = இப்போது: { $title }, { $format }-ஐ EPUB 3 ஆக மாற்றுகிறது
library-import-note = புத்தகங்கள் வந்து சேரச் சேரக் கீழே தோன்றும். இறக்குமதி நடக்கும்போது நீங்கள் படிக்கலாம், ஒத்திசைக்கலாம்.
library-stop-import = இறக்குமதியை நிறுத்து
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = ஒரு நிமிடத்துக்கும் குறைவாக மீதம்
library-left-about = சுமார் { $time } மீதம்
library-time-minutes = { $minutes } நிமி.
library-time-hours = { $hours } ம.நே.
library-time-hours-minutes = { $hours } ம.நே. { $minutes } நிமி.
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · { $time } மீதம்
library-stack-left-short = { $progress } · ஒரு நிமிடத்துக்கும் குறைவாக மீதம்
# The line of the switcher of the libraries during an import.
library-importing = இறக்குமதிசெய்கிறது · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] calibre-இலிருந்து இறக்குமதி நின்றது.
    [compact] இடத்தை விடுவித்தல் நின்றது.
    [covers] அட்டைப்படங்களுக்கான தேடல் நின்றது.
   *[details] விவரங்களுக்கான தேடல் நின்றது.
} { $reason }
library-import-stopped = இறக்குமதி நிறுத்தப்பட்டது. மொத்தம் { $books }, அவற்றில் { $library }-இல் உள்ளவை: { $done }.
library-imported = { $library }-இல் இறக்குமதிசெய்யப்பட்டவை: { $books }.
library-import-problems = { $count ->
    [one] 1 புத்தகத்தில் சிக்கல்கள் இருந்தன.
   *[other] { $count } புத்தகங்களில் சிக்கல்கள் இருந்தன.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] மேலும் 1 புத்தகத்தில் சிக்கல்கள் இருந்தன.
   *[other] மேலும் { $count } புத்தகங்களில் சிக்கல்கள் இருந்தன.
}
library-compact-stopped = இடத்தை விடுவித்தல் நிறுத்தப்பட்டது. எதுவும் மாறவில்லை.
library-compacted = { $library }-இன் இடம் விடுவிக்கப்பட்டது.
library-covers-stopped = அட்டைப்படங்களுக்கான தேடல் நிறுத்தப்பட்டது.
library-covers-ended = அட்டைப்படங்களுக்கான தேடல் முடிந்தது.
library-details-stopped = விவரங்களுக்கான தேடல் நிறுத்தப்பட்டது.
library-details-ended = விவரங்களுக்கான தேடல் முடிந்தது.

### The library of another device and the status card.

library-unreachable = { $name }-ஐத் தொடர்புகொள்ள முடியவில்லை.
library-unreachable-text = ஆஃப்லைனில் கிடைக்கும் புத்தகங்கள் இப்போதும் திறக்கும். { $name } மீண்டும் கிடைக்கும்போது உங்கள் முன்னேற்றமும் ஹைலைட்டுகளும் அதற்குச் செல்லும். { -brand-name } ஒவ்வொரு 30 வினாடிக்கும் மீண்டும் முயலும்.
# The Sync button while the other device cannot be reached.
library-sync-needs = ஒத்திசைவுக்கு { $name } தேவை
library-sending-to = { $name }-க்கு அனுப்புகிறது
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = ஆஃப்லைனில் செய்த { $count ->
    [one] 1 மாற்றத்தில்
   *[other] { $shown } மாற்றங்களில்
} { $sent }
# The levels are names of server-level-*.
library-access-request = { $level } அணுகலைக் கோருகிறது. இப்போது அதற்கு { $current } உரிமை உள்ளது.
library-pair-request = உங்கள் நூலகங்களைத் திறக்கக் கோருகிறது. அதற்கு { $level } உரிமை கிடைக்கும்; நீங்கள் அதை அமைப்புகளில் மாற்றலாம்.
library-libraries-on = { $name }-இல் உள்ள நூலகங்கள்
library-connection-to = { $name }-உடன் இணைப்பு…
library-libraries = { $count ->
    [0] இன்னும் நூலகங்கள் இல்லை
    [one] 1 நூலகம்
   *[other] { $shown } நூலகங்கள்
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } ஆஃப்லைனில்
