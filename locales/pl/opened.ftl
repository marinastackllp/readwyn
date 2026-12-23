## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Otwieranie książki
# The app cannot open a file while the review of an import is open.
opened-finish-review = Najpierw dokończ przegląd importu, a potem otwórz plik ponownie.
opened-no-pages = Plik nie ma stron.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Nie udało się otworzyć książki: jej biblioteki już tam nie ma. Wybierz inną książkę.
# The reason is a sentence of the importer.
opened-add-failed = Nie udało się dodać książki. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Dodano do biblioteki „{ $name }”.
