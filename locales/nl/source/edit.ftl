edit-title = Edit details
edit-fetch-metadata = Fetch details
edit-fetching-metadata = Fetching details
edit-cancel = Cancel
edit-saving = Saving the details

edit-label-title = Title
edit-authors = Authors
edit-genres = Genres
edit-tags = Tags
edit-label-series = Series
edit-label-number = Number in series
edit-label-publisher = Publisher
edit-label-published = Published
edit-label-language = Language
edit-label-pages = Pages
edit-label-voice = Voice
edit-label-section = Section in the 3D library
edit-label-description = Description
edit-identifiers = Identifiers
edit-identifiers-none = No identifiers
edit-add-identifier = Add identifier
edit-placeholder-title = Title
edit-placeholder-none = Not set
edit-placeholder-count-words = Count words first
edit-placeholder-description = No description
edit-placeholder-author = Add author
edit-placeholder-genre = Add genre
edit-placeholder-tag = Add tag
edit-add-name-hint = Return adds the name. Tab adds it too, and goes on.
edit-remove-name = Remove { $name }
edit-not-set = Not set
edit-automatic = Automatic
edit-section-automatic = Automatic ({ $section })
edit-automatic-line = From the genres and tags
edit-pages-from-word-count = { $pages } from the word count
edit-note-word-count = From the word count

edit-more-details = More details
edit-more-details-changes = More details · { $count ->
    [one] 1 change
   *[other] { $count } changes
}
edit-more-details-changes-spoken = More details, { $count ->
    [one] 1 change
   *[other] { $count } changes
}

edit-was = Was
edit-added = Added { $names }
edit-undo = Undo

edit-voice-note = Reads the book aloud and speaks looked-up words.
edit-system-voice = System voice
edit-voice-name = { $language } ({ $region })
edit-region-au = Australia
edit-region-gb = UK
edit-region-us = US
edit-region-ca = Canada
edit-region-in = India
edit-region-ie = Ireland
edit-region-nz = New Zealand
edit-region-za = South Africa
edit-region-fr = France
edit-region-be = Belgium
edit-region-ch = Switzerland
edit-region-es = Spain
edit-region-mx = Mexico
edit-region-br = Brazil
edit-voice-automatic-from = Automatic · { $source }
edit-voice-from-setting = from the place of the story
edit-voice-from-spelling = from the spelling
edit-voice-from-isbn = from the ISBN
edit-voice-from-publisher = from the publisher
edit-voice-from-language-tag = from the language tag
edit-voice-from-settings = Automatic · from Settings
edit-voice-automatic-none = { $system ->
    [mac] Automatic · no { $language } voice on this Mac yet
   *[other] Automatic · no { $language } voice on this computer yet
}
edit-voice-chosen = Chosen by you
edit-voice-chosen-lookup = Chosen by you · only for looked-up words
edit-voice-automatic = Automatic · { $voice }
edit-voice-line-settings = The { $language } voice in Settings
edit-voice-line-accent = The nearest accent of the book
edit-voice-line-none = { $system ->
    [mac] No { $language } voice on this Mac yet
   *[other] No { $language } voice on this computer yet
}
edit-voice-system-line = Only for looked-up words · { $accent }

edit-change-cover = Change cover
edit-choose-image = Choose an image…
edit-choose-prompt = Choose
edit-paste-image = Paste image
edit-clipboard-no-image = The clipboard holds no image.
edit-cover-from-file = Use the cover in the book file
edit-fetch-cover = Fetch a cover
edit-cover-from-open-library = From Open Library
edit-cover-from-google = From Google Books
edit-fetching-cover = Fetching a cover
edit-remove-cover = Remove cover
edit-no-cover = No cover
edit-new-cover = New cover
edit-new-cover-from = New cover · { $source }
edit-spine = Spine
edit-change-spine = Change spine
edit-spine-from-file = Use the spine in the book file
edit-remove-spine = Remove spine
edit-no-spine = No spine image
edit-new-spine = New spine
edit-spine-chosen = Chosen image
edit-spine-book-file = From the book file
edit-spine-from-cover = Made from the cover

edit-fetch-nothing-new = Nothing new from { $sources }.
edit-fetch-nothing-new-line = The fields keep their values.
edit-fetched = Fetched from { $sources }. { $count ->
    [one] 1 field changed
   *[other] { $count } fields changed
}.
edit-fetched-line = Check them, undo what you don’t want, then save. Tags are never changed by a fetch.

edit-summary = { $count ->
    [0] No changes
    [one] 1 change
   *[other] { $count } changes
}
edit-summary-device = { $count ->
    [one] 1 change
   *[other] { $count } changes
} · your { $kind } keeps the old details until you send the book again
edit-save = { $count ->
    [0] Save
    [one] Save 1 change
   *[other] Save { $count } changes
}
edit-changes = { $count ->
    [0] No changes.
    [one] 1 change.
   *[other] { $count } changes.
}
edit-device-keeps = Your { $kind } keeps the old details until you send the book again.
edit-saved = { $count ->
    [0] Nothing changed.
    [one] Saved 1 change.
   *[other] Saved { $count } changes.
}

edit-discard-title = { $count ->
    [one] Discard 1 change?
   *[other] Discard { $count } changes?
}
edit-field-title = the title
edit-field-authors = the authors
edit-field-series = the series
edit-field-number = the number in the series
edit-field-publisher = the publisher
edit-field-published = the published date
edit-field-language = the language
edit-field-pages = the page count
edit-field-voice = the voice
edit-field-genres = the genres
edit-field-tags = the tags
edit-field-section = the section in the 3D library
edit-field-description = the description
edit-field-cover = the cover
edit-field-spine = the spine
edit-field-isbn = the ISBN
edit-field-identifier = the { $scheme } ID
edit-identifier-spoken = Identifier, { $scheme }
edit-fields-others = { $first }, { $second } and { $others ->
    [one] 1 other field
   *[other] { $others } other fields
}
edit-discard-text = { $fields } { $number ->
    [one] goes back to what it was.
   *[other] go back to what they were.
}
edit-keep-editing = Keep editing
edit-discard = Discard changes

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Undo the change of { $field }
edit-was-spoken = Was { $old }
edit-added-spoken = Added { $names }
edit-name-added-spoken = Added { $name } to { $field }
edit-name-removed-spoken = Removed { $name } from { $field }
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Author
    [genres] Genre
   *[tags] Tag
} { $index } of { $count }
edit-note-number-default = 1 if you leave it empty
edit-saved-with-number = { $saved } The number in the series is { $number }.
edit-dialog-spoken = Edit details of { $title }, by { $authors }
edit-dialog-spoken-no-author = Edit details of { $title }
edit-reader-closed-spoken = The reader closed. Edit details opens over the page of the book.
edit-dialog-keys = Return in a field saves. More details, after the description, shows the other fields. After Save, Tab goes on to Fetch details and the cover.
edit-not-saved = The details were not saved. { $reason }
edit-cover-not-loaded = The cover did not load. { $reason }
edit-spine-not-loaded = The spine did not load. { $reason }
