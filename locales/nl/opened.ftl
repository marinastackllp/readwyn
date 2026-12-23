## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Het boek wordt geopend
# The app cannot open a file while the review of an import is open.
opened-finish-review = Voltooi eerst de controle en open het bestand dan opnieuw.
opened-no-pages = Het bestand heeft geen pagina’s.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Het boek kon niet worden geopend: de bibliotheek ervan is er niet meer. Kies een ander boek.
# The reason is a sentence of the importer.
opened-add-failed = Het boek kon niet worden toegevoegd. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Toegevoegd aan { $name }.
