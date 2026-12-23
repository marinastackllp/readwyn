## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Abrindo o livro
# The app cannot open a file while the review of an import is open.
opened-finish-review = Conclua a revisão primeiro e abra o arquivo novamente.
opened-no-pages = O arquivo não tem páginas.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Não foi possível abrir o livro: a biblioteca dele não está mais lá. Escolha outro livro.
# The reason is a sentence of the importer.
opened-add-failed = Não foi possível adicionar o livro. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Adicionado à biblioteca { $name }.
