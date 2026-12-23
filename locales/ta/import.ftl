## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = சேர்
# The status while the app adds the books.
import-adding-books = புத்தகங்களைச் சேர்க்கிறது
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தைச் சேர்க்கிறது
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தை EPUB 3-க்கு மாற்றுகிறது
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = { $total }-இல் { $current }-ஆவது புத்தகத்தைப் பதிவேற்றுகிறது
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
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
# A comic archive without a page image.
import-no-pages = “{ $name }” தவிர்க்கப்பட்டது: அதில் பக்கப் படங்கள் இல்லை.
# The reason is a sentence of the importer.
import-failed = { $name } தோல்வியடைந்தது: { $reason }
import-more-failed = மேலும் தோல்வியடைந்தவை: { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = நூலகம்

### The overlay of a drop.

import-drop-accepted = { -brand-name } EPUB, MOBI, AZW3, PDF, OEB கோப்புகளையும் CBZ, CB7, CBT காமிக்ஸையும் சேர்க்கும், மேலும் MOBI, AZW3, PDF, OEB-ஐ EPUB 3 ஆக மாற்றும்.
import-drop-unsaved = முதலில் உங்கள் மாற்றங்களைச் சேமிக்கவும் அல்லது ரத்துசெய்யவும்
import-drop-no-library = புத்தகங்களைச் சேர்க்க ஒரு நூலகத்தைத் திறக்கவும்
import-drop-no-library-note = முதலில் ஒரு நூலகத்தை உருவாக்கவும் அல்லது calibre-இலிருந்து ஒன்றை இறக்குமதிசெய்யவும்.
import-drop-cant-add = { -brand-name }-ஆல் இந்தக் கோப்புகளைச் சேர்க்க முடியாது
import-drop-cant-add-books = { $system ->
    [mac] இந்த Mac-ஆல் புத்தகங்களைச் சேர்க்க முடியாது
   *[other] இந்தக் கணினியால் புத்தகங்களைச் சேர்க்க முடியாது
}
# The name is the name of the other device.
import-drop-needs-admin = புத்தகங்களைச் சேர்க்க { $name }-இல் நிர்வாகி உரிமை தேவை.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = { $library }-இல் { $count ->
    [one] 1 புத்தகத்தைச்
   *[other] { $count } புத்தகங்களைச்
} சேர்க்க இங்கே விடவும்
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 கோப்பு தவிர்க்கப்படும்.
   *[other] { $count } கோப்புகள் தவிர்க்கப்படும்.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } அதன் விவரங்களைப் படிக்கும்.
   *[other] { -brand-name } அவற்றின் விவரங்களைப் படிக்கும்.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } அதன் விவரங்களைப் படித்து, { $formats }-ஐ EPUB 3 ஆக மாற்றும்.
   *[other] { -brand-name } அவற்றின் விவரங்களைப் படித்து, { $formats }-ஐ EPUB 3 ஆக மாற்றும்.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } மற்றும் { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = தவிர்க்கப்படும்
import-drop-folder = கோப்புறை
import-drop-file = கோப்பு
# The files after the first rows of the list: "and 7 more".
import-drop-more = மேலும் { $count }

### Import from calibre.

import-title = calibre-இலிருந்து இறக்குமதிசெய்
import-subtitle = { -brand-name } உங்கள் calibre நூலகத்தை ஒருமுறை நகலெடுக்கும். calibre சிறிதும் மாறாமல் அப்படியே இருக்கும்.
# The labels of the fields.
import-field-source = calibre நூலகம்
import-field-into = இறக்குமதிசெய்யும் இடம்
import-field-keeps = கொண்டுவரப்படுபவை
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = கொண்டுவரப்படுபவை: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = தலைப்புகள், ஆசிரியர்கள், தொடர்கள், குறிச்சொற்கள்
import-keep-files = புத்தகக் கோப்புகளும் அட்டைப்படங்களும்
import-keep-ids = புத்தக ID-களும் அடையாளங்காட்டிகளும்
import-keep-ratings = மதிப்பீடுகளும் மதிப்புரைகளும்
import-keep-kobo = Kobo வாசிப்புத் தரவு
import-keep-goodreads = Goodreads அலமாரிகளும் தேதிகளும்
import-keep-converted = EPUB 3 ஆக மாற்றப்பட்ட MOBI, AZW3, PDF
import-choose = தேர்வுசெய்…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = வேறொரு calibre நூலகத்தைத் தேர்வுசெய்…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = இப்போதைய calibre நூலகம்: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $folder }-இல் { $line }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. புதிய நூலகத்தின் பெயர் இப்போது { $name }.
# The button of the folder dialog.
import-choose-prompt = தேர்வுசெய்
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = நூலகத்தைப் படிக்கிறது…
import-new-library = ஒரு புதிய நூலகம்
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = புதிய நூலகத்தில் இறக்குமதிசெய்
import-name-placeholder = நூலகத்தின் பெயர்
# A library without books, in the list of the libraries.
import-empty = காலி
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, காலி
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $count }-இல் { $index }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = அடையாளங்காட்டிகள்
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = புத்தகங்கள்
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = { $library }-இல் உள்ள புத்தகங்களைத் தேடுகிறது…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] இந்த calibre நூலகத்தின் ஒவ்வொரு புத்தகமும் { $library }-இல் உள்ளது.
    [one] 1 புத்தகம் இன்னும் { $library }-இல் இல்லை.
   *[other] { $new } புத்தகங்கள் இன்னும் { $library }-இல் இல்லை.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = மற்றொரு நகலை இறக்குமதிசெய்ய, இறுதியில் உள்ள ஒரு புத்தகத்தைக் குறியிடவும்.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = ஏற்கெனவே { $library }-இல் உள்ளவை · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = நீங்கள் நூலகத்தைத் தேர்வுசெய்த பிறகு நேரம் காட்டப்படும்.
import-keep-using = இது இயங்கும்போதும் நீங்கள் { -brand-name }-ஐத் தொடர்ந்து பயன்படுத்தலாம். புத்தகங்கள் வந்துசேரும்போதே தோன்றும்.
import-cancel = ரத்துசெய்
# The status while the app starts the import.
import-starting = இறக்குமதியைத் தொடங்குகிறது
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = புத்தகங்கள் செல்லும் நூலகத்தை இப்போது சாளரம் காட்டுகிறது.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = உங்கள் calibre நூலகத்தின் கோப்புறையைத் தேர்வுசெய்யவும்.
import-sandbox-note = { $system ->
    [mac] நீங்கள் தேர்வுசெய்யும் கோப்புறையை மட்டுமே { -brand-name }-ஆல் திறக்க முடியும். Finder { $default }-ஐக் காட்டியபடி திறக்கும்.
   *[other] நீங்கள் தேர்வுசெய்யும் கோப்புறையை மட்டுமே { -brand-name }-ஆல் திறக்க முடியும். கோப்புறையைத் தேர்வுசெய்யும் சாளரம் { $default }-ஐக் காட்டியபடி திறக்கும்.
}
import-sandbox-button = calibre நூலகத்தைத் தேர்வுசெய்…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = { $device }-இலிருந்து இறக்குமதிசெய்
# The item of the menu of "Add books".
import-device-menu = { $device }-இலிருந்து இறக்குமதிசெய்…
# The line under import-device-title on the welcome page.
import-device-welcome-line = அதன் புத்தகங்களை இந்த நூலகத்திற்கு நகலெடுக்கும். இ-ரீடர் அப்படியே இருக்கும்.
import-device-subtitle = { -brand-name } புத்தகங்களை நகலெடுக்கும். இ-ரீடர் அப்படியே இருக்கும்.
# The label of the list.
import-device-books = புத்தகங்கள்
# While the app reads the list of the books from the e-reader.
import-device-reading = இ-ரீடரைப் படிக்கிறது…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] இ-ரீடரில் உள்ள 1 புத்தகம் { $library }-இல் இல்லை.
   *[other] இ-ரீடரில் உள்ள { $count } புத்தகங்கள் { $library }-இல் இல்லை.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] மேலும் 1 புத்தகம் ஏற்கெனவே அதில் உள்ளது.
   *[other] மேலும் { $count } புத்தகங்கள் ஏற்கெனவே அதில் உள்ளன.
}
# The check box that ticks every book, or none.
import-device-all = எல்லாப் புத்தகங்களும்
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $total }-இல் { $chosen } தேர்ந்தெடுக்கப்பட்டன
# The heading over the books that cannot come in, with their count.
import-device-cannot = இந்தப் புத்தகங்களை இறக்குமதிசெய்ய முடியாது · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = நகல் பாதுகாப்பு உள்ளது
import-device-cloud = கிளவுடில் மட்டுமே உள்ளது, இ-ரீடரில் இல்லை
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } { $format } கோப்புகளைப் படிக்காது
import-device-gone = இதன் கோப்பு இ-ரீடரில் இல்லை
import-device-damaged = இதன் கோப்பு சேதமடைந்துள்ளது
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } படிக்கப்பட்டது
import-device-finished = முடிக்கப்பட்டது
import-device-not-opened = திறக்கப்படவில்லை
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = { $author } எழுதியது. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = உங்கள் முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகள் ஒத்திசைவுடன் வரும்.
import-device-sync-offer = புத்தகங்கள் வந்ததும், { -brand-name } அதை வழங்கும்.
# The sheet when the library has every book of the e-reader.
import-device-none = { $device }-இல் உள்ள ஒவ்வொரு புத்தகமும் ஏற்கெனவே { $library }-இல் உள்ளது.
# The sheet when the e-reader has no book.
import-device-no-books = { $device }-இல் புத்தகங்கள் இல்லை.
import-device-cancel = ரத்துசெய்
import-device-done = முடிந்தது
# The title of the import in the sidebar while it runs.
import-device-running = { $device }-இலிருந்து இறக்குமதிசெய்கிறது
# The notice in the library while the import runs, under its bar.
import-device-note = { $device }-ஐ இணைத்தே வைத்திருக்கவும். இறக்குமதி நடக்கும்போது நீங்கள் படிக்கலாம்.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = { $device }-இலிருந்து { $library }-இல் இறக்குமதிசெய்யப்பட்டவை: { $books }.
import-device-imported-none = { $device }-இலிருந்து புதிய புத்தகங்கள் எதுவும் வரவில்லை.
import-device-left-out = { $count ->
    [one] 1 புத்தகம் இறக்குமதிசெய்யப்படவில்லை.
   *[other] { $count } புத்தகங்கள் இறக்குமதிசெய்யப்படவில்லை.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: நகல் பாதுகாப்பு உள்ளது
import-device-why-cloud = { $title }: கிளவுடில் மட்டுமே உள்ளது, இ-ரீடரில் இல்லை
import-device-why-format = { $title }: { -brand-name } { $format } கோப்புகளைப் படிக்காது
import-device-why-gone = { $title }: இதன் கோப்பு இ-ரீடரில் இல்லை
import-device-why-damaged = { $title }: கோப்பு சேதமடைந்துள்ளது
import-device-more = { $count ->
    [one] மேலும் 1 புத்தகம் இறக்குமதிசெய்யப்படவில்லை.
   *[other] மேலும் { $count } புத்தகங்கள் இறக்குமதிசெய்யப்படவில்லை.
}
# The buttons of the notice.
import-device-show = புதிய புத்தகங்களைக் காட்டு
import-device-bring = முன்னேற்றத்தையும் ஹைலைட்டுகளையும் கொண்டுவா…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = இறக்குமதி நின்றது: இ-ரீடர் துண்டிக்கப்பட்டது.
import-device-stopped = இறக்குமதி நின்றது.
import-device-connect-again = மொத்தம் { $books }, அவற்றில் { $library }-இல் உள்ளவை: { $done }. மீதியைக் கொண்டுவர, இ-ரீடரை இணைத்து மீண்டும் இறக்குமதிசெய்யவும்.
import-device-again = மொத்தம் { $books }, அவற்றில் { $library }-இல் உள்ளவை: { $done }. மீதியைக் கொண்டுவர, மீண்டும் இறக்குமதிசெய்யவும்.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Goodreads-இலிருந்து இறக்குமதிசெய்
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Goodreads ஏற்றுமதியிலிருந்து உங்கள் அலமாரிகள், மதிப்பீடுகள், மதிப்புரைகள், படித்த தேதிகள்.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = goodreads.com-இல் { $books }-ஐத் திறந்து, பின்னர் { $export }-ஐத் திறக்கவும்.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = { $button }-ஐக் கிளிக் செய்யவும். ஏற்றுமதி தயாரானதும், அதைப் பதிவிறக்கவும்.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = கோப்பை இங்கே தேர்வுசெய்யவும். அதன் பெயர் { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = { $library }-இல் ஏற்கெனவே உள்ள புத்தகங்கள் மட்டுமே மாறும்.
import-goodreads-notice-note = ஒவ்வொரு மாற்றத்தையும் முதலில் நீங்கள் பார்ப்பீர்கள். மதிப்புரைகள் முழுமையாக வரும், நீளமானவையும்கூட.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = கோப்பைத் தேர்வுசெய்…
import-goodreads-prompt = தேர்வுசெய்
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name }-ஆல் இந்தக் கோப்பைப் படிக்க முடியவில்லை. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = இந்தக் கோப்பு இறக்குமதிக்கு மிகப் பெரியது: { -brand-name } அதிகபட்சம் { $size } MB வரை படிக்கும். எதுவும் இறக்குமதிசெய்யப்படவில்லை. கோப்பைப் பிரித்து, ஒவ்வொரு பகுதியையும் இறக்குமதிசெய்யவும்.
# The chosen file is not text.
import-goodreads-not-text = இந்தக் கோப்பு Goodreads நூலக ஏற்றுமதி அல்ல: இது உரைக் கோப்பு அல்ல. Export Library தரும் கோப்பைத் தேர்வுசெய்யவும்.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = ஏற்றுமதியைப் படிக்கிறது…
import-goodreads-reading-note = { -brand-name } ஏற்றுமதியின் ஒவ்வொரு புத்தகத்தையும் { $library }-இல் கண்டுபிடிக்கிறது.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · இறக்குமதிசெய்ய வேண்டிய மாற்றங்களைக் குறியிடவும். நீங்கள் இறக்குமதிசெய்யும் வரை எதுவும் மாறாது.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = Goodreads ID மூலம் கண்டறியப்பட்டது
import-goodreads-found-by-isbn = ISBN மூலம் கண்டறியப்பட்டது
import-goodreads-found-by-title = தலைப்பு, ஆசிரியர் மூலம் கண்டறியப்பட்டது
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = முழு மதிப்புரை, { $length } எழுத்துகள். { $library }-இல் அதன் முதல் { $start } எழுத்துகள் மட்டுமே உள்ளன: Goodreads-உடனான ஒத்திசைவு அதற்கு மேல் தருவதில்லை.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = இவை ஒன்றாகவே வரும்.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] 1 மாற்றத்தை இறக்குமதிசெய்
   *[other] { $count } மாற்றங்களை இறக்குமதிசெய்
}
# The button of the review while the app reads the export.
import-goodreads-import = இறக்குமதிசெய்
# The button of the review while the import runs.
import-goodreads-importing = இறக்குமதிசெய்கிறது…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = இறக்குமதிசெய்யப்படாதவை
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] ஏற்றுமதியின் 1 புத்தகம்
   *[other] ஏற்றுமதியின் { $count } புத்தகங்கள்
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = { $library }-இல் இல்லை
import-goodreads-several-books = { $library }-இல் { $count } புத்தகங்களுடன் பொருந்துகிறது
import-goodreads-another-edition = ஏற்றுமதியில் உள்ள மற்றொரு பதிப்பும் இந்தப் புத்தகத்தைக் குறிக்கிறது
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] ஏற்றுமதியின் வேறு 1 புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் வேறு { $count } புத்தகங்கள் { $library }-இலும் அப்படியே உள்ளன.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = இறக்குமதிசெய்ய எதுவுமில்லை
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] ஏற்றுமதியின் மற்ற புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் மற்ற { $count } புத்தகங்கள் { $library }-இலும் அப்படியே உள்ளன.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] ஏற்றுமதியில் உள்ள புத்தகம் { $library }-இலும் அப்படியே உள்ளது.
   *[other] ஏற்றுமதியின் { $count } புத்தகங்களும் { $library }-இலும் அப்படியே உள்ளன.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = ஏற்றுமதியின் எந்தப் புத்தகமும் { $library }-இல் இல்லை.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Goodreads-இலிருந்து இறக்குமதிசெய்யப்பட்டது
import-goodreads-done-changed = { $count ->
    [one] { $library }-இல் 1 புத்தகம் மாற்றப்பட்டது
   *[other] { $library }-இல் { $count } புத்தகங்கள் மாற்றப்பட்டன
}
import-goodreads-done-nothing = { $library }-இல் எதுவும் மாறவில்லை.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· இவை வந்துசேரவில்லை
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = குறியிடப்படவில்லை.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Goodreads-இலிருந்து 1 புத்தகத்தின் மாற்றங்கள் இறக்குமதிசெய்யப்பட்டன.
   *[other] Goodreads-இலிருந்து { $count } புத்தகங்களின் மாற்றங்கள் இறக்குமதிசெய்யப்பட்டன.
}
