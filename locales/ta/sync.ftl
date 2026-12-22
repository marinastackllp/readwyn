## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = நிலை
sync-field-progress = முன்னேற்றம்
sync-field-rating = மதிப்பீடு
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = படித்த நேரம்
# What a row of the preview does.
sync-action-add = சேர்
sync-action-update = புதுப்பி
sync-action-delete = நீக்கு
sync-action-keep = வைத்திரு
sync-action-set = அமை
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = சேர்
sync-change-update = புதுப்பி
sync-change-delete = நீக்கு
sync-change-keep = வைத்திரு
# The thing that a change changes: "Add · Note".
sync-item-note = குறிப்பு
sync-item-highlight = ஹைலைட்
sync-item-colour = நிறம்
sync-item-date = தேதி
sync-item-word = சொல்
sync-item-shelf = அலமாரி

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = மாடல்
sync-feature-firmware = ஃபர்ம்வேர் பதிப்பு
sync-feature-progress = முன்னேற்றம்
sync-feature-status = வாசிப்பு நிலை
sync-feature-rating = மதிப்பீடு
sync-feature-time-read = படித்த நேரம்
sync-feature-progress-to-device = சாதனத்துக்கு முன்னேற்றம்
sync-feature-reading-to-device = சாதனத்துக்கு வாசிப்பு நிலை, மதிப்பீடு, படித்த நேரம்
sync-feature-highlight-colours = ஹைலைட் நிறங்கள்
sync-feature-highlight-deletions = ஹைலைட் நீக்கங்கள்
sync-feature-highlights-to-device = சாதனத்துக்கு ஹைலைட்டுகளும் குறிப்புகளும்
sync-feature-my-words = என் சொற்கள்
sync-feature-my-words-to-device = சாதனத்துக்கு என் சொற்கள்
sync-feature-collections = தொகுப்புகளாக அலமாரிகள்
sync-feature-collections-to-device = சாதனத்துக்கு அலமாரிகள்
# The title of a sync in the history.
sync-record-from-device = சாதனம் → { -brand-name }
sync-record-to-device = { -brand-name } → சாதனம்
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = கோப்பு
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = முன்னேற்றம்
sync-carries-highlights = ஹைலைட்டுகள்
sync-carries-notes = குறிப்புகள்
sync-carries-status = நிலை
sync-carries-rating = மதிப்பீடு
# How long the reader read the book.
sync-carries-time-read = படித்த நேரம்
sync-carries-shelves = அலமாரிகள்
sync-carries-my-words = என் சொற்கள்

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = சாதனம் → { -brand-name }
sync-rules-app-device = { -brand-name } → சாதனம்
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = மீண்டும் மதிப்பாய்வுசெய்
sync-rules-review = மதிப்பாய்வுசெய்
sync-rules-counted-again-after-last-sync = கடைசி ஒத்திசைவுக்குப் பிறகு மீண்டும் கணக்கிடப்பட்டது.
sync-rules-connected = இணைக்கப்பட்டது
sync-rules-app-can-see-model-books = நீங்கள் அணுகல் வழங்கிய பிறகு, { -brand-name } மாடலையும் உங்கள் புத்தகங்களையும் பார்க்க முடியும்.
sync-rules-not-yet-added-by-device = சாதனம் இன்னும் சேர்க்கவில்லை
sync-rules-not-opened = திறக்கப்படவில்லை
sync-rules-on-the-sd-card = SD கார்டில்
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = அலமாரிகள், மதிப்பீடுகள், மதிப்புரைகள் மற்றும் படித்த தேதிகள்
sync-rules-convert-epub-kepub-when-sending = அனுப்பும்போது EPUB-ஐ KEPUB ஆக மாற்று
sync-rules-kobos-own-format-better-page = Kobo-இன் சொந்த வடிவம்: சிறந்த பக்க எண்களும் வாசிப்புப் புள்ளிவிவரங்களும். உரை மாறாது.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = புத்தகங்களைத் தனிப்பட்ட ஆவணங்களாக அனுப்பு
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Kindle அவற்றைப் புத்தகங்கள் பட்டியலில் அல்ல, ஆவணங்கள் பட்டியலில் காட்டும்.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = படித்து முடித்த புத்தகங்களை வைத்திரு
sync-rules-device-app-leaves-out-status = சாதனம் → { -brand-name }, { -brand-name }-இல் 100% படிக்கப்பட்ட புத்தகத்தின் நிலை, முன்னேற்றம் அல்லது படித்த நேரத்தை மாற்றாது.
sync-rules-merge-highlights-notes-words = ஹைலைட்டுகள், குறிப்புகள் மற்றும் சொற்களை ஒன்றிணை
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே இலக்கில் உள்ள ஒவ்வொரு புத்தகமும் மூலத்தைப் போலவே அமையும்.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = உலாவியில் அணுகலை அனுமதித்து, பின்னர் இணைப்பை முடிக்கவும்.
sync-rules-not-connected = இணைக்கப்படவில்லை
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = டெவலப்பர் விசை தேவை · அமைப்புகள் › வாசிப்புச் சேவைகள்
sync-rules-connected-needs-access = இணைக்கப்பட்டது · அணுகல் தேவை
sync-rules-connected-up-to-date = இணைக்கப்பட்டது · புதுப்பித்த நிலையில் உள்ளது
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = இணைக்கப்பட்டது · பணிமிகுதி
sync-rules-connected-in-use = இணைக்கப்பட்டது · பயன்பாட்டில் உள்ளது
sync-rules-connected-no-permission = இணைக்கப்பட்டது · அனுமதி இல்லை
sync-rules-connect-kobo-kindle-usb-cable = USB கேபிள் மூலம் Kobo அல்லது Kindle-ஐ இணைக்கவும்
sync-rules-in-app = { -brand-name }-இல்
sync-rules-on-the-device = சாதனத்தில்
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = எதுவுமில்லை
sync-rules-no-note = குறிப்பு இல்லை
sync-rules-a-shelf-in-app = { -brand-name }-இல் உள்ள அலமாரி
sync-rules-not-device-replacing-deletes-here = சாதனத்தில் இல்லை. மாற்றீடுசெய்தால் இது இங்கே நீக்கப்படும்.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = குறியிடப்படவில்லை

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = இணைக்கப்பட்டது.
sync-state-allow-access-browser-then-click = உலாவியில் அணுகலை அனுமதித்து, பின்னர் இணைப்பை முடி என்பதைக் கிளிக் செய்யவும்.
sync-state-disconnected = துண்டிக்கப்பட்டது.
sync-state-apply = செயல்படுத்து

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = ஒத்திசைவு
sync-screen-eject-device = சாதனத்தை வெளியேற்று
sync-screen-no-device-connected = எந்தச் சாதனமும் இணைக்கப்படவில்லை
sync-screen-connect-kobo-kindle-sync-reads = உங்கள் Kobo அல்லது Kindle-ஐ USB கேபிள் மூலம் இணைக்கவும். Kobo-இல், அதன் திரையில் Connect-ஐத் தட்டவும். நீங்கள் மதிப்பாய்வுசெய்யும் வரை ஒத்திசைவு சாதனத்தைப் படிக்க மட்டுமே செய்யும்.
sync-screen-options = விருப்பங்கள்
sync-screen-your-devices = உங்கள் இ-ரீடர்கள்
sync-screen-finder-window-opens-at-device = சாதனத்தைக் காட்டும் Finder சாளரம் திறக்கும். அனுமதி என்பதைக் கிளிக் செய்யவும்.
sync-screen-choose-what-to-sync = எதை ஒத்திசைப்பது எனத் தேர்வுசெய்யவும்
sync-screen-run-either-direction-first-only = எந்தத் திசையையும் முதலில் இயக்கலாம், அல்லது ஒன்றை மட்டும் இயக்கலாம். எதுவும் எழுதப்படுவதற்கு முன் ஒவ்வொரு மாற்றத்தையும் நீங்கள் பார்ப்பீர்கள்.
sync-screen-where-two-differ-target-takes = இரண்டும் வேறுபடும் இடத்தில், இலக்கு மூலத்தின் மதிப்பை எடுக்கும்.
sync-screen-so-order-matters-after-you = எனவே வரிசை முக்கியம்: ஒரு திசையை நீங்கள் செயல்படுத்திய பிறகு, மற்றொன்று தன் மாற்றங்களை மீண்டும் கணக்கிடும்.
sync-screen-up-to-date = புதுப்பித்த நிலையில் உள்ளது
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = இரு பக்கங்களிலும் உள்ள புத்தகம் இன்னும் எதுவும் இல்லை
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = முதலில் ஒரு புத்தகத்தை { $maker }-க்கு அனுப்பவும்
sync-screen-how-to-send = ஒத்திசைவு புத்தகங்களை நகலெடுக்காது. நூலகத்தில், ஒரு அட்டையின் மேல் சுட்டியை வைத்து, “{ $button }” என்பதைக் கிளிக் செய்யவும்.
# The button of the notice: it shows the library.
sync-screen-open-library = நூலகத்தைத் திற
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = மாற்றங்கள் இல்லை
sync-screen-counting-changes = மாற்றங்களைக் கணக்கிடுகிறது…
sync-screen-hide = மறை
sync-screen-show = காட்டு
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] ஒத்திசைவு இதைத் தவிர்க்கிறது. ஒத்திசைவு சாதனத்தில் புத்தகங்களை ஒருபோதும் சேர்க்காது, அகற்றாது: ஒரு புத்தகத்தை அதன் புத்தகப் பக்கத்திலிருந்து அனுப்பவும் அல்லது அகற்றவும்.
   *[other] ஒத்திசைவு இவற்றைத் தவிர்க்கிறது. ஒத்திசைவு சாதனத்தில் புத்தகங்களை ஒருபோதும் சேர்க்காது, அகற்றாது: ஒரு புத்தகத்தை அதன் புத்தகப் பக்கத்திலிருந்து அனுப்பவும் அல்லது அகற்றவும்.
}
sync-screen-keep-one-app-add-its = ஒன்றை { -brand-name }-இல் வைத்திருக்க, புத்தகங்களைச் சேர் என்பதைக் கொண்டு அதன் கோப்பைச் சேர்க்கவும். பின்னர் அடுத்த ஒத்திசைவு அதையும் உள்ளடக்கும்.
sync-screen-app-leaves-these-out-every = இந்தச் சாதனத்துடனான ஒவ்வொரு ஒத்திசைவிலிருந்தும் { -brand-name } இவற்றை விலக்குகிறது.
sync-screen-options-for-this-device = இந்தச் சாதனத்துக்கான விருப்பங்கள்
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = இந்தச் சாதனத்தின் முதல் ஒத்திசைவு அல்லது அனுப்புதல் வரை, இந்த ஸ்விட்சுகள் அமைப்புகள் › இ-ரீடர்கள் என்பதன் இயல்புநிலைகளை மாற்றும், சொந்த விருப்பங்கள் இல்லாத ஒவ்வோர் இ-ரீடருக்கும்.
sync-screen-reading-services = வாசிப்புச் சேவைகள்
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = துண்டி…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = ரத்துசெய்
sync-screen-recent-syncs = சமீபத்திய ஒத்திசைவுகள்
sync-screen-wait = காத்திரு
sync-screen-stop-and-eject = நிறுத்தி வெளியேற்று
sync-screen-wait-sync-finish-before-you = கேபிளை எடுக்கும் முன் ஒத்திசைவு முடியும் வரை காத்திருக்கவும், இல்லையெனில் சாதனம் அதன் ஹைலைட்டுகளை இழக்கக்கூடும்.
sync-screen-ejecting-the-device = சாதனத்தை வெளியேற்றுகிறது
sync-screen-allow = அனுமதி
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = மறுபெயரிடு…
sync-screen-rename-spoken = { $device }-ஐ மறுபெயரிடு…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = சாதனத்தின் பெயர்
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = சேமி

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = ஹைலைட்டுகள், குறிப்புகள் மற்றும் சொற்களை ஒன்றிணை
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = படித்து முடித்த புத்தகங்களை வைத்திரு
sync-review-review-the-sync = ஒத்திசைவை மதிப்பாய்வுசெய்
sync-review-nothing-change-device-app-agree = மாற்ற எதுவுமில்லை: சாதனமும் { -brand-name }-உம் ஒத்துப்போகின்றன.
sync-review-left-out = விலக்கப்பட்டவை

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = பரிசோதனை நிலை

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = சாதனத்தைப் படிக்கிறது
sync-ui-actions-syncing = ஒத்திசைக்கிறது
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = இணைக்கிறது

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = சாதனம்
sync-not-available = இந்த { $maker }-இல் கிடைக்காது
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = இந்தச் சாதனத்தில் கிடைக்காது
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = { $maker } பணிமிகுதியாக உள்ளது
sync-blocked-held = வேறொரு நிரல் { $maker }-ஐப் பயன்படுத்துகிறது
sync-blocked-no-permission = { -brand-name }-ஆல் { $maker }-ஐத் திறக்க முடியாது
sync-try-again = மீண்டும் முயல்
sync-changes = { $count ->
    [one] 1 மாற்றம்
   *[other] { $count } மாற்றங்கள்
}
sync-in-books = { $count ->
    [one] 1 புத்தகத்தில்
   *[other] { $count } புத்தகங்களில்
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $books } { $changes }
sync-review-changes = மதிப்பாய்வுசெய்: { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = கடைசி ஒத்திசைவுக்குப் பிறகு மீண்டும் கணக்கிடப்பட்டது: { $books }-இன் முன்னேற்றம் இனி பின்னோக்கிச் செல்லாது.
sync-counted-again-many = கடைசி ஒத்திசைவுக்குப் பிறகு மீண்டும் கணக்கிடப்பட்டது: { $books }-இன் முன்னேற்றம் இனி பின்னோக்கிச் செல்லாது.
sync-nothing-goes = நூலகத்திலிருந்து இந்த { $maker }-க்கு எதுவும் செல்லாது. ஏன் என்பதைக் கீழே உள்ள பட்டியல் சொல்கிறது.
# The same text for a device without a model name.
sync-nothing-goes-device = நூலகத்திலிருந்து இந்தச் சாதனத்துக்கு எதுவும் செல்லாது. ஏன் என்பதைக் கீழே உள்ள பட்டியல் சொல்கிறது.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = புத்தகங்களை அவற்றின் புத்தகப் பக்கங்களில் அனுப்பவும் அகற்றவும்: EPUB, PDF, TXT ஆகியவை Books கோப்புறைக்குச் செல்லும், ஓர் அலமாரியின் புத்தகம் அந்த அலமாரியின் கோப்புறைக்குச் செல்லும். வேறு எதுவும் இந்த Tolino-க்குச் செல்லாது. ஏன் என்பதைக் கீழே உள்ள பட்டியல் சொல்கிறது.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } மற்றும் { $last }
# $library is the name of the open library.
sync-bring = { $maker }-இலிருந்து { $list } { $library }-க்கு வரும்.
sync-send = { $library }-இலிருந்து { $list } { $maker }-க்குச் செல்லும்.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = நீங்கள் அனுப்பிய புத்தகங்களை, நீங்கள் வெளியேற்றும்போது { $maker } சேர்க்கும். அதை வெளியேற்றி, சேர்த்து முடிக்க விட்டு, இந்த மாற்றங்களை அனுப்ப மீண்டும் இணைக்கவும்.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = { $when } செயல்படுத்தப்பட்டவை: { $changes }.
sync-applied-unticked = { $applied } குறியிடப்படாமல் விடப்பட்டவை: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] சாதனத்தில் 1 புத்தகம்
   *[other] சாதனத்தில் { $count } புத்தகங்கள்
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 அனுப்பப்பட்டது, நீங்கள் வெளியேற்றிய பிறகு சேர்க்கப்படும்
   *[other] { $count } அனுப்பப்பட்டன, நீங்கள் வெளியேற்றிய பிறகு சேர்க்கப்படும்
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] 1 புத்தகத்தைச் சேர்க்க, வெளியேற்றவும்
   *[other] { $count } புத்தகங்களைச் சேர்க்க, வெளியேற்றவும்
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] மேலும் 1 இ-ரீடர் இணைக்கப்பட்டுள்ளது
   *[other] மேலும் { $count } இ-ரீடர்கள் இணைக்கப்பட்டுள்ளன
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } காலி
sync-firmware = ஃபர்ம்வேர் { $version }
sync-since = { $date } முதல் ஒத்திசைக்கிறது
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 புத்தகம் ஒத்திசைக்கப்பட்டது
   *[other] { $count } புத்தகங்கள் ஒத்திசைக்கப்பட்டன
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = எதை ஒத்திசைப்பது எனத் தேர்வுசெய்யவும் · { $changes }
sync-menu-sync-up-to-date = எதை ஒத்திசைப்பது எனத் தேர்வுசெய்யவும் · புதுப்பித்த நிலையில் உள்ளது
sync-connected-over = { $connection } மூலம் இணைக்கப்பட்டது
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $count } புத்தகங்கள்
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = இந்த நூலகம்
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } { $device }-இல் உள்ளது, { $library }-இல் இல்லை
   *[other] { $books } { $device }-இல் உள்ளன, { $library }-இல் இல்லை
}
sync-read-on-device = சாதனத்தில் { $percent } படிக்கப்பட்டது
# A time of a sync: "Today, 14:02".
sync-today-at = இன்று, { $time }
sync-yesterday-at = நேற்று, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = இன்று, { $time }
sync-yesterday-at-in-line = நேற்று, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = இன்று
sync-yesterday = நேற்று
sync-last-synced = கடைசி ஒத்திசைவு { $when }
sync-service-line = { $what } · கடைசி ஒத்திசைவு { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = { $name } இணைப்பை முடி
sync-connect = { $name }-ஐ இணை
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = விசையைச் சேர்…
# The result of a sync in the list of recent syncs.
sync-applied = செயல்படுத்தப்பட்டவை: { $changes }
sync-applied-left-out = செயல்படுத்தப்பட்டவை: { $changes } · விலக்கப்பட்டவை: { $left_out }
sync-books-changed = { $count ->
    [one] 1 புத்தகம் மாற்றப்பட்டது
   *[other] { $count } புத்தகங்கள் மாற்றப்பட்டன
}
sync-connected-changes = இணைக்கப்பட்டது · நிலுவையில்: { $changes }
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = இணைக்கப்பட்டது · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] { $maker } அனுப்பும் 1 மாற்றம்
   *[other] { $maker } அனுப்பும் { $count } மாற்றங்கள்
}
sync-changes-to-maker = { $count ->
    [one] { $maker } பெறும் 1 மாற்றம்
   *[other] { $maker } பெறும் { $count } மாற்றங்கள்
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] இணைக்கப்பட்டது · 1 புத்தகம் இந்த நூலகத்தில் இல்லை
   *[other] இணைக்கப்பட்டது · { $count } புத்தகங்கள் இந்த நூலகத்தில் இல்லை
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = கடைசியாக: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }” { $place } அப்படியே இருக்கிறது; ஒன்றிணைத்தல் எதையும் நீக்காது.
sync-on-maker = { $maker }-இல்
sync-shelf-stays = { $place } உள்ள “{ $shelf }”-இல் புத்தகம் அப்படியே இருக்கிறது; ஒன்றிணைத்தல் எதையும் நீக்காது.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = புத்தகம் இதிலிருந்து வெளியேறும்: { $place }
sync-collection-on = { $maker }-இல் உள்ள தொகுப்பு
sync-moves-back = { $maker }-இல் முன்னேற்றம் அதிகமாக உள்ளது. இது அதை { $to }-க்குப் பின்னோக்கி நகர்த்தும். { $keep }-ஐ வைத்திருக்க, முதலில் சாதனம் → { -brand-name }-ஐ இயக்கவும்.
sync-here = இங்கே
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · பின்னர் { $side } மாற்றப்பட்டது
sync-changed-later-on = · பின்னர் { $side }, { $date } அன்று மாற்றப்பட்டது
sync-not-in-app = { -brand-name }-இல் இல்லை. மாற்றீடுசெய்தால் இது { $maker }-இலிருந்து நீக்கப்படும்.
sync-highlight-stays = { $place } அப்படியே இருக்கிறது; ஒன்றிணைத்தல் எதையும் நீக்காது.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = குறியிடப்பட்டவை: { $on }
sync-kept = ஒன்றிணைப்பால் வைத்திருப்பவை: { $kept }
sync-ticked-of = குறியிடப்பட்டவை: { $all ->
    [one] 1 மாற்றத்தில்
   *[other] { $all } மாற்றங்களில்
} { $on }
sync-left-out-word = சொல் · “{ $word }”
sync-left-out-highlight = ஹைலைட் · { $title }
sync-left-out-shelf = அலமாரி · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = { $device }-இலிருந்து செயல்படுத்தப்பட்டவை: { $changes }.
sync-applied-to = { $device }-இல் செயல்படுத்தப்பட்டவை: { $changes }.
sync-backed-up-kobo = சாதனத்தின் தரவுத்தளம் காப்புப்பிரதி எடுக்கப்பட்டது.
sync-backed-up-kindle = Kindle-இன் கோப்புகள் காப்புப்பிரதி எடுக்கப்பட்டன.
sync-review-subtitle = { $device } · மாற்ற வேண்டியதைக் குறியிடவும். நீங்கள் செயல்படுத்தும் வரை எதுவும் எழுதப்படாது.
sync-quote-note = குறிப்பு: “{ $note }”
sync-still-writing = { -brand-name } இன்னும் { $maker }-இல் எழுதிக்கொண்டிருக்கிறது
sync-state-sent-received = அனுப்பிய புத்தகங்கள்: { $sent }, பெற்ற புத்தகங்கள்: { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 புத்தகம் ஒத்திசைக்கப்படவில்லை. { $first }
   *[other] { $count } புத்தகங்கள் ஒத்திசைக்கப்படவில்லை. முதலாவது: { $first }
}
sync-state-ejected = { $name } வெளியேற்றப்பட்டது. இப்போது அதன் கேபிளை எடுக்கலாம்.
sync-state-apply-changes = { $count ->
    [one] 1 மாற்றத்தைச் செயல்படுத்து
   *[other] { $count } மாற்றங்களைச் செயல்படுத்து
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = { $name }-ஐயே தேர்ந்தெடுக்கவும்.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· இவை ஒத்திசைக்கப்படாது
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = { $name }-க்கான அணுகலை { -brand-name }-க்கு வழங்கவும்
sync-screen-pick-once = சாதனத்தை ஒருமுறை தேர்வுசெய்யுமாறு macOS உங்களிடம் கோரும். { -brand-name } அதை நினைவில் வைத்திருக்கும், எனவே இதே { $maker } மீண்டும் இணைக்கப்படும்போது இதைப் பார்க்க மாட்டீர்கள்.
# The same text for a device without a model name.
sync-screen-pick-once-device = சாதனத்தை ஒருமுறை தேர்வுசெய்யுமாறு macOS உங்களிடம் கோரும். { -brand-name } அதை நினைவில் வைத்திருக்கும், எனவே இதே சாதனம் மீண்டும் இணைக்கப்படும்போது இதைப் பார்க்க மாட்டீர்கள்.
sync-screen-select = { $name }-ஐத் தேர்ந்தெடு…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = புதுப்பித்த நிலையில் உள்ளது. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = இரு பக்கங்களிலும் உள்ள புத்தகம் இன்னும் எதுவும் இல்லை. { $text }
sync-direction-spoken-count = { $books } { $changes }. { $text }
sync-direction-spoken-counting = மாற்றங்களைக் கணக்கிடுகிறது. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = மாற்றங்கள் இல்லை. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] { $device }-இல் உள்ள 1 புத்தகம் இந்த நூலகத்தில் இல்லை
   *[other] { $device }-இல் உள்ள { $count } புத்தகங்கள் இந்த நூலகத்தில் இல்லை
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = மாற்றங்கள்
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = முன்பு { $old }, இப்போது { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, புதியது
sync-review-change-changed-spoken = { $field }, மாற்றப்பட்டது
sync-review-change-deleted-spoken = { $field }, நீக்கப்படும்
sync-review-change-kept-spoken = { $field }, வைத்திருக்கப்படும்
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = சுமார் பக்கம் { $page }
sync-review-page-spoken = பக்கம் { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 நட்சத்திரம்
   *[other] { $count } நட்சத்திரங்கள்
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = { $date } முதல் { -brand-name }-உடன் ஒத்திசைக்கப்பட்டது
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = ஆன் எனில், இலக்கில் மட்டும் உள்ள ஹைலைட்டுகள், குறிப்புகள், சொற்கள் வைத்திருக்கப்படும். ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே ஒவ்வொரு புத்தகமும் நூலகத்திலும் { $maker } வைத்திருக்கும் நகலிலும் ஒரே மாதிரியாக அமையும்.
sync-merge-spoken-from-device = ஆன் எனில், நூலகத்தில் மட்டும் உள்ள ஹைலைட்டுகள், குறிப்புகள், சொற்கள் வைத்திருக்கப்படும். ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே நூலகத்தில் உள்ள ஒவ்வொரு புத்தகமும் { $maker } வைத்திருப்பதைப் போலவே அமையும்.
sync-merge-spoken-to-device = ஆன் எனில், { $maker } மட்டும் வைத்திருக்கும் ஹைலைட்டுகள், குறிப்புகள், சொற்கள் வைத்திருக்கப்படும். ஆஃப் எனில் அவை மாற்றீடுசெய்யப்படும், எனவே { $maker } வைத்திருக்கும் ஒவ்வொரு புத்தகமும் நூலகத்தில் உள்ளதைப் போலவே அமையும்.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = ஆன் எனில், நூலகத்தில் 100% படிக்கப்பட்ட புத்தகங்கள் படித்து முடித்தவையாகவே இருக்கும்: { $maker } தரும் அவற்றின் நிலை, முன்னேற்றம், படித்த நேரத்தை ஒத்திசைவு விலக்கும். ஆஃப் எனில், படித்து முடித்த புத்தகத்துக்கும் அவற்றை { $maker } தரும்.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = இந்த நூலகத்தில் இல்லாத புத்தகங்கள்
sync-device-book-spoken = { $title }, { $author } எழுதியது. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] நிலை
   *[other] நிலையின் { $count } மாற்றங்கள்
}
sync-review-kind-progress = { $count ->
    [one] முன்னேற்றம்
   *[other] முன்னேற்றத்தின் { $count } மாற்றங்கள்
}
sync-review-kind-rating = { $count ->
    [one] மதிப்பீடு
   *[other] மதிப்பீட்டின் { $count } மாற்றங்கள்
}
sync-review-kind-time-read = { $count ->
    [one] படித்த நேரம்
   *[other] படித்த நேரத்தின் { $count } மாற்றங்கள்
}
sync-review-kind-highlight = { $count ->
    [one] 1 ஹைலைட்
   *[other] { $count } ஹைலைட்டுகள்
}
sync-review-kind-note = { $count ->
    [one] 1 குறிப்பு
   *[other] { $count } குறிப்புகள்
}
sync-review-kind-colour = { $count ->
    [one] 1 நிறம்
   *[other] { $count } நிறங்கள்
}
sync-review-kind-date = { $count ->
    [one] 1 தேதி
   *[other] { $count } தேதிகள்
}
sync-review-kind-word = { $count ->
    [one] 1 சொல்
   *[other] { $count } சொற்கள்
}
sync-review-kind-shelf = { $count ->
    [one] 1 அலமாரி
   *[other] { $count } அலமாரிகள்
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · ஒத்திசைக்க வேண்டிய மாற்றங்களைக் குறியிடவும். நீங்கள் ஒத்திசைக்கும் வரை எதுவும் அனுப்பப்படாது.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = இன்னும் { $service }-இல் இல்லை
sync-service-review-removed-on-service = { $service }-இலிருந்து அகற்றப்பட்டது
# $date is a short date: "20 Nov".
sync-service-review-changed-on = { $date } அன்று { $service }-இல் மாற்றப்பட்டது
sync-service-review-ticked-changes = குறியிடப்பட்டவை: { $all ->
    [one] 1 மாற்றத்தில்
   *[other] { $all } மாற்றங்களில்
} { $on }
sync-service-review-sync-changes = { $count ->
    [one] 1 மாற்றத்தை ஒத்திசை
   *[other] { $count } மாற்றங்களை ஒத்திசை
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } இவற்றை ஒன்றாக மாற்றுகிறது.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = முன்னேற்றம்
sync-service-review-progress-tail = { "\u00A0" }· ஒத்திசைவின் பகுதி அல்ல
sync-service-review-progress-note = ஒத்திசைவு முன்னேற்றத்தை அனுப்பாது. புத்தகத்தின் முன்னேற்றத்தை அனுப்ப, புத்தகத்தின் மெனுவில் உள்ள “{ $service }-க்கு முன்னேற்றத்தை அனுப்பு” என்பதைப் பயன்படுத்தவும்.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · கடைசியாக { $date } அன்று { $last }% அனுப்பப்பட்டது
sync-service-review-progress-never = { $percent }% · ஒருபோதும் அனுப்பப்படவில்லை
sync-service-review-review-date = புதிய அல்லது மாற்றப்பட்ட மதிப்புரைக்கு, அதைப் பெறும் நாளின் தேதியை { $service } இடுகிறது.
sync-service-review-fetching = உங்கள் { $service } அலமாரிகளைப் படிக்கிறது…
sync-service-review-fetching-note = { $service } ஒரு வினாடிக்கு ஒரு கோரிக்கையை மட்டுமே ஏற்கிறது, எனவே பெரிய நூலகத்துக்குச் சிறிது நேரம் ஆகும்.
sync-service-review-nothing = ஒத்திசைக்க எதுவுமில்லை
sync-service-review-nothing-note = உங்கள் அலமாரிகள், மதிப்பீடுகள், மதிப்புரைகள், படித்த தேதிகள் { -brand-name }-இலும் { $service }-இலும் ஒரே மாதிரியாக உள்ளன.
sync-service-review-nothing-left-out-note = மற்ற புத்தகங்கள் { -brand-name }-இலும் { $service }-இலும் ஒரே மாதிரியாக உள்ளன.
sync-service-review-done = முடிந்தது
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = நிலை
sync-service-field-shelf = அலமாரி
sync-service-field-rating = மதிப்பீடு
sync-service-field-review = மதிப்புரை
sync-service-field-spoilers = ஸ்பாய்லர்கள்
sync-service-field-date-read = படித்த தேதி
sync-service-spoilers-yes = ஸ்பாய்லர்கள் உள்ளன
sync-service-spoilers-no = ஸ்பாய்லர்கள் இல்லை
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 புத்தகம் மதிப்பாய்வுக்குப் பிறகு மாறியதால் விலக்கப்பட்டது: அதைக் காண மீண்டும் ஒத்திசைக்கவும்.
   *[other] { $count } புத்தகங்கள் மதிப்பாய்வுக்குப் பிறகு மாறியதால் விலக்கப்பட்டன: அவற்றைக் காண மீண்டும் ஒத்திசைக்கவும்.
}
sync-service-review-sync-plain = ஒத்திசை
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = { $service }-உடன் ஒத்திசைக்கிறது…
sync-service-syncing-changes = { $count ->
    [one] 1 மாற்றம் குறியிடப்பட்டது
   *[other] { $count } மாற்றங்கள் குறியிடப்பட்டன
} · வேறு எதுவும் மாறாது.
sync-service-syncing-send-take = { $sent ->
    [one] 1 புத்தகத்தை
   *[other] { $sent } புத்தகங்களை
} அனுப்பி, { $taken ->
    [one] 1 புத்தகத்தைப்
   *[other] { $taken } புத்தகங்களைப்
} பெறுகிறது
sync-service-syncing-send = { $sent ->
    [one] 1 புத்தகத்தை
   *[other] { $sent } புத்தகங்களை
} அனுப்புகிறது
sync-service-syncing-take = { $taken ->
    [one] 1 புத்தகத்தைப்
   *[other] { $taken } புத்தகங்களைப்
} பெறுகிறது
sync-service-syncing-note = { $service } ஒரு வினாடிக்கு ஒரு கோரிக்கையை மட்டுமே ஏற்கிறது, எனவே ஒவ்வொரு புத்தகத்துக்கும் சில வினாடிகள் ஆகும். ஒத்திசைவு முடியும் வரை ஆப்பைத் திறந்தே வைத்திருக்கவும்.
sync-service-syncing-button = ஒத்திசைக்கிறது…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = { $service }-உடன் ஒத்திசைக்கப்பட்டது
sync-service-done-counts = { $sent ->
    [one] 1 புத்தகம் அனுப்பப்பட்டது
   *[other] { $sent } புத்தகங்கள் அனுப்பப்பட்டன
}, { $received ->
    [one] 1 புத்தகம் பெறப்பட்டது
   *[other] { $received } புத்தகங்கள் பெறப்பட்டன
}
sync-service-done-sent-books = { $sent ->
    [one] 1 புத்தகம் அனுப்பப்பட்டது
   *[other] { $sent } புத்தகங்கள் அனுப்பப்பட்டன
}
sync-service-done-received-books = { $received ->
    [one] 1 புத்தகம் பெறப்பட்டது
   *[other] { $received } புத்தகங்கள் பெறப்பட்டன
}
sync-service-done-nothing = எதுவும் அனுப்பப்படவுமில்லை, பெறப்படவுமில்லை.
sync-service-done-sent = { $service }-க்கு அனுப்பப்பட்டவை
sync-service-done-received = { $service }-இலிருந்து பெறப்பட்டவை
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 புத்தகம்
   *[other] { $count } புத்தகங்கள்
}
sync-service-done-didnt-sync = { " " }· இவை ஒத்திசைக்கப்படவில்லை
sync-service-done-added = { $service }-இல் சேர்க்கப்பட்டது
sync-service-left-unticked = குறியிடப்படவில்லை. அடுத்த மதிப்பாய்வு இதை மீண்டும் காட்டும்.
sync-service-left-changed = மதிப்பாய்வுக்குப் பிறகு மாறியது. மாற்றத்தைக் காண மீண்டும் ஒத்திசைக்கவும்.
sync-service-left-while-syncing = ஒத்திசைவு இயங்கியபோது மாறியது. அடுத்த ஒத்திசைவு மாற்றத்தை அனுப்பும்.
