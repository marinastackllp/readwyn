## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Abriendo el libro
# The app cannot open a file while the review of an import is open.
opened-finish-review = Termina primero la revisión y luego vuelve a abrir el archivo.
opened-no-pages = El archivo no tiene páginas.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = No se pudo abrir el libro: su biblioteca ya no está ahí. Elige otro libro.
# The reason is a sentence of the importer.
opened-add-failed = No se pudo agregar el libro. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Agregado a la biblioteca { $name }.
