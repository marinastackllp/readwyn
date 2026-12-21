## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = புனைவு
library3d-family-speculative = ஊகப் புனைவு
library3d-family-young-readers = இளம் வாசகர்கள்
library3d-family-poetry-drama-comics = கவிதை, நாடகம் மற்றும் காமிக்ஸ்
library3d-family-nonfiction = அபுனைவு
library3d-family-other = பிற
library3d-genre-literary-fiction = இலக்கியப் புனைவு
library3d-genre-historical-fiction = வரலாற்றுப் புனைவு
library3d-genre-mystery-thriller = மர்மம் மற்றும் திரில்லர்
library3d-genre-romance = காதல்
library3d-genre-myth-legend = தொன்மம் மற்றும் புராணக்கதை
library3d-genre-science-fiction = அறிவியல் புனைவு
library3d-genre-fantasy = மாயப் புனைவு
library3d-genre-horror = திகில்
library3d-genre-young-adult = பதின்பருவத்தினர்
library3d-genre-childrens = சிறுவர்
library3d-genre-poetry = கவிதை
library3d-genre-drama = நாடகம்
library3d-genre-comics = காமிக்ஸ் மற்றும் கிராஃபிக் நாவல்கள்
library3d-genre-manga = மங்கா
library3d-genre-biography-memoir = வாழ்க்கை வரலாறு மற்றும் நினைவலைகள்
library3d-genre-history = வரலாறு
library3d-genre-science-technology = அறிவியல் மற்றும் தொழில்நுட்பம்
library3d-genre-mind-health = மனம் மற்றும் உடல்நலம்
library3d-genre-philosophy-religion = தத்துவம் மற்றும் சமயம்
library3d-genre-society-politics = சமூகம் மற்றும் அரசியல்
library3d-genre-business-money = வணிகம் மற்றும் பணம்
library3d-genre-arts-culture = கலை மற்றும் பண்பாடு
library3d-genre-travel-places = பயணம் மற்றும் ஊர்கள்
library3d-genre-home-food-hobbies = வீடு, உணவு மற்றும் பொழுதுபோக்குகள்
library3d-genre-reference-learning = குறிப்புதவி மற்றும் கல்வி
library3d-genre-other = பிற
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = மர்மம்
library3d-short-myth-legend = தொன்மம்
library3d-short-comics = காமிக்ஸ்
library3d-short-biography-memoir = வாழ்க்கை வரலாறு
library3d-short-science-technology = அறிவியல்
library3d-short-philosophy-religion = தத்துவம்
library3d-short-society-politics = சமூகம்
library3d-short-business-money = வணிகம்
library3d-short-arts-culture = கலை
library3d-short-travel-places = பயணம்
library3d-short-home-food-hobbies = வீடு மற்றும் பொழுதுபோக்கு
library3d-short-reference-learning = குறிப்புதவி
# The sign of a reading room.
library3d-sign-reading-room = வாசிப்பு அறை
# The title of the directory at the entrance of the grand hall.
library3d-directory = வழிகாட்டி
# The names of the floors.
library3d-floor = { $floor ->
    [0] தரைத்தளம்
    [1] முதல் தளம்
    [2] இரண்டாம் தளம்
    [3] மூன்றாம் தளம்
    [4] நான்காம் தளம்
    [5] ஐந்தாம் தளம்
    [6] ஆறாம் தளம்
    [7] ஏழாம் தளம்
    [8] எட்டாம் தளம்
    [9] ஒன்பதாம் தளம்
    [10] பத்தாம் தளம்
   *[other] தளம் { $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] இரண்டு தளங்கள்
    [3] மூன்று தளங்கள்
    [4] நான்கு தளங்கள்
    [5] ஐந்து தளங்கள்
    [6] ஆறு தளங்கள்
    [7] ஏழு தளங்கள்
    [8] எட்டு தளங்கள்
    [9] ஒன்பது தளங்கள்
    [10] பத்து தளங்கள்
   *[other] { $floors } தளங்கள்
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = அறை { $number }
library3d-rooms = அறைகள் { $span }
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = வாசிப்பு அறை { $span }
library3d-floor-reading-rooms = வாசிப்பு அறைகள் { $span }
library3d-floor-rooms-reading-room = { $rooms } · வாசிப்பு அறை { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · வாசிப்பு அறைகள் { $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = வாசிப்பு அறை
library3d-directory-reading-rooms = வாசிப்பு அறைகள்

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = வாசிப்பு மூலை
library3d-tier-home = வீட்டு நூலகம்
library3d-tier-gallery = காட்சியக நூலகம்
library3d-tier-hall = பெருங்கூடம்
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = உங்கள் நூலகம் { $from ->
    [nook] வாசிப்பு மூலைக்குள்
    [home] வீட்டு நூலகத்துக்குள்
    [gallery] காட்சியக நூலகத்துக்குள்
   *[hall] பெருங்கூடத்துக்குள்
} அடங்காத அளவுக்கு வளர்ந்துவிட்டது. { $to ->
    [nook] உங்கள் வாசிப்பு மூலைக்கு
    [home] உங்கள் வீட்டு நூலகத்துக்கு
    [gallery] காட்சியக நூலகத்துக்கு
   *[hall] பெருங்கூடத்துக்கு
} வரவேற்கிறோம்.
library3d-tier-shrank = உங்கள் நூலகம் இப்போது சிறிய இடத்தில் அடங்குகிறது. { $to ->
    [nook] உங்கள் வாசிப்பு மூலைக்கு
    [home] உங்கள் வீட்டு நூலகத்துக்கு
    [gallery] காட்சியக நூலகத்துக்கு
   *[hall] பெருங்கூடத்துக்கு
} வரவேற்கிறோம்.

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = 3D நூலகத்துக்குள் நுழை
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = 3D நூலகத்துக்குள் நுழை: உங்கள் தட்டுகளுக்கு இடையே நடந்து செல்லவும் · { $shortcut }
library3d-empty-tip = உங்கள் நூலகத்தை நிரப்பப் புத்தகங்களைச் சேர்க்கவும்
# The description of the entry button for a screen reader.
library3d-enter-description = 3D நூலகத்தைத் திறக்கும்: தட்டுகளில் உள்ள உங்கள் புத்தகங்களுக்கு இடையே நடந்து செல்லவும்.
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
# The text over the first frame.
library3d-opening = உங்கள் நூலகத்தைத் திறக்கிறது…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = 3D நூலகத்தைத் திறக்க முடியவில்லை
# The renderer could not draw the scene.
library3d-failed-renderer = இந்தக் கணினியின் வரைகலையால் அதை வரைய முடியவில்லை. உங்கள் புத்தகங்கள் அனைத்தும் நூலகத்தில் உள்ளன.
# The books of the visit did not load.
library3d-failed-load = இந்த நூலகத்தின் புத்தகங்களை ஏற்ற முடியவில்லை. உங்கள் புத்தகங்கள் அனைத்தும் நூலகத்தில் உள்ளன.
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = 3D நூலகம்
library3d-back = நூலகத்துக்குத் திரும்பு
# The label of "‹ Library".
library3d-back-label = நூலகம்
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = 3D நூலகம், { $tier }, { $books }. அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும் செல்கின்றன. நீங்கள் எங்கே இருக்கிறீர்கள் என்பதை L சொல்லும். Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = 3D நூலகம், { $tier }, { $books }. நூலகத்தின் மேல் ஒரு கார்டு தெரிகிறது: Return அல்லது Escape அதை மூடும். பின்னர் அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும் செல்கின்றன, Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = கார்டு மூடப்பட்டது. Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = தேடு
library3d-show-controls = கட்டுப்பாடுகளைக் காட்டு
library3d-got-it = புரிந்தது
library3d-controls-title = உங்கள் நூலகத்தில் உலவவும்
# After the keys W A S D.
library3d-controls-walk = நடக்க
library3d-controls-look = சுற்றிப் பார்க்க மவுஸை நகர்த்தவும்
library3d-controls-take = ஒரு புத்தகத்தை வெளியே எடுக்க அதைக் கிளிக் செய்யவும்
# After the key of the search.
library3d-controls-search = தேட
library3d-controls-note = அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும், Page Up, Page Down அறையிலிருந்து அறைக்கும் செல்கின்றன, L நீங்கள் எங்கே இருக்கிறீர்கள் என்பதைச் சொல்லும். Shift வேகமாக நடக்கவும், Space குதிக்கவும், C குனியவும், V கால்விரல்களில் நிற்கவும் உதவும், Esc சுட்டியை விடுவிக்கும்.
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = இதை மீண்டும் பார்க்க
library3d-controls-again-after = அழுத்தவும்
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = W A S D நடக்கவும், Shift வேகமாக நடக்கவும், Space குதிக்கவும் உதவும். அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும், Page Up, Page Down அறையிலிருந்து அறைக்கும் செல்கின்றன. நீங்கள் மீண்டும் நடக்கும் வரை, C கீழ்த் தட்டுகளுக்காகக் குனியவும், V மேல் தட்டுகளுக்காகக் கால்விரல்களில் நிற்கவும் உதவும்.

### The search and the panel of a book.

library3d-search-placeholder = தலைப்பு, ஆசிரியர் அல்லது தொடரைக் கண்டுபிடிக்கவும்
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] தலைப்புகள், ஆசிரியர்கள், தொடர்கள் · நகர ↑ ↓ · புத்தகத்துக்குச் செல்ல Return · மூட Esc
   *[other] தலைப்புகள், ஆசிரியர்கள், தொடர்கள் · நகர ↑ ↓ · புத்தகத்துக்குச் செல்ல Enter · மூட Esc
}
library3d-put-back-hint = Esc அல்லது ஒரு நகர்வு விசை
# The button of the panel of a book that opens the book page of that book.
library3d-details = விவரங்கள்
library3d-put-back = திரும்ப வை
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }, { $authors } எழுதியது
# The rows of the panel.
library3d-row-series = தொடர்
library3d-row-year = ஆண்டு
library3d-row-pages = பக்கங்கள்
library3d-row-status = நிலை

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = புத்தகம்
library3d-walk-shelf = தட்டு
library3d-walk-take-out = வெளியே எடு
library3d-walk-where = நான் எங்கே
library3d-walk-library = நூலகம்
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = தொகுதி { $number }
library3d-place-room = அறை { $number }
library3d-place-upper-bay = மேல் பகுதி { $letter }
library3d-place-bay = பகுதி { $letter }
library3d-place-shelf = தட்டு { $number }
library3d-place-book = { $of } புத்தகங்களில் { $number }-ஆவது
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = , { $authors } எழுதியது
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors } எழுதியது
# The note of an edge that a move met.
library3d-edge-top = மேல் தட்டு.
library3d-edge-bottom = கீழ்த் தட்டு.
library3d-edge-shelf-end = தட்டின் முடிவு.
library3d-edge-run-end = தொகுதியின் முடிவு.
library3d-edge-room-end = அறையின் முடிவு.
library3d-edge-first-run = முதல் தொகுதி.
library3d-edge-first-room = முதல் அறை.
library3d-edge-last-run = கடைசித் தொகுதி.
library3d-edge-last-room = கடைசி அறை.
library3d-edge-one-room = இந்த நூலகத்தில் ஒரே ஓர் அறை உள்ளது.
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: வாசிப்பு அறை

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = தானியங்கு · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · தானியங்கு { $tier ->
    [nook] வாசிப்பு மூலையைத்
    [home] வீட்டு நூலகத்தைத்
    [gallery] காட்சியக நூலகத்தைத்
   *[hall] பெருங்கூடத்தைத்
} தரும்
library3d-materials-ask = உங்கள் நூலகத்தின் மரம், சுவர்ப் பூச்சு, அறைகலன்கள் ஆகியவற்றைப் பதிவிறக்கவா? அதுவரை, அது வெற்றுப் பரப்புகளைக் காட்டும்.
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = மெட்டீரியல்களைப் பதிவிறக்குகிறது · { $bytes }
library3d-materials-downloading-left = மெட்டீரியல்களைப் பதிவிறக்குகிறது · { $bytes } · { $left }
library3d-materials-not-now = இப்போது வேண்டாம்
library3d-materials-download = பதிவிறக்கு
library3d-materials-retry = மீண்டும் முயல்
library3d-materials-stop = நிறுத்து
