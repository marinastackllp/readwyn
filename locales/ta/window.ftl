## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = நூலகம்
window-place-notebook = குறிப்பேடு
window-place-stats = புள்ளிவிவரங்கள்
window-place-health = சீரமைப்பு
window-place-sync = ஒத்திசைவு
window-place-settings = அமைப்புகள்
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] நூலகம், 1 புத்தகம்
   *[other] நூலகம், { $shown } புத்தகங்கள்
}
window-place-notebook-spoken = { $count ->
    [one] குறிப்பேடு, 1 ஹைலைட்
   *[other] குறிப்பேடு, { $shown } ஹைலைட்டுகள்
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 சொல்
   *[other] { $shown } சொற்கள்
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = என் சொற்களும் புத்தகங்கள் பற்றிய உங்கள் குறிப்புகளும்
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = உங்கள் ஆண்டின் ஒரு சிறு கதை, ஒவ்வொரு கார்டாக. ஒவ்வோர் ஆண்டும் புள்ளிவிவரங்கள் என்பதில் உள்ளது.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 புத்தகத்தை முடித்தீர்கள். உங்கள் ஆண்டின் ஒரு சிறு கதை, ஒவ்வொரு கார்டாக. ஒவ்வோர் ஆண்டும் புள்ளிவிவரங்கள் என்பதில் உள்ளது.
   *[other] { $count } புத்தகங்களை முடித்தீர்கள். உங்கள் ஆண்டின் ஒரு சிறு கதை, ஒவ்வொரு கார்டாக. ஒவ்வோர் ஆண்டும் புள்ளிவிவரங்கள் என்பதில் உள்ளது.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 புத்தகம் · ஆண்டைப் பார்
   *[other] { $count } புத்தகங்கள் · ஆண்டைப் பார்
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = உங்கள் ஆண்டைப் பார்
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: சாதனத்தை வெளியேற்று, இந்தச் சாதனத்தின் விருப்பங்கள், அதன் மாற்றங்களின் மதிப்பாய்வு.
window-place-health-spoken = { $count ->
    [one] சீரமைப்பு, 1 கண்டுபிடிப்பு
   *[other] சீரமைப்பு, { $shown } கண்டுபிடிப்புகள்
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = பக்கப்பட்டியைக் காட்டு
window-sidebar = பக்கப்பட்டி
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = தலைப்பு, ஆசிரியர், தொடர்
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = தலைப்புகள், ஆசிரியர்கள், தொடர்களில் தேடவும்
window-shelf-name-placeholder = புதிய அலமாரி
window-find-author-placeholder = ஆசிரியரைக் கண்டுபிடிக்கவும்
window-find-tag-placeholder = குறிச்சொல்லைக் கண்டுபிடிக்கவும்
window-review-placeholder = இந்தப் புத்தகத்தைப் பற்றி நீங்கள் என்ன நினைத்தீர்கள்?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 சாளரத்தின் விசைகளைச் சொல்லும்.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = நூலகம் இல்லை
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, { $device }-இன் ஒரு நூலகம், அணுகல்: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = வேறொன்றுக்கு மாறவும் அல்லது புதியதை உருவாக்கவும்
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = நூலகத்தைத் தேர்வுசெய்யவும். உங்கள் அணுகல்: { $access }
window-libraries-here = { $system ->
    [mac] இந்த Mac-இல் உள்ள நூலகங்கள்
   *[other] இந்தக் கணினியில் உள்ள நூலகங்கள்
}
window-create-library = நூலகத்தை உருவாக்கு…
window-import-calibre = calibre-இலிருந்து இறக்குமதிசெய்…
window-use-libraries-here = { $system ->
    [mac] இந்த Mac-இல் உள்ள நூலகங்களைப் பயன்படுத்து
   *[other] இந்தக் கணினியில் உள்ள நூலகங்களைப் பயன்படுத்து
}
window-use-libraries-other = மற்றொரு கணினியில் உள்ள நூலகங்களைப் பயன்படுத்து…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = நூலகங்களை நிர்வகி…
# The title of the device card without a device.
window-no-device = சாதனம் இல்லை
# The buttons of a request to pair.
window-pair-deny = மறு
window-pair-allow = அனுமதி
window-device-access = அணுகல் வழங்கு…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = ஒத்திசைவைத் திற
window-device-review = மதிப்பாய்வுசெய்
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = இந்தச் சாதனத்துக்கான கூடுதல் செயல்கள்
window-device-more-spoken = { $device }-க்கான கூடுதல் செயல்கள்
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = ஒத்திசைவு
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = { $name }-ஐ வெளியேற்று
window-importing-calibre = calibre-இலிருந்து இறக்குமதிசெய்கிறது
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = calibre-இலிருந்து இறக்குமதியை நிறுத்திவிட்டு வெளியேறவா?
# The same question for an import from an e-reader.
window-quit-importing-device-title = { $device }-இலிருந்து இறக்குமதியை நிறுத்திவிட்டு வெளியேறவா?
window-quit-importing-text = { $count ->
    [one] தற்போதைய புத்தகத்துக்குப் பிறகு இறக்குமதி நிற்கும். வந்து சேர்ந்த புத்தகம் “{ $library }”-இல் அப்படியே இருக்கும்.
   *[other] தற்போதைய புத்தகத்துக்குப் பிறகு இறக்குமதி நிற்கும். வந்து சேர்ந்த { $count } புத்தகங்கள் “{ $library }”-இல் அப்படியே இருக்கும்.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = இறக்குமதிகளை நிறுத்திவிட்டு வெளியேறவா?
window-quit-imports-text = ஒவ்வொரு இறக்குமதியும் அதன் தற்போதைய புத்தகத்துக்குப் பிறகு நிற்கும். வந்து சேர்ந்த புத்தகங்கள் அவற்றின் நூலகங்களில் அப்படியே இருக்கும்.
window-quit-importing-keep = இறக்குமதியைத் தொடர்
window-quit-importing-quit = நிறுத்திவிட்டு வெளியேறு
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = இறக்குமதியை நிறுத்துகிறது…
window-waiting-to-send = அனுப்பக் காத்திருக்கிறது

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = தனிப்பட்ட வாசிப்பு
# The badge of the card. It shows in capitals.
window-guest-badge = விருந்தினர்
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = இணைக்கப்பட்டது: { $name }
window-guest-unreachable-line = தொடர்புகொள்ள முடியவில்லை: { $name }
window-guest-open = ஒவ்வொரு புத்தகத்தையும் திறந்து படிக்கலாம்
window-guest-nothing-saved = எதுவும் சேமிக்கப்படாது: முன்னேற்றம், ஹைலைட்டுகள், மதிப்பீடுகள் எதுவும் இல்லை

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = பிழை
window-toast-dismiss = நிராகரி
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = செயல்தவிர்
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } செயல்தவிர் பொத்தான் அறிவிப்பில் உள்ளது.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = கோப்புத் தேர்வியைத் திறக்கிறது…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, { $name }-இல் உள்ள நூலகங்கள்
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = நூலகத்தைத் தேர்வுசெய்யவும். படித்தல் உரிமையுடன் நீங்கள் ஒரு புத்தகத்தின் வாசிப்பு நிலையை அமைக்கலாம், படித்த இடத்தை நினைவில் வைக்கலாம், ஹைலைட் செய்யலாம், புத்தகங்களை ஆஃப்லைனில் வைத்திருக்கலாம், ஒரு Kobo-ஐ ஒத்திசைக்கலாம்.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = அமைப்புகளில் பிற சாதனங்கள் என்பதைத் திறக்கும்: இணைப்பு, உங்கள் அணுகல், துண்டி.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } பொத்தான் பக்கப்பட்டியில் உள்ளது: தேடலிலிருந்து { $back }-ஐ மூன்று முறை அழுத்தவும்.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } { $number } என்ற ஜோடிசேர்ப்பு எண்ணுடன் இணைக்கக் கோருகிறது. அனுமதி, மறு ஆகியவை பக்கப்பட்டியில் உள்ளன: தேடலிலிருந்து { $back } அவற்றுக்குச் செல்லும். அமைப்புகளில் உள்ள பிற சாதனங்கள் என்பதிலும் அதன் அணுகலைத் தேர்வுசெய்யலாம்.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = { $name }-இல் உள்ள நூலகங்களைக் காட்டுகிறது.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = சாளரம் இப்போது இதைக் காட்டுகிறது: { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab பக்கப்பட்டியிலிருந்து தேடலுக்கும் புத்தகங்களுக்கும் செல்லும், { $back } திரும்பிச் செல்லும். பக்கப்பட்டியில் நூலகம், உங்கள் ஹைலைட்டுகளும் என் சொற்களும் உள்ள குறிப்பேடு, புள்ளிவிவரங்கள், இ-ரீடரின் மதிப்பாய்வும் சாதனத்தை வெளியேற்று என்பதும் உள்ள ஒத்திசைவு ஆகியவை உள்ளன. அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கு நகரும், Return புத்தகப் பக்கத்தைத் திறக்கும். { $menu } புத்தகத்தின் மெனுவைத் திறக்கும். { $search } தேடலுக்குச் செல்லும். { $add } புத்தகங்களைச் சேர்க்கும். { $settings } குரல்கள், இ-ரீடர்கள், பிற சாதனங்கள் ஆகியவற்றுடன் அமைப்புகளைத் திறக்கும். Escape நூலகத்துக்குத் திரும்பும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = தாவல்களில் இடது, வலது அம்புக்குறி விசைகள் ஹைலைட்டுகள் அல்லது என் சொற்கள் என்பதைக் காட்டும். Tab தேடலுக்கும் புத்தகங்களுக்கும் பட்டியலுக்கும் செல்லும். பட்டியலில், மேல், கீழ் அம்புக்குறி விசைகள் உருப்படியிலிருந்து உருப்படிக்குச் செல்லும். ஒரு ஹைலைட்டில், Return அதன் செயல்களுக்குச் செல்லும். ஒரு சொல்லில், Return அதன் முழுப் பதிவைக் காட்டும், Tab அகற்று என்பதற்குச் செல்லும். Escape நூலகத்துக்குத் திரும்பும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab புத்தகத்தின் செயல்கள் வழியாக அதன் தாவல்களுக்குச் செல்லும், { $back } திரும்பிச் செல்லும். தாவல்களில் இடது, வலது அம்புக்குறி விசைகள் மேலோட்டம், ஹைலைட்டுகள், மதிப்புரை, விவரங்கள் ஆகியவற்றைக் காட்டும். மேலோட்டத்தில் புத்தகத்தின் அலமாரிகள் உள்ளன. Escape நூலகத்துக்குத் திரும்பும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab அடுத்த தேர்வுப்பெட்டிக்கு அல்லது பிரிவுக்குச் செல்லும், { $back } திரும்பிச் செல்லும். Space ஒரு தேர்வுப்பெட்டியைக் குறியிடும் அல்லது ஒரு சிப்பைத் தேர்வுசெய்யும். சிப்களின் பிரிவில், இடது, வலது அம்புக்குறி விசைகள் சிப்பிலிருந்து சிப்புக்கு நகரும். Escape வடிகட்டியை மூடும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab இந்தப் பக்கத்தின் வழியாகச் சென்று பின்னர் பக்கப்பட்டிக்குச் செல்லும், { $back } திரும்பிச் செல்லும். Escape நூலகத்துக்குத் திரும்பும். { $search } தேடலுக்குச் செல்லும். { $settings } அமைப்புகளைத் திறக்கும். F1 இந்த விசைகளை மீண்டும் சொல்லும்.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name }-ஆல் தொடங்க முடியவில்லை
window-start-failed-text = { $reason } { -brand-name }-இலிருந்து வெளியேறி, அதை மீண்டும் திறக்கவும்.
window-start-failed-quit = வெளியேறு
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = சிஸ்டம் { -brand-name }-க்கு ஒரு சாளரத்தைத் திறக்கவில்லை.
