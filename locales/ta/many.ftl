many-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}

many-selected = தேர்ந்தெடுத்தவை: { $books }
many-bar-spoken = தேர்ந்தெடுத்தவற்றுக்கான செயல்கள்: { $books }
many-merge-hint = { $system ->
    [mac] மேலும் புத்தகங்களை ⌘-கிளிக் செய்யவும், பின்னர் … › ஒரே புத்தகமாக ஒன்றிணை…
   *[other] மேலும் புத்தகங்களை Ctrl+கிளிக் செய்யவும், பின்னர் … › ஒரே புத்தகமாக ஒன்றிணை…
}
many-bar-edit = விவரங்களைத் திருத்து…
many-bar-shelf = அலமாரியில் சேர்
many-bar-status = நிலை
many-bar-remove = அகற்று…
many-bar-clear = தேர்வை அழி
many-key-esc = Esc
many-selection-cleared = தேர்வு அழிக்கப்பட்டது
many-status-heading = நிலை: { $books }
many-status-set = நிலை { $status } என அமைக்கப்பட்டது: { $books }
many-no-status = நிலை இல்லை
many-no-status-line = புத்தகங்கள் எல்லா நிலைத் தாவல்களிலிருந்தும் வெளியேறும். முன்னேற்றம் அப்படியே இருக்கும்.
many-reread-line = 100% உள்ள புத்தகங்கள் 0%-இலிருந்து புதிய வாசிப்பைத் தொடங்கும்
many-shelves-heading = அலமாரியில் சேர்: { $books }
many-shelf-share = { $count } புத்தகங்களில் { $on }
many-shelf-add = சேர்
many-shelves-after = அலமாரிகளுக்குப் பிறகு: புதிய அலமாரி, புதிய அலமாரியின் பெயருக்கான புலம், பின்னர் சேர். கடைசி அலமாரிக்குப் பிறகு கீழ் அம்புக்குறி புலத்துக்குச் செல்லும்.
many-shelf-first-share = { $count } புத்தகங்களில் { $on }. அலமாரிகளுக்குப் பிறகு: புதிய அலமாரி, புதிய அலமாரியின் பெயருக்கான புலம், பின்னர் சேர். கடைசி அலமாரிக்குப் பிறகு கீழ் அம்புக்குறி புலத்துக்குச் செல்லும்.
many-shelf-added = { $shelf }-இல் சேர்க்கப்பட்டவை: { $books }
many-cancel = ரத்துசெய்

many-remove-title = { $books } { $library }-இலிருந்து அகற்றப்பட வேண்டுமா?
many-the-library = நூலகம்
many-quoted-title = “{ $title }”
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
many-remove-copies-stay = உங்கள் { $kind } வைத்திருக்கும் நகல்கள் அப்படியே இருக்கும்.
many-remove-cant-undo = அகற்றிய பிறகு தோன்றும் அறிவிப்பு சில வினாடிகளுக்கு “செயல்தவிர்” என்பதை வழங்கும். அதன் பிறகு அவற்றைத் திரும்பக் கொண்டுவர முடியாது. நூலகத்தின் இடத்தை நீங்கள் விடுவிக்கும்போது அவற்றின் தரவு வட்டிலிருந்து நீக்கப்படும்.
many-remove-button = அகற்று: { $books }
many-removed = { $count ->
    [one] 1 புத்தகம் அகற்றப்பட்டது
   *[other] { $shown } புத்தகங்கள் அகற்றப்பட்டன
}.

many-title = விவரங்களைத் திருத்து: { $books }
many-more = மேலும் { $count }
many-authors-others = { $first }, { $second } மற்றும் { $others ->
    [one] வேறு 1 ஆசிரியர்
   *[other] வேறு { $others } ஆசிரியர்கள்
}
many-reading = விவரங்களைப் படிக்கிறது
many-authors = ஆசிரியர்கள்
many-genres = வகைகள்
many-tags = குறிச்சொற்கள்
many-series = தொடர்
many-number = தொடரில் எண்
many-number-in-order = வரிசைப்படி எண்ணிடு
many-number-from = முதல் எண்
many-publisher = பதிப்பகம்
many-published = வெளியீடு
many-language = மொழி
many-section = 3D நூலகத்தில் பிரிவு
many-mode-replace = இதைக்கொண்டு மாற்றீடுசெய்
many-mode-add = சேர்
many-mode-remove = அகற்று
many-mixed = கலவையான மதிப்புகள்
many-add-author = ஆசிரியரைச் சேர்
many-add-genre = வகையைச் சேர்
many-add-tag = குறிச்சொல்லைச் சேர்
many-not-set = அமைக்கப்படவில்லை
many-automatic = தானியங்கு
many-automatic-line = வகைகள் மற்றும் குறிச்சொற்களிலிருந்து
many-was = முன்பு
many-undo = செயல்தவிர்
many-was-add = { $field ->
    [authors] ஒவ்வொரு புத்தகமும் அதன் பிற ஆசிரியர்களை வைத்திருக்கும்.
    [genres] ஒவ்வொரு புத்தகமும் அதன் பிற வகைகளை வைத்திருக்கும்.
   *[tags] ஒவ்வொரு புத்தகமும் அதன் பிற குறிச்சொற்களை வைத்திருக்கும்.
}
many-was-remove = இது உள்ள ஒவ்வொரு புத்தகத்திலிருந்தும் இது அகற்றப்படும்.
many-was-number = { $from } முதல் { $last } வரை, நூலகத்தின் வரிசைப்படி: { $order }
many-changes = { $count ->
    [0] மாற்றங்கள் இல்லை.
    [one] 1 மாற்றம்.
   *[other] { $count } மாற்றங்கள்.
}
many-on-device = { $count ->
    [one] இவற்றில் 1 புத்தகத்தை உங்கள் { $kind } வைத்திருக்கிறது. நீங்கள் அதை மீண்டும் அனுப்பும் வரை அதில் பழைய விவரங்களே இருக்கும்.
   *[other] இவற்றில் { $count } புத்தகங்களை உங்கள் { $kind } வைத்திருக்கிறது. நீங்கள் அவற்றை மீண்டும் அனுப்பும் வரை அவற்றில் பழைய விவரங்களே இருக்கும்.
}
many-save = சேமி: { $books }
many-saving = விவரங்களைச் சேமிக்கிறது
many-nothing-changed = எதுவும் மாறவில்லை.
many-saved = { $count ->
    [one] 1 புத்தகம் சேமிக்கப்பட்டது
   *[other] { $shown } புத்தகங்கள் சேமிக்கப்பட்டன
}.

many-discard-title = { $count ->
    [one] 1 மாற்றத்தைக் கைவிடவா?
   *[other] { $count } மாற்றங்களைக் கைவிடவா?
}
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
many-discard-text = { $fields } { $number ->
    [one] முன்பிருந்த நிலைக்குத் திரும்பும்.
   *[other] முன்பிருந்த நிலைக்குத் திரும்பும்.
}
many-keep-editing = தொடர்ந்து திருத்து
many-discard = மாற்றங்களைக் கைவிடு

many-field-mixed-spoken = { $label }, கலவையான மதிப்புகள்
many-from-spoken = முதல் எண் (காலியாக விட்டால் 1)
many-undo-spoken = { $field } புலத்தின் மாற்றத்தைச் செயல்தவிர்
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = புத்தகங்களின் நிலை சேமிக்கப்படவில்லை. { $reason }
many-shelf-on-not-saved = புத்தகங்கள் { $shelf }-இல் சேர்க்கப்படவில்லை. { $reason }
many-shelf-off-not-saved = புத்தகங்கள் { $shelf }-இலிருந்து அகற்றப்படவில்லை. { $reason }
many-details-not-loaded = புத்தகங்களின் விவரங்களை ஏற்ற முடியவில்லை. { $reason }
many-not-removed = புத்தகங்கள் அகற்றப்படவில்லை. { $reason }
