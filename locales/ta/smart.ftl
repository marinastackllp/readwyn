## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

smart-field-status = நிலை
smart-field-pages = பக்கங்கள்
smart-field-language = மொழி
smart-field-author = ஆசிரியர்
smart-field-genre = வகை
smart-field-rating = மதிப்பீடு
smart-field-last-read = கடைசியாகப் படித்தது
smart-field-date-added = சேர்த்த தேதி
smart-field-tag = குறிச்சொல்
smart-field-shelf = அலமாரி
smart-field-series = தொடர்
smart-field-format = வடிவம்
# The conditions follow the field: "Rating is over 3".
smart-condition-is = என்பது
smart-condition-is-not = என்பது அல்ல
smart-condition-contains = உள்ளடக்கியது
smart-condition-is-under = இதைவிடக் குறைவு
smart-condition-is-over = இதைவிட அதிகம்
smart-condition-in-last-days = இந்தக் காலத்துக்குள்
smart-condition-not-in-last-days = இந்தக் காலத்துக்குள் இல்லை
smart-condition-not-rated = மதிப்பிடப்படவில்லை
smart-condition-never = ஒருபோதும் இல்லை

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = புதிய ஸ்மார்ட் அலமாரி
smart-title-edit = ஸ்மார்ட் அலமாரியைத் திருத்து
# The line under the title.
smart-sheet-line = புத்தகங்கள் தாமாகவே இந்த அலமாரியில் சேர்கின்றன, வெளியேறுகின்றன.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = அலமாரியைத் திருத்து
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = இந்த அலமாரியில் புத்தகங்களை நீங்களே சேர்த்தீர்கள்.
smart-name = பெயர்
smart-name-placeholder = இந்த அலமாரிக்குப் பெயரிடவும்
smart-name-taken = இந்தப் பெயரில் ஓர் அலமாரி ஏற்கெனவே உள்ளது. வேறொரு பெயரைத் தேர்வுசெய்யவும்.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = இந்த விதிகளில்
smart-matching-after = பொருந்தும் புத்தகங்கள்
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = இந்த விதிகளில் { $matching } பொருந்தும் புத்தகங்கள்
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = விதி { $number }, புலம்: { $value }
smart-rule-condition-spoken = விதி { $number }, நிபந்தனை: { $value }
smart-rule-value-spoken = விதி { $number }, மதிப்பு: { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = தேர்வுகளின் மெனுவைத் திறக்கும்
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = விதி { $number }, மதிப்பு
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = விதி { $number }-ஐ அகற்று
smart-add-rule = விதியைச் சேர்
# A rule that this version cannot read.
smart-rule-unknown = { -brand-name }-இன் புதிய பதிப்பு இந்த விதியை உருவாக்கியது. இங்கே இது எந்தப் புத்தகத்துக்கும் பொருந்தாது.
# The menu of the values of a rule without a value.
smart-value-none = இன்னும் எதுவுமில்லை
# The status "none" in the values of a Status rule.
smart-no-status = நிலை இல்லை
# The placeholders of the value of a rule.
smart-placeholder-days = எண்
smart-placeholder-pages = பக்கங்களின் எண்ணிக்கை
smart-placeholder-status = நிலையைத் தேர்வுசெய்யவும்
smart-placeholder-language = மொழியைத் தேர்வுசெய்யவும்
smart-placeholder-genre = வகையைத் தேர்வுசெய்யவும்
smart-placeholder-rating = மதிப்பீட்டைத் தேர்வுசெய்யவும்
smart-placeholder-shelf = அலமாரியைத் தேர்வுசெய்யவும்
smart-placeholder-format = வடிவத்தைத் தேர்வுசெய்யவும்
smart-placeholder-author = பெயர்
smart-placeholder-tag = குறிச்சொல்
smart-placeholder-series = தொடர்
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } நட்சத்திரம்
   *[other] { $stars } நட்சத்திரங்கள்
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [0] { $stars } நட்சத்திரம்
    [one] { $stars } நட்சத்திரங்கள்
   *[other] { $stars } நட்சத்திரங்கள்
}
smart-save = சேமி
smart-create = அலமாரியை உருவாக்கு
smart-cancel = ரத்துசெய்
smart-delete = அலமாரியை நீக்கு…

### The panel of the books that match.

smart-panel-no-rules = இன்னும் விதிகள் இல்லை
smart-panel-no-rules-line = எந்தப் புத்தகங்கள் பொருந்துகின்றன என்று பார்க்க, ஒரு விதியைச் சேர்க்கவும்.
smart-panel-none-complete = இன்னும் எந்த விதியும் முழுமையாக இல்லை
smart-panel-none-complete-line = எந்தப் புத்தகங்கள் பொருந்துகின்றன என்று பார்க்க, ஒரு விதியை முடிக்கவும்.
smart-panel-counting = எண்ணுகிறது…
smart-panel-failed = இப்போது புத்தகங்களை எண்ண முடியாது.
smart-panel-failed-line = சிறிது நேரத்தில் மீண்டும் முயலவும்.
smart-panel-no-match = எந்தப் புத்தகமும் பொருந்தவில்லை
smart-panel-match = { $count ->
    [one] 1 புத்தகம் பொருந்துகிறது
   *[other] { $shown } புத்தகங்கள் பொருந்துகின்றன
}
smart-panel-not-complete = { $count ->
    [one] ஒரு விதி முழுமையாக இல்லை. அது இன்னும் கணக்கில் கொள்ளப்படாது.
   *[other] { $count } விதிகள் முழுமையாக இல்லை. அவை இன்னும் கணக்கில் கொள்ளப்படா.
}
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = இவற்றில் ஒன்றைப் படித்து முடித்தால், அது இந்த அலமாரியிலிருந்து வெளியேறும்.
# Why no book matches.
smart-no-match = ஒரு புத்தகம் பொருந்தியவுடன் இந்த அலமாரியில் சேரும்.
smart-no-match-unknown = { $system ->
    [mac] இந்த அலமாரிக்கு ஒவ்வொரு விதியும் தேவை, அவற்றில் ஒன்றை இந்த Mac-ஆல் படிக்க முடியாது. { -brand-name }-ஐப் புதுப்பிக்கவும், அல்லது அந்த விதியை மாற்றவும்.
   *[other] இந்த அலமாரிக்கு ஒவ்வொரு விதியும் தேவை, அவற்றில் ஒன்றை இந்தக் கணினியால் படிக்க முடியாது. { -brand-name }-ஐப் புதுப்பிக்கவும், அல்லது அந்த விதியை மாற்றவும்.
}

### The alert of "Delete shelf…".

smart-delete-title = “{ $name }”-ஐ நீக்கவா?
smart-delete-message = { $count ->
    [0] உங்கள் புத்தகங்கள் உங்கள் நூலகத்திலேயே இருக்கும்.
    [one] புத்தகம் உங்கள் நூலகத்திலேயே இருக்கும்.
   *[other] { $shown } புத்தகங்களும் உங்கள் நூலகத்திலேயே இருக்கும்.
} { $system ->
    [mac] இந்த அலமாரி மட்டுமே ஒவ்வொரு Mac-இலும் நீக்கப்படும்.
   *[other] இந்த அலமாரி மட்டுமே ஒவ்வொரு கணினியிலும் நீக்கப்படும்.
} இதைச் செயல்தவிர்க்க முடியாது.
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
smart-delete-hand-message = { $count ->
    [0] உங்கள் புத்தகங்கள் உங்கள் நூலகத்திலேயே இருக்கும்
    [one] புத்தகம் உங்கள் நூலகத்திலேயே இருக்கும்
   *[other] { $shown } புத்தகங்களும் உங்கள் நூலகத்திலேயே இருக்கும்
}, { $system ->
    [mac] ஆனால் ஒவ்வொரு Mac-இலும் இந்த அலமாரியிலிருந்து வெளியேறும்
   *[other] ஆனால் ஒவ்வொரு கணினியிலும் இந்த அலமாரியிலிருந்து வெளியேறும்
}. இதைச் செயல்தவிர்க்க முடியாது.
smart-delete-confirm = அலமாரியை நீக்கு
