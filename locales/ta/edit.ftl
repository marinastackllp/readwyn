## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = விவரங்களைத் திருத்து
edit-fetch-metadata = விவரங்களைப் பெறு
# The status while the app fetches.
edit-fetching-metadata = விவரங்களைப் பெறுகிறது
edit-cancel = ரத்துசெய்
# The status while the app saves.
edit-saving = விவரங்களைச் சேமிக்கிறது

### The labels and the placeholders of the fields.

edit-label-title = தலைப்பு
edit-authors = ஆசிரியர்கள்
edit-genres = வகைகள்
edit-tags = குறிச்சொற்கள்
edit-label-series = தொடர்
edit-label-number = தொடரில் எண்
edit-label-publisher = பதிப்பகம்
edit-label-published = வெளியீடு
edit-label-language = மொழி
edit-label-pages = பக்கங்கள்
edit-label-voice = குரல்
edit-label-section = 3D நூலகத்தில் பிரிவு
edit-label-description = விளக்கம்
edit-identifiers = அடையாளங்காட்டிகள்
edit-identifiers-none = அடையாளங்காட்டிகள் இல்லை
edit-add-identifier = அடையாளங்காட்டியைச் சேர்
edit-placeholder-title = தலைப்பு
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = அமைக்கப்படவில்லை
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = முதலில் சொற்களை எண்ணவும்
edit-placeholder-description = விளக்கம் இல்லை
edit-placeholder-author = ஆசிரியரைச் சேர்க்கவும்
edit-placeholder-genre = வகையைச் சேர்க்கவும்
edit-placeholder-tag = குறிச்சொல்லைச் சேர்க்கவும்
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Return பெயரைச் சேர்க்கும். Tab-உம் அதைச் சேர்த்து, அடுத்ததற்குச் செல்லும்.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = { $name }-ஐ அகற்று
edit-not-set = அமைக்கப்படவில்லை
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = தானியங்கு
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = தானியங்கு ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = வகைகள் மற்றும் குறிச்சொற்களிலிருந்து
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = சொல் எண்ணிக்கையின்படி { $pages }
# The note under the page count.
edit-note-word-count = சொல் எண்ணிக்கையிலிருந்து

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = கூடுதல் விவரங்கள்
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = கூடுதல் விவரங்கள் · { $count ->
    [one] 1 மாற்றம்
   *[other] { $count } மாற்றங்கள்
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = கூடுதல் விவரங்கள், { $count ->
    [one] 1 மாற்றம்
   *[other] { $count } மாற்றங்கள்
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = முன்பு
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = சேர்க்கப்பட்டவை: { $names }
edit-undo = செயல்தவிர்

### The voice.

edit-voice-note = புத்தகத்தை உரக்கப் படிக்கிறது, பொருள் பார்த்த சொற்களைப் பேசுகிறது.
edit-system-voice = சிஸ்டம் குரல்
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = ஆஸ்திரேலியா
edit-region-gb = ஐக்கிய இராச்சியம்
edit-region-us = அமெரிக்கா
edit-region-ca = கனடா
edit-region-in = இந்தியா
edit-region-ie = அயர்லாந்து
edit-region-nz = நியூசிலாந்து
edit-region-za = தென் ஆப்பிரிக்கா
edit-region-fr = பிரான்ஸ்
edit-region-be = பெல்ஜியம்
edit-region-ch = சுவிட்சர்லாந்து
edit-region-es = ஸ்பெயின்
edit-region-mx = மெக்சிகோ
edit-region-br = பிரேசில்
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = தானியங்கு · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = கதை நடக்கும் இடத்திலிருந்து
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = எழுத்துக்கூட்டலிலிருந்து
edit-voice-from-isbn = ISBN-இலிருந்து
edit-voice-from-publisher = பதிப்பகத்திலிருந்து
edit-voice-from-language-tag = மொழிக் குறியீட்டிலிருந்து
edit-voice-from-settings = தானியங்கு · அமைப்புகளிலிருந்து
edit-voice-automatic-none = { $system ->
    [mac] தானியங்கு · இந்த Mac-இல் இன்னும் { $language } மொழிக்குக் குரல் இல்லை
   *[other] தானியங்கு · இந்தக் கணினியில் இன்னும் { $language } மொழிக்குக் குரல் இல்லை
}
edit-voice-chosen = நீங்கள் தேர்வுசெய்தது
edit-voice-chosen-lookup = நீங்கள் தேர்வுசெய்தது · பொருள் பார்த்த சொற்களுக்கு மட்டும்
# The items of the Voice menu.
edit-voice-automatic = தானியங்கு · { $voice }
edit-voice-line-settings = அமைப்புகளில் { $language } மொழிக்கான குரல்
edit-voice-line-accent = புத்தகத்துக்கு மிக நெருக்கமான உச்சரிப்பு
edit-voice-line-none = { $system ->
    [mac] இந்த Mac-இல் இன்னும் { $language } மொழிக்குக் குரல் இல்லை
   *[other] இந்தக் கணினியில் இன்னும் { $language } மொழிக்குக் குரல் இல்லை
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = பொருள் பார்த்த சொற்களுக்கு மட்டும் · { $accent }

### The cover and the spine.

edit-change-cover = அட்டைப்படத்தை மாற்று
edit-choose-image = படத்தைத் தேர்வுசெய்…
# The button of the file dialog.
edit-choose-prompt = தேர்வுசெய்
edit-paste-image = படத்தை ஒட்டு
edit-clipboard-no-image = கிளிப்போர்டில் படம் எதுவும் இல்லை.
edit-cover-from-file = புத்தகக் கோப்பில் உள்ள அட்டைப்படத்தைப் பயன்படுத்து
edit-fetch-cover = அட்டைப்படத்தைப் பெறு
edit-cover-from-open-library = Open Library-இலிருந்து
edit-cover-from-google = Google Books-இலிருந்து
# The status while the app fetches a cover.
edit-fetching-cover = அட்டைப்படத்தைப் பெறுகிறது
edit-remove-cover = அட்டைப்படத்தை அகற்று
edit-no-cover = அட்டைப்படம் இல்லை
edit-new-cover = புதிய அட்டைப்படம்
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = புதிய அட்டைப்படம் · { $source }
edit-spine = முதுகு
edit-change-spine = முதுகை மாற்று
edit-spine-from-file = புத்தகக் கோப்பில் உள்ள முதுகைப் பயன்படுத்து
edit-remove-spine = முதுகை அகற்று
edit-no-spine = முதுகுப் படம் இல்லை
edit-new-spine = புதிய முதுகு
edit-spine-chosen = தேர்வுசெய்த படம்
edit-spine-book-file = புத்தகக் கோப்பிலிருந்து
edit-spine-from-cover = அட்டைப்படத்திலிருந்து உருவாக்கப்பட்டது

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = { $sources }-இலிருந்து புதிதாக எதுவும் இல்லை.
edit-fetch-nothing-new-line = புலங்களின் மதிப்புகள் அப்படியே இருக்கின்றன.
edit-fetched = { $sources }-இலிருந்து பெறப்பட்டது. { $count ->
    [one] 1 புலம் மாற்றப்பட்டது
   *[other] { $count } புலங்கள் மாற்றப்பட்டன
}.
edit-fetched-line = அவற்றைச் சரிபார்த்து, வேண்டாதவற்றைச் செயல்தவிர்த்து, பின்னர் சேமிக்கவும். பெறுதலால் குறிச்சொற்கள் ஒருபோதும் மாற்றப்படுவதில்லை.

### The foot of the sheet.

edit-summary = { $count ->
    [0] மாற்றங்கள் இல்லை
    [one] 1 மாற்றம்
   *[other] { $count } மாற்றங்கள்
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] 1 மாற்றம்
   *[other] { $count } மாற்றங்கள்
} · நீங்கள் புத்தகத்தை மீண்டும் அனுப்பும் வரை உங்கள் { $kind } பழைய விவரங்களையே வைத்திருக்கும்
edit-save = { $count ->
    [0] சேமி
    [one] 1 மாற்றத்தைச் சேமி
   *[other] { $count } மாற்றங்களைச் சேமி
}
edit-changes = { $count ->
    [0] மாற்றங்கள் இல்லை.
    [one] 1 மாற்றம்.
   *[other] { $count } மாற்றங்கள்.
}
edit-device-keeps = நீங்கள் புத்தகத்தை மீண்டும் அனுப்பும் வரை உங்கள் { $kind } பழைய விவரங்களையே வைத்திருக்கும்.
edit-saved = { $count ->
    [0] எதுவும் மாறவில்லை.
    [one] 1 மாற்றம் சேமிக்கப்பட்டது.
   *[other] { $count } மாற்றங்கள் சேமிக்கப்பட்டன.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] 1 மாற்றத்தைக் கைவிடவா?
   *[other] { $count } மாற்றங்களைக் கைவிடவா?
}
# The fields in the text of the alert.
edit-field-title = தலைப்பு
edit-field-authors = ஆசிரியர்கள்
edit-field-series = தொடர்
edit-field-number = தொடரில் எண்
edit-field-publisher = பதிப்பகம்
edit-field-published = வெளியீட்டுத் தேதி
edit-field-language = மொழி
edit-field-pages = பக்க எண்ணிக்கை
edit-field-voice = குரல்
edit-field-genres = வகைகள்
edit-field-tags = குறிச்சொற்கள்
edit-field-section = 3D நூலகத்தில் பிரிவு
edit-field-description = விளக்கம்
edit-field-cover = அட்டைப்படம்
edit-field-spine = முதுகு
edit-field-isbn = ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = { $scheme } ID
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = அடையாளங்காட்டி, { $scheme }
edit-fields-others = { $first }, { $second } மற்றும் { $others ->
    [one] வேறு 1 புலம்
   *[other] வேறு { $others } புலங்கள்
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] முன்பிருந்த நிலைக்குத் திரும்பும்.
   *[other] முன்பிருந்த நிலைக்குத் திரும்பும்.
}
edit-keep-editing = தொடர்ந்து திருத்து
edit-discard = மாற்றங்களைக் கைவிடு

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
edit-undo-spoken = { $field } புலத்தின் மாற்றத்தைச் செயல்தவிர்
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = முன்பு { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = சேர்க்கப்பட்டவை: { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = { $field } பட்டியலில் { $name } சேர்க்கப்பட்டது
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $field } பட்டியலிலிருந்து { $name } அகற்றப்பட்டது
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] ஆசிரியர்
    [genres] வகை
   *[tags] குறிச்சொல்
} { $count }-இல் { $index }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = காலியாக விட்டால் 1
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } தொடரில் எண் { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = { $authors } எழுதிய { $title }-இன் விவரங்களைத் திருத்து
edit-dialog-spoken-no-author = { $title }-இன் விவரங்களைத் திருத்து
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = ரீடர் மூடப்பட்டது. புத்தகப் பக்கத்தின் மேல் “விவரங்களைத் திருத்து” திறக்கிறது.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = ஒரு புலத்தில் Return சேமிக்கும். விளக்கத்துக்குப் பிறகு வரும் கூடுதல் விவரங்கள் மற்ற புலங்களைக் காட்டும். சேமி என்பதற்குப் பிறகு, Tab விவரங்களைப் பெறு, அட்டைப்படம் ஆகியவற்றுக்குச் செல்லும்.
