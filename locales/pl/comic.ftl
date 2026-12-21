## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = Biblioteka
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = Wróć do biblioteki
comic-back-to-book = Wróć do karty książki
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = Wróć do książki „{ $title }”
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = Wróć do dopasowania · { $shortcut }
comic-fit-page = Dopasuj stronę
comic-fit-width = Dopasuj szerokość
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = Od prawej do lewej
comic-right-to-left-spoken = Ten komiks czyta się od prawej do lewej
# The pill of private reading, and its text for a screen reader.
comic-private = Prywatne czytanie · nic nie jest zapisywane
comic-private-spoken = Prywatne czytanie: nic nie jest zapisywane

### The pages.

comic-page-cant-be-shown = Nie można wyświetlić tej strony
# The buttons at the sides of the page, for a screen reader.
comic-next-page = Następna strona
comic-previous-page = Poprzednia strona
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = str. { $page } z { $total }
comic-pages = str. { $first }–{ $last } z { $total }
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = Strona { $page }
comic-page-spread-spoken = Strona { $page }, rozkładówka
comic-place-spread-spoken = { $place }, rozkładówka
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }. Strona jest obrazem.
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = Klawisz strzałki w prawo, klawisz Page Down lub spacja przewraca na następną stronę, a klawisz strzałki w lewo lub klawisz Page Up – na poprzednią. Klawisze strzałek w górę i w dół przesuwają powiększoną stronę. Skrót { $bookmark } oznacza stronę zakładką. Skrót { $toolbar } przechodzi do paska narzędzi, a klawisz Esc wraca stamtąd do strony. Klawisz F1 ponownie odczytuje te klawisze.
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = Ten komiks czyta się od prawej do lewej. Klawisz strzałki w lewo, klawisz Page Down lub spacja przewraca na następną stronę, a klawisz strzałki w prawo lub klawisz Page Up – na poprzednią. Klawisze strzałek w górę i w dół przesuwają powiększoną stronę. Skrót { $bookmark } oznacza stronę zakładką. Skrót { $toolbar } przechodzi do paska narzędzi, a klawisz Esc wraca stamtąd do strony. Klawisz F1 ponownie odczytuje te klawisze.
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = Koniec książki
comic-start-of-book = Początek książki
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = Pozostało: { $time }
comic-time-minutes = { $minutes } min
comic-time-hours = { $hours } godz.
comic-time-hours-minutes = { $hours } godz. { $minutes } min

### The bookmarks.

# The button of the top bar.
comic-bookmarks = Zakładki
# The head of the panel.
comic-bookmarks-title = Zakładki
# The tooltip of the close button of the panel.
comic-bookmarks-close = Zamknij
# A row of the list: "Page 12".
comic-bookmark-page = Strona { $page }
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = ta strona
# The tooltip of the remove button of a row.
comic-bookmark-remove = Usuń zakładkę
# The line of the empty list.
comic-bookmarks-private = Prywatne czytanie nie zapisuje zakładek.
comic-bookmarks-press = Naciśnij { $shortcut }, aby oznaczyć tę stronę.

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = Miejsce w komiksie
