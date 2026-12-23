## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Buch wird geöffnet
# The app cannot open a file while the review of an import is open.
opened-finish-review = Schließe zuerst die Prüfung ab und öffne die Datei dann erneut.
opened-no-pages = Die Datei hat keine Seiten.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Das Buch konnte nicht geöffnet werden: Seine Bibliothek ist nicht mehr vorhanden. Wähle ein anderes Buch.
# The reason is a sentence of the importer.
opened-add-failed = Das Buch konnte nicht hinzugefügt werden. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Zur Bibliothek „{ $name }“ hinzugefügt.
