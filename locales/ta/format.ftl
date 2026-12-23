## The words and the numbers that many screens show: crates/ryn-view/src/format.rs.

# The count of pages of a book: "312 pages". An estimated count starts with "~".
format-pages = { $count ->
    [one] 1 பக்கம்
   *[other] { $count } பக்கங்கள்
}
format-pages-estimated = { $count ->
    [one] ~1 பக்கம்
   *[other] ~{ $count } பக்கங்கள்
}
# An estimated count of pages alone, as the value of the row Pages of the details of a
# book: "~880". $pages is the count with its group separator. The estimate of the line
# under the title is format-pages-estimated ("~880 pages").
format-page-count-estimated = ~{ $pages }

# The name of a language in that language, in the Filter panel. A translation keeps
# these names.
format-language-own-eng = English
format-language-own-tam = தமிழ்
format-language-own-fra = Français
format-language-own-deu = Deutsch
format-language-own-spa = Español
format-language-own-ita = Italiano
format-language-own-por = Português
format-language-own-nld = Nederlands
format-language-own-rus = Русский
format-language-own-jpn = 日本語
format-language-own-zho = 中文
format-language-own-hin = हिन्दी
format-language-own-mal = മലയാളം
format-language-own-tel = తెలుగు
format-language-own-kan = ಕನ್ನಡ
format-language-own-ben = বাংলা
format-language-own-ara = العربية
format-language-own-kor = 한국어
format-language-own-swe = Svenska
format-language-own-pol = Polski
format-language-own-ces = Čeština
format-language-own-fin = Suomi
format-language-own-lat = Latina
format-language-own-ell = Ελληνικά
format-language-own-grc = Αρχαία Ελληνικά

# The time that a person read a book: "2 h 5 min read". The duration is a text of
# format-duration-*.
format-time-read = { $duration } வாசிப்பு
# The time left in a book.
format-time-left-hours = சுமார் { $hours } ம.நே. மீதம்
format-time-left-minutes = சுமார் { $minutes } நிமி. மீதம்
format-duration-hours = { $hours } ம.நே. { $minutes } நிமி.
format-duration-minutes = { $minutes } நிமி.

# The action that opens a book.
format-read = படி
format-continue-reading = தொடர்ந்து படி

# A device without a model name.
format-device = சாதனம்

# A date in a list.
format-today = இன்று
format-yesterday = நேற்று
# The short names of the months in a date: "9 Oct", "2 Dec 2025".
format-month-short-1 = ஜன.
format-month-short-2 = பிப்.
format-month-short-3 = மார்.
format-month-short-4 = ஏப்.
format-month-short-5 = மே
format-month-short-6 = ஜூன்
format-month-short-7 = ஜூலை
format-month-short-8 = ஆக.
format-month-short-9 = செப்.
format-month-short-10 = அக்.
format-month-short-11 = நவ.
format-month-short-12 = டிச.

# A book without a reading status.
format-no-status = நிலை இல்லை

# The count of books of a library, in the switcher of the libraries. "shown" is the count
# with a group separator: "1,204 books".
format-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
# A library whose books were all removed.
format-no-books = புத்தகங்கள் இல்லை
# A new library.
format-no-books-yet = இன்னும் புத்தகங்கள் இல்லை

# How long ago a thing happened.
format-just-now = இப்போதுதான்
format-minutes-ago = { $minutes } நிமி. முன்பு
format-hours-ago = { $hours } ம.நே. முன்பு
format-days-ago = { $days ->
    [one] 1 நாளுக்கு முன்பு
   *[other] { $days } நாட்களுக்கு முன்பு
}

# The count of the computers that connect to this library.
format-macs-connected = { $count ->
    [0] { $system ->
        [mac] Mac எதுவும் இணைக்கப்படவில்லை
       *[other] கணினி எதுவும் இணைக்கப்படவில்லை
    }
    [one] { $system ->
        [mac] 1 Mac இணைக்கப்பட்டது
       *[other] 1 கணினி இணைக்கப்பட்டது
    }
   *[other] { $system ->
        [mac] { $count } Mac-கள் இணைக்கப்பட்டன
       *[other] { $count } கணினிகள் இணைக்கப்பட்டன
    }
}

# A rating, for a screen reader. "stars" is a number with at most one decimal: "3.5".
format-no-rating = மதிப்பீடு இல்லை
format-rating-stars = 5 நட்சத்திரங்களில் { $stars }

# The name of a book for a screen reader: "Middlemarch, by George Eliot, Reading, 34 %".
# The parts come one after the other: format-book-spoken-by gives the authors, then
# format-book-spoken-status the status, then format-book-spoken-percent the share read.
format-book-spoken-by = { $title }, { $authors } எழுதியது
# Two authors of a book, or more: "A and B", "A and B and C".
format-book-spoken-authors-and = { $authors } மற்றும் { $author }
format-book-spoken-status = { $book }, { $status }
format-book-spoken-percent = { $book }, { $percent }%
