## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Ouverture du livre
# The app cannot open a file while the review of an import is open.
opened-finish-review = Terminez d’abord la vérification, puis ouvrez de nouveau le fichier.
opened-no-pages = Le fichier ne contient aucune page.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Impossible d’ouvrir le livre : sa bibliothèque n’est plus là. Choisissez un autre livre.
# The reason is a sentence of the importer.
opened-add-failed = Impossible d’ajouter le livre. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Ajouté à « { $name } ».
