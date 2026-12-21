## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = நூலகம்
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = நூலகத்துக்குத் திரும்பு
comic-back-to-book = புத்தகத்துக்குத் திரும்பு
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = { $title }-க்குத் திரும்பு
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = பொருத்திய அளவுக்குத் திரும்பு · { $shortcut }
comic-fit-page = பக்கத்துக்குப் பொருத்து
comic-fit-width = அகலத்துக்குப் பொருத்து
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = வலமிருந்து இடம்
comic-right-to-left-spoken = இந்தக் காமிக் வலமிருந்து இடமாகப் படிக்கப்படுகிறது
# The pill of private reading, and its text for a screen reader.
comic-private = தனிப்பட்ட வாசிப்பு · சேமிக்கப்படாது
comic-private-spoken = தனிப்பட்ட வாசிப்பு: எதுவும் சேமிக்கப்படாது

### The pages.

comic-page-cant-be-shown = இந்தப் பக்கத்தைக் காட்ட முடியாது
# The buttons at the sides of the page, for a screen reader.
comic-next-page = அடுத்த பக்கம்
comic-previous-page = முந்தைய பக்கம்
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = { $total }-இல் பக். { $page }
comic-pages = { $total }-இல் பக். { $first }–{ $last }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = பக்கம் { $page }
comic-page-spread-spoken = பக்கம் { $page }, இரட்டைப் பக்க விரிப்பு
comic-place-spread-spoken = { $place }, இரட்டைப் பக்க விரிப்பு
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. பக்கம் ஒரு படம்.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = வலது அம்புக்குறி, Page Down, அல்லது Space அடுத்த பக்கத்துக்குப் புரட்டும், இடது அம்புக்குறி அல்லது Page Up பின்னோக்கிப் புரட்டும். மேல், கீழ் அம்புக்குறி விசைகள் பெரிதாக்கிய பக்கத்தை நகர்த்தும். { $bookmark } பக்கத்தைக் குறிக்கும். { $toolbar } கருவிப்பட்டிக்குச் செல்லும், அங்கே Escape பக்கத்துக்குத் திரும்பும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = இந்தக் காமிக் வலமிருந்து இடமாகப் படிக்கப்படுகிறது. இடது அம்புக்குறி, Page Down, அல்லது Space அடுத்த பக்கத்துக்குப் புரட்டும், வலது அம்புக்குறி அல்லது Page Up பின்னோக்கிப் புரட்டும். மேல், கீழ் அம்புக்குறி விசைகள் பெரிதாக்கிய பக்கத்தை நகர்த்தும். { $bookmark } பக்கத்தைக் குறிக்கும். { $toolbar } கருவிப்பட்டிக்குச் செல்லும், அங்கே Escape பக்கத்துக்குத் திரும்பும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = புத்தகத்தின் முடிவு
comic-start-of-book = புத்தகத்தின் தொடக்கம்
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = { $time } மீதம்
comic-time-minutes = { $minutes } நிமி.
comic-time-hours = { $hours } ம.நே.
comic-time-hours-minutes = { $hours } ம.நே. { $minutes } நிமி.

### The bookmarks.

# The button of the top bar.
comic-bookmarks = புக்மார்க்குகள்
# The head of the panel.
comic-bookmarks-title = புக்மார்க்குகள்
# The tooltip of the close button of the panel.
comic-bookmarks-close = மூடு
# A row of the list: "Page 12".
comic-bookmark-page = பக்கம் { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = இந்தப் பக்கம்
# The tooltip of the remove button of a row.
comic-bookmark-remove = புக்மார்க்கை அகற்று
# The line of the empty list.
comic-bookmarks-private = தனிப்பட்ட வாசிப்பு எந்தப் புக்மார்க்கையும் சேமிக்காது.
comic-bookmarks-press = இந்தப் பக்கத்தைக் குறிக்க { $shortcut }-ஐ அழுத்தவும்.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = காமிக்கில் படித்த இடம்
