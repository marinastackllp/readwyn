## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = சிறந்த அட்டைப்படங்களைக் கண்டுபிடி…
covers-search-error = அட்டைப்படங்களுக்கான தேடல் முடிவதற்கு முன்பே நின்றது. அதை மீண்டும் தொடங்கவும்.
# The status while the app starts the search.
covers-starting = அட்டைப்படங்களுக்கான தேடலைத் தொடங்குகிறது
# The status while the app replaces the covers.
covers-replacing = அட்டைப்படங்களை மாற்றீடுசெய்கிறது

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = அட்டைப்படம்{ "\u00A0" }இல்லை
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , தற்போது{ "\u00A0" }{ $size }
covers-smaller = தற்போதைய அட்டைப்படத்தைவிடச் சிறியது.

### The notice of a run.

covers-running-headline = சிறந்த அட்டைப்படங்களைக் கண்டுபிடிக்கிறது · { $total ->
    [one] 1 புத்தகத்தில்
   *[other] { $shown } புத்தகங்களில்
} { $done }
# The book that the run looks up now.
covers-running-now = · தற்போது: { $title }
covers-running-note = Open Library ஒரு வினாடிக்கு ஒரு கோரிக்கையை மட்டுமே அனுமதிக்கிறது, எனவே இதற்குச் சிறிது நேரம் ஆகும். நீங்கள் அவற்றை மதிப்பாய்வுசெய்யும் வரை எந்த அட்டைப்படமும் மாறாது.
covers-stop = நிறுத்து
covers-found-headline = { $books ->
    [one] 1 புத்தகத்துக்கு
   *[other] { $books_shown } புத்தகங்களுக்கு
} { $covers ->
    [one] 1 சிறந்த அட்டைப்படம் கண்டுபிடிக்கப்பட்டது
   *[other] { $covers_shown } சிறந்த அட்டைப்படங்கள் கண்டுபிடிக்கப்பட்டன
}
covers-review = அட்டைப்படங்களை மதிப்பாய்வுசெய்
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] நீங்கள் தேர்வுசெய்த 1 அட்டைப்படம் அப்படியே இருக்கிறது.
   *[other] நீங்கள் தேர்வுசெய்த { $shown } அட்டைப்படங்கள் அப்படியே இருக்கின்றன.
}
covers-kept-no-taller = { $count ->
    [one] 1 புத்தகத்துக்கு உயரமான அட்டைப்படம் இல்லை.
   *[other] { $shown } புத்தகங்களுக்கு உயரமான அட்டைப்படம் இல்லை.
}
covers-kept-not-found = எந்த மூலத்துக்கும் { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
} தெரியவில்லை.
covers-kept-failed = { $count ->
    [one] 1 புத்தகத்துக்கு
   *[other] { $shown } புத்தகங்களுக்கு
} மூலங்கள் பதிலளிக்கவில்லை.
covers-until-review = நீங்கள் அவற்றை மதிப்பாய்வுசெய்யும் வரை எந்த அட்டைப்படமும் மாறாது.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] இந்தப் புத்தகத்துக்குச் சிறந்த அட்டைப்படங்கள் இல்லை.
   *[other] இந்த { $shown } புத்தகங்களுக்குச் சிறந்த அட்டைப்படங்கள் இல்லை.
}

### The review sheet.

covers-review-title = புதிய அட்டைப்படங்களை மதிப்பாய்வுசெய்
covers-review-subtitle = { $books ->
    [one] 1 புத்தகத்துக்கு
   *[other] { $books_shown } புத்தகங்களுக்கு
} { $covers ->
    [one] 1 சிறந்த அட்டைப்படம்
   *[other] { $covers_shown } சிறந்த அட்டைப்படங்கள்
} · மாற்றீடுசெய்ய வேண்டியதைக் குறியிடவும். நீங்கள் மாற்றீடுசெய்யும் வரை எந்த அட்டைப்படமும் மாறாது.
# Why the cover of a book stays.
covers-reason-chosen = இந்த அட்டைப்படத்தை நீங்கள் தேர்வுசெய்தீர்கள். அதை விவரங்களைத் திருத்து என்பதில் மாற்றவும்.
covers-reason-no-taller = எந்த மூலத்திலும் உயரமான அட்டைப்படம் இல்லை.
covers-reason-not-found = எந்த மூலத்துக்கும் இந்தப் புத்தகம் தெரியவில்லை.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = மூலங்கள் பதிலளிக்கவில்லை. { $reason }
covers-ticked = { $count ->
    [one] 1 அட்டைப்படத்தில்
   *[other] { $shown } அட்டைப்படங்களில்
} { $ticked } குறியிடப்பட்டது
covers-replace = அட்டைப்படங்களை மாற்றீடுசெய்
covers-replace-count = { $count ->
    [one] 1 அட்டைப்படத்தை
   *[other] { $shown } அட்டைப்படங்களை
} மாற்றீடுசெய்
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] 1 அட்டைப்படம் மாற்றீடுசெய்யப்பட்டது
   *[other] { $shown } அட்டைப்படங்கள் மாற்றீடுசெய்யப்பட்டன
}.
covers-changed-since = { $count ->
    [one] தேடலுக்குப் பிறகு 1 அட்டைப்படம் மாற்றப்பட்டதால், அது அப்படியே இருக்கிறது.
   *[other] தேடலுக்குப் பிறகு { $shown } அட்டைப்படங்கள் மாற்றப்பட்டதால், அவை அப்படியே இருக்கின்றன.
}
