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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = வாசிப்பு அறை
library3d-directory = வழிகாட்டி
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
library3d-room = அறை { $number }
library3d-rooms = அறைகள் { $span }
library3d-floor-reading-room = வாசிப்பு அறை { $span }
library3d-floor-reading-rooms = வாசிப்பு அறைகள் { $span }
library3d-floor-rooms-reading-room = { $rooms } · வாசிப்பு அறை { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · வாசிப்பு அறைகள் { $span }
library3d-directory-reading-room = வாசிப்பு அறை
library3d-directory-reading-rooms = வாசிப்பு அறைகள்

library3d-tier-nook = வாசிப்பு மூலை
library3d-tier-home = வீட்டு நூலகம்
library3d-tier-gallery = காட்சியக நூலகம்
library3d-tier-hall = பெருங்கூடம்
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

library3d-enter = 3D நூலகத்துக்குள் நுழை
library3d-enter-tip = 3D நூலகத்துக்குள் நுழை: உங்கள் தட்டுகளுக்கு இடையே நடந்து செல்லவும் · { $shortcut }
library3d-empty-tip = உங்கள் நூலகத்தை நிரப்பப் புத்தகங்களைச் சேர்க்கவும்
library3d-enter-description = 3D நூலகத்தைத் திறக்கும்: தட்டுகளில் உள்ள உங்கள் புத்தகங்களுக்கு இடையே நடந்து செல்லவும்.
library3d-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
library3d-opening = உங்கள் நூலகத்தைத் திறக்கிறது…
library3d-failed-title = 3D நூலகத்தைத் திறக்க முடியவில்லை
library3d-failed-renderer = இந்தக் கணினியின் வரைகலையால் அதை வரைய முடியவில்லை. உங்கள் புத்தகங்கள் அனைத்தும் நூலகத்தில் உள்ளன.
library3d-failed-load = இந்த நூலகத்தின் புத்தகங்களை ஏற்ற முடியவில்லை. உங்கள் புத்தகங்கள் அனைத்தும் நூலகத்தில் உள்ளன.
library3d-screen = 3D நூலகம்
library3d-back = நூலகத்துக்குத் திரும்பு
library3d-back-label = நூலகம்
library3d-entered = 3D நூலகம், { $tier }, { $books }. அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும் செல்கின்றன. நீங்கள் எங்கே இருக்கிறீர்கள் என்பதை L சொல்லும். Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
library3d-entered-card = 3D நூலகம், { $tier }, { $books }. நூலகத்தின் மேல் ஒரு கார்டு தெரிகிறது: Return அல்லது Escape அதை மூடும். பின்னர் அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும் செல்கின்றன, Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
library3d-entered-question = 3D நூலகம், { $tier }, { $books }. நூலகத்தின் மேல் ஒரு கேள்வி தெரிகிறது. { $question } Tab அதன் பதில்களுக்குச் செல்லும். Escape என்றால் { $answer } என்று பொருள்.
library3d-card-closed = கார்டு மூடப்பட்டது. Escape நூலகத்துக்குத் திரும்பிச் செல்லும்.
library3d-card-closed-next = கார்டு மூடப்பட்டது. மற்றொரு கார்டு தெரிகிறது: Escape அதை மூடும்.
library3d-card-closed-book = கார்டு மூடப்பட்டது. Escape புத்தகத்தைத் திரும்ப வைக்கும்.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = தேடு
library3d-show-controls = கட்டுப்பாடுகளைக் காட்டு
library3d-got-it = புரிந்தது
library3d-controls-title = உங்கள் நூலகத்தில் உலவவும்
library3d-controls-walk = நடக்க
library3d-controls-look = சுற்றிப் பார்க்க மவுஸை நகர்த்தவும்
library3d-controls-take = ஒரு புத்தகத்தை வெளியே எடுக்க அதைக் கிளிக் செய்யவும்
library3d-controls-search = தேட
library3d-controls-note = அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும், Page Up, Page Down அறையிலிருந்து அறைக்கும் செல்கின்றன, L நீங்கள் எங்கே இருக்கிறீர்கள் என்பதைச் சொல்லும். Shift வேகமாக நடக்கவும், Space குதிக்கவும், C குனியவும், V கால்விரல்களில் நிற்கவும் உதவும், Esc சுட்டியை விடுவிக்கும்.
library3d-controls-again-before = இதை மீண்டும் பார்க்க
library3d-controls-again-after = அழுத்தவும்
library3d-settings-moving = W A S D நடக்கவும், Shift வேகமாக நடக்கவும், Space குதிக்கவும் உதவும். அம்புக்குறி விசைகள் புத்தகத்திலிருந்து புத்தகத்துக்கும் தட்டிலிருந்து தட்டுக்கும், Page Up, Page Down அறையிலிருந்து அறைக்கும் செல்கின்றன. நீங்கள் மீண்டும் நடக்கும் வரை, C கீழ்த் தட்டுகளுக்காகக் குனியவும், V மேல் தட்டுகளுக்காகக் கால்விரல்களில் நிற்கவும் உதவும்.

library3d-search-placeholder = தலைப்பு, ஆசிரியர் அல்லது தொடரைக் கண்டுபிடிக்கவும்
library3d-search-hint = { $system ->
    [mac] தலைப்புகள், ஆசிரியர்கள், தொடர்கள் · நகர ↑ ↓ · புத்தகத்துக்குச் செல்ல Return · மூட Esc
   *[other] தலைப்புகள், ஆசிரியர்கள், தொடர்கள் · நகர ↑ ↓ · புத்தகத்துக்குச் செல்ல Enter · மூட Esc
}
library3d-put-back-hint = Esc அல்லது ஒரு நகர்வு விசை
library3d-details = விவரங்கள்
library3d-put-back = திரும்ப வை
library3d-panel-name = { $title }, { $authors } எழுதியது
library3d-row-series = தொடர்
library3d-row-year = ஆண்டு
library3d-row-pages = பக்கங்கள்
library3d-row-status = நிலை

library3d-walk-book = புத்தகம்
library3d-walk-shelf = தட்டு
library3d-walk-take-out = வெளியே எடு
library3d-walk-where = நான் எங்கே
library3d-walk-library = நூலகம்
library3d-place-run = தொகுதி { $number }
library3d-place-room = அறை { $number }
library3d-place-upper-bay = மேல் பகுதி { $letter }
library3d-place-bay = பகுதி { $letter }
library3d-place-shelf = தட்டு { $number }
library3d-place-book = { $of } புத்தகங்களில் { $number }-ஆவது
library3d-by = , { $authors } எழுதியது
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, { $authors } எழுதியது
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
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: வாசிப்பு அறை

library3d-tier-automatic = தானியங்கு · { $tier }
library3d-tier-line = { $books } · தானியங்கு { $tier ->
    [nook] வாசிப்பு மூலையைத்
    [home] வீட்டு நூலகத்தைத்
    [gallery] காட்சியக நூலகத்தைத்
   *[hall] பெருங்கூடத்தைத்
} தரும்
library3d-materials-ask = உங்கள் நூலகத்தின் மரம், சுவர்ப் பூச்சு, அறைகலன்கள் ஆகியவற்றைப் பதிவிறக்கவா? அதுவரை, அது வெற்றுப் பரப்புகளைக் காட்டும்.
library3d-materials-downloading = மெட்டீரியல்களைப் பதிவிறக்குகிறது · { $bytes }
library3d-materials-downloading-left = மெட்டீரியல்களைப் பதிவிறக்குகிறது · { $bytes } · { $left }
library3d-materials-not-now = இப்போது வேண்டாம்
library3d-materials-download = பதிவிறக்கு
library3d-materials-retry = மீண்டும் முயல்
library3d-materials-stop = நிறுத்து
