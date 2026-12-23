## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Apertura del libro
# The app cannot open a file while the review of an import is open.
opened-finish-review = Completa prima la revisione, poi apri di nuovo il file.
opened-no-pages = Il file non ha pagine.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Impossibile aprire il libro: la sua biblioteca non c’è più. Scegli un altro libro.
# The reason is a sentence of the importer.
opened-add-failed = Impossibile aggiungere il libro. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Aggiunto a { $name }.
