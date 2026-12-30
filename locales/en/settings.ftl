## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Text
settings-accessibility-seeing = Seeing
settings-accessibility-motion = Motion
settings-accessibility-sound = Sound
settings-larger-text = Larger text
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Bigger text in the app and in books. Also in the View menu.
   *[other] Bigger text in the app and in books. { $larger } and { $smaller } change it too.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Off
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent } %
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } of { $count }
settings-easy-books = Easy-to-read books
settings-easy-books-explanation = Books open in the reader style Easy: a clear font with more space. Another font, spacing, or margin turns it off.
settings-stronger-contrast = Stronger contrast
settings-stronger-contrast-explanation = Stronger edges and lines, and the High contrast page in the reader.
settings-shapes = Shapes, not only colours
settings-shapes-explanation = The reading status and the errors show a shape or a word.
settings-less-motion = Less motion
settings-less-motion-explanation = No page curl and no slides. The 3D library fades instead of gliding.
settings-sound-cues = Sound cues in the 3D library
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Hear the edge of a shelf, the end of a run, and a door, from where they are.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Starts as “Increase contrast” is set on this Mac.
    [windows] Starts as “Contrast themes” is set on this computer.
   *[other] Starts as “High contrast” is set on this computer.
}
settings-motion-system = { $system ->
    [mac] Starts as “Reduce motion” is set on this Mac.
    [windows] Starts as “Animation effects” is set on this computer.
   *[other] Starts as the animations of the desktop are set.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Starts as “Differentiate without colour” is set on this Mac.
# The line at the foot of the tab.
settings-accessibility-foot = Changes apply right away.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Natural
settings-voice-standard = Standard

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Name
settings-mod-save = Save
settings-mod-cancel = Cancel
settings-mod-settings = Settings
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Opens a menu of choices.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Saved. A change in Settings applies right away.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Theme
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = The colours of the windows. A book takes them too, unless you open it and choose another page colour in Text.
settings-appearance-accent-colour = Accent colour
settings-appearance-show-progress-under-covers = Show progress under covers
settings-appearance-bar-under-each-book-you = A bar under each book you are reading.
settings-appearance-show-counts-sidebar = Show counts in the sidebar
settings-appearance-show-covers-larger = Show covers larger
settings-appearance-fewer-books-row-more-each = Fewer books in a row, more of each cover.
settings-appearance-library = Library
settings-appearance-changes-apply-right-away = Changes apply right away.
settings-appearance-about-app = About { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Keyboard shortcuts
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = { -brand-name } help
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = { -brand-name } introduction

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = open now
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Open
settings-libraries-rename = Rename…
settings-libraries-stop = Stop
settings-libraries-compact = Free space
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Delete…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Show in Finder
    [windows] Show in File Explorer
   *[other] Show in folder
}
settings-libraries-create = Create
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Name of the new library
settings-libraries-new-name-hint-spoken = Type the name, then press Return to create the library.
settings-libraries-cancel = Cancel
settings-libraries-create-library = Create library…
settings-libraries-import-from-calibre = Import from calibre…
settings-libraries-libraries = Libraries
settings-libraries-storage = Storage
settings-libraries-app-keeps-every-change-log = { -brand-name } keeps every change in a log, so other devices can catch up. A removed book stays in the log, with its files, until you free the space of its library.
settings-libraries-compact-deletes-removed-books = Click Free space in the row of a library above. It deletes the removed books for good. The other books, highlights and notes stay.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Reading services
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = The sync with a reading service runs from the Sync screen, in Reading services.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Command line
settings-command-line-intro = Use your libraries from Terminal, or let an AI agent use them, with readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Install…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Install readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Installing…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Install puts readwyn-cli in { $folder }, so Terminal finds it by its name. macOS asks for your password.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } is another program. Install replaces it.
# The line of the group when the link leads to this app.
settings-command-line-installed = Installed. Type readwyn-cli help in Terminal to see the commands.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Copy command
settings-command-line-copied = Copied
settings-command-line-copy-note = Run this command in Terminal, so Terminal finds readwyn-cli by its name.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli reads books in your Downloads folder. Add a folder to let it read and write the files in it.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Add Folder…
settings-command-line-allow-folder = Allow
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Remove
settings-command-line-remove-folder-spoken = Remove { $folder }
settings-libraries-disconnect = Disconnect…
settings-libraries-allow-access-browser-then-click = Allow access in the browser, then click Finish connecting.
settings-libraries-finish-connecting = Finish connecting
settings-libraries-not-connected = Not connected
settings-libraries-connect = Connect…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Needs a developer key
# A reading service whose stored sign-in or developer key Windows can no longer decrypt, for example
# after a reset of the Windows password (SettingsReadingServicesUnreadable.dc.html). The button
# "Connect…" or "Add key…" is beside the text. Settings and the Sync screen show it.
settings-libraries-sign-in-unreadable = { -brand-name } can’t read the stored sign-in. Connect again.
settings-libraries-key-unreadable = { -brand-name } can’t read the stored developer key. Add the key again.
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Add key…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Developer key…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = { $service } developer key
settings-service-key-intro = { $service } gives no new developer keys. If you have a key and its secret, { -brand-name } syncs your { $service } account with them.
# The label of the field of the key.
settings-service-key-key = Key
# The label of the field of the secret of the key.
settings-service-key-secret = Secret
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } checks the key with { $service }, and keeps it in the Keychain of this Mac.
   *[other] { -brand-name } checks the key with { $service }, and keeps it in the secret store of this computer.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } checks the key with { $service }, and keeps it on { $name }.
# The note of a connected account.
settings-service-key-disconnects = Your { $service } account is connected with the key in use. Another key disconnects it: connect again after you save.
settings-service-key-remove = Remove key
settings-service-key-cancel = Cancel
settings-service-key-save = Save
# The button Save while the app checks the key with the service.
settings-service-key-checking = Checking…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Space
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = The space of each library
settings-library3d-look-speed = Look speed
settings-library3d-slower = Slower
settings-library3d-faster = Faster
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Moving
settings-library3d-materials = Materials
settings-library3d-changes-apply-right-away = Changes apply right away.
settings-library3d-remove = Remove…
# The button beside settings-state-not-downloaded-3d-library-downloads: the 3D library then asks
# before it downloads the materials.
settings-library3d-ask-first = Ask first
settings-library3d-stop = Stop
settings-library3d-automatic-chooses-space-from-number = Automatic chooses the space from the number of books. You can choose a larger space, not a smaller one: every book always has its place.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …for the growing good of the world is partly dependent on unhistoric acts; and that things are not so ill with you and me as they might have been, is half owing to the number who lived faithfully a hidden life, and rest in unvisited tombs.
settings-reading-text = Text
settings-reading-two-pages-when-window-wide = Two pages when the window is wide
settings-reading-side-by-side-from-1000 = Side by side from 1000 px, like an open book.
settings-reading-always-one-page = Always one page
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Pages
settings-reading-turning-pages = Turning pages
settings-reading-animation = Page turn
settings-reading-slide-cover-fade-curl-flip = Slide, Cover, Fade, Curl, Flip or None
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = Less motion is on: pages fade.
settings-reading-turn-page-click-its-left = Turn the page with a click on its left or right side
settings-reading-look-up = Look up
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = First one that has the word
settings-reading-speak = Listen
settings-reading-one-voice-each-language = One voice for each language
settings-reading-font = Font
settings-reading-size = Size
settings-reading-line-spacing = Line spacing
settings-reading-margins = Margins
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Text size in points
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } of { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Page colour
settings-reading-look-speed = Look speed
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Step { $stop } of { $count }, from slower to faster
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Ready
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = The up and down arrow keys move it in the list
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Ready
settings-reading-remove = Remove…
settings-reading-stop = Stop

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Change…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Voices…
settings-speak-another-language = Another language…
settings-speak-open-spoken-content-settings = Open Spoken Content settings
settings-speak-stop = Stop
settings-speak-remove = Remove…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = the Natural voices

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = No e-reader has synced yet. Connect a Kobo or a Kindle with a USB cable to sync it.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } is connected. It shows here after its first sync or send.
settings-ereaders-connected = Connected
settings-ereaders-rename = Rename…
settings-ereaders-forget = Forget…
settings-ereaders-your-e-readers = Your e-readers
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Show Sync with the changes counted
settings-ereaders-stay-where-i-am = Stay where I am
settings-ereaders-sidebar-still-shows-device-its = The sidebar still shows the device and its changes.
settings-ereaders-when-e-reader-connects = When an e-reader connects
settings-ereaders-sending-books = Sending books
settings-ereaders-convert-epub-kepub-kobo-e = Convert EPUB to KEPUB when sending
settings-ereaders-same-text-kobos-page-numbers = Same text, with Kobo’s page numbers and reading statistics.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Send Kindle books as
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Books
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = The Kindle lists them under Books.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = The Kindle shows the cover in the book file.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Personal documents
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = The Kindle lists them under Documents.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = The Kindle shows the cover in the book file.
settings-ereaders-syncing = Syncing
settings-ereaders-defaults-each-review-can-change = Defaults; each review can change them
settings-ereaders-merge-highlights-notes-words-instead = Merge highlights, notes and words
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Off replaces them, so each book on the target ends up exactly like the source.
settings-ereaders-keep-finished-books = Keep finished books
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Device → { -brand-name } does not change the status, progress or time read of a book that is 100% read in { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Off replaces them, so each book on the target ends up exactly like the source.
settings-ereaders-backups = Backups
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Before a sync writes to an e-reader, or a send changes the database of a Kobo, { -brand-name } saves on this Mac a copy of each file that the write changes.
   *[other] Before a sync writes to an e-reader, or a send changes the database of a Kobo, { -brand-name } saves on this computer a copy of each file that the write changes.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Show backups in Finder
    [windows] Show backups in File Explorer
   *[other] Show the backups folder
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Not connected. Connect it to restore a backup.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Other { $maker } backups
# What a backup of a Kobo holds. $maker is Kobo, or Tolino for a Tolino that Kobo made.
settings-ereaders-backup-kobo-database = The { $maker } database
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 file: { $names }
   *[other] { $count } files: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names }, and { $more } more
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Show all { $count } backups
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Restore…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Restore the backup of { $time } on { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Restoring…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Connect { $device } to restore this backup.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Connect the { $maker } of this backup to restore it.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Connect only one { $maker } to restore this backup.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } is connected, but { -brand-name } cannot read it now. Open Sync to see why.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Restore the backup of { $time } on { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
# $maker as in settings-ereaders-backup-kobo-database.
settings-ereaders-restore-kobo-text = The database of the backup replaces the database on { $device }: the { $maker } loses the progress, highlights, and notes that it got after the backup. { -brand-name } first saves the database of the { $maker } in a new backup, at the top of this list. To undo the restore, restore that backup.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = The backup puts back its files on { $device }: { $files }. The { $maker } loses the progress, highlights, and notes in these files that it got after the backup. { -brand-name } first saves the files that the restore replaces in a new backup, at the top of this list. To undo the restore, restore that backup.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = To keep the reading in { -brand-name }, sync Device → { -brand-name } first.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Sync first, then restore
settings-ereaders-restore-now = Restore without syncing
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Restore
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Restored the backup of { $time } on { $device }. The backup of { $new } holds what the restore replaced: restore it to undo the restore.
# The note after a restore that only put back files that the e-reader no longer had: no file was
# replaced, so there is no new backup.
settings-ereaders-restored-missing-files = Restored the backup of { $time } on { $device }.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } already had the files of the backup of { $time }. Nothing changed.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = { -brand-name } server
settings-devices-show-libraries-from = Show libraries from
settings-devices-your-access = Your access
settings-devices-offline-books = Offline books
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Off while this Mac shows another device’s libraries.
   *[other] Off while this computer shows another device’s libraries.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] The server shares the libraries of this Mac. Choose This Mac above to turn it on and pair devices.
   *[other] The server shares the libraries of this computer. Choose This computer above to turn it on and pair devices.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] On. Other devices can still open the libraries of this Mac.
   *[other] On. Other devices can still open the libraries of this computer.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] The server shares the libraries of this Mac. Choose This Mac above to turn it off or to pair devices.
   *[other] The server shares the libraries of this computer. Choose This computer above to turn it off or to pair devices.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server is on, with "This Mac only" as its network (SettingsRemoteServerClosed.dc.html).
settings-devices-on-while-remote-this-mac-only = { $system ->
    [mac] On. Only this Mac can reach the server now.
   *[other] On. Only this computer can reach the server now.
}
# The same row while sharing pauses: this computer is on a network that the user did not share
# on, as in settings-state-sharing-paused.
settings-devices-on-while-remote-paused = { $system ->
    [mac] On, but sharing is paused: this Mac is on a network that you did not share on. Other devices on this network cannot reach it.
   *[other] On, but sharing is paused: this computer is on a network that you did not share on. Other devices on this network cannot reach it.
}
# The note under the two lines above, and under the message of a server that cannot listen, for
# example server-cannot-listen. "This Mac" is the choice in "Show libraries from".
settings-devices-server-while-remote-change = { $system ->
    [mac] Choose This Mac above to change the settings of the server, to turn it off or to pair devices.
   *[other] Choose This computer above to change the settings of the server, to turn it off or to pair devices.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Network
settings-devices-paired-devices = Paired devices
settings-devices-reader-apps = Reader apps
settings-devices-while-server-shows-who-connected = While the server is on. It shows who is connected and lets you pair a device.
settings-devices-loading = Loading…
settings-devices-on = On
settings-devices-off = Off
settings-devices-no-other-device-can-open = { $system ->
    [mac] No other device can open the libraries of this Mac. Turn it on to share them with devices you pair.
   *[other] No other device can open the libraries of this computer. Turn it on to share them with devices you pair.
}
settings-devices-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}
settings-devices-another-device = Another device
settings-devices-address = Address
settings-devices-connect = Connect
settings-devices-pair = Pair
settings-devices-choose-allow-there-notification-settings = Choose Allow there, in the notification or in Settings › Other devices.
settings-devices-pairing-number = Pairing number
settings-devices-cancel = Cancel
settings-devices-try-again = Try again
settings-devices-disconnect = Disconnect…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Remove all…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Port for devices
settings-devices-turn-app-server-let-other = Turn on { -brand-name } server to let other devices connect.
settings-devices-devices-below-connect-again-when = The devices below connect again when it is on.
settings-devices-turn-on = Turn on
settings-devices-deny = Deny
settings-devices-allow = Allow
settings-devices-no-device-paired-yet = No device is paired yet.
settings-devices-pair-a-device = Pair a device…
# Under the paired devices while the server is on (SettingsMacs.dc.html): the heading of three
# switches, each with one value of the reading of the owner. The heading is also the name of the
# group for a screen reader.
settings-devices-guests-can-see = Guests can see
settings-devices-guests-status = Status
settings-devices-guests-progress = Progress and last read
settings-devices-guests-rating = Rating
settings-devices-guests-note = For every device with Guest access. Your reviews, highlights and reading time stay hidden.
settings-devices-remove = Remove…
settings-devices-copy = Copy
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] This Mac listens to itself only. Choose a network in “Network” first.
   *[other] This computer listens to itself only. Choose a network in “Network” first.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Works once, for the next 10 minutes, also after you click Done.
settings-devices-new-code = New code
settings-devices-pair-a-device-2 = Pair a device
settings-devices-other-device-connect-then-code = On the other device, open { -brand-name } › Settings › Other devices, choose Another device, type the address, and click Connect. Then type the code.
settings-devices-code = Code
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Access
settings-devices-done = Done

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Loading…
settings-reader-apps-share-reader-apps-opds = Share with reader apps (OPDS)
settings-reader-apps-address = Address
settings-reader-apps-copy = Copy
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Catalogue port
settings-reader-apps-other-names = Other names
settings-reader-apps-other-names-example = For example: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] For a reader app that reaches this Mac by another name, for example one from your router. Separate names with commas. The address and the .local name of this Mac always work.
   *[other] For a reader app that reaches this computer by another name, for example one from your router. Separate names with commas. The address and the .local name of this computer always work.
}
settings-reader-apps-no-reader-apps-yet-add = No reader apps yet. Add one to get its user name and password.
settings-reader-apps-add-a-reader-app = Add a reader app…
settings-reader-apps-currently-reading = Currently reading
settings-reader-apps-remove = Remove…
settings-reader-apps-name = Name
settings-reader-apps-name-helps-you-tell-reader = The name helps you tell the reader apps apart.
settings-reader-apps-show-currently-reading = Show Currently reading
settings-reader-apps-reader-app-also-lists-books = The reader app also lists the books that you are reading now. It never gets your progress, ratings or reviews.
settings-reader-apps-add = Add
settings-reader-apps-cancel = Cancel
settings-reader-apps-add-a-reader-app-2 = Add a reader app
settings-reader-apps-app-makes-user-name-password = { -brand-name } makes a user name and a password for one reader app. Remove the app here to stop it at once.
settings-reader-apps-catalogue-off-turn-share-reader = The catalogue is off. Turn on Share with reader apps first.
# In the sheet with the user name and the password of a new reader app, in place of the address
# (OpdsAddedNoAddress.dc.html). “Done” is settings-reader-apps-done, the button of the sheet, and
# “Share on this network” is settings-devices-share-here, a button behind the sheet.
settings-reader-apps-no-address-paused = { $system ->
    [mac] Sharing is paused: this Mac is on a network that you did not share on. To get the address, click Done, then “Share on this network”.
   *[other] Sharing is paused: this computer is on a network that you did not share on. To get the address, click Done, then “Share on this network”.
}
# The same place while this computer has no network. When it has one, the address shows there.
settings-reader-apps-no-address-no-network = { $system ->
    [mac] This Mac is not connected to a network. Connect it to get the address.
   *[other] This computer is not connected to a network. Connect it to get the address.
}
settings-reader-apps-user-name = User name
settings-reader-apps-password = Password
settings-reader-apps-shows-only-now-if-you = Shows only now. If you lose it, remove the reader app and add it again.
settings-reader-apps-done = Done
settings-reader-apps-reader-app-add-opds-catalogue = In the reader app, add an OPDS catalogue and type:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Appearance
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = The language of the app, and the fonts for the languages of your books.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Theme, accent colour, and the library: progress under covers, counts in the sidebar, and larger covers.
settings-state-reading = Reading
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Text, pages, turning pages, look up, and Listen, with the voices that read books aloud. For another page colour, open a book and choose it in Text.
settings-state-accessibility = Accessibility
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Larger text, easy-to-read books, stronger contrast, shapes, less motion, and the sound cues of the 3D library.
settings-state-libraries = Libraries
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Rename and open libraries, free their space on the disk, create libraries and delete them, show their folders, and import from calibre.
settings-state-3d-library = 3D library
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = The space of each library, look speed, moving, and materials. Sound cues are in Accessibility.
settings-state-e-readers = E-readers
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Rename or forget an e-reader, what happens when an e-reader connects, sending books, the defaults of syncing, and backups.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Reading services
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Connect or disconnect Goodreads, and its developer key. The sync runs from the Sync screen.
settings-state-other-devices = Other devices
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = The libraries of another computer, pairing, the { -brand-name } server of this computer, and reader apps.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Menu bar
    [windows] Notification area
   *[other] System tray
}
settings-state-tray-option = { $system ->
    [mac] Show the { -brand-name } icon in the menu bar
    [windows] Show the { -brand-name } icon in the notification area
   *[other] Show the { -brand-name } icon in the system tray
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] The menu bar icon is hidden. To show it again, turn on “Show the { -brand-name } icon in the menu bar”.
    [windows] The notification area icon is hidden. To show it again, turn on “Show the { -brand-name } icon in the notification area”.
   *[other] The system tray icon is hidden. To show it again, turn on “Show the { -brand-name } icon in the system tray”.
}
settings-state-colours-main-button-current-place = Colours the main button, the current place, and progress.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Colours the main button, the current place, progress, and the app icon in the Dock.
settings-state-how-far-view-turns-when = How far the view turns when you move the mouse, or one finger on the touchpad, while the pointer is locked.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = How far the view turns when you move the mouse, or one finger on the trackpad, while the pointer is locked.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] With Reduce Motion on in System Settings › Accessibility › Display, a glide to a book is a short fade.
    [windows] With Animation effects off in Settings, a glide to a book is a short fade.
   *[other] With animations off in the settings of the desktop, a glide to a book is a short fade.
}
settings-state-nothing-to-free = Nothing to free
settings-state-never-compacted = never freed
settings-state-on-this-mac-2 = { $system ->
    [mac] On this Mac
   *[other] On this computer
}
settings-state-not-on-this-mac = { $system ->
    [mac] Not on this Mac
   *[other] Not on this computer
}
settings-state-off = Off
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Other devices can open the libraries of this Mac. It keeps running when you quit { -brand-name }, and starts at login.
   *[other] Other devices can open the libraries of this computer. It keeps running when you quit { -brand-name }, and starts at login.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Other devices can open the libraries of this Mac while { -brand-name } is open. Turn { -brand-name } server off and on again to keep it running when you quit.
   *[other] Other devices can open the libraries of this computer while { -brand-name } is open. Turn { -brand-name } server off and on again to keep it running when you quit.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Only this Mac can reach the server now. To share the libraries with another device, choose the network of this Mac in “Network”.
   *[other] Only this computer can reach the server now. To share the libraries with another device, choose the network of this computer in “Network”.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] Sharing is paused: this Mac is on a network that you did not share on. Other devices on this network cannot reach it.
   *[other] Sharing is paused: this computer is on a network that you did not share on. Other devices on this network cannot reach it.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Share on this network
settings-state-connected = Connected
settings-state-never-connected = Never connected
settings-state-1-week-ago = 1 week ago
settings-state-just-now = Just now
settings-state-no-code-is-open = No code is open.
# The line under the struck code of the sheet "Pair a device", 10 minutes after it was made
# (PairCodeExpired.dc.html).
settings-state-code-expired = This code has expired. Make a new code.
settings-state-waiting-other-device = Waiting for the other device…
settings-state-no-libraries-yet = No libraries yet
settings-state-shelves-ratings-reviews-progress-dates = shelves, ratings, reviews and dates read
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = It can’t open these libraries until it pairs again. What it saved stays here.
settings-state-remove-device = Remove device
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = It can’t open the catalogue any more. The books that it downloaded stay on the device.
settings-state-remove-reader-app = Remove reader app
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Its syncs and its options go. Its books, highlights and reading data stay in your libraries. Its next sync adds it again.
settings-state-forget-e-reader = Forget e-reader
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] It leaves this Mac. You can download it again.
   *[other] It leaves this computer. You can download it again.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Remove
settings-state-disconnect = Disconnect
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] This Mac shows its own libraries again. To connect again, enter the address of the device.
   *[other] This computer shows its own libraries again. To connect again, enter the address of the device.
}
settings-state-forget = Forget
settings-state-remove-all-offline-books = Remove all offline books?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Remove all
settings-state-remove-materials-3d-library = Remove the materials of the 3D library?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Delete library
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = It has no books. You can’t undo this.
# The text of the alert "Delete “Kids”?" for a library that the app cannot read
# (SettingsLibrariesDeleteUnread.dc.html). "they" is the books.
settings-state-delete-unread-library = { -brand-name } can’t read this library. It may hold books, and they go for good on every device. You can’t undo this.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = The only library can’t be deleted. Create another library first.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Wait until the job of this library ends.
settings-state-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}
settings-state-wood-plaster-furniture-3d-libraries = The wood, the plaster, and the furniture of your 3D libraries. A larger library downloads only what it adds.
settings-state-not-downloaded-3d-library-asks = Not downloaded. The 3D library asks when you open it.
# The same line after the user agreed to the download, but it stopped before the first file
# was complete (Settings3dMaterialsAgreed.dc.html).
settings-state-not-downloaded-3d-library-downloads = Not downloaded. The 3D library downloads the materials when you open it.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] This Mac only
   *[other] This computer only
}
settings-devices-all-networks = All networks
settings-devices-port-number-from-1-65535 = The port is a number from 1 to 65535.
settings-devices-read-from-device-that-keeps = Read from a device that keeps your libraries. The libraries here stay as they are.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Read from a device that keeps your libraries. { -brand-name } server does not need to be on.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Starting…
settings-devices-stopping = Stopping…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Reader apps such as KOReader, Thorium or Moon+ Reader can browse the libraries of this Mac and download books. They change nothing.
   *[other] Reader apps such as KOReader, Thorium or Moon+ Reader can browse the libraries of this computer and download books. They change nothing.
}
settings-reader-apps-turn-app-server-share-reader = Turn on { -brand-name } server to share with reader apps.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Download
settings-reading-try-again = Try again

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Move { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Font: { $font }
settings-reading-page-turn-spoken = Page turn animation: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = The animation of a page turn, and a turn with a click on a side of the page.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = The default for every e-reader. “Options for this device” on the Sync page of an e-reader changes it for that e-reader.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } of { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } of { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = For one column that scrolls, open a book and choose Scroll in Text, Customize, Layout.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Side by side, like an open book.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = One voice for each language.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } looks a word up in the first dictionary of the list that has it.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Open now. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Open now. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, connected. { $line }.
settings-reading-remove-spoken = Remove { $name }…
settings-reading-stop-spoken = Stop the download of { $name }
settings-reading-download-spoken = Download { $name }
settings-reading-try-again-spoken = Try the download of { $name } again
settings-speak-change-spoken = Change the voice for { $language }…
settings-speak-play-sample = Play a sample of the { $language } voice
settings-speak-stop-sample = Stop the sample of the { $language } voice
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
settings-libraries-open-spoken = Open { $name }
settings-libraries-rename-spoken = Rename { $name }…
settings-libraries-compact-spoken = Free space in { $name }
# The name of "Delete…" of a library for a screen reader: "Delete Kids…".
settings-libraries-delete-spoken = Delete { $name }…
settings-libraries-stop-spoken = Stop freeing space in { $name }
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Show { $name } in Finder
   *[other] Show the folder of { $name }
}
settings-libraries-disconnect-spoken = Disconnect { $name }…
settings-libraries-connect-spoken = Connect { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = 3D space of { $name }: { $tier }
settings-ereaders-rename-spoken = Rename { $name }…
settings-ereaders-forget-spoken = Forget { $name }…
settings-devices-listen-on-spoken = Network: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Access of { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Access of { $name }
settings-devices-deny-spoken = Deny { $name }
settings-devices-allow-spoken = Allow { $name }
settings-devices-remove-spoken = Remove { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Disconnect from { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Pairing code
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Six digits. The pairing starts after the sixth digit.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Empty. For example, { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = If the other device asks for it, the pairing code comes next.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Connected
settings-devices-unreachable-spoken = Can’t reach it

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] This Mac:{ "\u00A0" }
   *[other] This computer:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }asks to connect

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 library
   *[other] { $shown } libraries
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · on “{ $volume }”
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } to free
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = last freed { $date }
settings-state-compacting = Freeing space · { $percent }%
# A day in a line, in lower case.
settings-state-today = today
settings-state-yesterday = yesterday
settings-state-days-ago = { $days } days ago
settings-state-weeks-ago = { $weeks } weeks ago
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Last connected { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · last synced { $date }
settings-state-ereader-since = { $books } · syncing since { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } on this Mac
   *[other] { $size } on this computer
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = updated { $date }
settings-state-kept = { $size } kept. Download goes on from there.
settings-state-offline-size = About { $size } for offline use
settings-state-getting-ready = Getting it ready · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Trying again…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } The { $size } so far are kept.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } of { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Running · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Running. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = On { $name }
settings-state-connected-scope = Connected · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = Remove “{ $name }”?
settings-state-forget-quoted-title = Forget “{ $name }”?
settings-state-remove-title = Remove { $name }?
settings-state-dictionary-leaves = { $system ->
    [mac] Its { $size } leave this Mac. You can download it again.
   *[other] Its { $size } leave this computer. You can download it again.
}
settings-state-voices-leave = { $system ->
    [mac] Their { $size } leave this Mac. You can download them again.
   *[other] Their { $size } leave this computer. You can download them again.
}
settings-state-disconnect-service-title = Disconnect { $name }?
settings-state-disconnect-service = { -brand-name } stops syncing with { $name }. Your books and their reading data stay.
settings-state-disconnect-title = Disconnect from “{ $name }”?
settings-state-forget-server = { $system ->
    [mac] This Mac forgets the key of { $name }. Pair again to use its libraries. Do this only if { $name } got a new key, for example after a reinstall.
   *[other] This computer forgets the key of { $name }. Pair again to use its libraries. Do this only if { $name } got a new key, for example after a reinstall.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Changes made offline still go to { $name } when it is back.
settings-state-materials-leave = { $system ->
    [mac] Their { $size } leave this Mac. The 3D library asks again when it needs them.
   *[other] Their { $size } leave this computer. The 3D library asks again when it needs them.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server or the list of the paired devices under the line "Network"
# (SettingsMacsDamaged.dc.html, SettingsMacsKeyDamaged.dc.html,
# SettingsMacsDevicesDamaged.dc.html), the list of the reader apps in its group
# (SettingsReaderAppsDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Reset…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Reset
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Reset the settings of { -brand-name } server?
settings-state-reset-server-settings = { -brand-name } server gets the default settings: it is off, and other devices can’t connect until you turn it on. The paired devices and the reader apps stay. { -brand-name } keeps the old file under a new name in the same folder.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Reset the key of this server?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } makes a new key for this Mac. Each paired device then refuses this Mac: on each one, choose Forget and pair again. The reader apps stay. { -brand-name } keeps the old key under a new name.
   *[other] { -brand-name } makes a new key for this computer. Each paired device then refuses this computer: on each one, choose Forget and pair again. The reader apps stay. { -brand-name } keeps the old key under a new name.
}
# The alert of "Reset…" of the list of the paired devices (SettingsMacsResetDevices.dc.html).
settings-state-reset-paired-devices-title = Reset the list of the paired devices?
settings-state-reset-paired-devices = { -brand-name } forgets the paired devices: pair each one again. The settings of the server and the reader apps stay. { -brand-name } keeps the old file under a new name in the same folder.
# The alert of "Reset…" of the list of the reader apps (SettingsReaderAppsReset.dc.html). Each
# reader app gets a new user name and password when the user adds it again.
settings-state-reset-reader-apps-title = Reset the list of the reader apps?
settings-state-reset-reader-apps = { -brand-name } forgets the reader apps: add each one again, and use its new user name and password in the app. The paired devices stay. { -brand-name } keeps the old file under a new name in the same folder.
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Reset the access to your folders?
settings-state-reset-folder-access = { -brand-name } forgets the folders, the calibre libraries, and the e-readers that you allowed. Select each one again when { -brand-name } asks for it. { -brand-name } keeps the old file under a new name in the same folder.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = Delete “{ $name }”?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] Its { $books } goes for good, with its highlights, notes, and progress, on every device. This frees { $size }. You can’t undo this.
   *[other] Its { $books } go for good, with their highlights, notes, and progress, on every device. This frees { $size }. You can’t undo this.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Move { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Set on { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Found { $name }. It needs to know this Mac first.
   *[other] Found { $name }. It needs to know this computer first.
}
settings-devices-forget-device = Forget { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Ask { $name } to allow this Mac instead
   *[other] Ask { $name } to allow this computer instead
}
settings-devices-waiting-for = Waiting for { $name }
settings-devices-unreachable-at = Can’t reach · { $address }
settings-devices-connected-at = Connected · { $address }
settings-devices-asked = You asked { $name } for { $access }. The answer comes there.
settings-devices-offline-note = Turn on “Available offline” in the … menu of a book. Progress, highlights and notes made offline go to { $name } when it is back.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }asks for { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = { $level } now · { $when }
settings-devices-paired = { $name } is paired.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } asks to connect. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Pairing number { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } asks for { $access }. { $when }. Its access now: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync an e-reader." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Your access: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = { $name } is paired, with { $access }.
settings-devices-answer-not-paired-spoken = { $name } is not paired.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } now has { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } keeps { $access }.
# The error of the removal of a paired device.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-devices-not-removed = The device was not removed. { $reason }
# The error if the user removes all books that this computer keeps for offline use.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-devices-offline-not-removed = The offline books were not removed. { $reason }
# The error of the button that shows the backups of an e-reader in the file manager.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-ereaders-backups-not-shown = The folder of the backups was not shown. { $reason }
# The error of Forget for an e-reader.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-ereaders-not-forgotten = The e-reader was not forgotten. { $reason }
# The error of the restore of a backup of an e-reader.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-ereaders-not-restored = The backup was not restored. { $reason }
# The error of the reset of a damaged file of settings.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-file-not-reset = The file was not reset. { $reason }
# The error of the new name of a library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-libraries-name-not-saved = The name of the library was not saved. { $reason }
# The error of a new library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-libraries-not-created = The library was not created. { $reason }
# The error of Delete for a library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-libraries-not-deleted = The library was not deleted. { $reason }
# The error of Free up space for a library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-libraries-space-not-freed = The space was not freed. { $reason }
# The error if the user stops a work on a library, for example Free up space.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-libraries-work-not-stopped = The work on the library was not stopped. { $reason }
# The error of the removal of the materials of the 3D library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-library3d-not-removed = The materials were not removed. { $reason }
# The error of the values that a page of Settings or the intro shows.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-not-loaded = The settings did not load. { $reason }
# The error of a new reader app.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-reader-apps-not-added = The reader app was not added. { $reason }
# The error of the removal of a reader app.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-reader-apps-not-removed = The reader app was not removed. { $reason }
# The error of the removal of a dictionary.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-reading-dictionary-not-removed = The dictionary was not removed. { $reason }
# The error of Remove key in the sheet of a developer key.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-service-key-not-removed = The key was not removed. { $reason }
# The error of Save in the sheet of a developer key.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
settings-service-key-not-saved = The key was not saved. { $reason }
