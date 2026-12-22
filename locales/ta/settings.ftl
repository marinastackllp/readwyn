## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = உரை
settings-accessibility-seeing = பார்வை
settings-accessibility-motion = அசைவு
settings-accessibility-sound = ஒலி
settings-larger-text = பெரிய உரை
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] ஆப்பிலும் புத்தகங்களிலும் பெரிய உரை. காட்சி மெனுவிலும் உள்ளது.
   *[other] ஆப்பிலும் புத்தகங்களிலும் பெரிய உரை. { $larger }, { $smaller } ஆகியவையும் இதை மாற்றும்.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = ஆஃப்
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $count }-இல் { $index }
settings-easy-books = எளிதில் படிக்கக்கூடிய புத்தகங்கள்
settings-easy-books-explanation = புத்தகங்கள் எளிதான என்னும் ரீடர் பாணியில் திறக்கின்றன: தெளிவான எழுத்துரு, அதிக இடைவெளியுடன். வேறு எழுத்துரு, இடைவெளி அல்லது ஓரம் இதை முடக்கும்.
settings-stronger-contrast = அதிக மாறுபாடு
settings-stronger-contrast-explanation = வலுவான விளிம்புகளும் கோடுகளும், ரீடரில் உயர் மாறுபாடு பக்கமும்.
settings-shapes = நிறங்கள் மட்டுமல்ல, வடிவங்களும்
settings-shapes-explanation = வாசிப்பு நிலையும் பிழைகளும் ஒரு வடிவத்தை அல்லது ஒரு சொல்லைக் காட்டுகின்றன.
settings-less-motion = குறைந்த அசைவு
settings-less-motion-explanation = பக்கச் சுருட்டல் இல்லை, நழுவலும் இல்லை. 3D நூலகம் சறுக்குவதற்குப் பதிலாக மங்குகிறது.
settings-sound-cues = 3D நூலகத்தில் ஒலிச் சமிக்ஞைகள்
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = தட்டின் விளிம்பு, தொகுதியின் முடிவு, கதவு ஆகியவற்றை அவை இருக்கும் திசையிலிருந்து கேட்கலாம்.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] இந்த Mac-இல் “Increase contrast” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
    [windows] இந்தக் கணினியில் “மாறுபாட்டுத் தீம்கள்” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
   *[other] இந்தக் கணினியில் “உயர் மாறுபாடு” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
}
settings-motion-system = { $system ->
    [mac] இந்த Mac-இல் “Reduce motion” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
    [windows] இந்தக் கணினியில் “அனிமேஷன் விளைவுகள்” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
   *[other] டெஸ்க்டாப்பின் அனிமேஷன்கள் அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = இந்த Mac-இல் “Differentiate without colour” அமைக்கப்பட்டுள்ளபடி தொடங்குகிறது.
# The line at the foot of the tab.
settings-accessibility-foot = மாற்றங்கள் உடனே செயல்படும்.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = இயற்கையான
settings-voice-standard = வழக்கமான

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = பெயர்
settings-mod-save = சேமி
settings-mod-cancel = ரத்துசெய்
settings-mod-settings = அமைப்புகள்
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = தேர்வுகளின் மெனுவைத் திறக்கும்.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = சேமிக்கப்பட்டது. அமைப்புகளில் செய்யும் மாற்றம் உடனே செயல்படும்.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = தீம்
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = சாளரங்களின் நிறங்கள். புத்தகத்தைத் திறந்து உரை என்பதில் வேறு பக்க நிறத்தைத் தேர்வுசெய்யாவிட்டால், புத்தகமும் அவற்றையே எடுத்துக்கொள்ளும்.
settings-appearance-accent-colour = முதன்மை நிறம்
settings-appearance-show-progress-under-covers = அட்டைப்படங்களின் கீழ் முன்னேற்றத்தைக் காட்டு
settings-appearance-bar-under-each-book-you = நீங்கள் படிக்கும் ஒவ்வொரு புத்தகத்தின் கீழும் ஒரு பட்டை.
settings-appearance-show-counts-sidebar = பக்கப்பட்டியில் எண்ணிக்கைகளைக் காட்டு
settings-appearance-show-covers-larger = அட்டைப்படங்களைப் பெரிதாகக் காட்டு
settings-appearance-fewer-books-row-more-each = ஒரு வரிசையில் குறைவான புத்தகங்கள், ஒவ்வொரு அட்டைப்படமும் அதிகமாகத் தெரியும்.
settings-appearance-library = நூலகம்
settings-appearance-changes-apply-right-away = மாற்றங்கள் உடனே செயல்படும்.
settings-appearance-about-app = { -brand-name } பற்றி
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = விசைப்பலகைக் குறுக்குவழிகள்
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name } உதவி
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name } அறிமுகம்

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = இப்போது திறந்துள்ளது
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = திற
settings-libraries-rename = மறுபெயரிடு…
settings-libraries-stop = நிறுத்து
settings-libraries-compact = இடத்தை விடுவி
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = நீக்கு…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Finder-இல் காட்டு
    [windows] கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] கோப்புறையில் காட்டு
}
settings-libraries-create = உருவாக்கு
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = புதிய நூலகத்தின் பெயர்
settings-libraries-new-name-hint-spoken = பெயரைத் தட்டச்சு செய்து, நூலகத்தை உருவாக்க Return-ஐ அழுத்தவும்.
settings-libraries-cancel = ரத்துசெய்
settings-libraries-create-library = நூலகத்தை உருவாக்கு…
settings-libraries-import-from-calibre = calibre-இலிருந்து இறக்குமதிசெய்…
settings-libraries-libraries = நூலகங்கள்
settings-libraries-storage = சேமிப்பகம்
settings-libraries-app-keeps-every-change-log = { -brand-name } ஒவ்வொரு மாற்றத்தையும் ஒரு பதிவேட்டில் வைத்திருக்கிறது, அதனால் பிற சாதனங்கள் தங்களைப் புதுப்பித்துக்கொள்ள முடியும். அகற்றப்பட்ட புத்தகம், அதன் நூலகத்தின் இடத்தை நீங்கள் விடுவிக்கும் வரை, அதன் கோப்புகளுடன் பதிவேட்டில் இருக்கும்.
settings-libraries-compact-deletes-removed-books = மேலே உள்ள ஒரு நூலகத்தின் வரிசையில் இடத்தை விடுவி என்பதைக் கிளிக் செய்யவும். அது அகற்றப்பட்ட புத்தகங்களை நிரந்தரமாக நீக்குகிறது. மற்ற புத்தகங்கள், ஹைலைட்டுகள், குறிப்புகள் அப்படியே இருக்கும்.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = வாசிப்புச் சேவைகள்
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = வாசிப்புச் சேவையுடனான ஒத்திசைவு, ஒத்திசைவுப் பக்கத்தில் உள்ள வாசிப்புச் சேவைகள் என்பதிலிருந்து இயங்கும்.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = கட்டளை வரி
settings-command-line-intro = readwyn-cli மூலம் Terminal-இலிருந்து உங்கள் நூலகங்களைப் பயன்படுத்தவும், அல்லது ஒரு AI ஏஜென்ட் அவற்றைப் பயன்படுத்த அனுமதிக்கவும்.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = நிறுவு…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = readwyn-cli-ஐ நிறுவு…
# The button while the password dialog of macOS is open.
settings-command-line-installing = நிறுவுகிறது…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = நிறுவு என்பது readwyn-cli-ஐ { $folder }-இல் வைக்கும், அதனால் Terminal அதன் பெயரைக் கொண்டே அதைக் கண்டுபிடிக்கும். macOS உங்கள் கடவுச்சொல்லைக் கேட்கும்.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } வேறொரு நிரல். நிறுவு என்பது அதை மாற்றீடு செய்யும்.
# The line of the group when the link leads to this app.
settings-command-line-installed = நிறுவப்பட்டது. கட்டளைகளைப் பார்க்க, Terminal-இல் readwyn-cli help என்று தட்டச்சு செய்யவும்.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = கட்டளையை நகலெடு
settings-command-line-copied = நகலெடுக்கப்பட்டது
settings-command-line-copy-note = Terminal readwyn-cli-ஐ அதன் பெயரைக் கொண்டே கண்டுபிடிக்க, இந்தக் கட்டளையை Terminal-இல் இயக்கவும்.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli உங்கள் Downloads கோப்புறையில் உள்ள புத்தகங்களைப் படிக்கும். ஒரு கோப்புறையில் உள்ள கோப்புகளை அது படிக்கவும் எழுதவும், அந்தக் கோப்புறையைச் சேர்க்கவும்.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = கோப்புறையைச் சேர்…
settings-command-line-allow-folder = அனுமதி
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = அகற்று
settings-command-line-remove-folder-spoken = { $folder }-ஐ அகற்று
settings-libraries-disconnect = துண்டி…
settings-libraries-allow-access-browser-then-click = உலாவியில் அணுகலை அனுமதித்து, பின்னர் இணைப்பை முடி என்பதைக் கிளிக் செய்யவும்.
settings-libraries-finish-connecting = இணைப்பை முடி
settings-libraries-not-connected = இணைக்கப்படவில்லை
settings-libraries-connect = இணை…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = டெவலப்பர் விசை தேவை
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = விசையைச் சேர்…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = டெவலப்பர் விசை…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service } டெவலப்பர் விசை
settings-service-key-intro = { $service } புதிய டெவலப்பர் விசைகளை வழங்குவதில்லை. உங்களிடம் ஒரு விசையும் அதன் ரகசியமும் இருந்தால், { -brand-name } அவற்றைக் கொண்டு உங்கள் { $service } கணக்கை ஒத்திசைக்கும்.
# The label of the field of the key.
settings-service-key-key = விசை
# The label of the field of the secret of the key.
settings-service-key-secret = ரகசியம்
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } விசையை { $service }-உடன் சரிபார்த்து, இந்த Mac-இன் Keychain-இல் வைத்திருக்கும்.
   *[other] { -brand-name } விசையை { $service }-உடன் சரிபார்த்து, இந்தக் கணினியின் ரகசியச் சேமிப்பகத்தில் வைத்திருக்கும்.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } விசையை { $service }-உடன் சரிபார்த்து, { $name }-இல் வைத்திருக்கும்.
# The note of a connected account.
settings-service-key-disconnects = உங்கள் { $service } கணக்கு, பயன்பாட்டில் உள்ள விசையுடன் இணைக்கப்பட்டுள்ளது. வேறொரு விசை அதைத் துண்டிக்கும்: சேமித்த பிறகு மீண்டும் இணைக்கவும்.
settings-service-key-remove = விசையை அகற்று
settings-service-key-cancel = ரத்துசெய்
settings-service-key-save = சேமி
# The button Save while the app checks the key with the service.
settings-service-key-checking = சரிபார்க்கிறது…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = இடம்
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = ஒவ்வொரு நூலகத்தின் இடம்
settings-library3d-look-speed = பார்வை வேகம்
settings-library3d-slower = மெதுவாக
settings-library3d-faster = வேகமாக
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = நகர்தல்
settings-library3d-materials = மெட்டீரியல்கள்
settings-library3d-changes-apply-right-away = மாற்றங்கள் உடனே செயல்படும்.
settings-library3d-remove = அகற்று…
settings-library3d-stop = நிறுத்து
settings-library3d-automatic-chooses-space-from-number = தானியங்கு என்ற தேர்வு புத்தகங்களின் எண்ணிக்கையைக் கொண்டு இடத்தைத் தேர்வுசெய்கிறது. நீங்கள் பெரிய இடத்தைத் தேர்வுசெய்யலாம், சிறியதை அல்ல: ஒவ்வொரு புத்தகத்துக்கும் எப்போதும் அதற்கான இடம் உண்டு.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …உலகின் வளரும் நன்மை ஓரளவு வரலாற்றில் இடம்பெறாத செயல்களைச் சார்ந்திருக்கிறது; உங்களுக்கும் எனக்கும் நிலைமை இருந்திருக்கக்கூடிய அளவுக்கு மோசமாக இல்லாததற்கு, மறைவான ஒரு வாழ்க்கையை உண்மையுடன் வாழ்ந்து, யாரும் வருகை தராத கல்லறைகளில் ஓய்வெடுக்கும் பலரே பாதிக் காரணம்.
settings-reading-text = உரை
settings-reading-two-pages-when-window-wide = சாளரம் அகலமாக இருக்கும்போது இரண்டு பக்கங்கள்
settings-reading-side-by-side-from-1000 = 1000 px முதல் அருகருகே, திறந்த புத்தகம் போல.
settings-reading-always-one-page = எப்போதும் ஒரு பக்கம்
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = பக்கங்கள்
settings-reading-turning-pages = பக்கம் புரட்டல்
settings-reading-animation = பக்கம் புரட்டல்
settings-reading-slide-cover-fade-curl-flip = நழுவல், மேல்மூடல், மங்கல், சுருட்டல், கவிழ்த்தல் அல்லது எதுவுமில்லை
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = குறைந்த அசைவு ஆன் நிலையில் உள்ளது: பக்கங்கள் மங்கும்.
settings-reading-turn-page-click-its-left = பக்கத்தின் இடது அல்லது வலது ஓரத்தில் கிளிக் செய்து அதைப் புரட்டு
settings-reading-look-up = பொருள் பார்
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = அந்தச் சொல் உள்ள முதல் அகராதி
settings-reading-speak = கேள்
settings-reading-one-voice-each-language = ஒவ்வொரு மொழிக்கும் ஒரு குரல்
settings-reading-font = எழுத்துரு
settings-reading-size = அளவு
settings-reading-line-spacing = வரி இடைவெளி
settings-reading-margins = ஓரங்கள்
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = புள்ளிகளில் உரை அளவு
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $count }-இல் { $stop }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = பக்க நிறம்
settings-reading-look-speed = பார்வை வேகம்
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = படிநிலை { $count }-இல் { $stop }, மெதுவானதிலிருந்து வேகமானது வரை
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. தயார்
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = மேல், கீழ் அம்புக்குறி விசைகள் இதைப் பட்டியலில் நகர்த்துகின்றன
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = தயார்
settings-reading-remove = அகற்று…
settings-reading-stop = நிறுத்து

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = மாற்று…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = குரல்கள்…
settings-speak-another-language = மற்றொரு மொழி…
settings-speak-open-spoken-content-settings = Spoken Content அமைப்புகளைத் திற
settings-speak-stop = நிறுத்து
settings-speak-remove = அகற்று…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = இயற்கையான குரல்கள்

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = இதுவரை எந்த இ-ரீடரும் ஒத்திசைக்கப்படவில்லை. ஒத்திசைக்க, ஒரு Kobo அல்லது Kindle-ஐ USB கேபிள் மூலம் இணைக்கவும்.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } இணைக்கப்பட்டுள்ளது. அதன் முதல் ஒத்திசைவு அல்லது அனுப்புதலுக்குப் பிறகு அது இங்கே தெரியும்.
settings-ereaders-connected = ● இணைக்கப்பட்டது
settings-ereaders-rename = மறுபெயரிடு…
settings-ereaders-forget = மறந்துவிடு…
settings-ereaders-your-e-readers = உங்கள் இ-ரீடர்கள்
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = மாற்றங்களின் எண்ணிக்கையுடன் ஒத்திசைவைக் காட்டு
settings-ereaders-stay-where-i-am = தற்போதைய இடத்திலேயே இரு
settings-ereaders-sidebar-still-shows-device-its = பக்கப்பட்டி அப்போதும் சாதனத்தையும் அதன் மாற்றங்களையும் காட்டும்.
settings-ereaders-when-e-reader-connects = இ-ரீடர் இணையும்போது
settings-ereaders-sending-books = புத்தகங்களை அனுப்புதல்
settings-ereaders-convert-epub-kepub-kobo-e = அனுப்பும்போது EPUB-ஐ KEPUB ஆக மாற்று
settings-ereaders-same-text-kobos-page-numbers = அதே உரை, Kobo-இன் பக்க எண்கள் மற்றும் வாசிப்புப் புள்ளிவிவரங்களுடன்.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Kindle புத்தகங்களை இப்படி அனுப்பு
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = புத்தகங்கள்
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Kindle அவற்றைப் புத்தகங்கள் பட்டியலில் காட்டும்.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = புத்தகக் கோப்பில் உள்ள அட்டைப்படத்தை Kindle காட்டும்.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = தனிப்பட்ட ஆவணங்கள்
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Kindle அவற்றை ஆவணங்கள் பட்டியலில் காட்டும்.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = புத்தகக் கோப்பில் உள்ள அட்டைப்படத்தை Kindle காட்டும்.
settings-ereaders-syncing = ஒத்திசைவு
settings-ereaders-defaults-each-review-can-change = இயல்புநிலைகள்; ஒவ்வொரு மதிப்பாய்வும் அவற்றை மாற்றலாம்
settings-ereaders-merge-highlights-notes-words-instead = ஹைலைட்டுகள், குறிப்புகள் மற்றும் சொற்களை ஒன்றிணை
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே இலக்கில் உள்ள ஒவ்வொரு புத்தகமும் மூலத்தைப் போலவே அமையும்.
settings-ereaders-keep-finished-books = படித்து முடித்த புத்தகங்களை வைத்திரு
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = சாதனம் → { -brand-name }, { -brand-name }-இல் 100% படிக்கப்பட்ட புத்தகத்தின் நிலை, முன்னேற்றம் அல்லது படித்த நேரத்தை மாற்றாது.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே இலக்கில் உள்ள ஒவ்வொரு புத்தகமும் மூலத்தைப் போலவே அமையும்.
settings-ereaders-backups = காப்புப்பிரதிகள்
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] ஒத்திசைவு இ-ரீடரில் எழுதும் முன், அல்லது புத்தகத்தை அனுப்புவது Kobo-இன் தரவுத்தளத்தை மாற்றும் முன், அந்த எழுதுதல் மாற்றும் ஒவ்வொரு கோப்பின் நகலையும் { -brand-name } இந்த Mac-இல் சேமிக்கிறது.
   *[other] ஒத்திசைவு இ-ரீடரில் எழுதும் முன், அல்லது புத்தகத்தை அனுப்புவது Kobo-இன் தரவுத்தளத்தை மாற்றும் முன், அந்த எழுதுதல் மாற்றும் ஒவ்வொரு கோப்பின் நகலையும் { -brand-name } இந்தக் கணினியில் சேமிக்கிறது.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] காப்புப்பிரதிகளை Finder-இல் காட்டு
    [windows] காப்புப்பிரதிகளைக் கோப்பு எக்ஸ்ப்ளோரரில் காட்டு
   *[other] காப்புப்பிரதிகளின் கோப்புறையைக் காட்டு
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = இணைக்கப்படவில்லை. காப்புப்பிரதியை மீட்டமைக்க இதை இணைக்கவும்.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = பிற { $maker } காப்புப்பிரதிகள்
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Kobo தரவுத்தளம்
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 கோப்பு: { $names }
   *[other] { $count } கோப்புகள்: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names }, மேலும் { $more }
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = எல்லா { $count } காப்புப்பிரதிகளையும் காட்டு
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = மீட்டமை…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = { $device }-இல் { $time } காப்புப்பிரதியை மீட்டமை…
# The button while its restore runs.
settings-ereaders-restoring = மீட்டமைக்கிறது…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = இந்தக் காப்புப்பிரதியை மீட்டமைக்க { $device }-ஐ இணைக்கவும்.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = இந்தக் காப்புப்பிரதியை மீட்டமைக்க, அது எடுக்கப்பட்ட { $maker }-ஐ இணைக்கவும்.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = இந்தக் காப்புப்பிரதியை மீட்டமைக்க ஒரே ஒரு { $maker }-ஐ மட்டும் இணைக்கவும்.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } இணைக்கப்பட்டுள்ளது, ஆனால் { -brand-name }-ஆல் இப்போது அதைப் படிக்க முடியாது. காரணத்தைப் பார்க்க ஒத்திசைவைத் திறக்கவும்.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = { $device }-இல் { $time } காப்புப்பிரதியை மீட்டமைக்கவா?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = காப்புப்பிரதியின் தரவுத்தளம் { $device }-இல் உள்ள தரவுத்தளத்துக்குப் பதிலாக இடம்பெறும்: காப்புப்பிரதிக்குப் பிறகு Kobo பெற்ற முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகளை அது இழக்கும். { -brand-name } முதலில் Kobo-இன் தரவுத்தளத்தை ஒரு புதிய காப்புப்பிரதியில், இந்தப் பட்டியலின் மேலே சேமிக்கும். மீட்டமைப்பைச் செயல்தவிர்க்க, அந்தக் காப்புப்பிரதியை மீட்டமைக்கவும்.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = காப்புப்பிரதி தன் கோப்புகளை { $device }-இல் மீண்டும் வைக்கும்: { $files }. காப்புப்பிரதிக்குப் பிறகு இந்தக் கோப்புகளில் { $maker } பெற்ற முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகளை அது இழக்கும். மீட்டமைப்பு மாற்றும் கோப்புகளை { -brand-name } முதலில் ஒரு புதிய காப்புப்பிரதியில், இந்தப் பட்டியலின் மேலே சேமிக்கும். மீட்டமைப்பைச் செயல்தவிர்க்க, அந்தக் காப்புப்பிரதியை மீட்டமைக்கவும்.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = வாசிப்பை { -brand-name }-இல் வைத்திருக்க, முதலில் சாதனம் → { -brand-name } என்பதை ஒத்திசைக்கவும்.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = முதலில் ஒத்திசை, பிறகு மீட்டமை
settings-ereaders-restore-now = ஒத்திசைக்காமல் மீட்டமை
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = மீட்டமை
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = { $device }-இல் { $time } காப்புப்பிரதி மீட்டமைக்கப்பட்டது. மீட்டமைப்பு மாற்றியவற்றை { $new } காப்புப்பிரதி வைத்திருக்கிறது: மீட்டமைப்பைச் செயல்தவிர்க்க அதை மீட்டமைக்கவும்.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device }-இல் { $time } காப்புப்பிரதியின் கோப்புகள் ஏற்கெனவே இருந்தன. எதுவும் மாறவில்லை.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name } சர்வர்
settings-devices-show-libraries-from = நூலகங்களை எங்கிருந்து காட்டுவது
settings-devices-your-access = உங்கள் அணுகல்
settings-devices-offline-books = ஆஃப்லைன் புத்தகங்கள்
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] இந்த Mac மற்றொரு சாதனத்தின் நூலகங்களைக் காட்டும்போது ஆஃப்.
   *[other] இந்தக் கணினி மற்றொரு சாதனத்தின் நூலகங்களைக் காட்டும்போது ஆஃப்.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] சர்வர் இந்த Mac-இன் நூலகங்களைப் பகிர்கிறது. இதை இயக்கவும் சாதனங்களை ஜோடிசேர்க்கவும், மேலே இந்த Mac என்பதைத் தேர்வுசெய்யவும்.
   *[other] சர்வர் இந்தக் கணினியின் நூலகங்களைப் பகிர்கிறது. இதை இயக்கவும் சாதனங்களை ஜோடிசேர்க்கவும், மேலே இந்தக் கணினி என்பதைத் தேர்வுசெய்யவும்.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] ஆன். பிற சாதனங்கள் இப்போதும் இந்த Mac-இன் நூலகங்களைத் திறக்க முடியும்.
   *[other] ஆன். பிற சாதனங்கள் இப்போதும் இந்தக் கணினியின் நூலகங்களைத் திறக்க முடியும்.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] சர்வர் இந்த Mac-இன் நூலகங்களைப் பகிர்கிறது. இதை முடக்கவும் சாதனங்களை ஜோடிசேர்க்கவும், மேலே இந்த Mac என்பதைத் தேர்வுசெய்யவும்.
   *[other] சர்வர் இந்தக் கணினியின் நூலகங்களைப் பகிர்கிறது. இதை முடக்கவும் சாதனங்களை ஜோடிசேர்க்கவும், மேலே இந்தக் கணினி என்பதைத் தேர்வுசெய்யவும்.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = நெட்வொர்க்
settings-devices-paired-devices = ஜோடிசேர்க்கப்பட்ட சாதனங்கள்
settings-devices-reader-apps = ரீடர் ஆப்ஸ்
settings-devices-while-server-shows-who-connected = சர்வர் இயங்கும்போது. யார் இணைக்கப்பட்டுள்ளனர் என்பதை இது காட்டுகிறது, சாதனத்தை ஜோடிசேர்க்கவும் உதவுகிறது.
settings-devices-loading = ஏற்றுகிறது…
settings-devices-on = ஆன்
settings-devices-off = ஆஃப்
settings-devices-no-other-device-can-open = { $system ->
    [mac] வேறு எந்தச் சாதனமும் இந்த Mac-இன் நூலகங்களைத் திறக்க முடியாது. நீங்கள் ஜோடிசேர்க்கும் சாதனங்களுடன் அவற்றைப் பகிர, இதை இயக்கவும்.
   *[other] வேறு எந்தச் சாதனமும் இந்தக் கணினியின் நூலகங்களைத் திறக்க முடியாது. நீங்கள் ஜோடிசேர்க்கும் சாதனங்களுடன் அவற்றைப் பகிர, இதை இயக்கவும்.
}
settings-devices-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
settings-devices-another-device = மற்றொரு சாதனம்
settings-devices-address = முகவரி
settings-devices-connect = இணை
settings-devices-pair = ஜோடிசேர்
settings-devices-choose-allow-there-notification-settings = அங்கே, அறிவிப்பில் அல்லது அமைப்புகள் › பிற சாதனங்கள் என்பதில், அனுமதி என்பதைத் தேர்வுசெய்யவும்.
settings-devices-pairing-number = ஜோடிசேர்ப்பு எண்
settings-devices-cancel = ரத்துசெய்
settings-devices-try-again = மீண்டும் முயல்
settings-devices-disconnect = துண்டி…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = அனைத்தையும் அகற்று…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = சாதனங்களுக்கான போர்ட்
settings-devices-turn-app-server-let-other = பிற சாதனங்கள் இணைய, { -brand-name } சர்வரை இயக்கவும்.
settings-devices-devices-below-connect-again-when = இது இயங்கும்போது, கீழே உள்ள சாதனங்கள் மீண்டும் இணையும்.
settings-devices-turn-on = இயக்கு
settings-devices-deny = மறு
settings-devices-allow = அனுமதி
settings-devices-no-device-paired-yet = இன்னும் எந்தச் சாதனமும் ஜோடிசேர்க்கப்படவில்லை.
settings-devices-pair-a-device = சாதனத்தை ஜோடிசேர்…
settings-devices-remove = அகற்று…
settings-devices-copy = நகலெடு
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] இந்த Mac தன்னிடமிருந்து வரும் இணைப்புகளை மட்டுமே கவனிக்கிறது. முதலில் “நெட்வொர்க்” என்பதில் ஒரு நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
   *[other] இந்தக் கணினி தன்னிடமிருந்து வரும் இணைப்புகளை மட்டுமே கவனிக்கிறது. முதலில் “நெட்வொர்க்” என்பதில் ஒரு நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = அடுத்த 10 நிமிடங்களுக்குள், ஒருமுறை மட்டும் செயல்படும், முடிந்தது என்பதைக் கிளிக் செய்த பிறகும்.
settings-devices-new-code = புதிய குறியீடு
settings-devices-pair-a-device-2 = சாதனத்தை ஜோடிசேர்
settings-devices-other-device-connect-then-code = மற்ற சாதனத்தில், { -brand-name } › அமைப்புகள் › பிற சாதனங்கள் என்பதைத் திறந்து, மற்றொரு சாதனம் என்பதைத் தேர்வுசெய்து, முகவரியைத் தட்டச்சு செய்து, இணை என்பதைக் கிளிக் செய்யவும். பிறகு குறியீட்டைத் தட்டச்சு செய்யவும்.
settings-devices-code = குறியீடு
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = அணுகல்
settings-devices-done = முடிந்தது

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = ஏற்றுகிறது…
settings-reader-apps-share-reader-apps-opds = ரீடர் ஆப்ஸுடன் பகிர் (OPDS)
settings-reader-apps-address = முகவரி
settings-reader-apps-copy = நகலெடு
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = நூற்பட்டியல் போர்ட்
settings-reader-apps-other-names = பிற பெயர்கள்
settings-reader-apps-other-names-example = எடுத்துக்காட்டு: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] வேறொரு பெயரில் இந்த Mac-ஐத் தொடர்புகொள்ளும் ரீடர் ஆப்புக்கு, எடுத்துக்காட்டாக உங்கள் ரூட்டரிலிருந்து வரும் பெயர். பெயர்களைக் காற்புள்ளிகளால் பிரிக்கவும். இந்த Mac-இன் முகவரியும் .local பெயரும் எப்போதும் செயல்படும்.
   *[other] வேறொரு பெயரில் இந்தக் கணினியைத் தொடர்புகொள்ளும் ரீடர் ஆப்புக்கு, எடுத்துக்காட்டாக உங்கள் ரூட்டரிலிருந்து வரும் பெயர். பெயர்களைக் காற்புள்ளிகளால் பிரிக்கவும். இந்தக் கணினியின் முகவரியும் .local பெயரும் எப்போதும் செயல்படும்.
}
settings-reader-apps-no-reader-apps-yet-add = இன்னும் ரீடர் ஆப்ஸ் இல்லை. அதன் பயனர்பெயரையும் கடவுச்சொல்லையும் பெற, ஒன்றைச் சேர்க்கவும்.
settings-reader-apps-add-a-reader-app = ரீடர் ஆப்பைச் சேர்…
settings-reader-apps-currently-reading = தற்போது படிப்பவை
settings-reader-apps-remove = அகற்று…
settings-reader-apps-name = பெயர்
settings-reader-apps-name-helps-you-tell-reader = ரீடர் ஆப்ஸை வேறுபடுத்தி அறியப் பெயர் உதவுகிறது.
settings-reader-apps-show-currently-reading = தற்போது படிப்பவற்றைக் காட்டு
settings-reader-apps-reader-app-also-lists-books = நீங்கள் இப்போது படிக்கும் புத்தகங்களையும் ரீடர் ஆப் பட்டியலிடுகிறது. உங்கள் முன்னேற்றம், மதிப்பீடுகள், மதிப்புரைகளை அது ஒருபோதும் பெறாது.
settings-reader-apps-add = சேர்
settings-reader-apps-cancel = ரத்துசெய்
settings-reader-apps-add-a-reader-app-2 = ரீடர் ஆப்பைச் சேர்
settings-reader-apps-app-makes-user-name-password = { -brand-name } ஒரு ரீடர் ஆப்புக்கு ஒரு பயனர்பெயரையும் ஒரு கடவுச்சொல்லையும் உருவாக்குகிறது. அதை உடனே நிறுத்த, ஆப்பை இங்கே அகற்றவும்.
settings-reader-apps-catalogue-off-turn-share-reader = நூற்பட்டியல் ஆஃப் நிலையில் உள்ளது. முதலில் ரீடர் ஆப்ஸுடன் பகிர் என்பதை இயக்கவும்.
settings-reader-apps-user-name = பயனர்பெயர்
settings-reader-apps-password = கடவுச்சொல்
settings-reader-apps-shows-only-now-if-you = இப்போது மட்டுமே காட்டப்படும். இதை இழந்தால், ரீடர் ஆப்பை அகற்றி மீண்டும் சேர்க்கவும்.
settings-reader-apps-done = முடிந்தது
settings-reader-apps-reader-app-add-opds-catalogue = ரீடர் ஆப்பில், ஒரு OPDS நூற்பட்டியலைச் சேர்த்து, இதைத் தட்டச்சு செய்யவும்:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = தோற்றம்
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = ஆப்பின் மொழி, உங்கள் புத்தகங்களின் மொழிகளுக்கான எழுத்துருக்கள்.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = தீம், முதன்மை நிறம், நூலகம்: அட்டைப்படங்களின் கீழ் முன்னேற்றம், பக்கப்பட்டியில் எண்ணிக்கைகள், பெரிய அட்டைப்படங்கள்.
settings-state-reading = வாசிப்பு
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = உரை, பக்கங்கள், பக்கம் புரட்டல், பொருள் பார், புத்தகங்களை உரக்கப் படிக்கும் குரல்களுடன் “கேள்”. வேறு பக்க நிறத்துக்கு, புத்தகத்தைத் திறந்து உரை என்பதில் அதைத் தேர்வுசெய்யவும்.
settings-state-accessibility = அணுகல்தன்மை
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = பெரிய உரை, எளிதில் படிக்கக்கூடிய புத்தகங்கள், அதிக மாறுபாடு, வடிவங்கள், குறைந்த அசைவு, 3D நூலகத்தின் ஒலிச் சமிக்ஞைகள்.
settings-state-libraries = நூலகங்கள்
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = நூலகங்களை மறுபெயரிடுதல், திறத்தல், வட்டில் அவற்றின் இடத்தை விடுவித்தல், நூலகங்களை உருவாக்குதல், நீக்குதல், அவற்றின் கோப்புறைகளைக் காட்டுதல், calibre-இலிருந்து இறக்குமதிசெய்தல்.
settings-state-3d-library = 3D நூலகம்
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = ஒவ்வொரு நூலகத்தின் இடம், பார்வை வேகம், நகர்தல், மெட்டீரியல்கள். ஒலிச் சமிக்ஞைகள் அணுகல்தன்மை என்பதில் உள்ளன.
settings-state-e-readers = இ-ரீடர்கள்
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = இ-ரீடரை மறுபெயரிடுதல் அல்லது மறந்துவிடுதல், இ-ரீடர் இணையும்போது என்ன நடக்கும், புத்தகங்களை அனுப்புதல், ஒத்திசைவின் இயல்புநிலைகள், காப்புப்பிரதிகள்.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = வாசிப்புச் சேவைகள்
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Goodreads-ஐ இணைத்தல் அல்லது துண்டித்தல், அதன் டெவலப்பர் விசை. ஒத்திசைவு, ஒத்திசைவுப் பக்கத்திலிருந்து இயங்கும்.
settings-state-other-devices = பிற சாதனங்கள்
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = மற்றொரு கணினியின் நூலகங்கள், ஜோடிசேர்ப்பு, இந்தக் கணினியின் { -brand-name } சர்வர், ரீடர் ஆப்ஸ்.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] மெனு பார்
    [windows] அறிவிப்புப் பகுதி
   *[other] சிஸ்டம் ட்ரே
}
settings-state-tray-option = { $system ->
    [mac] { -brand-name } ஐகானை மெனு பாரில் காட்டு
    [windows] { -brand-name } ஐகானை அறிவிப்புப் பகுதியில் காட்டு
   *[other] { -brand-name } ஐகானைச் சிஸ்டம் ட்ரேயில் காட்டு
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] மெனு பார் ஐகான் மறைக்கப்பட்டுள்ளது. அதை மீண்டும் காட்ட, “{ -brand-name } ஐகானை மெனு பாரில் காட்டு” என்பதை இயக்கவும்.
    [windows] அறிவிப்புப் பகுதி ஐகான் மறைக்கப்பட்டுள்ளது. அதை மீண்டும் காட்ட, “{ -brand-name } ஐகானை அறிவிப்புப் பகுதியில் காட்டு” என்பதை இயக்கவும்.
   *[other] சிஸ்டம் ட்ரே ஐகான் மறைக்கப்பட்டுள்ளது. அதை மீண்டும் காட்ட, “{ -brand-name } ஐகானைச் சிஸ்டம் ட்ரேயில் காட்டு” என்பதை இயக்கவும்.
}
settings-state-colours-main-button-current-place = முதன்மைப் பொத்தான், தற்போதைய இடம், முன்னேற்றம் ஆகியவற்றுக்கு நிறமிடுகிறது.
settings-state-colours-main-button-current-place-progress-app-icon-dock = முதன்மைப் பொத்தான், தற்போதைய இடம், முன்னேற்றம், Dock-இல் உள்ள ஆப் ஐகான் ஆகியவற்றுக்கு நிறமிடுகிறது.
settings-state-how-far-view-turns-when = சுட்டி பூட்டப்பட்டிருக்கும்போது, மவுஸை அல்லது டச்பேடில் ஒரு விரலை நகர்த்தினால் காட்சி எவ்வளவு திரும்பும் என்பது.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = சுட்டி பூட்டப்பட்டிருக்கும்போது, மவுஸை அல்லது டிராக்பேடில் ஒரு விரலை நகர்த்தினால் காட்சி எவ்வளவு திரும்பும் என்பது.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] System Settings › Accessibility › Display-இல் Reduce Motion ஆன் நிலையில் இருந்தால், ஒரு புத்தகத்தை நோக்கிய சறுக்கல் ஒரு குறுகிய மங்கலாக இருக்கும்.
    [windows] அமைப்புகளில் அனிமேஷன் விளைவுகள் ஆஃப் நிலையில் இருந்தால், ஒரு புத்தகத்தை நோக்கிய சறுக்கல் ஒரு குறுகிய மங்கலாக இருக்கும்.
   *[other] டெஸ்க்டாப்பின் அமைப்புகளில் அனிமேஷன்கள் ஆஃப் நிலையில் இருந்தால், ஒரு புத்தகத்தை நோக்கிய சறுக்கல் ஒரு குறுகிய மங்கலாக இருக்கும்.
}
settings-state-nothing-to-free = விடுவிக்க எதுவுமில்லை
settings-state-never-compacted = ஒருபோதும் விடுவிக்கப்படவில்லை
settings-state-on-this-mac-2 = { $system ->
    [mac] இந்த Mac-இல்
   *[other] இந்தக் கணினியில்
}
settings-state-not-on-this-mac = { $system ->
    [mac] இந்த Mac-இல் இல்லை
   *[other] இந்தக் கணினியில் இல்லை
}
settings-state-off = ஆஃப்
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] பிற சாதனங்கள் இந்த Mac-இன் நூலகங்களைத் திறக்க முடியும். நீங்கள் { -brand-name }-இலிருந்து வெளியேறும்போதும் இது இயங்கிக்கொண்டிருக்கும், உள்நுழையும்போது தொடங்கும்.
   *[other] பிற சாதனங்கள் இந்தக் கணினியின் நூலகங்களைத் திறக்க முடியும். நீங்கள் { -brand-name }-இலிருந்து வெளியேறும்போதும் இது இயங்கிக்கொண்டிருக்கும், உள்நுழையும்போது தொடங்கும்.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] { -brand-name } திறந்திருக்கும்போது, பிற சாதனங்கள் இந்த Mac-இன் நூலகங்களைத் திறக்க முடியும். நீங்கள் வெளியேறும்போதும் இது இயங்கிக்கொண்டிருக்க, { -brand-name } சர்வரை முடக்கி மீண்டும் இயக்கவும்.
   *[other] { -brand-name } திறந்திருக்கும்போது, பிற சாதனங்கள் இந்தக் கணினியின் நூலகங்களைத் திறக்க முடியும். நீங்கள் வெளியேறும்போதும் இது இயங்கிக்கொண்டிருக்க, { -brand-name } சர்வரை முடக்கி மீண்டும் இயக்கவும்.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] இப்போது இந்த Mac மட்டுமே சர்வரைத் தொடர்புகொள்ள முடியும். நூலகங்களை மற்றொரு சாதனத்துடன் பகிர, “நெட்வொர்க்” என்பதில் இந்த Mac-இன் நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
   *[other] இப்போது இந்தக் கணினி மட்டுமே சர்வரைத் தொடர்புகொள்ள முடியும். நூலகங்களை மற்றொரு சாதனத்துடன் பகிர, “நெட்வொர்க்” என்பதில் இந்தக் கணினியின் நெட்வொர்க்கைத் தேர்வுசெய்யவும்.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] பகிர்தல் இடைநிறுத்தப்பட்டுள்ளது: நீங்கள் பகிராத ஒரு நெட்வொர்க்கில் இந்த Mac உள்ளது. இந்த நெட்வொர்க்கில் உள்ள பிற சாதனங்களால் அதைத் தொடர்புகொள்ள முடியாது.
   *[other] பகிர்தல் இடைநிறுத்தப்பட்டுள்ளது: நீங்கள் பகிராத ஒரு நெட்வொர்க்கில் இந்தக் கணினி உள்ளது. இந்த நெட்வொர்க்கில் உள்ள பிற சாதனங்களால் அதைத் தொடர்புகொள்ள முடியாது.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = இந்த நெட்வொர்க்கில் பகிர்
settings-state-connected = இணைக்கப்பட்டது
settings-state-never-connected = ஒருபோதும் இணைக்கப்படவில்லை
settings-state-1-week-ago = 1 வாரத்துக்கு முன்பு
settings-state-just-now = இப்போதுதான்
settings-state-no-code-is-open = எந்தக் குறியீடும் திறந்திருக்கவில்லை.
settings-state-waiting-other-device = மற்ற சாதனத்துக்காகக் காத்திருக்கிறது…
settings-state-no-libraries-yet = இன்னும் நூலகங்கள் இல்லை
settings-state-shelves-ratings-reviews-progress-dates = அலமாரிகள், மதிப்பீடுகள், மதிப்புரைகள் மற்றும் படித்த தேதிகள்
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = மீண்டும் ஜோடிசேரும் வரை இதனால் இந்த நூலகங்களைத் திறக்க முடியாது. இது சேமித்தவை இங்கேயே இருக்கும்.
settings-state-remove-device = சாதனத்தை அகற்று
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = இனி இதனால் நூற்பட்டியலைத் திறக்க முடியாது. இது பதிவிறக்கிய புத்தகங்கள் சாதனத்திலேயே இருக்கும்.
settings-state-remove-reader-app = ரீடர் ஆப்பை அகற்று
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = இதன் ஒத்திசைவுகளும் விருப்பங்களும் நீக்கப்படும். இதன் புத்தகங்கள், ஹைலைட்டுகள், வாசிப்புத் தரவு உங்கள் நூலகங்களிலேயே இருக்கும். இதன் அடுத்த ஒத்திசைவு இதை மீண்டும் சேர்க்கும்.
settings-state-forget-e-reader = இ-ரீடரை மறந்துவிடு
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] இது இந்த Mac-இலிருந்து அகற்றப்படும். நீங்கள் இதை மீண்டும் பதிவிறக்கலாம்.
   *[other] இது இந்தக் கணினியிலிருந்து அகற்றப்படும். நீங்கள் இதை மீண்டும் பதிவிறக்கலாம்.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = அகற்று
settings-state-disconnect = துண்டி
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] இந்த Mac மீண்டும் தன் சொந்த நூலகங்களைக் காட்டும். மீண்டும் இணைக்க, சாதனத்தின் முகவரியை உள்ளிடவும்.
   *[other] இந்தக் கணினி மீண்டும் தன் சொந்த நூலகங்களைக் காட்டும். மீண்டும் இணைக்க, சாதனத்தின் முகவரியை உள்ளிடவும்.
}
settings-state-forget = மறந்துவிடு
settings-state-remove-all-offline-books = எல்லா ஆஃப்லைன் புத்தகங்களையும் அகற்றவா?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = அனைத்தையும் அகற்று
settings-state-remove-materials-3d-library = 3D நூலகத்தின் மெட்டீரியல்களை அகற்றவா?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = நூலகத்தை நீக்கு
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = இதில் புத்தகங்கள் இல்லை. இதைச் செயல்தவிர்க்க முடியாது.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = ஒரே ஒரு நூலகம் மட்டும் இருப்பதால் அதை நீக்க முடியாது. முதலில் வேறொரு நூலகத்தை உருவாக்கவும்.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = இந்த நூலகத்தின் பணி முடியும் வரை காத்திருக்கவும்.
settings-state-this-mac = { $system ->
    [mac] இந்த Mac
   *[other] இந்தக் கணினி
}
settings-state-wood-plaster-furniture-3d-libraries = உங்கள் 3D நூலகங்களின் மரம், சுவர்ப் பூச்சு, அறைகலன்கள். இன்னும் பெரிய நூலகம் தான் கூடுதலாகச் சேர்ப்பதை மட்டுமே பதிவிறக்கும்.
settings-state-not-downloaded-3d-library-asks = பதிவிறக்கப்படவில்லை. நீங்கள் 3D நூலகத்தைத் திறக்கும்போது அது அனுமதி கோரும்.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] இந்த Mac மட்டும்
   *[other] இந்தக் கணினி மட்டும்
}
settings-devices-all-networks = அனைத்து நெட்வொர்க்குகள்
settings-devices-port-number-from-1-65535 = போர்ட் என்பது 1 முதல் 65535 வரையிலான ஓர் எண்.
settings-devices-read-from-device-that-keeps = உங்கள் நூலகங்களை வைத்திருக்கும் ஒரு சாதனத்திலிருந்து படிக்கவும். இங்குள்ள நூலகங்கள் அப்படியே இருக்கும்.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = உங்கள் நூலகங்களை வைத்திருக்கும் ஒரு சாதனத்திலிருந்து படிக்கவும். { -brand-name } சர்வர் இயக்கத்தில் இருக்கத் தேவையில்லை.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = தொடங்குகிறது…
settings-devices-stopping = நிறுத்துகிறது…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] KOReader, Thorium, Moon+ Reader போன்ற ரீடர் ஆப்ஸ் இந்த Mac-இன் நூலகங்களை உலாவிப் புத்தகங்களைப் பதிவிறக்க முடியும். அவை எதையும் மாற்றாது.
   *[other] KOReader, Thorium, Moon+ Reader போன்ற ரீடர் ஆப்ஸ் இந்தக் கணினியின் நூலகங்களை உலாவிப் புத்தகங்களைப் பதிவிறக்க முடியும். அவை எதையும் மாற்றாது.
}
settings-reader-apps-turn-app-server-share-reader = ரீடர் ஆப்ஸுடன் பகிர, { -brand-name } சர்வரை இயக்கவும்.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = பதிவிறக்கு
settings-reading-try-again = மீண்டும் முயல்

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = { $name }-ஐ நகர்த்து

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = எழுத்துரு: { $font }
settings-reading-page-turn-spoken = பக்கம் புரட்டல் அனிமேஷன்: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = பக்கம் புரட்டலின் அனிமேஷன், பக்கத்தின் ஓரத்தில் கிளிக் செய்து புரட்டுதல்.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = ஒவ்வோர் இ-ரீடருக்குமான இயல்புநிலை. இ-ரீடரின் ஒத்திசைவுப் பக்கத்தில் உள்ள “இந்தச் சாதனத்துக்கான விருப்பங்கள்” அந்த இ-ரீடருக்கு இதை மாற்றும்.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $count }-இல் { $index }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $count }-இல் { $index }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = உருளும் ஒற்றை நெடுவரிசைக்கு, புத்தகத்தைத் திறந்து உரை, தனிப்பயனாக்கு, தளவமைப்பு என்பதில் உருட்டல் என்பதைத் தேர்வுசெய்யவும்.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = அருகருகே, திறந்த புத்தகம் போல.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = ஒவ்வொரு மொழிக்கும் ஒரு குரல்.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } ஒரு சொல்லின் பொருளை, அந்தச் சொல் உள்ள பட்டியலின் முதல் அகராதியில் பார்க்கும்.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = இப்போது திறந்துள்ளது. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = இப்போது திறந்துள்ளது. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, இணைக்கப்பட்டது. { $line }.
settings-reading-remove-spoken = { $name } அகராதியை அகற்று…
settings-reading-stop-spoken = { $name } அகராதியின் பதிவிறக்கத்தை நிறுத்து
settings-reading-download-spoken = { $name } அகராதியைப் பதிவிறக்கு
settings-reading-try-again-spoken = { $name } அகராதியின் பதிவிறக்கத்தை மீண்டும் முயல்
settings-speak-change-spoken = { $language } மொழிக்கான குரலை மாற்று…
settings-speak-play-sample = { $language } மொழிக்கான குரலின் மாதிரியை இயக்கு
settings-speak-stop-sample = { $language } மொழிக்கான குரலின் மாதிரியை நிறுத்து
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = { $name }-ஐத் திற
settings-libraries-rename-spoken = { $name }-ஐ மறுபெயரிடு…
settings-libraries-compact-spoken = { $name }-இல் இடத்தை விடுவி
settings-libraries-delete-spoken = { $name }-ஐ நீக்கு…
settings-libraries-stop-spoken = { $name }-இல் இடத்தை விடுவிப்பதை நிறுத்து
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] { $name }-ஐ Finder-இல் காட்டு
   *[other] { $name }-இன் கோப்புறையைக் காட்டு
}
settings-libraries-disconnect-spoken = { $name }-ஐத் துண்டி…
settings-libraries-connect-spoken = { $name }-ஐ இணை…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = { $name }-இன் 3D இடம்: { $tier }
settings-ereaders-rename-spoken = { $name }-ஐ மறுபெயரிடு…
settings-ereaders-forget-spoken = { $name }-ஐ மறந்துவிடு…
settings-devices-listen-on-spoken = நெட்வொர்க்: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = { $name }-இன் அணுகல்: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = { $name }-இன் அணுகல்
settings-devices-deny-spoken = { $name }-ஐ மறு
settings-devices-allow-spoken = { $name }-ஐ அனுமதி
settings-devices-remove-spoken = { $name }-ஐ அகற்று…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = { $name }-இலிருந்து துண்டி…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = ஜோடிசேர்ப்புக் குறியீடு
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = ஆறு இலக்கங்கள். ஆறாவது இலக்கத்துக்குப் பிறகு ஜோடிசேர்ப்பு தொடங்கும்.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = காலியாக உள்ளது. எடுத்துக்காட்டு: { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = மற்ற சாதனம் கோரினால், அடுத்து ஜோடிசேர்ப்புக் குறியீடு வரும்.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = இணைக்கப்பட்டது
settings-devices-unreachable-spoken = அதைத் தொடர்புகொள்ள முடியவில்லை

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] இந்த Mac:{ " " }
   *[other] இந்தக் கணினி:{ " " }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { " " }இணைக்கக் கோருகிறது

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 நூலகம்
   *[other] { $shown } நூலகங்கள்
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · “{ $volume }”-இல்
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } விடுவிக்கலாம்
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = கடைசியாக { $date } விடுவிக்கப்பட்டது
settings-state-compacting = இடத்தை விடுவிக்கிறது · { $percent }%
# A day in a line, in lower case.
settings-state-today = இன்று
settings-state-yesterday = நேற்று
settings-state-days-ago = { $days } நாட்களுக்கு முன்பு
settings-state-weeks-ago = { $weeks } வாரங்களுக்கு முன்பு
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = கடைசி இணைப்பு { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · கடைசி ஒத்திசைவு { $date }
settings-state-ereader-since = { $books } · { $date } முதல் ஒத்திசைக்கிறது
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] இந்த Mac-இல் { $size }
   *[other] இந்தக் கணினியில் { $size }
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = { $date } புதுப்பிக்கப்பட்டது
settings-state-kept = { $size } வைக்கப்பட்டுள்ளது. பதிவிறக்கம் அங்கிருந்து தொடரும்.
settings-state-offline-size = ஆஃப்லைன் பயன்பாட்டுக்குச் சுமார் { $size }
settings-state-getting-ready = தயார்செய்கிறது · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = மீண்டும் முயல்கிறது…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } இதுவரை பதிவிறக்கிய { $size } சேமித்து வைக்கப்பட்டுள்ளது.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $total }-இல் { $done }
# The state of the server: "Running · 2 devices connected".
settings-state-running = இயங்குகிறது · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = இயங்குகிறது. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = { $name }-இல்
settings-state-connected-scope = இணைக்கப்பட்டது · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = “{ $name }”-ஐ அகற்றவா?
settings-state-forget-quoted-title = “{ $name }”-ஐ மறந்துவிடவா?
settings-state-remove-title = { $name } அகற்றப்பட வேண்டுமா?
settings-state-dictionary-leaves = { $system ->
    [mac] இதன் { $size } இந்த Mac-இலிருந்து அகற்றப்படும். நீங்கள் இதை மீண்டும் பதிவிறக்கலாம்.
   *[other] இதன் { $size } இந்தக் கணினியிலிருந்து அகற்றப்படும். நீங்கள் இதை மீண்டும் பதிவிறக்கலாம்.
}
settings-state-voices-leave = { $system ->
    [mac] அவற்றின் { $size } இந்த Mac-இலிருந்து அகற்றப்படும். நீங்கள் அவற்றை மீண்டும் பதிவிறக்கலாம்.
   *[other] அவற்றின் { $size } இந்தக் கணினியிலிருந்து அகற்றப்படும். நீங்கள் அவற்றை மீண்டும் பதிவிறக்கலாம்.
}
settings-state-disconnect-service-title = { $name }-ஐத் துண்டிக்கவா?
settings-state-disconnect-service = { -brand-name } { $name }-உடன் ஒத்திசைப்பதை நிறுத்தும். உங்கள் புத்தகங்களும் அவற்றின் வாசிப்புத் தரவும் அப்படியே இருக்கும்.
settings-state-disconnect-title = “{ $name }”-இலிருந்து துண்டிக்கவா?
settings-state-forget-server = { $system ->
    [mac] இந்த Mac { $name }-இன் விசையை மறந்துவிடும். அதன் நூலகங்களைப் பயன்படுத்த மீண்டும் ஜோடிசேர்க்கவும். { $name }-க்குப் புதிய விசை கிடைத்திருந்தால் மட்டுமே இதைச் செய்யவும், எடுத்துக்காட்டாக மீண்டும் நிறுவிய பிறகு.
   *[other] இந்தக் கணினி { $name }-இன் விசையை மறந்துவிடும். அதன் நூலகங்களைப் பயன்படுத்த மீண்டும் ஜோடிசேர்க்கவும். { $name }-க்குப் புதிய விசை கிடைத்திருந்தால் மட்டுமே இதைச் செய்யவும், எடுத்துக்காட்டாக மீண்டும் நிறுவிய பிறகு.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. ஆஃப்லைனில் செய்த மாற்றங்கள், { $name } மீண்டும் கிடைக்கும்போது அதற்குச் செல்லும்.
settings-state-materials-leave = { $system ->
    [mac] அவற்றின் { $size } இந்த Mac-இலிருந்து அகற்றப்படும். தேவைப்படும்போது 3D நூலகம் மீண்டும் அனுமதி கோரும்.
   *[other] அவற்றின் { $size } இந்தக் கணினியிலிருந்து அகற்றப்படும். தேவைப்படும்போது 3D நூலகம் மீண்டும் அனுமதி கோரும்.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = மீட்டமை…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = மீட்டமை
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = { -brand-name } சர்வரின் அமைப்புகளை மீட்டமைக்கவா?
settings-state-reset-server-settings = { -brand-name } சர்வர் இயல்பு அமைப்புகளைப் பெறும்: அது முடக்கப்பட்டிருக்கும், நீங்கள் அதை இயக்கும் வரை பிற சாதனங்களால் இணைய முடியாது. ஜோடிசேர்க்கப்பட்ட சாதனங்களும் ரீடர் ஆப்ஸும் அப்படியே இருக்கும். { -brand-name } பழைய கோப்பை அதே கோப்புறையில் புதிய பெயரில் வைத்திருக்கும்.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = இந்தச் சர்வரின் விசையை மீட்டமைக்கவா?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } இந்த Mac-க்குப் புதிய விசையை உருவாக்கும். அதன் பிறகு ஜோடிசேர்க்கப்பட்ட ஒவ்வொரு சாதனமும் இந்த Mac-ஐ மறுக்கும்: ஒவ்வொன்றிலும் மறந்துவிடு என்பதைத் தேர்வுசெய்து, மீண்டும் ஜோடிசேர்க்கவும். ரீடர் ஆப்ஸ் அப்படியே இருக்கும். { -brand-name } பழைய விசையைப் புதிய பெயரில் வைத்திருக்கும்.
   *[other] { -brand-name } இந்தக் கணினிக்குப் புதிய விசையை உருவாக்கும். அதன் பிறகு ஜோடிசேர்க்கப்பட்ட ஒவ்வொரு சாதனமும் இந்தக் கணினியை மறுக்கும்: ஒவ்வொன்றிலும் மறந்துவிடு என்பதைத் தேர்வுசெய்து, மீண்டும் ஜோடிசேர்க்கவும். ரீடர் ஆப்ஸ் அப்படியே இருக்கும். { -brand-name } பழைய விசையைப் புதிய பெயரில் வைத்திருக்கும்.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = உங்கள் கோப்புறைகளுக்கான அணுகலை மீட்டமைக்கவா?
settings-state-reset-folder-access = நீங்கள் அனுமதித்த கோப்புறைகள், calibre நூலகங்கள், இ-ரீடர்கள் ஆகியவற்றை { -brand-name } மறந்துவிடும். { -brand-name } கேட்கும்போது ஒவ்வொன்றையும் மீண்டும் தேர்ந்தெடுக்கவும். { -brand-name } பழைய கோப்பை அதே கோப்புறையில் புதிய பெயரில் வைத்திருக்கும்.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = “{ $name }”-ஐ நீக்கவா?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] இதன் { $books }, அதன் ஹைலைட்டுகள், குறிப்புகள், முன்னேற்றத்துடன் ஒவ்வொரு சாதனத்திலும் நிரந்தரமாக நீக்கப்படும். இது { $size } இடத்தை விடுவிக்கும். இதைச் செயல்தவிர்க்க முடியாது.
   *[other] இதன் { $books }, அவற்றின் ஹைலைட்டுகள், குறிப்புகள், முன்னேற்றத்துடன் ஒவ்வொரு சாதனத்திலும் நிரந்தரமாக நீக்கப்படும். இது { $size } இடத்தை விடுவிக்கும். இதைச் செயல்தவிர்க்க முடியாது.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = { $name }-ஐ நகர்த்து

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = { $name }-இல் அமைக்கப்பட்டது
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] { $name } கண்டறியப்பட்டது. அதற்கு முதலில் இந்த Mac-ஐத் தெரிந்திருக்க வேண்டும்.
   *[other] { $name } கண்டறியப்பட்டது. அதற்கு முதலில் இந்தக் கணினியைத் தெரிந்திருக்க வேண்டும்.
}
settings-devices-forget-device = { $name }-ஐ மறந்துவிடு…
settings-devices-ask-to-pair = { $system ->
    [mac] இதற்குப் பதிலாக, இந்த Mac-ஐ அனுமதிக்குமாறு { $name }-இடம் கோரு
   *[other] இதற்குப் பதிலாக, இந்தக் கணினியை அனுமதிக்குமாறு { $name }-இடம் கோரு
}
settings-devices-waiting-for = { $name }-க்காகக் காத்திருக்கிறது
settings-devices-unreachable-at = தொடர்புகொள்ள முடியவில்லை · { $address }
settings-devices-connected-at = இணைக்கப்பட்டது · { $address }
settings-devices-asked = நீங்கள் { $name }-இடம் { $access } பெறக் கோரினீர்கள். பதில் அங்கே அளிக்கப்படும்.
settings-devices-offline-note = ஒரு புத்தகத்தின் … மெனுவில் “ஆஃப்லைனில் கிடைக்கும்” என்பதை இயக்கவும். ஆஃப்லைனில் செய்த முன்னேற்றம், ஹைலைட்டுகள், குறிப்புகள் ஆகியவை { $name } மீண்டும் கிடைக்கும்போது அதற்குச் செல்லும்.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }{ $access } பெறக் கோருகிறது
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = இப்போது { $level } · { $when }
settings-devices-paired = { $name } ஜோடிசேர்க்கப்பட்டது.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } இணைக்கக் கோருகிறது. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = ஜோடிசேர்ப்பு எண் { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } { $access } பெறக் கோருகிறது. { $when }. இப்போது அதன் அணுகல்: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = உங்கள் அணுகல்: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } ஜோடிசேர்க்கப்பட்டது, அதற்கு { $access } உள்ளது.
settings-devices-answer-not-paired-spoken = { $name } ஜோடிசேர்க்கப்படவில்லை.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name }-க்கு இப்போது { $access } உள்ளது.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name }-க்கு { $access } தொடர்கிறது.
