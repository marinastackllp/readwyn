## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 புத்தகம்
   *[other] { $shown } புத்தகங்கள்
}
omnibus-pages = { $count ->
    [one] 1 பக்கம்
   *[other] { $shown } பக்கங்கள்
}
omnibus-more-actions = கூடுதல் செயல்கள்
omnibus-cancel = ரத்துசெய்

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = ஒரே புத்தகமாக ஒன்றிணை…
omnibus-merge-line = { $books } ஒன்றிணைந்த புதிய புத்தகம்
omnibus-merge-needs-epub = ஒவ்வொரு புத்தகத்துக்கும் EPUB தேவை
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = இரண்டு அல்லது அதற்கு மேற்பட்ட புத்தகங்களைத் தேர்ந்தெடுக்கவும்
# The status while the app reads the books.
omnibus-reading-books = புத்தகங்களைப் படிக்கிறது
omnibus-merge-title = ஒரே புத்தகமாக ஒன்றிணை
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } மற்றும் { $others ->
    [one] வேறு 1 ஆசிரியர்
   *[other] வேறு { $others } ஆசிரியர்கள்
}
omnibus-books-in-order = புத்தகங்கள், வரிசைப்படி
omnibus-move-up = மேலே நகர்த்து
omnibus-move-down = கீழே நகர்த்து
omnibus-title = தலைப்பு
omnibus-authors = ஆசிரியர்கள்
omnibus-add-author = ஆசிரியரைச் சேர்
omnibus-series = தொடர்
# The placeholder of the series.
omnibus-series-none = எதுவுமில்லை
omnibus-number = தொடரில் எண்
omnibus-change-cover = அட்டைப்படத்தை மாற்று
omnibus-no-cover = அட்டைப்படம் இல்லை
omnibus-cover-of = { $title }-இன் அட்டைப்படம்
omnibus-cover-pages = ஒவ்வொரு புத்தகத்தையும் அதன் அட்டைப்படத்துடன் தொடங்கு
omnibus-cover-pages-line = ஒவ்வொரு புத்தகமும் அதன் சொந்த அட்டைப் பக்கத்தில் தொடங்கும்.
omnibus-remove-books = ஒன்றிணைத்த புத்தகங்களை அகற்று
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = ஆன்: { $count } புத்தகங்களும் அவற்றின் ஹைலைட்டுகள், முன்னேற்றம் மற்றும் வாசிப்புகளுடன் அகற்றப்படும்.
omnibus-remove-books-off = ஆஃப்: { $count } புத்தகங்களும் அவற்றின் ஹைலைட்டுகள், முன்னேற்றம் மற்றும் வாசிப்புகளுடன் அப்படியே இருக்கின்றன.
omnibus-summary = புதிய புத்தகத்துக்கு, ஒவ்வொரு புத்தகத்துக்கும் ஒரு பொருளடக்கப் பதிவுடன் ஒரே EPUB கிடைக்கும்.
omnibus-summary-pages = புதிய புத்தகத்துக்கு, ஒவ்வொரு புத்தகத்துக்கும் ஒரு பொருளடக்கப் பதிவுடன் ஒரே EPUB கிடைக்கும். சுமார் { $pages }.
# The button: "Merge 3 books".
omnibus-merge = ஒன்றிணை: { $books }
omnibus-title-needed = புதிய புத்தகத்துக்குத் தலைப்பிடவும்.
omnibus-number-invalid = தொடரில் உள்ள எண் சரியான எண் அல்ல. ஓர் எண்ணை உள்ளிடவும், எடுத்துக்காட்டாக 2 அல்லது 2.5.
# The status while the app merges.
omnibus-merging = புத்தகங்களை ஒன்றிணைக்கிறது
omnibus-merged = { $books } “{ $title }” ஆக ஒன்றிணைக்கப்பட்டன.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = பொருளடக்கத்தைப் படிக்கிறது
omnibus-no-entry-to-split = இந்தப் புத்தகத்தில் பிரிப்பதற்கான பொருளடக்கப் பதிவு எதுவும் இல்லை.
omnibus-split-title = புத்தகங்களாகப் பிரி
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = புதிய புத்தகத்தைத் தொடங்கும் ஒவ்வொரு பதிவையும் குறியிடவும். புத்தகம் அடுத்த குறியிட்ட பதிவு வரை நீளும். ஒவ்வொரு புதிய புத்தகமும் இந்தப் புத்தகத்தின் ஆசிரியர்களைப் பெறும், அட்டைப்படம் எதையும் பெறாது.
# The placeholder of the title of a new book.
omnibus-part-title = புதிய புத்தகத்தின் தலைப்பு
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = புத்தகம் { $number } · ~{ $pages }
omnibus-before-entry = { $entry } குறியிட்ட முதல் பதிவுக்கு முன் வருகிறது: இது எந்தப் புதிய புத்தகத்திலும் இல்லை.
omnibus-before-text = குறியிட்ட முதல் பதிவுக்கு முந்தைய உரை எந்தப் புதிய புத்தகத்திலும் இல்லை.
omnibus-before-entries = குறியிட்ட முதல் பதிவுக்கு முந்தைய பதிவுகள் எந்தப் புதிய புத்தகத்திலும் இல்லை.
omnibus-remove-source = மூலப் புத்தகத்தை அகற்று
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = ஆன்: { $title } அதன் ஹைலைட்டுகள், முன்னேற்றம் மற்றும் வாசிப்புகளுடன் அகற்றப்படும்.
omnibus-remove-source-off = ஆஃப்: { $title } அதன் ஹைலைட்டுகள், முன்னேற்றம் மற்றும் வாசிப்புகளுடன் அப்படியே இருக்கிறது.
omnibus-new-books = { $count ->
    [one] 1 புதிய புத்தகம்.
   *[other] { $shown } புதிய புத்தகங்கள்.
}
omnibus-note-source-goes = மூலப் புத்தகம் அகற்றப்படும்.
omnibus-note-source-stays = மூலப் புத்தகம் மாறாது.
# The button: "Split into 3 books".
omnibus-split = பிரித்து உருவாக்கு: { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = புதிய புத்தகத்தைத் தொடங்க ஒரு பதிவைக் குறியிடவும்.
omnibus-part-title-needed = “{ $entry }”-இன் புத்தகத்துக்குத் தலைப்பிடவும்.
# The status while the app splits.
omnibus-splitting = புத்தகத்தைப் பிரிக்கிறது
omnibus-made = “{ $title }”-இலிருந்து உருவாக்கப்பட்டவை: { $books }.
