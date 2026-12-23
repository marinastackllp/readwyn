## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}

### The selection bar.

many-selected = தேர்ந்தெடுத்தவை: { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = தேர்ந்தெடுத்தவற்றுக்கான செயல்கள்: { $books }
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] மேலும் புத்தகங்களை ⌘-கிளிக் செய்யவும், பின்னர் … › ஒரே புத்தகமாக ஒன்றிணை…
   *[other] மேலும் புத்தகங்களை Ctrl+கிளிக் செய்யவும், பின்னர் … › ஒரே புத்தகமாக ஒன்றிணை…
}
many-bar-edit = விவரங்களைத் திருத்து…
many-bar-shelf = அலமாரியில் சேர்
many-bar-status = நிலை
many-bar-remove = அகற்று…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = தேர்வை அழி
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = தேர்வு அழிக்கப்பட்டது
many-status-heading = நிலை: { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = நிலை { $status } என அமைக்கப்பட்டது: { $books }
many-no-status = நிலை இல்லை
many-no-status-line = புத்தகங்கள் எல்லா நிலைத் தாவல்களிலிருந்தும் வெளியேறும். முன்னேற்றம் அப்படியே இருக்கும்.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = 100% உள்ள புத்தகங்கள் 0%-இலிருந்து புதிய வாசிப்பைத் தொடங்கும்
many-shelves-heading = அலமாரியில் சேர்: { $books }
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $count } புத்தகங்களில் { $on }
many-shelf-add = சேர்
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = அலமாரிகளுக்குப் பிறகு: புதிய அலமாரி, புதிய அலமாரியின் பெயருக்கான புலம், பின்னர் சேர். கடைசி அலமாரிக்குப் பிறகு கீழ் அம்புக்குறி புலத்துக்குச் செல்லும்.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $count } புத்தகங்களில் { $on }. அலமாரிகளுக்குப் பிறகு: புதிய அலமாரி, புதிய அலமாரியின் பெயருக்கான புலம், பின்னர் சேர். கடைசி அலமாரிக்குப் பிறகு கீழ் அம்புக்குறி புலத்துக்குச் செல்லும்.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = { $shelf }-இல் சேர்க்கப்பட்டவை: { $books }
many-cancel = ரத்துசெய்

### The alert of "Remove…".

many-remove-title = { $books } { $library }-இலிருந்து அகற்றப்பட வேண்டுமா?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = நூலகம்
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
many-remove-others = { $named } மற்றும் { $others ->
    [one] வேறு 1 புத்தகம்
   *[other] வேறு { $others } புத்தகங்கள்
}
many-remove-go = { $subject } கோப்புகளுடன் சேர்த்து அகற்றப்படும்.
many-remove-go-highlights = { $subject } கோப்புகளுடனும் { $highlights ->
    [one] 1 ஹைலைட்டுடனும்
   *[other] { $highlights } ஹைலைட்டுகளுடனும்
} சேர்த்து அகற்றப்படும்.
many-remove-go-reviews = { $subject } கோப்புகளுடனும் { $reviews ->
    [one] உங்கள் மதிப்புரையுடனும்
   *[other] உங்கள் மதிப்புரைகளுடனும்
} சேர்த்து அகற்றப்படும்.
many-remove-go-highlights-reviews = { $subject } கோப்புகளுடனும் { $highlights ->
    [one] 1 ஹைலைட்டுடனும்
   *[other] { $highlights } ஹைலைட்டுகளுடனும்
} { $reviews ->
    [one] உங்கள் மதிப்புரையுடனும்
   *[other] உங்கள் மதிப்புரைகளுடனும்
} சேர்த்து அகற்றப்படும்.
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = உங்கள் { $kind } வைத்திருக்கும் நகல்கள் அப்படியே இருக்கும்.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = அகற்றிய பிறகு தோன்றும் அறிவிப்பு சில வினாடிகளுக்கு “செயல்தவிர்” என்பதை வழங்கும். அதன் பிறகு அவற்றைத் திரும்பக் கொண்டுவர முடியாது. நூலகத்தின் இடத்தை நீங்கள் விடுவிக்கும்போது அவற்றின் தரவு வட்டிலிருந்து நீக்கப்படும்.
many-remove-button = அகற்று: { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] 1 புத்தகம் அகற்றப்பட்டது
   *[other] { $shown } புத்தகங்கள் அகற்றப்பட்டன
}.

### The sheet "Edit details of many books".

many-title = விவரங்களைத் திருத்து: { $books }
# The books after the first covers: "and 7 more".
many-more = மேலும் { $count }
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } மற்றும் { $others ->
    [one] வேறு 1 ஆசிரியர்
   *[other] வேறு { $others } ஆசிரியர்கள்
}
# The status while the app reads the details.
many-reading = விவரங்களைப் படிக்கிறது
many-authors = ஆசிரியர்கள்
many-genres = வகைகள்
many-tags = குறிச்சொற்கள்
many-series = தொடர்
many-number = தொடரில் எண்
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = வரிசைப்படி எண்ணிடு
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = முதல் எண்
many-publisher = பதிப்பகம்
many-published = வெளியீடு
many-language = மொழி
many-section = 3D நூலகத்தில் பிரிவு
# The modes of a list field.
many-mode-replace = இதைக்கொண்டு மாற்றீடுசெய்
many-mode-add = சேர்
many-mode-remove = அகற்று
# The placeholders of the fields.
many-mixed = கலவையான மதிப்புகள்
many-add-author = ஆசிரியரைச் சேர்
many-add-genre = வகையைச் சேர்
many-add-tag = குறிச்சொல்லைச் சேர்
many-not-set = அமைக்கப்படவில்லை
many-automatic = தானியங்கு
# The second line of Automatic in the section menu.
many-automatic-line = வகைகள் மற்றும் குறிச்சொற்களிலிருந்து
# The line under a changed field: "Was Mixed values · Undo".
many-was = முன்பு
many-undo = செயல்தவிர்
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] ஒவ்வொரு புத்தகமும் அதன் பிற ஆசிரியர்களை வைத்திருக்கும்.
    [genres] ஒவ்வொரு புத்தகமும் அதன் பிற வகைகளை வைத்திருக்கும்.
   *[tags] ஒவ்வொரு புத்தகமும் அதன் பிற குறிச்சொற்களை வைத்திருக்கும்.
}
many-was-remove = இது உள்ள ஒவ்வொரு புத்தகத்திலிருந்தும் இது அகற்றப்படும்.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } முதல் { $last } வரை, நூலகத்தின் வரிசைப்படி: { $order }
many-changes = { $count ->
    [0] மாற்றங்கள் இல்லை.
    [one] 1 மாற்றம்.
   *[other] { $count } மாற்றங்கள்.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] இவற்றில் 1 புத்தகத்தை உங்கள் { $kind } வைத்திருக்கிறது. நீங்கள் அதை மீண்டும் அனுப்பும் வரை அதில் பழைய விவரங்களே இருக்கும்.
   *[other] இவற்றில் { $count } புத்தகங்களை உங்கள் { $kind } வைத்திருக்கிறது. நீங்கள் அவற்றை மீண்டும் அனுப்பும் வரை அவற்றில் பழைய விவரங்களே இருக்கும்.
}
many-save = சேமி: { $books }
# The status while the app saves.
many-saving = விவரங்களைச் சேமிக்கிறது
many-nothing-changed = எதுவும் மாறவில்லை.
many-saved = { $count ->
    [one] 1 புத்தகம் சேமிக்கப்பட்டது
   *[other] { $shown } புத்தகங்கள் சேமிக்கப்பட்டன
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] 1 மாற்றத்தைக் கைவிடவா?
   *[other] { $count } மாற்றங்களைக் கைவிடவா?
}
# The fields in the text of the alert.
many-field-authors = ஆசிரியர்கள்
many-field-series = தொடர்
many-field-number = தொடரில் உள்ள எண்கள்
many-field-publisher = பதிப்பகம்
many-field-published = வெளியீட்டுத் தேதி
many-field-language = மொழி
many-field-genres = வகைகள்
many-field-tags = குறிச்சொற்கள்
many-field-section = 3D நூலகத்தில் பிரிவு
many-fields-others = { $first }, { $second } மற்றும் { $others ->
    [one] வேறு 1 புலம்
   *[other] வேறு { $others } புலங்கள்
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] முன்பிருந்த நிலைக்குத் திரும்பும்.
   *[other] முன்பிருந்த நிலைக்குத் திரும்பும்.
}
many-keep-editing = தொடர்ந்து திருத்து
many-discard = மாற்றங்களைக் கைவிடு

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, கலவையான மதிப்புகள்
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = முதல் எண் (காலியாக விட்டால் 1)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = { $field } புலத்தின் மாற்றத்தைச் செயல்தவிர்
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
