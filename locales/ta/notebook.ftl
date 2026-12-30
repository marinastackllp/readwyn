notebook-format-markdown = Markdown
notebook-format-plain-text = எளிய உரை
notebook-export-file = { $title } - ஹைலைட்டுகள்.{ $extension }
notebook-untitled = தலைப்பில்லாதது
notebook-word-in-book = , { $title }-இல்

notebook-title = குறிப்பேடு
notebook-tab-highlights = ஹைலைட்டுகள்
notebook-tab-words = என் சொற்கள்
notebook-search-highlights = தேடல்: ஹைலைட்டுகள், குறிப்புகள்
notebook-search-words = தேடல்: என் சொற்கள்
notebook-export = ஏற்றுமதிசெய்
notebook-exported = ஏற்றுமதிசெய்யப்பட்டது.
notebook-exported-file = “{ $file }” ஏற்றுமதிசெய்யப்பட்டது.
notebook-show-in-folder = { $system ->
    [mac] Finder-இல் காட்டு
    [windows] கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] கோப்புறையில் காட்டு
}
notebook-exported-spoken = “{ $file }” { $folder }-இல் சேமிக்கப்பட்டது.
notebook-export-chooser-opens = { $folder }-இல் கோப்புத் தேர்வியைத் திறக்கிறது…
notebook-could-not-save = கோப்பு சேமிக்கப்படவில்லை. வேறொரு கோப்புறையைத் தேர்வுசெய்துவிட்டு, மீண்டும் முயலவும்.
notebook-copy-all-highlights = அனைத்தையும் நகலெடு
notebook-open-book = புத்தகத்தைத் திற
notebook-opening-book = புத்தகத்தைத் திறக்கிறது
notebook-not-offline = இந்தப் புத்தகம் ஆஃப்லைனில் கிடைக்காது. அதன் நூலகம் மீண்டும் கிடைக்கும்போது அது திறக்கும்.

notebook-book-line = { $highlights ->
    [one] 1 ஹைலைட்
   *[other] { $highlights } ஹைலைட்டுகள்
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 ஹைலைட்
   *[other] { $highlights } ஹைலைட்டுகள்
} · { $notes ->
    [one] 1 குறிப்பு
   *[other] { $notes } குறிப்புகள்
}
notebook-chip-all = அனைத்தும் { $count }
notebook-source-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
notebook-from-a-kobo = ஒரு { $maker }
notebook-unplaced = { $system ->
    [mac] இந்த ஹைலைட்டுகள் { $from }-இலிருந்து வந்தன. இந்த Mac-இல் உள்ள நகல் வேறொரு பதிப்பு, அதில் இவற்றின் உரை இல்லை, எனவே இவற்றுக்குப் பக்கமோ சூழலோ இல்லை. இவை குறிப்பேட்டிலும் சாதனத்திலும் இருக்கும்.
   *[other] இந்த ஹைலைட்டுகள் { $from }-இலிருந்து வந்தன. இந்தக் கணினியில் உள்ள நகல் வேறொரு பதிப்பு, அதில் இவற்றின் உரை இல்லை, எனவே இவற்றுக்குப் பக்கமோ சூழலோ இல்லை. இவை குறிப்பேட்டிலும் சாதனத்திலும் இருக்கும்.
}
notebook-unplaced-tolino = இந்த ஹைலைட்டுகள் ஒரு Tolino-இலிருந்து வந்தவை. notes.txt கோப்பு புத்தகத்தில் இருப்பிடம் எதையும் தருவதில்லை, அவற்றின் குறிக்கப்பட்ட உரை புத்தகத்தில் சரியாக ஒருமுறை இல்லை, எனவே அவற்றுக்குப் பக்கமும் சூழலும் இல்லை. அவை குறிப்பேட்டில் அப்படியே இருக்கும்.
notebook-matches = { $count ->
    [one] 1 பொருத்தம்
   *[other] { $count } பொருத்தங்கள்
}
notebook-no-hits = “{ $query }”-ஐக் கொண்ட ஹைலைட்டுகளோ குறிப்புகளோ இல்லை.
notebook-no-highlights-yet = இன்னும் ஹைலைட்டுகள் இல்லை. ரீடரில் ஹைலைட் செய்யவும், அல்லது ஒரு சாதனத்தை ஒத்திசைக்கவும்.
notebook-loading = ஏற்றுகிறது…
notebook-highlights-not-loaded = ஹைலைட்டுகளை ஏற்ற முடியவில்லை
notebook-try-again = மீண்டும் முயல்
notebook-highlight-spoken = { $colour } ஹைலைட்
notebook-highlight-spoken-page = { $colour } ஹைலைட், { $page }
notebook-highlight-spoken-note = { $highlight }. குறிப்பு: { $note }
notebook-page-spoken = பக்கம் { $page }
notebook-page-estimated-spoken = சுமார் பக்கம் { $page }
notebook-percent-spoken = சுமார் { $percent }%-இல்
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = மேல், கீழ் அம்புக்குறி விசைகள் ஹைலைட்டிலிருந்து ஹைலைட்டுக்குச் செல்லும், Return அதன் செயல்களுக்குச் செல்லும்.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] 1 ஹைலைட்டை ஏற்றுமதிசெய்
   *[other] { $count } ஹைலைட்டுகளை ஏற்றுமதிசெய்
}
notebook-highlight-colour = நிறம்: { $colour }
notebook-colour-menu = நிறம்
notebook-book-first-row = { $highlight } Shift+Tab குறிப்பேட்டில் திற, ஏற்றுமதிசெய், அனைத்தையும் நகலெடு ஆகியவற்றுக்குச் செல்லும்.

notebook-words = { $count ->
    [one] 1 சொல்
   *[other] { $count } சொற்கள்
}
notebook-all-words = { $count ->
    [one] 1 சொல்
   *[other] { $count } சொற்கள்
} · அனைத்து நூலகங்களும்
notebook-all-books = அனைத்துப் புத்தகங்கள்
notebook-words-loading = ஏற்றுகிறது…
notebook-words-not-loaded = சொற்களை ஏற்ற முடியவில்லை
notebook-no-words-yet = இன்னும் சொற்கள் இல்லை
notebook-no-words-help = பொருள் பார்க்க, ரீடரில் ஒரு சொல்லை அழுத்திப் பிடிக்கவும், பின்னர் அதை என் சொற்களில் சேமிக்கவும்.
notebook-no-words-help-sync = பொருள் பார்க்க, ரீடரில் ஒரு சொல்லை அழுத்திப் பிடிக்கவும், பின்னர் அதை என் சொற்களில் சேமிக்கவும். Kobo அல்லது Kindle-இல் சேமித்த சொற்கள் ஒத்திசைவின் மூலம் வரும்: ஒத்திசைவுப் பக்கத்தில் சாதனம் → { -brand-name }-ஐ மதிப்பாய்வுசெய்யவும்.
notebook-go-to-sync = ஒத்திசைவுக்குச் செல்
notebook-no-words-hold = “{ $query }”-ஐக் கொண்ட சொற்கள் இல்லை.
notebook-words-order = புதியவை முதலில் · ஒரு சொல்லின் முழுப் பதிவைப் பார்க்க அதைக் கிளிக் செய்யவும்
notebook-copy-all-words = அனைத்தையும் நகலெடு
notebook-term-in-book = புத்தகம்: { $title }
notebook-no-entry = { $system ->
    [mac] இந்த Mac-இல் உள்ள அகராதிகளில் பதிவு இல்லை.
   *[other] இந்தக் கணினியில் உள்ள அகராதிகளில் பதிவு இல்லை.
}
notebook-no-dictionary = எந்த அகராதியும் தயாராக இல்லை. அமைப்புகள் › வாசிப்பு › பொருள் பார் என்பதில் ஒன்றைப் பதிவிறக்கவும்.
notebook-remove-words = { $count ->
    [0] அகற்று
    [one] அகற்று
   *[other] { $count } சொற்களை அகற்று
}
notebook-remove-words-name = { $count ->
    [0] { $word }-ஐ அகற்று
    [one] { $word }-ஐ அகற்று
   *[other] { $word }-இன் { $count } சொற்களை அகற்று
}
notebook-word-remove-keys = Tab { $remove } பொத்தானுக்குச் செல்லும்.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] { $word } என் சொற்களிலிருந்து அகற்றப்பட்டது.
   *[other] { $word }-இன் { $count } சொற்கள் என் சொற்களிலிருந்து அகற்றப்பட்டன.
}
notebook-not-exported = ஹைலைட்டுகள் ஏற்றுமதி செய்யப்படவில்லை. { $reason }
notebook-word-not-spoken = சொல் உச்சரிக்கப்படவில்லை. { $reason }
notebook-words-not-loaded-reason = சொற்களை ஏற்ற முடியவில்லை. { $reason }
