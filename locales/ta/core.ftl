## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = பதிவிறக்கம் நின்றுவிட்டது: { $reason }.
core-download-unreachable = { $system ->
    [mac] இந்த Mac-ஆல் சர்வரைத் தொடர்புகொள்ள முடியவில்லை
   *[other] இந்தக் கணினியால் சர்வரைத் தொடர்புகொள்ள முடியவில்லை
}
core-download-busy = சர்வர் பணிமிகுதியாக உள்ளது. ஒரு நிமிடம் கழித்து மீண்டும் முயலவும்
core-download-server-answered = சர்வர் கோப்பைத் தரவில்லை. பிறகு மீண்டும் முயலவும்
core-download-not-written = கோப்பை இந்தக் கணினியில் எழுத முடியாது
core-download-not-read = பதிவிறக்கிய ஒரு கோப்பைப் படிக்க முடியாது
core-download-not-kept = பதிவிறக்கிய ஒரு கோப்பைச் சேமித்து வைக்க முடியாது
core-download-lost = இணைப்பு துண்டிக்கப்பட்டது
core-download-too-large = { $what ->
    [icon] சர்வர் ஐகானின் அளவைவிட அதிகமாக அனுப்பியது
    [materials] சர்வர் மெட்டீரியல்களின் அளவைவிட அதிகமாக அனுப்பியது
    [font] சர்வர் எழுத்துருவின் அளவைவிட அதிகமாக அனுப்பியது
    [voice] சர்வர் குரலின் அளவைவிட அதிகமாக அனுப்பியது
   *[dictionary] சர்வர் அகராதியின் அளவைவிட அதிகமாக அனுப்பியது
}
core-download-not-expected = பதிவிறக்கிய ஒரு கோப்பு எதிர்பார்த்த கோப்பு அல்ல. அதைப் புதிதாகப் பதிவிறக்க மீண்டும் முயலவும்.
core-download-cannot-start = பதிவிறக்கத்தைத் தொடங்க முடியவில்லை. மற்ற ஆப்ஸிலிருந்து வெளியேறிவிட்டு, மீண்டும் முயலவும்.
core-icon-gone = சர்வரில் இந்த ஐகான் இனி இல்லை. { -brand-name }-ஐப் புதுப்பித்துவிட்டு, மீண்டும் முயலவும்.
core-materials-gone = சர்வரில் இந்த மெட்டீரியல்கள் இனி இல்லை. { -brand-name }-ஐப் புதுப்பித்துவிட்டு, மீண்டும் முயலவும்.
core-script-font-gone = சர்வரில் இந்த எழுத்துரு இனி இல்லை. { -brand-name }-ஐப் புதுப்பித்துவிட்டு, மீண்டும் முயலவும்.
core-voice-gone = சர்வரில் இந்தக் குரல் இனி இல்லை. { -brand-name }-ஐப் புதுப்பித்துவிட்டு, மீண்டும் முயலவும்.
core-dictionary-gone = சர்வரில் இந்த அகராதி இனி இல்லை. { -brand-name }-ஐப் புதுப்பித்துவிட்டு, மீண்டும் முயலவும்.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = இந்த நிறத்தின் ஐகானை அமைக்க முடியவில்லை. மீண்டும் முயலவும்.
core-icon-no-program = { -brand-name }-இன் ஒரு பகுதி காணவில்லை, அதனால் இந்த நிறத்தின் ஐகானை அமைக்க முடியாது. { -brand-name }-ஐ மீண்டும் நிறுவவும்.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = அது நிறுத்தப்பட்டது
core-icon-of-the-app = { $accent } நிறத்துக்குப் பதிவிறக்க ஐகான் இல்லை: அது ஆப்பின் ஐகான்.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] இந்த Mac-இல் “{ $name }” என்ற அகராதி இல்லை. வேறோர் அகராதியைத் தேர்வுசெய்யவும்.
   *[other] இந்தக் கணினியில் “{ $name }” என்ற அகராதி இல்லை. வேறோர் அகராதியைத் தேர்வுசெய்யவும்.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } இந்த Mac-இல் உள்ளது, அதற்குப் பதிவிறக்கம் தேவையில்லை.
   *[other] { $name } இந்தக் கணினியில் உள்ளது, அதற்குப் பதிவிறக்கம் தேவையில்லை.
}
core-dictionary-not-removed = { $name } அகற்றப்படவில்லை. மீண்டும் முயலவும்.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = “{ $id }” என்ற அடுக்கு இல்லை.
core-materials-not-removed = மெட்டீரியல்கள் அகற்றப்படவில்லை. மீண்டும் முயலவும்.
core-script-font-not-removed = எழுத்துரு அகற்றப்படவில்லை. மீண்டும் முயலவும்.

### The voices and Listen.

core-voice-not-found = “{ $voice }” என்ற குரல் இல்லை. வேறொரு குரலைத் தேர்வுசெய்யவும்.
core-voice-language-needed = மொழி தேவை.
core-voice-other-language = { $voice } இந்த மொழியைப் பேசாது.
core-voices-not-removed = குரல்கள் அகற்றப்படவில்லை. மீண்டும் முயலவும்.
core-voice-did-not-load = குரல் ஏற்றப்படவில்லை. வேறொரு குரலைத் தேர்வுசெய்யவும்.
core-voice-no-sample = { $voice }-க்கு இன்னும் மாதிரி இல்லை.
core-voice-none-for-book = புத்தகத்தின் மொழியில் எந்தக் குரலும் இந்தக் கணினியில் இல்லை.
core-audiobook-cannot-start = ஒலிப்புத்தகத்தை உருவாக்குவதைத் தொடங்க முடியவில்லை. மற்ற ஆப்ஸிலிருந்து வெளியேறிவிட்டு, மீண்டும் முயலவும்.
core-audiobook-not-removed = ஒலிப்புத்தகம் அகற்றப்படவில்லை. மீண்டும் முயலவும்.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = EPUB, MOBI, PDF, OEB அல்லது காமிக் கோப்பு அல்ல
core-file-does-not-read = கோப்பு சேதமடைந்துள்ளது, அல்லது அது முழுமையான புத்தகம் அல்ல
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = கோப்பில் நகல் பாதுகாப்பு உள்ளது, { -brand-name } அதைத் திறக்காது
core-file-changed-while-added = சேர்க்கும்போது கோப்பு மாறியது; கோப்பை மீண்டும் சேர்க்கவும்
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = கோப்பைப் படிக்க முடியவில்லை: இந்தக் கோப்பில் படிக்கும் நிரல் தோல்வியடைந்தது
# The book has a file of this format: "The book has a PDF file already."
core-format-already = புத்தகத்தில் ஏற்கெனவே ஒரு { $format } கோப்பு உள்ளது.
core-no-book-file = { $title }-க்குப் புத்தகக் கோப்பு இல்லை
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = புத்தகத்தில் எண்ணுவதற்கு உரை இல்லை. அதன் சொல் எண்ணிக்கையும் பக்க எண்ணிக்கையும் முன்பு இருந்தபடியே இருக்கும்.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = புத்தகம் இனி நூலகத்தில் இல்லை. வேறொரு புத்தகத்தைத் தேர்வுசெய்யவும்.
core-page-too-large = பக்கம் காட்ட முடியாத அளவுக்குப் பெரியது: { $width } x { $height } பிக்சல்கள். தொடர்ந்து படிக்கப் பக்கத்தைப் புரட்டவும்.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = பக்கம் சேதமடைந்துள்ளது, அல்லது அது படம் அல்ல. தொடர்ந்து படிக்கப் பக்கத்தைப் புரட்டவும்.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = பக்கம் காட்ட முடியாத அளவுக்குச் சிக்கலானது. தொடர்ந்து படிக்கப் பக்கத்தைப் புரட்டவும்.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = பக்கம் காமிக்குக்கு வெளியே உள்ள கோப்புகளைப் பயன்படுத்துகிறது, அதனால் அது காட்டப்படவில்லை. தொடர்ந்து படிக்கப் பக்கத்தைப் புரட்டவும்.
core-book-needs-title = புத்தகத்துக்குத் தலைப்பு தேவை.
core-cover-not-image = அட்டைப்படம் JPEG, PNG அல்லது GIF படம் அல்ல. வேறொரு படத்தைத் தேர்வுசெய்யவும்.
core-file-has-no-cover = புத்தகக் கோப்பில் அட்டைப்படம் இல்லை.
core-bookmark-too-long = புக்மார்க்கின் உரை மிக நீளமாக உள்ளது. சிறிய உரையைப் பயன்படுத்தவும்.

### Find better covers and Fetch missing details.

core-covers-select-books = அட்டைப்படங்களைக் கண்டுபிடிக்க வேண்டிய புத்தகங்களைத் தேர்ந்தெடுக்கவும்.
core-covers-wait = அட்டைப்படங்கள் கண்டுபிடிக்கப்படும் வரை காத்திருக்கவும்.
core-no-metadata-source = மெட்டாடேட்டா மூலம் எதுவும் இல்லை.
core-details-wait = விவரங்கள் கண்டுபிடிக்கப்படும் வரை காத்திருக்கவும்.

### The access of the app to a folder.

core-no-access = macOS { -brand-name }-க்கு { $folder }-ஐ அணுக அனுமதி வழங்கவில்லை. கோப்புறையை மீண்டும் தேர்வுசெய்யவும்.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { $folder }-ஐ அணுக { -brand-name }-க்கு அனுமதி இல்லை. அமைப்புகள் › நூலகங்கள் › கட்டளை வரி என்பதில் அந்தக் கோப்புறையை அனுமதித்துவிட்டு, மீண்டும் முயலவும்.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = .readwyn/device-id கோப்பில் உள்ள இந்த இ-ரீடரின் ID-ஐ { -brand-name }-ஆல் படிக்க முடியவில்லை. { -brand-name }-இன் புதிய பதிப்பு அதை எழுதியிருக்கலாம், அல்லது கோப்பு சேதமடைந்திருக்கலாம். { -brand-name } கோப்பை அப்படியே வைத்திருக்கும், இ-ரீடரில் எதையும் எழுதாது. { -brand-name }-ஐப் புதுப்பிக்கவும், அல்லது இ-ரீடரைப் புதிய சாதனமாக்கக் கோப்பை அகற்றவும்.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = படிக்காதது
core-sync-state-reading = தற்போது படிப்பது
core-sync-state-finished = படித்து முடித்தது
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } நிமி.
core-sync-hours = { $hours } ம.நே.
core-sync-hours-minutes = { $hours } ம.நே. { $minutes } நிமி.
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } வினாடி
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · { $date } அன்று படித்தது
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (தயாரிப்பு { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = சாதனத்தில் உள்ள நகலில் இதன் இருப்பிடம் இல்லை ({ $reason }).
core-sync-progress-stays = முன்னேற்றம் { -brand-name }-இல் இருக்கும். { $reason }
core-sync-no-epub = நூலகத்தில் இந்தப் புத்தகத்துக்கு EPUB இல்லை
core-sync-no-highlights-kindle = ஹைலைட்டுகள் Kindle-க்குச் செல்லாது
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: ஹைலைட்டுகள் சாதனத்துக்குச் செல்ல முடியாது: { $reason }
core-sync-out-of-date = இந்த முன்னோட்டம் காலாவதியானது. ஒத்திசைவை மீண்டும் திறக்கவும்.
core-sync-other-device = இப்போது வேறொரு சாதனம் இணைக்கப்பட்டுள்ளது. ஒத்திசைவை மீண்டும் திறக்கவும்.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] Kobo இன்னும் { $files } என்ற புத்தகத்தைச் சேர்க்கிறது. Kobo-ஐ வெளியேற்றி, சேர்த்து முடிக்க விட்டு, மீண்டும் இணைக்கவும்.
   *[other] Kobo இன்னும் { $count } புத்தகங்களைச் சேர்க்கிறது ({ $files }). Kobo-ஐ வெளியேற்றி, சேர்த்து முடிக்க விட்டு, மீண்டும் இணைக்கவும்.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = சாதனத்தில் இல்லை. முதலில் அதன் புத்தகப் பக்கத்திலிருந்து அதை அனுப்பவும்.
core-sync-not-in-library = இந்த நூலகத்தில் இல்லை.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = சாதனத்தில் உள்ள என் சொற்கள் பட்டியலின் சொற்களைப் படிக்க முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = சாதனத்தில் உள்ள ஹைலைட்டுகளைப் படிக்க முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-ratings-left-out = சாதனத்தில் உள்ள மதிப்பீடுகளைப் படிக்க முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-collections-left-out = சாதனத்தில் உள்ள தொகுப்புகளைப் படிக்க முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = சாதனத்தில் உள்ள ஹைலைட்டுகளைப் பாதுகாப்பாக மாற்ற முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றின் மாற்றங்களை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-ratings-not-written = சாதனத்தில் உள்ள மதிப்பீடுகளைப் பாதுகாப்பாக மாற்ற முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றின் மாற்றங்களை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-reading-not-written = சாதனத்தில் உள்ள வாசிப்பு முன்னேற்றத்தைப் பாதுகாப்பாக மாற்ற முடியாது, அதனால் இந்த ஒத்திசைவு அதன் மாற்றங்களை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-collections-not-written = சாதனத்தில் உள்ள தொகுப்புகளைப் பாதுகாப்பாக மாற்ற முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றின் மாற்றங்களை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-sync-words-not-written = சாதனத்தில் உள்ள என் சொற்கள் பட்டியலின் சொற்களைப் பாதுகாப்பாக மாற்ற முடியாது, அதனால் இந்த ஒத்திசைவு அவற்றின் மாற்றங்களை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = சாதனத்தில் உள்ள ஒரு ஹைலைட் அல்லது குறிப்பு ஒத்திசைக்க முடியாத அளவுக்கு நீளமானது, அதனால் இந்த ஒத்திசைவு அதை விலக்குகிறது. ஒத்திசைவின் மீதிப் பகுதி தொடர்கிறது.
core-device-not-ejected = சாதனத்தை வெளியேற்ற முடியவில்லை. சிறிது நேரம் காத்திருந்து, மீண்டும் முயலவும்.
core-device-in-use = சாதனத்தை வெளியேற்ற முடியவில்லை: வேறொரு நிரல் அதைப் பயன்படுத்துகிறது. அந்த நிரலை மூடிவிட்டு, மீண்டும் முயலவும்.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = சாதனத்தை உரிய நேரத்தில் வெளியேற்ற முடியவில்லை. மீண்டும் முயலவும்.
core-device-unknown = இந்தச் சாதனத்தை எந்த நூலகமும் அறியாது.
# The name of a device that has no name.
core-device-name = சாதனம்
core-device-book-not-there = இந்தப் புத்தகம் சாதனத்தில் இல்லை. சாதனத்தின் புத்தகங்களைக் காண மீண்டும் ஒத்திசைக்கவும்.
core-device-not-connected = சாதனம் இணைக்கப்படவில்லை. அதை இணைத்துவிட்டு, மீண்டும் முயலவும்.
core-device-still-writing = { -brand-name } இன்னும் சாதனத்தில் எழுதுகிறது. ஒத்திசைவு முடிந்ததும் மீண்டும் முயலவும்.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = இந்தப் பெயரில் காப்புப்பிரதி எதுவும் இல்லை. வேறொரு காப்புப்பிரதியைத் தேர்வுசெய்யவும்.
core-backup-other-kind = இந்தக் காப்புப்பிரதி வேறு வகை இ-ரீடருடையது. இந்த இ-ரீடரின் காப்புப்பிரதியைத் தேர்வுசெய்யவும்.
core-backup-other-device = இந்தக் காப்புப்பிரதி வேறோர் இ-ரீடருடையது. இந்த இ-ரீடரின் காப்புப்பிரதியைத் தேர்வுசெய்யவும்.
core-kindle-converter-failed = இந்தப் புத்தகத்தில் மாற்றி தோல்வியடைந்தது
core-kindle-no-comics = Kindle காமிக்ஸைப் படிக்காது
core-book-no-epub = புத்தகத்தில் EPUB கோப்பு இல்லை
core-kindle-link-out = சாதனத்தில் உள்ள புத்தகத்தின் கோப்புறை சாதனத்துக்கு வெளியே செல்லும் ஓர் இணைப்பு
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = Tolino காமிக்ஸைப் படிக்காது
core-tolino-no-file = Tolino EPUB, PDF, TXT ஆகியவற்றைப் படிக்கும், இந்தப் புத்தகத்துக்கு EPUB அல்லது PDF கோப்பு இல்லை
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] 1 ஹைலைட்டின் குறிக்கப்பட்ட உரை புத்தகத்தில் சரியாக ஒருமுறை இல்லை, எனவே அந்த ஹைலைட் புத்தகத்தில் இருப்பிடம் இல்லாமல் வருகிறது.
   *[other] { $count } ஹைலைட்டுகளின் குறிக்கப்பட்ட உரை புத்தகத்தில் சரியாக ஒருமுறை இல்லை, எனவே அந்த ஹைலைட்டுகள் புத்தகத்தில் இருப்பிடம் இல்லாமல் வருகின்றன.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] notes.txt-இன் 1 பதிவு { -brand-name }-க்குத் தெரியாத வடிவில் உள்ளது, எனவே இந்த ஒத்திசைவு அதை விலக்குகிறது.
   *[other] notes.txt-இன் { $count } பதிவுகள் { -brand-name }-க்குத் தெரியாத வடிவில் உள்ளன, எனவே இந்த ஒத்திசைவு அவற்றை விலக்குகிறது.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Tolino-இன் சேமிப்பகம் அதன் மாடலைக் குறிப்பிடுவதில்லை.
core-tolino-lacks-firmware = இந்த Tolino அதன் ஃபர்ம்வேர் பதிப்பை அதன் சேமிப்பகத்தில் எழுதுவதில்லை.
core-tolino-lacks-progress = Tolino அதன் முன்னேற்றத்தைச் சாதனத்தின் உள்ளே ஒரு தரவுத்தளத்தில் வைத்திருக்கிறது, அங்கே கணினியால் அணுக முடியாது.
core-tolino-lacks-status = Tolino அதன் வாசிப்பு நிலையைச் சாதனத்தின் உள்ளே வைத்திருக்கிறது, அங்கே கணினியால் அணுக முடியாது.
core-tolino-lacks-rating = கணினியால் அணுகக்கூடிய எந்த மதிப்பீட்டையும் Tolino வைத்திருப்பதில்லை.
core-tolino-lacks-time = கணினியால் அணுகக்கூடிய படித்த நேரம் எதையும் Tolino வைத்திருப்பதில்லை.
core-tolino-lacks-colours = Tolino-இன் notes.txt கோப்பில் நிறங்கள் இல்லை. ஹைலைட்டுகள் மஞ்சள் நிறத்தில் வருகின்றன, { -brand-name }-இல் அமைத்த நிறம் அப்படியே இருக்கிறது.
core-tolino-lacks-deletions = notes.txt கோப்பு வளர மட்டுமே செய்யும்: Tolino-இல் நீங்கள் நீக்கும் ஹைலைட் கோப்பில் அப்படியே இருக்கும், எனவே { -brand-name }-இலும் அது அப்படியே இருக்கும்.
core-tolino-lacks-highlights-to-device = Tolino அதன் ஹைலைட்டுகளைச் சாதனத்தின் உள்ளே வைத்திருக்கிறது. notes.txt-இல் உள்ள அவற்றின் நகலை மட்டுமே கணினியால் படிக்க முடியும்.
core-tolino-lacks-words = கணினியால் அணுகக்கூடிய, சேமித்த சொற்களின் பட்டியல் எதையும் Tolino வைத்திருப்பதில்லை.
core-tolino-lacks-collections = Tolino அதன் தொகுப்புகளைச் சாதனத்தின் உள்ளே வைத்திருக்கிறது. ஓர் அலமாரியின் புத்தகத்தை நீங்கள் அனுப்பும்போது, அது அந்த அலமாரியின் கோப்புறைக்குச் செல்லும், Tolino அந்தக் கோப்புறையிலிருந்து ஒரு தொகுப்பை உருவாக்கும்.
core-tolino-lacks-collections-old = Tolino அதன் தொகுப்புகளைச் சாதனத்தின் உள்ளே வைத்திருக்கிறது, இந்த ஃபர்ம்வேர் கோப்புறையிலிருந்து தொகுப்பை உருவாக்குவதில்லை. நீங்கள் அனுப்பும் புத்தகம் Books கோப்புறைக்குச் செல்லும்.
core-tolino-lacks-collections-unknown = Tolino அதன் தொகுப்புகளைச் சாதனத்தின் உள்ளே வைத்திருக்கிறது. இந்த Tolino அதன் ஃபர்ம்வேர் பதிப்பைத் தெரிவிப்பதில்லை, எனவே நீங்கள் அனுப்பும் புத்தகம் Books கோப்புறைக்குச் செல்லும், அங்கே எல்லா ஃபர்ம்வேர்களும் அதைக் கண்டுபிடிக்கும்.

### My Words on a device.

core-word-not-in-library = அதன் புத்தகம், “{ $title }”, இந்த நூலகத்தில் இல்லை.
core-word-book-not-on-device = அதன் புத்தகம் சாதனத்தில் இல்லை.
core-word-other-library = அதன் புத்தகம் வேறொரு நூலகத்தில் உள்ளது.
core-word-title-not-on-device = அதன் புத்தகம், “{ $title }”, சாதனத்தில் இல்லை.
core-word-no-book = { -brand-name }-இல் அதற்குப் புத்தகம் இல்லை.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = { $fields } இல்லை
core-health-small-cover = அட்டைப்படத்தின் உயரம் { $height } பிக்சல்கள்
core-health-isbn = { $why ->
    [digit] ISBN { $isbn }-இன் சரிபார்ப்பு இலக்கம் தவறு
   *[length] ISBN { $isbn }-இன் நீளம் தவறு
}
core-health-series-in-title = தலைப்பில் “{ $part }”
core-health-title-case = { $case ->
    [upper] தலைப்பு பெரிய எழுத்துகளில்
   *[lower] தலைப்பு சிறிய எழுத்துகளில்
}
core-health-author-case = { $case ->
    [upper] ஆசிரியர் பெரிய எழுத்துகளில்: { $author }
   *[lower] ஆசிரியர் சிறிய எழுத்துகளில்: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } மேலும் 1 சிக்கல் உள்ளது.
   *[other] { $first } மேலும் { $more } சிக்கல்கள் உள்ளன.
}
core-health-drm = EPUB-இல் எழுத்துரு அல்லாத, மறையாக்கப்பட்ட ஒரு கோப்பு உள்ளது
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = சீரமைப்பு கணக்கிடும் ஒவ்வொரு விவரமும் தேர்ந்தெடுத்த புத்தகங்களில் உள்ளது.
core-health-series-gap-one = { $series }: புத்தகம் { $number } இல்லை
core-health-series-gap = { $series }: புத்தகங்கள் { $first }–{ $last } இல்லை
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = { $series }-இன் புத்தகம் { $number }, “{ $title }”-ஐப் போலவே
core-health-series-order = புத்தகம் { $number } { $year }-இல் வெளிவந்தது, புத்தகம் { $before }-க்கு முன் ({ $before_year })
core-health-spelling = “{ $name }”, “{ $main }” என்றும் எழுதப்படுகிறது
core-health-epub-not-open = EPUB திறக்கவில்லை: கோப்பு சேதமடைந்துள்ளது.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = புத்தகக் கோப்பு ஓர் இணைப்பு, ஒரு பைப், அல்லது ஒரு சாதனம்; அது கோப்பு அல்ல. { -brand-name } அதைப் படிக்காது. புத்தகத்தை அதன் கோப்பிலிருந்து மீண்டும் சேர்க்கவும்.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Open Library பதிப்பு { $id }
core-health-same-text = புத்தகங்களின் உரை பொருந்துகிறது
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = ஒரே தொடர், எண், தொகுதி
core-health-same-work = Open Library படைப்பு { $id }
core-health-same-title = ஒரே தலைப்பு, ஆசிரியர்
core-health-same-file = ஒரே கோப்பு
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, புத்தகம் { $number }
core-health-changed-since-preview = முன்னோட்டத்துக்குப் பிறகு “{ $title }” மாறியுள்ளது. சோதனையை மீண்டும் திறக்கவும்.
core-health-title-needed = புத்தகத்துக்குத் தலைப்பு தேவை

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = என் நூலகம்
core-library-exists = “{ $name }” என்ற பெயரில் ஒரு நூலகம் ஏற்கெனவே உள்ளது.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = { -brand-name }-இன் புதிய பதிப்பு இந்த நூலகத்தை உருவாக்கியது. அதைத் திறக்க { -brand-name }-ஐப் புதுப்பிக்கவும்.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name }-ஆல் { $what ->
    [server] { -brand-name } சர்வரின் அமைப்புகளைப்
    [access] readwyn-cli பயன்படுத்தக்கூடிய கோப்புறைகளின் பட்டியலைப்
    [tasks] { -brand-name } தொடரும் பணிகளின் பட்டியலைப்
    [connection] மற்ற சாதனத்துடனான இணைப்பின் கோப்பைப்
   *[other] அதன் அமைப்புகளின் ஒரு கோப்பைப்
} படிக்க முடியவில்லை. { -brand-name }-இன் புதிய பதிப்பு அதை எழுதியிருக்கலாம், அல்லது அது சேதமடைந்திருக்கலாம். { -brand-name } அதை அப்படியே வைத்திருக்கும்.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name }-ஆல் இப்போது { $what ->
    [server] { -brand-name } சர்வரின் அமைப்புகளைப்
    [access] readwyn-cli பயன்படுத்தக்கூடிய கோப்புறைகளின் பட்டியலைப்
    [tasks] { -brand-name } தொடரும் பணிகளின் பட்டியலைப்
    [connection] மற்ற சாதனத்துடனான இணைப்பின் கோப்பைப்
   *[other] இந்தக் கோப்பைப்
} படிக்க முடிகிறது, எனவே அது அதை மீட்டமைக்காது.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = ஒரே ஒரு நூலகம் மட்டும் இருப்பதால் அதை நீக்க முடியாது. முதலில் வேறொரு நூலகத்தை உருவாக்கவும்.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = நூலகம் நீக்கப்பட்டது, ஆனால் அதன் கோப்புறை அப்படியே உள்ளது: { $folder }. கோப்புறையை நீங்களே நீக்கவும்.
core-jobs-busy = நூலகம் ஓர் இறக்குமதியை இயக்குகிறது, அதன் இடத்தை விடுவிக்கிறது, அல்லது அட்டைப்படங்களையோ விவரங்களையோ தேடுகிறது. அது முடியும் வரை காத்திருக்கவும்.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } எதிர்பாராத ஒரு சிக்கலைச் சந்தித்தது. அதை மீண்டும் தொடங்கவும்.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = புத்தகம் { $book }: மாற்றப்பட்ட EPUB 3 இல்லாமல் அசல் அப்படியே இருக்கும்: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] மேலும் 1 எச்சரிக்கை காட்டப்படவில்லை
   *[other] மேலும் { $count } எச்சரிக்கைகள் காட்டப்படவில்லை
}
core-calibre-choose-folder = calibre நூலகக் கோப்புறையைத் தேர்வுசெய்யவும்.
core-calibre-not-a-library = { $folder } ஒரு calibre நூலகம் அல்ல: அதில் metadata.db கோப்பு இல்லை. உங்கள் calibre நூலகத்தின் கோப்புறையைத் தேர்வுசெய்யவும்.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = calibre நூலகம்
core-import-stopped = இறக்குமதி முடிவதற்கு முன்பே நின்றது. அதை மீண்டும் தொடங்கவும்.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = அழைப்பு இயங்கும் முன்பே நூலகங்கள் வேறொரு செயல்முறைக்கு மாறிவிட்டன. சிறிது நேரத்தில் மீண்டும் முயலவும்.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = நூலகங்கள் { -brand-name } சர்வருக்கு நகர்கின்றன, அல்லது அதிலிருந்து நகர்கின்றன. சிறிது நேரத்தில் மீண்டும் முயலவும்.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] முதுகு ஒரு JPEG, PNG அல்லது GIF படம் அல்ல. வேறொரு படத்தைத் தேர்வுசெய்யவும்.
   *[cover] அட்டைப்படம் ஒரு JPEG, PNG அல்லது GIF படம் அல்ல. வேறொரு படத்தைத் தேர்வுசெய்யவும்.
}
core-image-too-large = { $what ->
    [spine] முதுகுப் படம் { $size } MB-ஐவிடப் பெரியது. சிறிய படத்தைத் தேர்வுசெய்யவும்.
   *[cover] அட்டைப்படம் { $size } MB-ஐவிடப் பெரியது. சிறிய படத்தைத் தேர்வுசெய்யவும்.
}
core-no-device = எந்தச் சாதனமும் இணைக்கப்படவில்லை.
core-no-source-cover = இந்தப் புத்தகத்துக்கான அட்டைப்படம் எந்த மூலத்திலும் இல்லை.
core-source-no-cover = { $source }-இல் இந்தப் புத்தகத்துக்கான அட்டைப்படம் இல்லை.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } பணிமிகுதியாக உள்ளது. சில நிமிடங்கள் கழித்து மீண்டும் முயலவும்.
# The request did not reach the source.
core-source-unreachable = { -brand-name }-ஆல் { $source }-ஐத் தொடர்புகொள்ள முடியவில்லை. இணைய இணைப்பைச் சரிபார்க்கவும்.
# The source answered with an error of its own.
core-source-failed = { $source }-ஆல் இப்போது பதிலளிக்க முடியவில்லை. பிறகு மீண்டும் முயலவும்.
# The source answered with a text that is not what it gives.
core-source-unreadable = { -brand-name }-ஆல் படிக்க முடியாத பதிலை { $source } அளித்தது. பிறகு மீண்டும் முயலவும்.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = { $source }-இன் அட்டைப்படம் { -brand-name } பயன்படுத்தக்கூடிய படம் அல்ல. வேறொரு மூலத்தின் அட்டைப்படத்தைத் தேர்வுசெய்யவும்.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source }-க்கு இந்தப் புத்தகம் தெரியாது. தலைப்பையும் ஆசிரியரையும் சரிபார்க்கவும், அல்லது வேறொரு மூலத்தை முயலவும்.
core-connect-account-first = முதலில் உங்கள் { $service } கணக்கை இணைக்கவும்.
# The request did not reach the service.
core-service-unreachable = { -brand-name }-ஆல் { $service }-ஐத் தொடர்புகொள்ள முடியவில்லை. இணைய இணைப்பைச் சரிபார்க்கவும்.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } பணிமிகுதியாக உள்ளது. சில நிமிடங்கள் கழித்து மீண்டும் முயலவும்.
# The service answered with an error of its own.
core-service-failed = { $service }-ஆல் இப்போது பதிலளிக்க முடியவில்லை. பிறகு மீண்டும் முயலவும்.
# The service answered with a text that is not what it gives.
core-service-unreadable = { -brand-name }-ஆல் படிக்க முடியாத பதிலை { $service } அளித்தது. பிறகு மீண்டும் முயலவும்.
core-service-another-book = இந்த நூலகத்திலுள்ள மற்றொரு புத்தகம் ஏற்கனவே { $service }-இல் உள்ள இந்தப் புத்தகத்துடன் ஒத்திசைக்கப்படுகிறது.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } அணுகலை மறுத்தது. உங்கள் { $service } கணக்கை மீண்டும் இணைக்கவும்.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = முதலில் அமைப்புகள் › வாசிப்புச் சேவைகள் என்பதில் { $service }-க்கான டெவலப்பர் விசையைச் சேர்க்கவும்.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = விசையையும் ரகசியத்தையும் உள்ளிடவும்.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = இந்த விசை அல்லது ரகசியம் { $service }-க்கு மிக நீளமானது. இரண்டையும் சரிபார்த்துவிட்டு, மீண்டும் சேமிக்கவும்.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } இந்த விசையையும் ரகசியத்தையும் ஏற்கவில்லை. இரண்டையும் சரிபார்த்துவிட்டு, மீண்டும் சேமிக்கவும்.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = இந்தக் கோப்பு Goodreads நூலக ஏற்றுமதி அல்ல: அதில் “{ $column }” நெடுவரிசை இல்லை. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = இந்தக் கோப்பு Goodreads நூலக ஏற்றுமதி அல்ல: இது CSV கோப்பு அல்ல. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = இந்தக் கோப்பு இறக்குமதிக்கு மிகப் பெரியது: { -brand-name } அதிகபட்சம் { $size } MB-ஐயும் 1,00,000 புத்தகங்களையும் படிக்கும். எதுவும் இறக்குமதிசெய்யப்படவில்லை. கோப்பைப் பிரித்து, ஒவ்வொரு பகுதியையும் இறக்குமதிசெய்யவும்.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = கடைசி ஒத்திசைவின்போது இந்தப் புத்தகம் { $service }-இல் “currently-reading” அலமாரியில் இல்லை. முதலில் { $service }-உடன் அதன் நிலையை ஒத்திசைக்கவும்.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name }-ஆல் இந்த Mac-இன் Keychain-ஐப் பயன்படுத்த முடியவில்லை. Keychain-இன் பூட்டைத் திறந்துவிட்டு, மீண்டும் முயலவும்.
   *[other] { -brand-name }-ஆல் இந்தக் கணினியின் ரகசியச் சேமிப்பகத்தைப் பயன்படுத்த முடியவில்லை. அதன் பூட்டைத் திறந்துவிட்டு, மீண்டும் முயலவும்.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name }-ஆல் “{ $name }”-ஐத் திறக்க முடியாது. கோப்பு சேதமடைந்துள்ளது, அல்லது அது புத்தகம் அல்ல. புத்தகத்தின் வேறொரு நகலைத் திறக்கவும்.
core-open-gone = “{ $name }” இனி அங்கு இல்லை. கோப்பைக் கண்டுபிடித்து, அதை மீண்டும் திறக்கவும்.
core-open-no-access = { -brand-name }-க்கு “{ $name }”-க்கான அணுகல் இல்லை. { -brand-name }-க்கு அணுகல் வழங்க, கோப்பை மீண்டும் தேர்வுசெய்யவும்.
core-open-cannot-read = { -brand-name }-ஆல் “{ $name }”-ஐப் படிக்க முடியாது. கோப்பை மீண்டும் நகலெடுத்து, அந்த நகலைத் திறக்கவும்.
core-open-folder = “{ $name }” ஒரு கோப்புறை, புத்தகக் கோப்பு அல்ல. ஒரு புத்தகக் கோப்பைத் தேர்வுசெய்யவும்.
core-open-not-a-book = “{ $name }” ஒரு புத்தகக் கோப்பு அல்ல. ஒரு புத்தகக் கோப்பைத் தேர்வுசெய்யவும்.
core-open-too-large = “{ $name }” திறக்க முடியாத அளவுக்குப் பெரியது: வரம்பு { $size } GB.
core-reader-no-epub = { $title }-இல் EPUB கோப்பு இல்லை
core-narration-no-part = விவரிப்பின் இந்தப் பகுதி புத்தகத்தில் இல்லை. வேறோர் இடத்திலிருந்து கேட்கவும்.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = இந்தப் புத்தகத்தின் ஒலி சேதமடைந்துள்ளது, அதனால் அது இயங்காது.

### Merge and split of books.

core-omnibus-comic = “{ $title }” ஒரு காமிக். காமிக்ஸை ஒன்றிணைக்கவோ பிரிக்கவோ முடியாது.
core-omnibus-no-epub = “{ $title }”-இல் EPUB இல்லை.
core-omnibus-two-books = ஒன்றிணைக்க இரண்டு அல்லது அதற்கு மேற்பட்ட புத்தகங்கள் தேவை.
core-omnibus-check-entry = புதிய புத்தகத்தைத் தொடங்க ஒரு பதிவைக் குறியிடவும்.

### The fonts of the reader.

core-font-unreadable = { -brand-name }-ஆல் இந்தக் கோப்பைப் படிக்க முடியவில்லை. எழுத்துருக் கோப்பை மீண்டும் தேர்வுசெய்யவும்.
core-font-damaged = இந்த எழுத்துருக் கோப்பு சேதமடைந்துள்ளது. வேறோர் எழுத்துருக் கோப்பைத் தேர்வுசெய்யவும்.
core-font-exists = { -brand-name }-இல் “{ $family }” என்ற எழுத்துரு ஏற்கெனவே உள்ளது.
core-font-too-many = { -brand-name }-ஆல் மேலும் எழுத்துருக்களைச் சேமித்து வைக்க முடியாது. முதலில் ஓர் எழுத்துருவை அகற்றவும்.
core-font-not-kept = { -brand-name }-ஆல் எழுத்துருவைச் சேமித்து வைக்க முடியவில்லை. மீண்டும் முயலவும்.
core-font-not-removed = { -brand-name }-ஆல் எழுத்துருவை அகற்ற முடியவில்லை. மீண்டும் முயலவும்.

### Smart shelves.

core-smart-shelf-exists = இந்தப் பெயரில் ஓர் அலமாரி உள்ளது.
core-smart-needs-name = ஸ்மார்ட் அலமாரிக்குப் பெயர் தேவை.
core-smart-name-too-long = அலமாரியின் பெயர் மிக நீளமாக உள்ளது. சிறிய பெயரைப் பயன்படுத்தவும்.
core-smart-rules-too-long = இந்த விதிகள் மிக நீளமாக உள்ளன. சில விதிகளை அகற்றவும்.
core-smart-needs-rule = ஸ்மார்ட் அலமாரிக்குக் குறைந்தது ஒரு விதி தேவை, ஒவ்வொரு விதியும் முழுமையாக இருக்க வேண்டும்.
core-smart-gone = இந்த ஸ்மார்ட் அலமாரி இனி இல்லை. புதிய ஸ்மார்ட் அலமாரியை உருவாக்கவும்.
core-smart-too-many = இந்த நூலகத்தில் மிக அதிகமான ஸ்மார்ட் அலமாரிகள் உள்ளன. முதலில் ஒரு ஸ்மார்ட் அலமாரியை அகற்றவும்.
core-smart-name-taken = இந்தப் பெயரில் ஒரு ஸ்மார்ட் அலமாரி உள்ளது.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = புத்தகக் கோப்பில் முதுகுப் படம் இல்லை.
core-spine-not-image = முதுகு ஒரு JPEG, PNG, GIF, TIFF, WebP அல்லது BMP படம் அல்ல. வேறொரு படத்தைத் தேர்வுசெய்யவும்.
core-word-none = சேமிக்க எந்தச் சொல்லும் இல்லை.
core-notebook-search-too-long = தேடல் மிக நீளமாக உள்ளது: அதில் அதிகபட்சம் { $max } எழுத்துகள் இருக்கலாம்.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = அமெரிக்க
core-accent-brazilian = பிரேசிலிய
core-accent-british = பிரிட்டிஷ்
core-accent-british-scottish = பிரிட்டிஷ் · ஸ்காட்டிஷ்
core-accent-chinese = சீன
core-accent-czech = செக்
core-accent-dutch = டச்சு
core-accent-finnish = ஃபின்னிஷ்
core-accent-flemish = ஃபிளெமிஷ்
core-accent-french = பிரெஞ்சு
core-accent-german = ஜெர்மன்
core-accent-italian = இத்தாலிய
core-accent-polish = போலிஷ்
core-accent-russian = ரஷ்ய
core-accent-spanish = ஸ்பானிஷ்

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name }-ஆல் readwyn-cli-ஐ நிறுவ முடியவில்லை. மீண்டும் முயலவும், அல்லது கட்டளையை நகலெடுத்து Terminal-இல் இயக்கவும்.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli என்பது { -brand-name }.app-இன் ஒரு பகுதி. அதை ஆப்பிலிருந்து நிறுவவும்.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name }-ஆல் readwyn-cli-ஐத் தானாக நிறுவ முடியாது. கட்டளையை நகலெடுத்து Terminal-இல் இயக்கவும்.
