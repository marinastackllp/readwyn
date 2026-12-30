## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = Status
smart-field-pages = Pages
smart-field-language = Language
smart-field-author = Author
smart-field-genre = Genre
smart-field-rating = Rating
smart-field-last-read = Last read
smart-field-date-added = Date added
smart-field-tag = Tag
smart-field-shelf = Shelf
smart-field-series = Series
smart-field-format = Format
# The conditions follow the field: "Rating is over 3".
smart-condition-is = is
smart-condition-is-not = is not
smart-condition-contains = contains
smart-condition-is-under = is under
smart-condition-is-over = is over
smart-condition-in-last-days = in the last
smart-condition-not-in-last-days = not in the last
smart-condition-not-rated = is not rated
smart-condition-never = never

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = New smart shelf
smart-title-edit = Edit smart shelf
# The line under the title.
smart-sheet-line = Books join and leave this shelf by themselves.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Edit shelf
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = You put the books on this shelf by hand.
smart-name = Name
smart-name-placeholder = Name this shelf
smart-name-taken = A shelf has this name. Choose another name.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Books that match
smart-matching-after = of these rules
# The two choices of the match line. The words stand between smart-matching-before and
# smart-matching-after, so the three texts must read as one phrase.
smart-match-all = all
smart-match-any = any
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". $matching is the key "all" or "any", not the words of the choice.
smart-matching-spoken = Books that match { $matching } of these rules
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Rule { $number }, field: { $value }
smart-rule-condition-spoken = Rule { $number }, condition: { $value }
smart-rule-value-spoken = Rule { $number }, value: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Opens a menu of the choices
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Rule { $number }, value
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Remove rule { $number }
smart-add-rule = Add a rule
# A rule that this version cannot read.
smart-rule-unknown = A newer version of { -brand-name } made this rule. It matches no book here.
# The unit after the number field of a rule, which follows its condition: "in the last [30]
# days", "not in the last [1] day". $count is the number in the field.
smart-rule-days-unit = { $count ->
    [one] day
   *[other] days
}
# The menu of the values of a rule without a value.
smart-value-none = None yet
# The status "none" in the values of a Status rule.
smart-no-status = No status
# The placeholders of the value of a rule.
smart-placeholder-days = Number
smart-placeholder-pages = Number of pages
smart-placeholder-status = Choose a status
smart-placeholder-language = Choose a language
smart-placeholder-genre = Choose a genre
smart-placeholder-rating = Choose a rating
smart-placeholder-shelf = Choose a shelf
smart-placeholder-format = Choose a format
smart-placeholder-author = A name
smart-placeholder-tag = A tag
smart-placeholder-series = A series
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } star
   *[other] { $stars } stars
}
# A value of the Rating rule with a part of a star: "½ star", "1½ stars", "3½ stars", and
# a quarter of the command line: "¼ star", "3¾ stars". "stars" is the number with "¼", "½", or
# "¾". "whole" is the number of whole stars (0 for "½"), for the plural: French writes
# "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } star
    [one] { $stars } stars
   *[other] { $stars } stars
}
smart-save = Save
smart-create = Create shelf
smart-cancel = Cancel
smart-delete = Delete shelf…

### The panel of the books that match.

smart-panel-no-rules = No rules yet
smart-panel-no-rules-line = Add a rule to see which books match.
smart-panel-none-complete = No rule is complete yet
smart-panel-none-complete-line = Finish a rule to see which books match.
smart-panel-counting = Counting…
smart-panel-failed = The books can’t be counted now.
smart-panel-failed-line = Try again in a moment.
smart-panel-no-match = No books match
smart-panel-match = { $count ->
    [one] 1 book matches
   *[other] { $shown } books match
}
smart-panel-not-complete = { $count ->
    [one] One rule is not complete. It does not count yet.
   *[other] { $count } rules are not complete. They do not count yet.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Finish one, and it leaves this shelf.
# Why no book matches.
smart-no-match = A book joins this shelf as soon as it matches.
smart-no-match-unknown = { $system ->
    [mac] This shelf needs every rule, and this Mac cannot read one of them. Update { -brand-name }, or change the rule.
   *[other] This shelf needs every rule, and this computer cannot read one of them. Update { -brand-name }, or change the rule.
}

### The alert of "Delete shelf…".

smart-delete-title = Delete “{ $name }”?
smart-delete-message = { $count ->
    [0] Your books stay in your library.
    [one] The book stays in your library.
   *[other] The { $shown } books stay in your library.
} { $system ->
    [mac] Only this shelf goes, on every Mac.
   *[other] Only this shelf goes, on every computer.
} This can’t be undone.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] Your books stay in your library and leave this shelf
    [one] The book stays in your library and leaves this shelf
   *[other] The { $shown } books stay in your library and leave this shelf
}, { $system ->
    [mac] on every Mac
   *[other] on every computer
}. This can’t be undone.
smart-delete-confirm = Delete shelf
# The errors of the sheet of a shelf.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the shelf.
smart-not-saved = The shelf was not saved. { $reason }
smart-not-deleted = The shelf was not deleted. { $reason }
