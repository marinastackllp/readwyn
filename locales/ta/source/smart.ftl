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
smart-condition-is = is
smart-condition-is-not = is not
smart-condition-contains = contains
smart-condition-is-under = is under
smart-condition-is-over = is over
smart-condition-in-last-days = in the last
smart-condition-not-in-last-days = not in the last
smart-condition-not-rated = is not rated
smart-condition-never = never

smart-title-new = New smart shelf
smart-title-edit = Edit smart shelf
smart-sheet-line = Books join and leave this shelf by themselves.
smart-title-shelf = Edit shelf
smart-sheet-line-hand = You put the books on this shelf by hand.
smart-name = Name
smart-name-placeholder = Name this shelf
smart-name-taken = A shelf has this name. Choose another name.
smart-matching-before = Books that match
smart-matching-after = of these rules
smart-match-all = all
smart-match-any = any
smart-matching-spoken = Books that match { $matching } of these rules
smart-rule-field-spoken = Rule { $number }, field: { $value }
smart-rule-condition-spoken = Rule { $number }, condition: { $value }
smart-rule-value-spoken = Rule { $number }, value: { $value }
smart-choice-description = Opens a menu of the choices
smart-rule-value-field-spoken = Rule { $number }, value
smart-remove-rule-spoken = Remove rule { $number }
smart-add-rule = Add a rule
smart-rule-unknown = A newer version of { -brand-name } made this rule. It matches no book here.
smart-rule-days-unit = { $count ->
    [one] day
   *[other] days
}
smart-value-none = None yet
smart-no-status = No status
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
smart-rating-stars = { $count ->
    [one] { $stars } star
   *[other] { $stars } stars
}
smart-rating-stars-half = { $whole ->
    [0] { $stars } star
    [one] { $stars } stars
   *[other] { $stars } stars
}
smart-save = Save
smart-create = Create shelf
smart-cancel = Cancel
smart-delete = Delete shelf…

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
smart-panel-finishing-leaves = Finish one, and it leaves this shelf.
smart-no-match = A book joins this shelf as soon as it matches.
smart-no-match-unknown = { $system ->
    [mac] This shelf needs every rule, and this Mac cannot read one of them. Update { -brand-name }, or change the rule.
   *[other] This shelf needs every rule, and this computer cannot read one of them. Update { -brand-name }, or change the rule.
}

smart-delete-title = Delete “{ $name }”?
smart-delete-message = { $count ->
    [0] Your books stay in your library.
    [one] The book stays in your library.
   *[other] The { $shown } books stay in your library.
} { $system ->
    [mac] Only this shelf goes, on every Mac.
   *[other] Only this shelf goes, on every computer.
} This can’t be undone.
smart-delete-hand-message = { $count ->
    [0] Your books stay in your library and leave this shelf
    [one] The book stays in your library and leaves this shelf
   *[other] The { $shown } books stay in your library and leave this shelf
}, { $system ->
    [mac] on every Mac
   *[other] on every computer
}. This can’t be undone.
smart-delete-confirm = Delete shelf
smart-not-saved = The shelf was not saved. { $reason }
smart-not-deleted = The shelf was not deleted. { $reason }
