import-add-prompt = சேர்
import-adding-books = புத்தகங்களைச் சேர்க்கிறது
import-adding-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தைச் சேர்க்கிறது
import-converting-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தை EPUB 3-க்கு மாற்றுகிறது
import-uploading-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தைப் பதிவேற்றுகிறது
import-added = { $count ->
    [0] எந்தப் புத்தகமும் சேர்க்கப்படவில்லை.
    [one] 1 புத்தகம் சேர்க்கப்பட்டது.
   *[other] { $count } புத்தகங்கள் சேர்க்கப்பட்டன.
}
import-added-to = { $count ->
    [0] எந்தப் புத்தகமும் சேர்க்கப்படவில்லை.
    [one] { $library }-இல் 1 புத்தகம் சேர்க்கப்பட்டது.
   *[other] { $library }-இல் { $count } புத்தகங்கள் சேர்க்கப்பட்டன.
}
import-files-skipped = { $count ->
    [one] 1 கோப்பு தவிர்க்கப்பட்டது.
   *[other] { $count } கோப்புகள் தவிர்க்கப்பட்டன.
}
import-already = ஏற்கெனவே நூலகத்தில் உள்ளவை: { $count }.
import-no-pages = “{ $name }” தவிர்க்கப்பட்டது: அதில் பக்கப் படங்கள் இல்லை.
import-failed = { $name } தோல்வியடைந்தது: { $reason }
import-more-failed = மேலும் தோல்வியடைந்தவை: { $count }.
import-not-reviewed = { $count ->
    [one] 1 கோப்பு உங்களிடம் உள்ள ஒரு புத்தகம் போல் தோன்றுகிறது, எனவே அது சேர்க்கப்படவில்லை.
   *[other] { $count } கோப்புகள் உங்களிடம் உள்ள புத்தகங்கள் போல் தோன்றுகின்றன, எனவே அவை சேர்க்கப்படவில்லை.
}
import-the-library = நூலகம்

import-drop-accepted = { -brand-name } EPUB, MOBI, AZW3, PDF, OEB கோப்புகளையும் CBZ, CB7, CBT காமிக்ஸையும் சேர்க்கும், மேலும் MOBI, AZW3, PDF, OEB-ஐ EPUB 3 ஆக மாற்றும்.
import-drop-unsaved = முதலில் உங்கள் மாற்றங்களைச் சேமிக்கவும் அல்லது ரத்துசெய்யவும்
import-drop-no-library = புத்தகங்களைச் சேர்க்க ஒரு நூலகத்தைத் திறக்கவும்
import-drop-no-library-note = முதலில் ஒரு நூலகத்தை உருவாக்கவும் அல்லது calibre-இலிருந்து ஒன்றை இறக்குமதிசெய்யவும்.
import-drop-cant-add = { -brand-name }-ஆல் இந்தக் கோப்புகளைச் சேர்க்க முடியாது
import-drop-cant-add-books = { $system ->
    [mac] இந்த Mac-ஆல் புத்தகங்களைச் சேர்க்க முடியாது
   *[other] இந்தக் கணினியால் புத்தகங்களைச் சேர்க்க முடியாது
}
import-drop-needs-admin = புத்தகங்களைச் சேர்க்க { $name }-இல் நிர்வாகி உரிமை தேவை.
import-drop-add = { $library }-இல் { $count ->
    [one] 1 புத்தகத்தைச்
   *[other] { $count } புத்தகங்களைச்
} சேர்க்க இங்கே விடவும்
import-drop-skipped = { $count ->
    [one] 1 கோப்பு தவிர்க்கப்படும்.
   *[other] { $count } கோப்புகள் தவிர்க்கப்படும்.
}
import-drop-details = { $files ->
    [one] { -brand-name } அதன் விவரங்களைப் படிக்கும்.
   *[other] { -brand-name } அவற்றின் விவரங்களைப் படிக்கும்.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } அதன் விவரங்களைப் படித்து, { $formats }-ஐ EPUB 3 ஆக மாற்றும்.
   *[other] { -brand-name } அவற்றின் விவரங்களைப் படித்து, { $formats }-ஐ EPUB 3 ஆக மாற்றும்.
}
import-drop-list-and = { $rest } மற்றும் { $last }
import-drop-row-skipped = தவிர்க்கப்படும்
import-drop-folder = கோப்புறை
import-drop-file = கோப்பு
import-drop-more = மேலும் { $count }

import-title = calibre-இலிருந்து இறக்குமதிசெய்
import-subtitle = { -brand-name } உங்கள் calibre நூலகத்தை ஒருமுறை நகலெடுக்கும். calibre சிறிதும் மாறாமல் அப்படியே இருக்கும்.
import-field-source = calibre நூலகம்
import-field-into = இறக்குமதிசெய்யும் இடம்
import-field-keeps = கொண்டுவரப்படுபவை
import-keeps-spoken = கொண்டுவரப்படுபவை: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = தலைப்புகள், ஆசிரியர்கள், தொடர்கள், குறிச்சொற்கள்
import-keep-files = புத்தகக் கோப்புகளும் அட்டைப்படங்களும்
import-keep-ids = புத்தக ID-களும் அடையாளங்காட்டிகளும்
import-keep-ratings = மதிப்பீடுகளும் மதிப்புரைகளும்
import-keep-kobo = Kobo வாசிப்புத் தரவு
import-keep-goodreads = Goodreads அலமாரிகளும் தேதிகளும்
import-keep-converted = EPUB 3 ஆக மாற்றப்பட்ட MOBI, AZW3, PDF
import-choose = தேர்வுசெய்…
import-choose-name = வேறொரு calibre நூலகத்தைத் தேர்வுசெய்…
import-choose-spoken = இப்போதைய calibre நூலகம்: { $folder }
import-scan-spoken = { $folder }-இல் { $line }
import-scan-renamed-spoken = { $found }. புதிய நூலகத்தின் பெயர் இப்போது { $name }.
import-choose-prompt = தேர்வுசெய்
import-reading = நூலகத்தைப் படிக்கிறது…
import-new-library = ஒரு புதிய நூலகம்
import-into-new-spoken = புதிய நூலகத்தில் இறக்குமதிசெய்
import-name-placeholder = நூலகத்தின் பெயர்
import-empty = காலி
import-into-empty-spoken = { $name }, காலி
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $count }-இல் { $index }
import-keep-identifiers = அடையாளங்காட்டிகள்
import-field-books = புத்தகங்கள்
import-books-comparing = { $library }-இல் உள்ள புத்தகங்களைத் தேடுகிறது…
import-books-new = { $new ->
    [0] இந்த calibre நூலகத்தின் ஒவ்வொரு புத்தகமும் { $library }-இல் உள்ளது.
    [one] 1 புத்தகம் இன்னும் { $library }-இல் இல்லை.
   *[other] { $new } புத்தகங்கள் இன்னும் { $library }-இல் இல்லை.
}
import-books-have-note = மற்றொரு நகலை இறக்குமதிசெய்ய, இறுதியில் உள்ள ஒரு புத்தகத்தைக் குறியிடவும்.
import-books-have = ஏற்கெனவே { $library }-இல் உள்ளவை · { $count }
import-time-after-choose = நீங்கள் நூலகத்தைத் தேர்வுசெய்த பிறகு நேரம் காட்டப்படும்.
import-keep-using = இது இயங்கும்போதும் நீங்கள் { -brand-name }-ஐத் தொடர்ந்து பயன்படுத்தலாம். புத்தகங்கள் வந்துசேரும்போதே தோன்றும்.
import-cancel = ரத்துசெய்
import-starting = இறக்குமதியைத் தொடங்குகிறது
import-window-shows-library = புத்தகங்கள் செல்லும் நூலகத்தை இப்போது சாளரம் காட்டுகிறது.
import-sandbox-choose = உங்கள் calibre நூலகத்தின் கோப்புறையைத் தேர்வுசெய்யவும்.
import-sandbox-note = { $system ->
    [mac] நீங்கள் தேர்வுசெய்யும் கோப்புறையை மட்டுமே { -brand-name }-ஆல் திறக்க முடியும். Finder { $default }-ஐக் காட்டியபடி திறக்கும்.
   *[other] நீங்கள் தேர்வுசெய்யும் கோப்புறையை மட்டுமே { -brand-name }-ஆல் திறக்க முடியும். கோப்புறையைத் தேர்வுசெய்யும் சாளரம் { $default }-ஐக் காட்டியபடி திறக்கும்.
}
import-sandbox-button = calibre நூலகத்தைத் தேர்வுசெய்…

import-device-title = { $device }-இலிருந்து இறக்குமதிசெய்
import-device-menu = { $device }-இலிருந்து இறக்குமதிசெய்…
import-device-welcome-line = அதன் புத்தகங்களை இந்த நூலகத்திற்கு நகலெடுக்கும். இ-ரீடர் அப்படியே இருக்கும்.
import-device-subtitle = { -brand-name } புத்தகங்களை நகலெடுக்கும். இ-ரீடர் அப்படியே இருக்கும்.
import-device-books = புத்தகங்கள்
import-device-reading = இ-ரீடரைப் படிக்கிறது…
import-device-new = { $count ->
    [one] இ-ரீடரில் உள்ள 1 புத்தகம் { $library }-இல் இல்லை.
   *[other] இ-ரீடரில் உள்ள { $count } புத்தகங்கள் { $library }-இல் இல்லை.
}
import-device-have = { $count ->
    [one] மேலும் 1 புத்தகம் ஏற்கெனவே அதில் உள்ளது.
   *[other] மேலும் { $count } புத்தகங்கள் ஏற்கெனவே அதில் உள்ளன.
}
import-device-all = எல்லாப் புத்தகங்களும்
import-device-chosen = { $total }-இல் { $chosen } தேர்ந்தெடுக்கப்பட்டன
import-device-cannot = இந்தப் புத்தகங்களை இறக்குமதிசெய்ய முடியாது · { $count }
import-device-protected = நகல் பாதுகாப்பு உள்ளது
import-device-needs-password = கடவுச்சொல் தேவை
import-device-cloud = கிளவுடில் மட்டுமே உள்ளது, இ-ரீடரில் இல்லை
import-device-format = { -brand-name } { $format } கோப்புகளைப் படிக்காது
import-device-gone = இதன் கோப்பு இ-ரீடரில் இல்லை
import-device-damaged = இதன் கோப்பு சேதமடைந்துள்ளது
import-device-read = { $percent } படிக்கப்பட்டது
import-device-finished = முடிக்கப்பட்டது
import-device-not-opened = திறக்கப்படவில்லை
import-device-row-spoken = { $author } எழுதியது. { $facts }
import-device-sync = உங்கள் முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகள் ஒத்திசைவுடன் வரும்.
import-device-sync-offer = புத்தகங்கள் வந்ததும், { -brand-name } அதை வழங்கும்.
import-device-none = { $device }-இல் உள்ள ஒவ்வொரு புத்தகமும் ஏற்கெனவே { $library }-இல் உள்ளது.
import-device-no-books = { $device }-இல் புத்தகங்கள் இல்லை.
import-device-cancel = ரத்துசெய்
import-device-done = முடிந்தது
import-device-running = { $device }-இலிருந்து இறக்குமதிசெய்கிறது
import-device-note = { $device }-ஐ இணைத்தே வைத்திருக்கவும். இறக்குமதி நடக்கும்போது நீங்கள் படிக்கலாம்.
import-device-imported = { $device }-இலிருந்து { $library }-இல் இறக்குமதிசெய்யப்பட்டவை: { $books }.
import-device-imported-none = { $device }-இலிருந்து புதிய புத்தகங்கள் எதுவும் வரவில்லை.
import-device-left-out = { $count ->
    [one] 1 புத்தகம் இறக்குமதிசெய்யப்படவில்லை.
   *[other] { $count } புத்தகங்கள் இறக்குமதிசெய்யப்படவில்லை.
}
import-device-why-protected = { $title }: நகல் பாதுகாப்பு உள்ளது
import-device-why-needs-password = { $title }: கடவுச்சொல் தேவை
import-device-why-cloud = { $title }: கிளவுடில் மட்டுமே உள்ளது, இ-ரீடரில் இல்லை
import-device-why-format = { $title }: { -brand-name } { $format } கோப்புகளைப் படிக்காது
import-device-why-gone = { $title }: இதன் கோப்பு இ-ரீடரில் இல்லை
import-device-why-damaged = { $title }: கோப்பு சேதமடைந்துள்ளது
import-device-more = { $count ->
    [one] மேலும் 1 புத்தகம் இறக்குமதிசெய்யப்படவில்லை.
   *[other] மேலும் { $count } புத்தகங்கள் இறக்குமதிசெய்யப்படவில்லை.
}
import-device-show = புதிய புத்தகங்களைக் காட்டு
import-device-bring = முன்னேற்றத்தையும் ஹைலைட்டுகளையும் கொண்டுவா…
import-device-unplugged = இறக்குமதி நின்றது: இ-ரீடர் துண்டிக்கப்பட்டது.
import-device-stopped = இறக்குமதி நின்றது.
import-device-connect-again = மொத்தம் { $books }, அவற்றில் { $library }-இல் உள்ளவை: { $done }. மீதியைக் கொண்டுவர, இ-ரீடரை இணைத்து மீண்டும் இறக்குமதிசெய்யவும்.
import-device-again = மொத்தம் { $books }, அவற்றில் { $library }-இல் உள்ளவை: { $done }. மீதியைக் கொண்டுவர, மீண்டும் இறக்குமதிசெய்யவும்.

import-goodreads-title = Goodreads-இலிருந்து இறக்குமதிசெய்
import-goodreads-subtitle = Goodreads ஏற்றுமதியிலிருந்து உங்கள் அலமாரிகள், மதிப்பீடுகள், மதிப்புரைகள், படித்த தேதிகள்.
import-goodreads-step-open = goodreads.com-இல் { $books }-ஐத் திறந்து, பின்னர் { $export }-ஐத் திறக்கவும்.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = { $button }-ஐக் கிளிக் செய்யவும். ஏற்றுமதி தயாரானதும், அதைப் பதிவிறக்கவும்.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = கோப்பை இங்கே தேர்வுசெய்யவும். அதன் பெயர் { $file }.
import-goodreads-notice = { $library }-இல் ஏற்கெனவே உள்ள புத்தகங்கள் மட்டுமே மாறும்.
import-goodreads-notice-note = ஒவ்வொரு மாற்றத்தையும் முதலில் நீங்கள் பார்ப்பீர்கள். மதிப்புரைகள் முழுமையாக வரும், நீளமானவையும்கூட.
import-goodreads-choose = கோப்பைத் தேர்வுசெய்…
import-goodreads-prompt = தேர்வுசெய்
import-goodreads-not-read = { -brand-name }-ஆல் இந்தக் கோப்பைப் படிக்க முடியவில்லை. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
import-goodreads-too-large = இந்தக் கோப்பு இறக்குமதிக்கு மிகப் பெரியது: { -brand-name } அதிகபட்சம் { $size } MB வரை படிக்கும். எதுவும் இறக்குமதிசெய்யப்படவில்லை. கோப்பைப் பிரித்து, ஒவ்வொரு பகுதியையும் இறக்குமதிசெய்யவும்.
import-goodreads-not-text = இந்தக் கோப்பு Goodreads நூலக ஏற்றுமதி அல்ல: இது உரைக் கோப்பு அல்ல. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
import-goodreads-reading = ஏற்றுமதியைப் படிக்கிறது…
import-goodreads-reading-note = { -brand-name } ஏற்றுமதியின் ஒவ்வொரு புத்தகத்தையும் { $library }-இல் கண்டுபிடிக்கிறது.
import-goodreads-review-subtitle = { $file } · இறக்குமதிசெய்ய வேண்டிய மாற்றங்களைக் குறியிடவும். நீங்கள் இறக்குமதிசெய்யும் வரை எதுவும் மாறாது.
import-goodreads-found-by-id = Goodreads ID மூலம் கண்டறியப்பட்டது
import-goodreads-found-by-isbn = ISBN மூலம் கண்டறியப்பட்டது
import-goodreads-found-by-title = தலைப்பு, ஆசிரியர் மூலம் கண்டறியப்பட்டது
import-goodreads-whole-review = முழு மதிப்புரை, { $length } எழுத்துகள். { $library }-இல் அதன் முதல் { $start } எழுத்துகள் மட்டுமே உள்ளன: Goodreads-உடனான ஒத்திசைவு அதற்கு மேல் தருவதில்லை.
import-goodreads-linked = இவை ஒன்றாகவே வரும்.
import-goodreads-import-changes = { $count ->
    [one] 1 மாற்றத்தை இறக்குமதிசெய்
   *[other] { $count } மாற்றங்களை இறக்குமதிசெய்
}
import-goodreads-import = இறக்குமதிசெய்
import-goodreads-importing = இறக்குமதிசெய்கிறது…
import-goodreads-not-imported = இறக்குமதிசெய்யப்படாதவை
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] ஏற்றுமதியின் 1 புத்தகம்
   *[other] ஏற்றுமதியின் { $count } புத்தகங்கள்
}
import-goodreads-not-in-library = { $library }-இல் இல்லை
import-goodreads-several-books = { $library }-இல் { $count } புத்தகங்களுடன் பொருந்துகிறது
import-goodreads-another-edition = ஏற்றுமதியில் உள்ள மற்றொரு பதிப்பும் இந்தப் புத்தகத்தைக் குறிக்கிறது
import-goodreads-same = { $count ->
    [one] ஏற்றுமதியின் வேறு 1 புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் வேறு { $count } புத்தகங்கள் { $library }-இலும் அப்படியே உள்ளன.
}
import-goodreads-nothing = இறக்குமதிசெய்ய எதுவுமில்லை
import-goodreads-nothing-other-same = { $count ->
    [one] ஏற்றுமதியின் மற்ற புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் மற்ற { $count } புத்தகங்கள் { $library }-இலும் அப்படியே உள்ளன.
}
import-goodreads-nothing-all-same = { $count ->
    [one] ஏற்றுமதியில் உள்ள புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் { $count } புத்தகங்களும் { $library }-இலும் அப்படியே உள்ளன.
}
import-goodreads-nothing-none = ஏற்றுமதியின் எந்தப் புத்தகமும் { $library }-இல் இல்லை.
import-goodreads-nothing-reasons = ஏற்றுமதியின் எந்தப் புத்தகத்தையும் { $library }-இல் இறக்குமதிசெய்ய முடியாது. காரணங்கள் பட்டியலில் உள்ளன.
import-goodreads-done-title = Goodreads-இலிருந்து இறக்குமதிசெய்யப்பட்டது
import-goodreads-done-changed = { $count ->
    [one] { $library }-இல் 1 புத்தகம் மாற்றப்பட்டது
   *[other] { $library }-இல் { $count } புத்தகங்கள் மாற்றப்பட்டன
}
import-goodreads-done-nothing = { $library }-இல் எதுவும் மாறவில்லை.
import-goodreads-done-didnt-come = { " " }· இவை வந்துசேரவில்லை
import-goodreads-left-unticked = குறியிடப்படவில்லை.
import-goodreads-state-imported = { $count ->
    [one] Goodreads-இலிருந்து 1 புத்தகத்தின் மாற்றங்கள் இறக்குமதிசெய்யப்பட்டன.
   *[other] Goodreads-இலிருந்து { $count } புத்தகங்களின் மாற்றங்கள் இறக்குமதிசெய்யப்பட்டன.
}
import-device-not-loaded = சாதனத்தின் புத்தகங்களை ஏற்ற முடியவில்லை. { $reason }
import-goodreads-not-complete = Goodreads-இலிருந்து இறக்குமதி நிறைவடையவில்லை. { $reason }
import-library-not-read = calibre நூலகம் படிக்கப்படவில்லை. { $reason }
import-not-compared = புத்தகங்கள் நூலகத்துடன் ஒப்பிடப்படவில்லை. { $reason }
import-not-started = இறக்குமதி தொடங்கவில்லை. { $reason }
import-not-stopped = இறக்குமதி நிறுத்தப்படவில்லை. { $reason }
