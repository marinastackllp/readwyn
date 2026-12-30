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
# The same error if the reader of the file closed before the add ended.
opened-file-add-failed = Could not add “{ $title }”. { $reason }
# The $reason of opened-file-add-failed if the add needs a choice of the user.
opened-review-gone = The library already has a similar book. To choose what to do, open the file and add it again.
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = Added to { $name }.
# The error if the add worked but the book cannot open: the reason is a sentence.
opened-added-not-open = Added to { $name }, but the book did not open. { $reason }
# The error of a file that the reader opened without the library, as its window closes.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
opened-not-closed = The file of the book did not close. { $reason }
