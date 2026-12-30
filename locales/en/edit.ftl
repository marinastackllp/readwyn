## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Edit details
edit-fetch-metadata = Fetch details
# The status while the app fetches.
edit-fetching-metadata = Fetching details
edit-cancel = Cancel
# The status while the app saves.
edit-saving = Saving the details

### The labels and the placeholders of the fields.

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
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Not set
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Count words first
edit-placeholder-description = No description
edit-placeholder-author = Add author
edit-placeholder-genre = Add genre
edit-placeholder-tag = Add tag
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Return adds the name. Tab adds it too, and goes on.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Remove { $name }
edit-not-set = Not set
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatic
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatic ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = From the genres and tags
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } from the word count
# The note under the page count.
edit-note-word-count = From the word count

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = More details
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = More details · { $count ->
    [one] 1 change
   *[other] { $count } changes
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = More details, { $count ->
    [one] 1 change
   *[other] { $count } changes
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Was
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Added { $names }
edit-undo = Undo

### The voice.

edit-voice-note = Reads the book aloud and speaks looked-up words.
edit-system-voice = System voice
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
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
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatic · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = from the place of the story
# The spelling of the text, for example "colour" or "color".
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
# The items of the Voice menu.
edit-voice-automatic = Automatic · { $voice }
edit-voice-line-settings = The { $language } voice in Settings
edit-voice-line-accent = The nearest accent of the book
edit-voice-line-none = { $system ->
    [mac] No { $language } voice on this Mac yet
   *[other] No { $language } voice on this computer yet
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Only for looked-up words · { $accent }

### The cover and the spine.

edit-change-cover = Change cover
edit-choose-image = Choose an image…
# The button of the file dialog.
edit-choose-prompt = Choose
edit-paste-image = Paste image
edit-clipboard-no-image = The clipboard holds no image.
edit-cover-from-file = Use the cover in the book file
edit-fetch-cover = Fetch a cover
edit-cover-from-open-library = From Open Library
edit-cover-from-google = From Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Fetching a cover
edit-remove-cover = Remove cover
edit-no-cover = No cover
edit-new-cover = New cover
# The source has no-break spaces: "New cover · Open Library".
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

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Nothing new from { $sources }.
edit-fetch-nothing-new-line = The fields keep their values.
edit-fetched = Fetched from { $sources }. { $count ->
    [one] 1 field changed
   *[other] { $count } fields changed
}.
edit-fetched-line = Check them, undo what you don’t want, then save. Tags are never changed by a fetch.

### The foot of the sheet.

edit-summary = { $count ->
    [0] No changes
    [one] 1 change
   *[other] { $count } changes
}
# The kind is the kind of the device: "Kobo".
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

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] Discard 1 change?
   *[other] Discard { $count } changes?
}
# The fields in the text of the alert.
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
# Another identifier: "the Goodreads ID".
edit-field-identifier = the { $scheme } ID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identifier, { $scheme }
edit-fields-others = { $first }, { $second } and { $others ->
    [one] 1 other field
   *[other] { $others } other fields
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] goes back to what it was.
   *[other] go back to what they were.
}
edit-keep-editing = Keep editing
edit-discard = Discard changes

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Undo the change of { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Was { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Added { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Added { $name } to { $field }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = Removed { $name } from { $field }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Author
    [genres] Genre
   *[tags] Tag
} { $index } of { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 if you leave it empty
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } The number in the series is { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Edit details of { $title }, by { $authors }
edit-dialog-spoken-no-author = Edit details of { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = The reader closed. Edit details opens over the page of the book.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Return in a field saves. More details, after the description, shows the other fields. After Save, Tab goes on to Fetch details and the cover.
# The error of Edit details, of a fix of Library Health, and of the review of found details.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the book or its details.
edit-not-saved = The details were not saved. { $reason }
# The error of the cover in Edit details.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
edit-cover-not-loaded = The cover did not load. { $reason }
# The error of the spine in Edit details.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
edit-spine-not-loaded = The spine did not load. { $reason }
