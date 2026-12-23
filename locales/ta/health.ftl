## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = ஒரே கோப்பு
health-match-same-edition = ஒரே பதிப்பு
health-match-same-text = ஒரே உரை
health-match-other-edition = ஒரே புத்தகம், வேறு பதிப்பு
# The groups of the checks.
health-group-details = விவரங்கள்
health-group-series = தொடர்
health-group-names = பெயர்கள்
health-group-files = கோப்புகள்
# The names of the checks.
health-check-missing-details = இல்லாத விவரங்கள்
health-check-small-cover = சிறிய அட்டைப்படம்
health-check-invalid-isbn = செல்லாத ISBN
health-check-series-gap = தொடரில் இடைவெளி
health-check-series-same-number = ஒரே எண் இருமுறை
health-check-series-order = தொடர் வரிசை
health-check-series-in-title = தலைப்பில் தொடர்
# The letter case: a text in capitals or in lower case.
health-check-case = பெரிய/சிறிய எழுத்து
health-check-author-spellings = ஒரே ஆசிரியர், இரு பெயர்கள்
health-check-did-not-convert = மாற்றப்படவில்லை
health-check-partly-converted = பகுதியாக மாற்றப்பட்டது
health-check-broken-epub = சேதமடைந்த EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = கணக்கில் கொள்ளப்படும் ஒரு புலத்தில் இந்தப் புத்தகங்களுக்கு மதிப்பு இல்லை.
health-about-small-cover = அட்டைப்படத்தின் உயரம் 870 பிக்சல்களுக்குக் குறைவு.
health-about-invalid-isbn = ISBN-இன் நீளம் தவறு, அல்லது அதன் சரிபார்ப்பு இலக்கம் தவறு.
health-about-series-gap = விடுபட்ட ஓர் எண்ணுக்கு முன்னும் பின்னும் அந்தத் தொடரின் புத்தகங்கள் நூலகத்தில் உள்ளன.
health-about-series-same-number = ஒரு தொடரின் இரண்டு புத்தகங்களுக்கு ஒரே எண் உள்ளது.
health-about-series-order = தொடர் எண்களின் வரிசை, வெளியீட்டுத் தேதிகளின் வரிசையிலிருந்து வேறுபடுகிறது.
health-about-series-in-title = புத்தகத்துக்குத் தொடர் இல்லை, அதன் தலைப்பில் தொடர் தகவல் உள்ளது.
health-about-case = ஒரு தலைப்போ ஆசிரியர் பெயரோ முழுவதும் பெரிய எழுத்துகளில் அல்லது முழுவதும் சிறிய எழுத்துகளில் உள்ளது.
health-about-author-spellings = இயல்பாக்கத்துக்குப் பிறகு இரண்டு ஆசிரியர் பெயர்கள் ஒன்றாக உள்ளன.
health-about-did-not-convert = ஒரு கோப்பு மாற்றப்படவில்லை. மாற்றியின் பிந்தைய பதிப்பு மீண்டும் முயலும்.
health-about-partly-converted = பகுதியாக மாற்றப்பட்ட ஒரு கோப்பு: மாற்றி ஒரு வரம்புக்குப் பிறகு உள்ள உரையை விட்டுவிட்டது. மாற்றியின் பிந்தைய பதிப்பு மீண்டும் முயலும்.
health-about-broken-epub = EPUB-இன் மேனிஃபெஸ்ட்டும் கோப்புகளும் முரண்படுகின்றன, அல்லது பொருளடக்கத்தின் ஓர் இணைப்பு எதையும் சுட்டவில்லை.
health-about-drm = EPUB-இல், தெளிவற்றதாக்கப்பட்ட எழுத்துரு அல்லாத ஒரு மறையாக்கப்பட்ட கோப்பு உள்ளது.
# The fields that "Missing details" counts.
health-field-cover = அட்டைப்படம்
health-field-description = விளக்கம்
health-field-isbn = ISBN
health-field-publisher = பதிப்பகம்
health-field-published = வெளியீடு
health-field-language = மொழி
health-field-genre = வகை
health-field-pages = பக்கங்கள்
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = அட்டைப்படம்
health-missing-description = விளக்கம்
health-missing-isbn = ISBN
health-missing-publisher = பதிப்பகம்
health-missing-published = வெளியீட்டுத் தேதி
health-missing-language = மொழி
health-missing-genre = வகை
health-missing-pages = பக்க எண்ணிக்கை
# The fields that a fix changes.
health-fix-title = தலைப்பு
health-fix-authors = ஆசிரியர்
health-fix-series = தொடர்

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = பெரிய/சிறிய எழுத்தைச் சரிசெய்…
health-panel-use-one-name = ஒரே பெயரைப் பயன்படுத்து…
health-panel-move-to-series = தொடருக்கு நகர்த்து…
health-panel-from-the-kept-book = வைத்திருக்கும் புத்தகத்திலிருந்து
health-panel-from-the-other-book = மற்ற புத்தகத்திலிருந்து
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · வைத்திருக்கும் புத்தகத்தில் உள்ளது
health-panel-comes-from-another-book = · வேறொரு புத்தகத்திலிருந்து வருகிறது
health-panel-comes-from-other-book = · மற்ற புத்தகத்திலிருந்து வருகிறது

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = வடிவங்கள்
health-rules-size = அளவு
health-rules-added = சேர்த்த தேதி
health-rules-status = நிலை
health-rules-highlights = ஹைலைட்டுகள்
health-rules-shelves = அலமாரிகள்
health-rules-no-books-look-like-same = ஒரே புத்தகம் போல் தோன்றும் புத்தகங்கள் எதுவும் இல்லை.
health-rules-these-books-look-like-same = இந்தப் புத்தகங்கள் ஒரே புத்தகம் போல் தோன்றுகின்றன. அவற்றை ஒரே புத்தகமாக ஒருங்கிணைக்கவும், அல்லது இரட்டைப் பதிவுகள் அல்ல எனக் குறிக்கவும்.
health-rules-nothing-to-fix = சரிசெய்ய எதுவுமில்லை.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = இதுவரை படித்த கோப்புகளில் எதுவும் கண்டுபிடிக்கப்படவில்லை.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = இரட்டைப் பதிவுகள் அல்ல எனக் குறிக்கப்பட்டது.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = புறக்கணிக்கப்பட்டவற்றை மறை
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Open Library-இலும் Google Books-இலும் உயரமான அட்டைப்படம் இல்லை. இதன் அட்டைப்படம் மாறும் வரை இந்தப் புத்தகம் சிறிய அட்டைப்படம் என்பதில் இருக்காது.
health-rules-fetch-metadata = விவரங்களைப் பெறு
health-rules-fetch-a-cover = அட்டைப்படத்தைப் பெறு
health-rules-edit-details = விவரங்களைத் திருத்து
health-rules-fix-case = பெரிய/சிறிய எழுத்தைச் சரிசெய்…
health-rules-move-to-series = தொடருக்கு நகர்த்து…
health-rules-fix-case-2 = பெரிய/சிறிய எழுத்தைச் சரிசெய்
health-rules-each-title-author-capitals-lower = முழுவதும் பெரிய எழுத்துகளில் அல்லது சிறிய எழுத்துகளில் உள்ள ஒவ்வொரு தலைப்பும் ஆசிரியர் பெயரும் தலைப்புக்கான பெரிய/சிறிய எழுத்து முறையைப் பெறுகின்றன. மாற்ற வேண்டியதைக் குறியிடவும். நீங்கள் சேமிக்கும் வரை எதுவும் மாறாது.
health-rules-use-one-name = ஒரே பெயரைப் பயன்படுத்து
health-rules-these-are-two-spellings-one = இவை ஒரே ஆசிரியரின் இரண்டு எழுத்துக்கூட்டல்கள். ஒவ்வொரு புத்தகமும் பெற வேண்டிய பெயரைத் தேர்வுசெய்யவும்.
health-rules-move-to-series-2 = தொடருக்கு நகர்த்து
health-rules-series-information-moves-from-title = தொடர் தகவல் தலைப்பிலிருந்து தொடருக்கு நகர்கிறது. மாற்ற வேண்டியதைக் குறியிடவும். நீங்கள் சேமிக்கும் வரை எதுவும் மாறாது.
health-rules-save = சேமி
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = வாசிப்புகள்
health-rules-identifiers = அடையாளங்காட்டிகள்
health-rules-reading-data = வாசிப்புத் தரவு
health-rules-data-status = நிலை
health-rules-data-progress = முன்னேற்றம்
health-rules-data-rating = மதிப்பீடு
health-rules-data-review = மதிப்புரை
health-rules-data-bookmarks = புக்மார்க்குகள்
health-rules-data-time-read = படித்த நேரம்
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = இந்தக் கோப்பை என்ன செய்வது எனத் தேர்வுசெய்யவும்.
health-rules-choose-what-do-each-these = இந்தக் கோப்புகள் ஒவ்வொன்றையும் என்ன செய்வது எனத் தேர்வுசெய்யவும்.
health-rules-done = முடிந்தது
health-rules-add-to-that-book = அந்தப் புத்தகத்தில் சேர்
health-rules-add-as-new-book = புதிய புத்தகமாகச் சேர்
health-rules-skip = தவிர்

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = இல்லாத விவரங்களைப் பெறு…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Open Library மற்றும் Google Books-இலிருந்து
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }” சிறந்த அட்டைப்படங்களைக் கண்டுபிடிக்கிறது. ஒரு நேரத்தில் ஒரு தேடல் மட்டுமே இயங்கும்: அது முடியும் வரை காத்திருக்கவும்.
   *[details] “{ $library }” இல்லாத விவரங்களைப் பெறுகிறது. ஒரு நேரத்தில் ஒரு தேடல் மட்டுமே இயங்கும்: அது முடியும் வரை காத்திருக்கவும்.
}
health-fetch-search-details-stopped-error = விவரங்களுக்கான தேடல் முடிவதற்கு முன்பே நின்றது. அதை மீண்டும் தொடங்கவும்.
health-fetch-starting-search-covers = அட்டைப்படங்களுக்கான தேடலைத் தொடங்குகிறது
health-fetch-starting-search-details = விவரங்களுக்கான தேடலைத் தொடங்குகிறது
health-fetch-open-library-asks-one-request = Open Library ஒரு வினாடிக்கு ஒரு கோரிக்கையை மட்டுமே அனுமதிக்கிறது, எனவே இதற்குச் சிறிது நேரம் ஆகும். நீங்கள் விவரங்களை மதிப்பாய்வுசெய்யும் வரை எதுவும் மாறாது.
health-fetch-nothing-changes-until-you-review = நீங்கள் அவற்றை மதிப்பாய்வுசெய்யும் வரை எதுவும் மாறாது.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = நூலகத்தில் எதுவும் மாறவில்லை.
health-fetch-page-count = பக்க எண்ணிக்கை
health-fetch-genres = வகைகள்
health-fetch-published-date = வெளியீட்டுத் தேதி
health-fetch-no-source-knows-book = எந்த மூலத்துக்கும் இந்தப் புத்தகம் தெரியவில்லை.
health-fetch-no-source-has-missing-fields = இல்லாத புலங்களுக்கான மதிப்புகள் எந்த மூலத்திலும் இல்லை.
health-fetch-save-details = விவரங்களைச் சேமி

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = சேமிக்கிறது
health-screen-merging = ஒருங்கிணைக்கிறது
health-screen-fetching-a-cover = அட்டைப்படத்தைப் பெறுகிறது
health-screen-adding-books = புத்தகங்களைச் சேர்க்கிறது
health-screen-duplicates = இரட்டைப் பதிவுகள்
health-screen-checks = சோதனைகள்
health-screen-library-health = சீரமைப்பு
health-screen-loading = ஏற்றுகிறது…
health-screen-fields-that-count = கணக்கில் கொள்ளப்படும் புலங்கள்
health-screen-ignore-for-this-book = இந்தப் புத்தகத்துக்குப் புறக்கணி
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = மீண்டும் காட்டு
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = செயல்தவிர்
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · இரண்டு புத்தகங்களிலும் உள்ளது. வைத்திருக்க வேண்டிய கோப்பைத் தேர்வுசெய்யவும்.
health-screen-files = கோப்புகள்
health-screen-the-kept-book-gets = வைத்திருக்கும் புத்தகம் பெறுபவை
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = மற்ற புத்தகங்களின் வாசிப்புத் தரவு வராது: அவற்றின் கோப்புகள் மட்டும்.
health-screen-status-progress-rating-review-kept = வைத்திருக்கும் புத்தகத்தின் நிலை, முன்னேற்றம், மதிப்பீடு, மதிப்புரை ஆகியவை அப்படியே இருக்கின்றன.
health-screen-compaction-frees-files-removed-book = அமைப்புகள் › நூலகங்கள் என்பதில் இடத்தை விடுவி என்பதை நீங்கள் கிளிக் செய்யும்போது, அகற்றப்பட்ட புத்தகத்தின் கோப்புகள் வட்டிலிருந்து நீங்கும்.
health-screen-cancel = ரத்துசெய்
health-screen-merge = ஒருங்கிணை
health-screen-nothing-to-change = மாற்ற எதுவுமில்லை.
health-screen-skip-all = அனைத்தையும் தவிர்
health-screen-not-duplicates = இரட்டைப் பதிவுகள் அல்ல
health-screen-merge-2 = நகல்களை ஒருங்கிணை…
health-screen-keep-this-book = இந்தப் புத்தகத்தை வைத்திரு

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = விவரங்களைச் சேமிக்கிறது
health-fetch-review-details = விவரங்களை மதிப்பாய்வுசெய்
health-fetch-stop = நிறுத்து
health-fetch-review-the-missing-details = இல்லாத விவரங்களை மதிப்பாய்வுசெய்

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = “{ $title }”-இன் நகல்கள் ஒருங்கிணைக்கப்பட்டன.
health-rules-saved-changes = { $count ->
    [one] 1 மாற்றம் சேமிக்கப்பட்டது.
   *[other] { $count } மாற்றங்கள் சேமிக்கப்பட்டன.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] 1 புத்தகம் சேர்க்கப்பட்டது.
   *[other] { $books } புத்தகங்கள் சேர்க்கப்பட்டன.
}
health-rules-added-files = { $files ->
    [one] 1 கோப்பு அதன் புத்தகத்தில் சேர்க்கப்பட்டது.
   *[other] { $files } கோப்புகள் அவற்றின் புத்தகங்களில் சேர்க்கப்பட்டன.
}
health-rules-added-books-and-files = { $books ->
    [one] 1 புத்தகம் சேர்க்கப்பட்டது
   *[other] { $books } புத்தகங்கள் சேர்க்கப்பட்டன
}, { $files ->
    [one] 1 கோப்பு அதன் புத்தகத்தில் சேர்க்கப்பட்டது
   *[other] { $files } கோப்புகள் அவற்றின் புத்தகங்களில் சேர்க்கப்பட்டன
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = தற்போது படிப்பது · { $percent }%
health-rules-duplicates-first = இந்தப் புத்தகங்கள் ஒரே புத்தகம் போல் தோன்றுகின்றன. அவற்றை ஒரே புத்தகமாக ஒருங்கிணைக்கவும், அல்லது இரட்டைப் பதிவுகள் அல்ல எனக் குறிக்கவும். { $total } குழுக்களில் முதல் { $shown } காட்டப்படுகின்றன.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] கணக்கில் கொள்ளப்படும் ஒரு புலத்தில் 1 புத்தகத்துக்கு மதிப்பு இல்லை.
   *[other] கணக்கில் கொள்ளப்படும் ஒரு புலத்தில் { $shown } புத்தகங்களுக்கு மதிப்பு இல்லை.
}
health-rules-findings = { $count ->
    [one] 1 கண்டுபிடிப்பு.
   *[other] { $shown } கண்டுபிடிப்புகள்.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = புறக்கணிக்கப்பட்டவை: { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = புறக்கணிக்கப்பட்ட { $shown }-ஐக் காட்டு
health-rules-no-taller-covers = { $count ->
    [one] 1 புத்தகத்துக்கு உயரமான அட்டைப்படம் இல்லை.
   *[other] { $shown } புத்தகங்களுக்கு உயரமான அட்டைப்படம் இல்லை.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = முதல் { $shown } காட்டப்படுகின்றன.
health-rules-save-changes = { $count ->
    [one] 1 மாற்றத்தைச் சேமி
   *[other] { $count } மாற்றங்களைச் சேமி
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = { $count } நகல்களை ஒருங்கிணை
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. வைத்திருக்க வேண்டிய புத்தகத்தைத் தேர்வுசெய்யவும். அது { $others ->
    [one] மற்ற புத்தகத்தின் கோப்புகளையும் வாசிப்புத் தரவையும் பெறும், மற்ற புத்தகம் அகற்றப்படும்
   *[other] மற்ற புத்தகங்களின் கோப்புகளையும் வாசிப்புத் தரவையும் பெறும், மற்ற புத்தகங்கள் அகற்றப்படும்
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 வாசிப்பு
   *[other] { $count } வாசிப்புகள்
}
health-rules-highlights-count = { $count ->
    [one] 1 ஹைலைட் அல்லது குறிப்பு
   *[other] { $count } ஹைலைட்டுகளும் குறிப்புகளும்
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · { $date } அன்று சேர்க்கப்பட்டது
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 புத்தகம் உங்களிடம் உள்ள ஒரு புத்தகம் போல் தோன்றுகிறது
   *[other] { $count } புத்தகங்கள் உங்களிடம் உள்ள புத்தகங்கள் போல் தோன்றுகின்றன
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] வேறு 1 புத்தகம் சேர்க்கப்பட்டது. { $each }
   *[other] வேறு { $count } புத்தகங்கள் சேர்க்கப்பட்டன. { $each }
}
health-rules-review-summary = சேர்க்க { $adds } · தவிர்க்க { $skips }
health-rules-add-files = { $count ->
    [one] 1 கோப்பைச் சேர்
   *[other] { $count } கோப்புகளைச் சேர்
}
health-rules-match-format = · { $format } · உங்களிடம் உள்ள ஒரு புத்தகம் போல் தோன்றுகிறது:
health-rules-match-authors = { $authors } எழுதியது
health-rules-match-line = { $formats } · { $date } அன்று சேர்க்கப்பட்டது
health-rules-add-note = அந்தப் புத்தகத்தில் ஏற்கெனவே ஒரு { $format } உள்ளது, எனவே இந்தக் கோப்பை அதில் சேர்க்க முடியாது.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = இல்லாத விவரங்களைப் பெறுகிறது · { $count ->
    [one] 1 புத்தகத்தில்
   *[other] { $total } புத்தகங்களில்
} { $done }
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $looked ->
    [one] 1 புத்தகத்தில்
   *[other] { $looked_shown } புத்தகங்களில்
} { $books }-க்கு { $fields ->
    [one] 1 இல்லாத விவரம் கண்டுபிடிக்கப்பட்டது
   *[other] { $fields_shown } இல்லாத விவரங்கள் கண்டுபிடிக்கப்பட்டன
}
health-fetch-kept-not-found = எந்த மூலத்துக்கும் { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
} தெரியவில்லை.
health-fetch-kept-no-values = { $count ->
    [one] 1 புத்தகத்தின்
   *[other] { $shown } புத்தகங்களின்
} இல்லாத புலங்களுக்கான மதிப்புகள் எந்த மூலத்திலும் இல்லை.
health-fetch-kept-failed = { $count ->
    [one] 1 புத்தகத்துக்கு
   *[other] { $shown } புத்தகங்களுக்கு
} மூலங்கள் பதிலளிக்கவில்லை.
health-fetch-none = { $count ->
    [one] இந்தப் புத்தகத்தின் இல்லாத விவரங்கள் எந்த மூலத்திலும் இல்லை.
   *[other] இந்த { $shown } புத்தகங்களின் இல்லாத விவரங்கள் எந்த மூலத்திலும் இல்லை.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] இந்தப் புத்தகத்துக்கு மூலங்கள் பதிலளிக்கவில்லை.
   *[other] இந்த { $shown } புத்தகங்களுக்கு மூலங்கள் பதிலளிக்கவில்லை.
}
health-fetch-review-subtitle = { $books ->
    [one] 1 புத்தகத்துக்கு
   *[other] { $books_shown } புத்தகங்களுக்கு
} { $fields ->
    [one] 1 இல்லாத விவரம்
   *[other] { $fields_shown } இல்லாத விவரங்கள்
} · புத்தகங்களில் மதிப்பு இல்லாத புலங்கள் மட்டும். நீங்கள் சேமிக்கும் வரை எதுவும் மாறாது.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = உயரம் { $height } பிக்சல்களுக்குக் குறைவு: சீரமைப்பு இதைச் சிறிய அட்டைப்படம் என்பதன் கீழ் பட்டியலிடுகிறது.
health-fetch-ticked = { $count ->
    [one] 1 விவரத்தில்
   *[other] { $all } விவரங்களில்
} { $ticked } குறியிடப்பட்டது
health-fetch-save-count = { $count ->
    [one] 1 விவரத்தைச் சேமி
   *[other] { $shown } விவரங்களைச் சேமி
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] 1 விவரம் சேமிக்கப்பட்டது.
   *[other] { $shown } விவரங்கள் சேமிக்கப்பட்டன.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } பெறுதலுக்குப் பிறகு 1 புலம் ஒரு மதிப்பைப் பெற்றது, அது அந்த மதிப்பை வைத்திருக்கிறது.
   *[other] { $saved } பெறுதலுக்குப் பிறகு { $shown } புலங்கள் ஒரு மதிப்பைப் பெற்றன, அவை அந்த மதிப்பை வைத்திருக்கின்றன.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = நூலகத்தின் கோப்புகளைப் படிக்கிறது: { $left } மீதம்.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 கோப்பு இன்னும் படிக்கப்படவில்லை. { $name }-இல் இந்தப் பேனல் திறக்கும் வரை சோதனைகள் அதை விலக்குகின்றன.
   *[other] { $shown } கோப்புகள் இன்னும் படிக்கப்படவில்லை. { $name }-இல் இந்தப் பேனல் திறக்கும் வரை சோதனைகள் அவற்றை விலக்குகின்றன.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 கோப்பு இன்னும் படிக்கப்படவில்லை. சோதனைகள் அதை விலக்குகின்றன.
   *[other] { $shown } கோப்புகள் இன்னும் படிக்கப்படவில்லை. சோதனைகள் அவற்றை விலக்குகின்றன.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $count } புத்தகங்கள்
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = “{ $title }”-இலிருந்து
