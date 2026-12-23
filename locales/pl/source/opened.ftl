## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = Opening the book
# The app cannot open a file while the review of an import is open.
opened-finish-review = Finish the review first, then open the file again.
opened-no-pages = The file has no pages.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = Could not open the book: its library is no longer there. Choose another book.
# The reason is a sentence of the importer.
opened-add-failed = Could not add the book. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Added to { $name }.
