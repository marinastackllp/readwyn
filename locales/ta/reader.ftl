## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = விளக்கம் இல்லாத படம்

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = பக்கம்
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = உருட்டல் காட்சி

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = புத்தகத்தில் படித்த இடம்

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = { $total }-இல் பக். { $page }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = …-இல் பக். { $page }
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = { $total }-இல் பக்கம் { $page }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = பக்கம் { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = { $total }-இல் பக்கங்கள் { $first } முதல் { $last } வரை
reader-spoken-pages-counting = பக்கங்கள் { $first } முதல் { $last } வரை
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. இந்தக் காட்சியின் பக்கங்கள் மீண்டும் எண்ணப்படுகின்றன.
reader-pages-view = பக்கங்கள் காட்சி
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. இந்த வரி பக்கம் { $page }-இல் உள்ளது.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = இந்தப் பக்கத்தில் உரை இல்லை
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] ஒரு படம், இந்தப் பக்கத்தில் உரை இல்லை
   *[other] { $count } படங்கள், இந்தப் பக்கத்தில் உரை இல்லை
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $count } புத்தகங்கள்
}
# The button of the bar of the file.
reader-add-to-library = { $library }-இல் சேர்
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = நீங்கள் படித்த இடம் சேமிக்கப்படவில்லை
reader-file-place-not-saved-until-add = இந்தப் புத்தகத்தைச் சேர்க்கும் வரை நீங்கள் படித்த இடம் சேமிக்கப்படாது
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = ஹைலைட்டுகளை வைத்திருக்கப் புத்தகத்தைச் சேர்க்கவும்
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = புக்மார்க்கை வைத்திருக்கப் புத்தகத்தை ஒரு நூலகத்தில் சேர்க்கவும்
# The empty list of bookmarks.
reader-file-no-bookmarks = புக்மார்க்கை வைத்திருக்கப் புத்தகத்தை ஒரு நூலகத்தில் சேர்க்கவும்.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = { $library }-இலிருந்து திறக்கப்பட்டது.
reader-opened-from-named = உங்கள் { $library }-இலிருந்து திறக்கப்பட்டது.
reader-opened-from = உங்கள் { $library } நூலகத்திலிருந்து திறக்கப்பட்டது.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = { $device }-இல் நீங்கள் படித்த இடத்தில் திறக்கப்பட்டது.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } ஒரே நேரத்தில் ஒரு புத்தகத்தை மட்டுமே திறக்கும். பிற கோப்பு திறக்கப்படவில்லை. அதைத் தனியாகத் திறக்கவும்.
   *[other] { -brand-name } ஒரே நேரத்தில் ஒரு புத்தகத்தை மட்டுமே திறக்கும். பிற { $count } கோப்புகள் திறக்கப்படவில்லை. ஒவ்வொன்றையும் தனியாகத் திறக்கவும்.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] அத்தியாயத்தில் 1 பக்கம் மீதம்
   *[other] அத்தியாயத்தில் { $shown } பக்கங்கள் மீதம்
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = அத்தியாயத்தின் கடைசிப் பக்கம்
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] புத்தகத்தில் 1 பக்கம் மீதம்
   *[other] புத்தகத்தில் { $shown } பக்கங்கள் மீதம்
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = எதுவும் சேமிக்கப்படாது
reader-private-saved-page = நீங்கள் படித்த இடம் பக். { $page }-இலேயே சேமிக்கப்பட்டிருக்கும்
reader-private-saved-place = நீங்கள் படித்த இடம் சேமித்தபடியே மாறாமல் இருக்கும்
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = { $place }-க்குத் திரும்பு

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = பக். { $page }
reader-bookmark-page-here = பக். { $page } · இந்தப் பக்கம்
reader-bookmark-here = இந்தப் பக்கம்
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = தனிப்பட்ட வாசிப்பில் புக்மார்க்குகள் இல்லை
reader-bookmark-tip-remove = புக்மார்க்கை அகற்று · { $shortcut }
reader-bookmark-tip-add = புக்மார்க்கைச் சேர் · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = முழுத்திரை
reader-full-screen-tip = முழுத்திரை · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = முழுத்திரையிலிருந்து வெளியேறு
reader-full-screen-exit-tip = முழுத்திரையிலிருந்து வெளியேறு · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = முழுத்திரை. பட்டிகள் மறைக்கப்பட்டுள்ளன. { $shortcut } முழுத்திரையிலிருந்து வெளியேறும்.
# What a screen reader hears when full screen ends.
reader-full-screen-left = முழுத்திரை முடக்கப்பட்டது.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = பக்கம் { $page }-ஐக் குறிக்கும்
# The line of the empty list.
reader-bookmarks-empty-private = தனிப்பட்ட வாசிப்பு எந்தப் புக்மார்க்கையும் சேமிக்காது.
reader-bookmarks-empty-place = இந்த இடத்தைக் குறிக்க { $shortcut }-ஐ அழுத்தவும்.
reader-bookmarks-empty-page = இந்தப் பக்கத்தைக் குறிக்க { $shortcut }-ஐ அழுத்தவும்.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · நீங்கள் இங்கே
reader-contents-here = நீங்கள் இங்கே

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = பொருத்தங்கள் இல்லை
reader-find-position = { $count }-இல் { $current }
reader-find-matches = { $count ->
    [one] 1 பொருத்தம்
   *[other] { $shown } பொருத்தங்கள்
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 பொருத்தம் · எழுத்து வடிவம் பாராமல், சொற்களுக்குள்ளும்
   *[other] { $shown } பொருத்தங்கள் · எழுத்து வடிவம் பாராமல், சொற்களுக்குள்ளும்
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = பக். { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = { $name }-ஐப் பதிவிறக்கு
reader-lookup-stop = நிறுத்து
reader-lookup-try-again = மீண்டும் முயல்
# The titles of the popover.
reader-lookup-not-ready = எந்த அகராதியும் தயாராக இல்லை
reader-lookup-downloading = { $name }-ஐப் பதிவிறக்குகிறது
reader-lookup-ready = { $name } தயாராக உள்ளது
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = { $name }-ஐப் பதிவிறக்குவதை நிறுத்து
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = { $name }-ஐத் தயார்செய்கிறது
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows-க்குச் சொந்த அகராதி இல்லை.
   *[other] Linux-க்குச் சொந்த அகராதி இல்லை.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows-க்குச் சொந்த அகராதி இல்லை. { $offer }
   *[other] Linux-க்குச் சொந்த அகராதி இல்லை. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } ஆஃப்லைனில் செயல்படும்.
reader-lookup-offer-language = { $name } ஆஃப்லைனில், { $language } மொழியில் செயல்படும்.
reader-lookup-offer-size = { $name } ஆஃப்லைனில் செயல்படும்: சுமார் { $size }, ஒருமுறை மட்டும்.
reader-lookup-offer-language-size = { $name } ஆஃப்லைனில், { $language } மொழியில் செயல்படும்: சுமார் { $size }, ஒருமுறை மட்டும்.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = பேசுகிறது, { $voice }
reader-lookup-speaking = பேசுகிறது

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = குறிப்பு { $label }
reader-footnote-title = குறிப்பு
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.
reader-open-away-no-title = இந்தப் புத்தகம் ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, தேர்ந்தெடுக்கப்பட்டது
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = புத்தகத்தின் முடிவு
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = புத்தகத்தின் தொடக்கம்
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = நிரை { $row }, நெடுவரிசை { $column }
reader-caret-cell-header = நிரை { $row }, நெடுவரிசை { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour } ஹைலைட்
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = “{ $text }”-இன் பொருள் பார்
reader-find-label = புத்தகத்தில் “{ $text }”-ஐக் கண்டுபிடி

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = இயல்பான
reader-spacing-custom = தனிப்பயன்
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = “{ $name }”-ஐச் சேர்க்க முடியவில்லை. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = தனிப்பட்ட வாசிப்பு · எதுவும் சேமிக்கப்படாது
reader-private-spoken = தனிப்பட்ட வாசிப்பு: எதுவும் சேமிக்கப்படாது
# The back button of a file outside a library, and its tooltip.
reader-back-library = நூலகம்
reader-back-library-tip = நூலகத்துக்குத் திரும்பு
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = புத்தகத்துக்குத் திரும்பு
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = { $title }-க்குத் திரும்பு
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = இந்தப் புத்தகத்தை மூடி, நீங்கள் அதைத் திறந்த இடத்துக்குத் திரும்பும்
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = பொருளடக்கம்
reader-find = கண்டுபிடி
reader-find-tip = இந்தப் புத்தகத்தில் கண்டுபிடி { $shortcut }
reader-text = உரை
reader-text-tip = உரை மற்றும் தளவமைப்பு
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = அத்தியாயங்களும் புக்மார்க்குகளும்
reader-text-holds = அளவு, பக்க நிறம், பாணி, எழுத்துரு, இடைவெளி, தளவமைப்பு
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = மேல், கீழ் அம்புக்குறி விசைகள் ஒரு வரியைப் படிக்கும். Page Down பக்கத்தைப் புரட்டும். Tab அடுத்த இணைப்புக்கு அல்லது குறிப்புக்குச் செல்லும், Return அதைப் பின்தொடரும். அம்புக்குறி விசையுடன் Shift உரையைத் தேர்ந்தெடுக்கும், { $word } ஒரு சொல்லைத் தேர்ந்தெடுக்கும். { $start } புத்தகத்தின் தொடக்கத்துக்குச் செல்லும், { $end } புத்தகத்தின் முடிவுக்குச் செல்லும். { $page } எண்ணின்படி ஒரு பக்கத்துக்குச் செல்லும். { $menu } உரையின் மெனுவைத் திறக்கும். { $toolbar } கருவிப்பட்டிக்குச் செல்லும். { $tab ->
    [highlights] { $highlights } புத்தகத்தின் ஹைலைட்டுகளைத் திறக்கும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
   *[none] F1 இந்த விசைகளை மீண்டும் சொல்லும்.
}
# The turn buttons beside the pages.
reader-previous-page = முந்தைய பக்கம்
reader-next-page = அடுத்த பக்கம்
# The text of a page that the app still lays out.
reader-loading = ஏற்றுகிறது…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = மூடு
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = பொருளடக்கப் பேனலை மூடு
# The tabs of the panel.
reader-contents-tab = பொருளடக்கம்
reader-bookmarks-tab = புக்மார்க்குகள்
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = இந்தப் பெயரில் எந்த அத்தியாயமும் இல்லை
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 அத்தியாயம்: { $first }. கீழ் அம்புக்குறி அதற்குச் செல்லும்.
   *[other] { $count } அத்தியாயங்கள், முதலாவது: { $first }. கீழ் அம்புக்குறி அவற்றுக்குச் செல்லும்.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = பொருளடக்கம்
reader-contents-tabs = பொருளடக்கம் மற்றும் புக்மார்க்குகள்
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = பொருளடக்கம், புக்மார்க்குகள் ஆகிய தாவல்கள் பேனலின் மேலே உள்ளன.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, பக்கம் { $page }
reader-contents-row-page-here = { $title }, பக்கம் { $page }, நீங்கள் இங்கே
reader-contents-row-here = { $title }, நீங்கள் இங்கே
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = { $title }-இன் பகுதிகள்
# The title of the empty list of bookmarks.
reader-bookmarks-none = இன்னும் புக்மார்க்குகள் இல்லை
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = புக்மார்க்கை அகற்று
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab அல்லது { $menu } அகற்று பொத்தானுக்குச் செல்லும்.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = புக்மார்க் அகற்றப்பட்டது
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = புக்மார்க்கை அகற்று: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = புக்மார்க்கை அகற்று: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = புக்மார்க் சேர்க்கப்பட்டது
reader-bookmark-added-page = பக்கம் { $page }-இல் புக்மார்க் சேர்க்கப்பட்டது
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = பக்கங்கள் { $page } முதல் { $last } வரையிலான விரிப்பில், பக்கம் { $page }-இன் தொடக்கத்தில் புக்மார்க் சேர்க்கப்பட்டது
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = இன்னும் புக்மார்க்குகள் இல்லை. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = ஹைலைட்டுகள்
reader-highlights-tab-tip = ஹைலைட்டுகள் { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = பொருளடக்கம், புக்மார்க்குகள் மற்றும் ஹைலைட்டுகள்
reader-contents-tabs-highlights = பொருளடக்கம், புக்மார்க்குகள் மற்றும் ஹைலைட்டுகள்
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = பொருளடக்கம், புக்மார்க்குகள், ஹைலைட்டுகள் ஆகிய தாவல்கள் பேனலின் மேலே உள்ளன.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = இந்தப் புத்தகத்தின் ஹைலைட்டுகள்
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour } ஹைலைட், { $chapter }, பக்கம் { $page }: { $text }
reader-highlight-row-spoken-about = { $colour } ஹைலைட், { $chapter }, சுமார் பக்கம் { $page }: { $text }
reader-highlight-row-spoken-no-page = { $colour } ஹைலைட், { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. குறிப்பு: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } குறிப்பு: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = மேல், கீழ் அம்புக்குறி விசைகள் ஹைலைட்டிலிருந்து ஹைலைட்டுக்குச் செல்லும். Return ஹைலைட்டை அதன் பக்கத்தில், அதன் நிறங்கள், அதன் குறிப்பு, நகலெடு, நீக்கு ஆகியவற்றுடன் காட்டும்.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = மேல், கீழ் அம்புக்குறி விசைகள் ஹைலைட்டிலிருந்து ஹைலைட்டுக்குச் செல்லும். Return ஹைலைட்டை அதன் பக்கத்தில் காட்டும்.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = இன்னும் ஹைலைட்டுகள் இல்லை
reader-highlights-empty-line = பக்கத்தில் சொற்களைத் தேர்ந்தெடுக்கவும், பின்னர் ஒரு நிறத்தைத் தேர்வுசெய்யவும்.
reader-highlights-empty-private = தனிப்பட்ட வாசிப்பு எந்த ஹைலைட்டையும் உருவாக்காது.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = இன்னும் ஹைலைட்டுகள் இல்லை. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = ஹைலைட்டுகளை ஏற்ற முடியவில்லை
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = ஹைலைட்டுகளை ஏற்ற முடியவில்லை. { $reason }
reader-highlights-try-again = மீண்டும் முயல்
# The buttons at the foot of the tab Highlights.
reader-highlights-export = ஏற்றுமதிசெய்
reader-highlights-open-in-notebook = குறிப்பேட்டில் திற

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = முந்தைய பொருத்தம் { $shortcut }
reader-find-next-tip = அடுத்த பொருத்தம் { $shortcut }
reader-find-done = முடிந்தது
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = நீங்கள் படித்த இடத்துக்குத் திரும்பு { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = நீங்கள் படித்துக்கொண்டிருந்த இடத்துக்குத் திரும்பும்
reader-stay-here = இங்கேயே இரு
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = இந்தப் பக்கத்தை நீங்கள் படித்த இடமாக்கும்; அடுத்த முறை புத்தகம் இங்கே திறக்கும்
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = நீங்கள் படித்த இடம் { $place }-இலேயே இருக்கும். கீழ்ப்பட்டியில் உள்ள { $place }-க்குத் திரும்பு, இங்கேயே இரு ஆகிய பொத்தான்களை அடைய, Escape-ஐ அழுத்தி, பின்னர் Tab-ஐ அழுத்தவும்.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = நீங்கள் { $place }-இல் இருந்தீர்கள். அங்கு திரும்ப, { $shortcut }-ஐ அழுத்தவும்.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = நீங்கள் படித்த இடம் இப்போது இங்கே
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = பொருத்தம் { $count }-இல் { $current }: { $context }
reader-find-spoken-position = பொருத்தம் { $count }-இல் { $current }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] பொருத்தம் { $count }-இல் { $current }: { $context }. Return அதைப் பக்கத்தில் காட்டும்.
   *[other] பொருத்தம் { $count }-இல் { $current }: { $context }. Return அதைப் பக்கத்தில் காட்டும், மீண்டும் Return அல்லது { $next } அடுத்த பொருத்தத்துக்குச் செல்லும்.
}
reader-find-spoken-position-keys = { $total ->
    [one] பொருத்தம் { $count }-இல் { $current }. Return அதைப் பக்கத்தில் காட்டும்.
   *[other] பொருத்தம் { $count }-இல் { $current }. Return அதைப் பக்கத்தில் காட்டும், மீண்டும் Return அல்லது { $next } அடுத்த பொருத்தத்துக்குச் செல்லும்.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] பொருத்தம் { $count }-இல் { $current }: { $context } Return அதைப் பக்கத்தில் காட்டும்.
   *[other] பொருத்தம் { $count }-இல் { $current }: { $context } Return அதைப் பக்கத்தில் காட்டும், மீண்டும் Return அல்லது { $next } அடுத்த பொருத்தத்துக்குச் செல்லும்.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = பக்கத்துக்குச் செல்… { $shortcut } · இந்த உரை அளவில் பக்கங்கள்
# The title of the popover for a screen reader.
reader-go-to-page-title = பக்கத்துக்குச் செல்
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = பக்கம்
reader-go-to-page-go = செல்

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = கேள்
reader-listen-tip = கேள் · அங்கிருந்து தொடங்க ஒரு சொல்லைத் தேர்ந்தெடுக்கவும்
reader-listen-stop-tip = கேட்பதை நிறுத்து
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = குரலுக்குத் திரும்பு
reader-listen-back-to-voice-tip = படிக்கப்படும் வாக்கியத்தைக் காட்டு
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = இங்கிருந்து கேள்
reader-listen-here-tip = இந்தப் பக்கத்தின் மேலிருந்து கேள்
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = { $language } மொழிக்கு இன்னும் குரல்கள் இல்லை.
reader-listen-close = மூடு
# The buttons of the offer of a voice.
reader-listen-offer-stop = நிறுத்து
reader-listen-offer-voices = குரல்கள்…
reader-listen-offer-later = இப்போது வேண்டாம்
reader-listen-offer-try-again = மீண்டும் முயல்
reader-listen-offer-download = பதிவிறக்கு
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = இடைநிறுத்து · Space
reader-listen-play-tip = இயக்கு · Space
# The line of the player bar at the end of the book.
reader-listen-ended = புத்தகத்தின் முடிவு
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = கேட்கிறீர்கள், குரல்: { $voice }. பிளேயர் பட்டி பக்கத்தின் கீழே உள்ளது: பக்க எண்ணுக்குப் பிறகு Tab அதை அடையும்.
reader-listen-started-no-voice = கேட்கிறீர்கள். பிளேயர் பட்டி பக்கத்தின் கீழே உள்ளது: பக்க எண்ணுக்குப் பிறகு Tab அதை அடையும்.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = அத்தியாயம்: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = முந்தைய வாக்கியம்
reader-listen-next = அடுத்த வாக்கியம்
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = வேகம்
reader-listen-voices = குரல்கள்…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = கேட்டல்
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = கேட்டல், { $chapter }, { $left }
reader-listen-player-chapter = கேட்டல், { $chapter }
reader-listen-player-left = கேட்டல், { $left }
reader-listen-speed-spoken = வேகம், { $speed }
reader-listen-voice-spoken = குரல், { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = குரல்
reader-listen-voice-menu-book = நீங்கள் இங்கே தேர்வுசெய்யும் குரல் இந்தப் புத்தகத்தின் குரலாகும்.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = தானியங்கு தேர்ந்தெடுத்த குரல்: { $voice }. இந்தப் புத்தகத்துக்குச் சொந்தக் குரல் இல்லை. Return அழுத்தினால் { $voice } இந்தப் புத்தகத்தின் குரலாகும்.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = புத்தகத்தை உரக்கப் படிக்கும்: அதில் பதிவுசெய்யப்பட்ட விவரிப்பு இருந்தால் அது, இல்லையெனில் ஒரு குரல்.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = சொற்றொடர்கள்
reader-lookup-derivatives = வழிச்சொற்கள்
reader-lookup-origin = சொற்பிறப்பு
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }:
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = எடுத்துக்காட்டு: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = { $headword } பதிவிலிருந்து:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = என் சொற்களில் உள்ளது
reader-lookup-save = என் சொற்களில் சேமி
reader-lookup-unsave-tip = என் சொற்களிலிருந்து அகற்று
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = பொருள் பார்த்த சொல்{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] இந்த Mac-இல் உள்ள அகராதிகளில் பதிவு இல்லை.
   *[other] இந்தக் கணினியில் உள்ள அகராதிகளில் பதிவு இல்லை.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Dictionary › Settings-இல் கூடுதல் அகராதிகளை இயக்கவும்.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = அமைப்புகள் › வாசிப்பு › பொருள் பார்
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = இங்கிருந்து கேள்
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = ஹைலைட் செய்
reader-menu-add-note = குறிப்பைச் சேர்
reader-menu-edit-note = குறிப்பைத் திருத்து
reader-menu-copy = நகலெடு
reader-menu-delete-highlight = ஹைலைட்டை நீக்கு
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target }, “{ $start }” முதல் “{ $end }” வரை
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, “{ $note }” என்ற குறிப்புடன்
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, குறிப்பு இல்லை: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, குறிப்பு இல்லை, “{ $start }” முதல் “{ $end }” வரை
reader-menu-target-selection = தேர்வு
reader-menu-target-highlight = ஹைலைட்
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour } ஹைலைட்
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = குறிப்பைச் சேர் அல்லது நிறத்தை மாற்று
reader-menu-edit-note-colour-spoken = குறிப்பைத் திருத்து அல்லது நிறத்தை மாற்று
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = “{ $word }” என்ற சொல்லின் பொருள் பார்
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = இங்கே உரை இல்லை. Shift மற்றும் ஓர் அம்புக்குறி விசையால் உரையைத் தேர்ந்தெடுத்து, பின்னர் மெனு விசையை அழுத்தவும்.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = குறிப்பை எழுதவும்.
reader-find-placeholder = புத்தகத்தில் தேடவும்
reader-contents-placeholder = அத்தியாயத்தைக் கண்டுபிடிக்கவும்

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = நிறம்
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = ஹைலைட்
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape பக்கத்துக்குத் திரும்பும்; ஹைலைட் அப்படியே இருக்கும்.
reader-highlight-delete = ஹைலைட்டை நீக்கு
reader-highlight-copy = நகலெடு
reader-highlight-add-note = குறிப்பைச் சேர்
reader-highlight-edit-note = குறிப்பைத் திருத்து
reader-highlight-edit-note-tip = குறிப்பைத் திருத்து
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = புதிய வரிக்கு { $shortcut }
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = புதிய வரிக்கு { $shortcut }. ஹைலைட்டின் நிறம் குறிப்புக்கு முன் உள்ளது: { $back }-ஐ இரண்டு முறை அழுத்தவும்.
reader-note-cancel = ரத்துசெய்
reader-note-save = குறிப்பைச் சேமி
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = குறிப்பை முன்பு இருந்தபடியே விடும். புதிய நிறம் ஏற்கெனவே சேமிக்கப்பட்டுவிட்டது.
reader-note-save-spoken-tip = குறிப்பை வைத்திருக்கும். புதிய நிறம் ஏற்கெனவே சேமிக்கப்பட்டுவிட்டது.
# The live status after "Save note" closed the editor.
reader-note-saved = குறிப்பு சேமிக்கப்பட்டது
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = குறிப்பு இல்லாமல் ஹைலைட் சேமிக்கப்பட்டது
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = ஹைலைட் இப்போது { $colour } நிறத்தில் உள்ளது
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = { $colour } ஹைலைட் உருவாக்கப்பட்டது: “{ $text }”
reader-highlight-made-no-text = { $colour } ஹைலைட் உருவாக்கப்பட்டது
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = ஹைலைட் சேமிக்கப்படவில்லை. { $reason }
# The popover of a selection.
reader-selection-add-note = குறிப்பைச் சேர்
reader-selection-private = தனிப்பட்ட வாசிப்பில் ஹைலைட்டுகள் இல்லை
reader-selection-copy-tip = நகலெடு { $shortcut }
reader-selection-find = புத்தகத்தில் கண்டுபிடி
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = பொருள் பார் · அல்லது சொல்லை அழுத்திப் பிடிக்கவும்
reader-selection-listen = இங்கிருந்து கேள்
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = குறிப்புக்குச் செல்
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = குறிப்புகள்
# The rows of the second level of the panel.
reader-text-font = எழுத்துரு
reader-text-spacing = இடைவெளி
reader-text-layout = தளவமைப்பு
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = சேர்
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = எழுத்துருவை அகற்று
reader-text-add-font = எழுத்துருவைச் சேர்…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = இந்தக் கணினியில் இல்லை
# The tooltips of the size stepper.
reader-text-smaller = சிறிய உரை
reader-text-larger = பெரிய உரை
# The name of the page colours for a screen reader.
reader-text-page-colour = பக்க நிறம்
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $count }-இல் { $index }
# The tooltip of the page colour "App".
reader-text-page-app-tip = ஆப்பின் லைட் அல்லது டார்க் தோற்றத்தைப் பின்பற்றும்
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = தனிப்பயனாக்கு
reader-text-customize-title = தனிப்பயனாக்கு
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = தனிப்பயனாக்கு, எழுத்துரு { $font }, காட்சி { $view }
reader-text-customize-tip = எழுத்துரு, இடைவெளி, தளவமைப்பு ஆகியவற்றைத் திறக்கும்.
# The labels of the groups of the first level.
reader-text-page = பக்கம்
reader-text-style = பாணி
# The note under the fonts.
reader-text-fonts-note = Atkinson குறைந்த பார்வை உள்ளவர்களுக்காக உருவாக்கப்பட்டது. Lexend எளிதாகப் படிப்பதற்காக உருவாக்கப்பட்டது.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = குறைந்த பார்வை உள்ளவர்களுக்காக உருவாக்கப்பட்டது, { $count }-இல் { $index }
reader-text-font-easier-reading-spoken = எளிதாகப் படிப்பதற்காக உருவாக்கப்பட்டது, { $count }-இல் { $index }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = ஆப்பின் தீமைப் பின்பற்றும், லைட் அல்லது டார்க், { $count }-இல் { $index }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = வரி
reader-text-letters = எழுத்துகள்
reader-text-words = சொற்கள்
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = வரி இடைவெளி
reader-text-letters-spoken = எழுத்து இடைவெளி
reader-text-words-spoken = சொல் இடைவெளி
reader-text-view = காட்சி
reader-text-margins = ஓரங்கள்
reader-text-page-turn = பக்கம் புரட்டல்
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = பக்கம் புரட்டல், { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = குறைந்த அசைவு ஆன் நிலையில் உள்ளது: பக்கங்கள் மங்கும்.
# The way back of the second level, and the button that resets the settings.
reader-text-back = உரை
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = உரை மற்றும் தளவமைப்புக்குத் திரும்பு
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = { $style }-க்கு மீட்டமை
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] இந்த Mac-இல் உள்ள ஒவ்வொரு புத்தகத்துக்கும் செயல்படும்.
   *[other] இந்தக் கணினியில் உள்ள ஒவ்வொரு புத்தகத்துக்கும் செயல்படும்.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] தனிப்பயனாக்கு: எழுத்துரு, இடைவெளி, தளவமைப்பு. இந்த Mac-இல் உள்ள ஒவ்வொரு புத்தகத்துக்கும் செயல்படும்.
   *[other] தனிப்பயனாக்கு: எழுத்துரு, இடைவெளி, தளவமைப்பு. இந்தக் கணினியில் உள்ள ஒவ்வொரு புத்தகத்துக்கும் செயல்படும்.
}
# The status of the library window while it opens a book.
reader-opening = புத்தகத்தைத் திறக்கிறது
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = உங்கள் நூலகத்தில் இல்லை
reader-file-not-in-library-tip = புத்தகம் ஒரு நூலகத்தில் சேரும் வரை எதுவும் சேமிக்கப்படாது
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = நூலகத்தில் சேர்
# The button that closes a notice of the reader.
reader-notice-dismiss = நிராகரி

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = பிரிவு { $number }
