## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}

### The selection bar.

many-selected = { $books } selected
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Actions for the { $books } selected
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-click more books, then … › Merge into one book…
   *[other] Ctrl+click more books, then … › Merge into one book…
}
many-bar-edit = Edit details…
many-bar-shelf = Add to shelf
many-bar-status = Status
many-bar-remove = Remove…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Clear
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Selection cleared
many-status-heading = Status of { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Status of { $books } set to { $status }
many-no-status = No status
many-no-status-line = The books leave every status tab. Progress stays.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Books at 100% start a new read at 0%
many-shelves-heading = Add { $books } to a shelf
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } of the { $count } books
many-shelf-add = Add
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = After the shelves: New shelf, a field for the name of a new shelf, and then Add. Down after the last shelf goes to the field.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } of the { $count } books. After the shelves: New shelf, a field for the name of a new shelf, and then Add. Down after the last shelf goes to the field.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Added { $books } to { $shelf }
many-cancel = Cancel

### The alert of "Remove…".

many-remove-title = Remove { $books } from { $library }?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = the library
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
many-remove-others = { $named } and { $others ->
    [one] 1 other book
   *[other] { $others } other books
}
many-remove-go = { $subject } go, with their files.
many-remove-go-highlights = { $subject } go, with their files and { $highlights ->
    [one] 1 highlight
   *[other] { $highlights } highlights
}.
many-remove-go-reviews = { $subject } go, with their files and { $reviews ->
    [one] your review
   *[other] your reviews
}.
many-remove-go-highlights-reviews = { $subject } go, with their files, { $highlights ->
    [one] 1 highlight
   *[other] { $highlights } highlights
} and { $reviews ->
    [one] your review
   *[other] your reviews
}.
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = The copies on your { $kind } stay.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = The toast after the removal offers Undo for a few seconds. Then you can’t bring them back. Their data leaves the disk when you free the space of the library.
many-remove-button = Remove { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = Removed { $count ->
    [one] 1 book
   *[other] { $shown } books
}.

### The sheet "Edit details of many books".

many-title = Edit details of { $books }
# The books after the first covers: "and 7 more".
many-more = and { $count } more
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } and { $others ->
    [one] 1 other author
   *[other] { $others } other authors
}
# The status while the app reads the details.
many-reading = Reading the details
many-authors = Authors
many-genres = Genres
many-tags = Tags
many-series = Series
many-number = Number in series
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Number in order
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = from
many-publisher = Publisher
many-published = Published
many-language = Language
many-section = Section in the 3D library
# The modes of a list field.
many-mode-replace = Replace with
many-mode-add = Add
many-mode-remove = Remove
# The placeholders of the fields.
many-mixed = Mixed values
many-add-author = Add author
many-add-genre = Add genre
many-add-tag = Add tag
many-not-set = Not set
many-automatic = Automatic
# The second line of Automatic in the section menu.
many-automatic-line = From the genres and tags
# The line under a changed field: "Was Mixed values · Undo".
many-was = Was
many-undo = Undo
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Each book keeps its other authors.
    [genres] Each book keeps its other genres.
   *[tags] Each book keeps its other tags.
}
many-was-remove = Each book that has it loses it.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } to { $last }, in the order of the library: { $order }
many-changes = { $count ->
    [0] No changes.
    [one] 1 change.
   *[other] { $count } changes.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 of these books is on your { $kind }. It keeps the old details until you send it again.
   *[other] { $count } of these books are on your { $kind }. They keep the old details until you send them again.
}
many-save = Save { $books }
# The status while the app saves.
many-saving = Saving the details
many-nothing-changed = Nothing changed.
many-saved = Saved { $count ->
    [one] 1 book
   *[other] { $shown } books
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] Discard 1 change?
   *[other] Discard { $count } changes?
}
# The fields in the text of the alert.
many-field-authors = the authors
many-field-series = the series
many-field-number = the numbers in the series
many-field-publisher = the publisher
many-field-published = the published date
many-field-language = the language
many-field-genres = the genres
many-field-tags = the tags
many-field-section = the section in the 3D library
many-fields-others = { $first }, { $second } and { $others ->
    [one] 1 other field
   *[other] { $others } other fields
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] goes back to what it was.
   *[other] go back to what they were.
}
many-keep-editing = Keep editing
many-discard = Discard changes

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, mixed values
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = First number (1 if you leave it empty)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Undo the change of { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
# The errors of a change of the ticked books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the shelf.
many-status-not-saved = The status of the books was not saved. { $reason }
many-shelf-on-not-saved = The books were not added to { $shelf }. { $reason }
many-shelf-off-not-saved = The books were not removed from { $shelf }. { $reason }
# The error of a sheet for some chosen books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
many-details-not-loaded = The details of the books did not load. { $reason }
# The error of Remove from library, for some books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
many-not-removed = The books were not removed. { $reason }
