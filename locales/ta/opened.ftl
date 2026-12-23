## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = புத்தகத்தைத் திறக்கிறது
# The app cannot open a file while the review of an import is open.
opened-finish-review = முதலில் மதிப்பாய்வை முடிக்கவும், பின்னர் கோப்பை மீண்டும் திறக்கவும்.
opened-no-pages = கோப்பில் பக்கங்கள் இல்லை.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = புத்தகத்தைத் திறக்க முடியவில்லை: அதன் நூலகம் இனி அங்கு இல்லை. வேறொரு புத்தகத்தைத் தேர்வுசெய்யவும்.
# The reason is a sentence of the importer.
opened-add-failed = புத்தகத்தைச் சேர்க்க முடியவில்லை. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = { $name }-இல் சேர்க்கப்பட்டது.
