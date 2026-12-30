many-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}

many-selected = { $books } selected
many-bar-spoken = Actions for the { $books } selected
many-merge-hint = { $system ->
    [mac] ⌘-click more books, then … › Merge into one book…
   *[other] Ctrl+click more books, then … › Merge into one book…
}
many-bar-edit = Edit details…
many-bar-shelf = Add to shelf
many-bar-status = Status
many-bar-remove = Remove…
many-bar-clear = Clear
many-key-esc = Esc
many-selection-cleared = Selection cleared
many-status-heading = Status of { $books }
many-status-set = Status of { $books } set to { $status }
many-no-status = No status
many-no-status-line = The books leave every status tab. Progress stays.
many-reread-line = Books at 100% start a new read at 0%
many-shelves-heading = Add { $books } to a shelf
many-shelf-share = { $on } of the { $count } books
many-shelf-add = Add
many-shelves-after = After the shelves: New shelf, a field for the name of a new shelf, and then Add. Down after the last shelf goes to the field.
many-shelf-first-share = { $on } of the { $count } books. After the shelves: New shelf, a field for the name of a new shelf, and then Add. Down after the last shelf goes to the field.
many-shelf-added = Added { $books } to { $shelf }
many-cancel = Cancel

many-remove-title = Remove { $books } from { $library }?
many-the-library = the library
many-quoted-title = “{ $title }”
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
many-remove-copies-stay = The copies on your { $kind } stay.
many-remove-cant-undo = The toast after the removal offers Undo for a few seconds. Then you can’t bring them back. Their data leaves the disk when you free the space of the library.
many-remove-button = Remove { $books }
many-removed = Removed { $count ->
    [one] 1 book
   *[other] { $shown } books
}.

many-title = Edit details of { $books }
many-more = and { $count } more
many-authors-others = { $first }, { $second } and { $others ->
    [one] 1 other author
   *[other] { $others } other authors
}
many-reading = Reading the details
many-authors = Authors
many-genres = Genres
many-tags = Tags
many-series = Series
many-number = Number in series
many-number-in-order = Number in order
many-number-from = from
many-publisher = Publisher
many-published = Published
many-language = Language
many-section = Section in the 3D library
many-mode-replace = Replace with
many-mode-add = Add
many-mode-remove = Remove
many-mixed = Mixed values
many-add-author = Add author
many-add-genre = Add genre
many-add-tag = Add tag
many-not-set = Not set
many-automatic = Automatic
many-automatic-line = From the genres and tags
many-was = Was
many-undo = Undo
many-was-add = { $field ->
    [authors] Each book keeps its other authors.
    [genres] Each book keeps its other genres.
   *[tags] Each book keeps its other tags.
}
many-was-remove = Each book that has it loses it.
many-was-number = { $from } to { $last }, in the order of the library: { $order }
many-changes = { $count ->
    [0] No changes.
    [one] 1 change.
   *[other] { $count } changes.
}
many-on-device = { $count ->
    [one] 1 of these books is on your { $kind }. It keeps the old details until you send it again.
   *[other] { $count } of these books are on your { $kind }. They keep the old details until you send them again.
}
many-save = Save { $books }
many-saving = Saving the details
many-nothing-changed = Nothing changed.
many-saved = Saved { $count ->
    [one] 1 book
   *[other] { $shown } books
}.

many-discard-title = { $count ->
    [one] Discard 1 change?
   *[other] Discard { $count } changes?
}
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
many-discard-text = { $fields } { $number ->
    [one] goes back to what it was.
   *[other] go back to what they were.
}
many-keep-editing = Keep editing
many-discard = Discard changes

many-field-mixed-spoken = { $label }, mixed values
many-from-spoken = First number (1 if you leave it empty)
many-undo-spoken = Undo the change of { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = The status of the books was not saved. { $reason }
many-shelf-on-not-saved = The books were not added to { $shelf }. { $reason }
many-shelf-off-not-saved = The books were not removed from { $shelf }. { $reason }
many-details-not-loaded = The details of the books did not load. { $reason }
many-not-removed = The books were not removed. { $reason }
