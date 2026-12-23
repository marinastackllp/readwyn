## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): { $format } வடிவம் ஆதரிக்கப்படவில்லை, அதனால் தவிர்க்கப்பட்டது
importer-file-outside = { $title } ({ $id }): { $path } கோப்பு calibre நூலகத்துக்கு வெளியே உள்ளது, அதனால் தவிர்க்கப்பட்டது
importer-file-missing = { $title } ({ $id }): { $path } கோப்பு இல்லை
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): { $file } கோப்பு தவிர்க்கப்பட்டது: புத்தகம் தன் வடிவத்தின் ஒரே கோப்பாக { $kept }-ஐ வைத்திருக்கிறது
importer-file-repeated = { $title } ({ $id }): { $path } கோப்பும் புத்தகத்தின் மற்றொரு வடிவத்தின் கோப்பும் ஒன்றே, அதனால் தவிர்க்கப்பட்டது
importer-file-not-a-book = { $title } ({ $id }): { $path } கோப்பு ஒரு { $format } புத்தகம் அல்ல, அதனால் தவிர்க்கப்பட்டது
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg ஒரு படம் அல்ல
    [too-large] { $title } ({ $id }): cover.jpg { $size } MB-ஐ விடப் பெரியது, அதனால் தவிர்க்கப்பட்டது
    [outside] { $title } ({ $id }): cover.jpg calibre நூலகத்துக்கு வெளியே உள்ளது, அதனால் தவிர்க்கப்பட்டது
    [not-a-file] { $title } ({ $id }): cover.jpg ஒரு கோப்பு அல்ல, அதனால் தவிர்க்கப்பட்டது
   *[missing] { $title } ({ $id }): cover.jpg இல்லை
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): பல பிரத்தியேக அலமாரிகள் { $shelves }; { $kept } வைத்திருக்கப்பட்டது
importer-review-skipped = { $title } ({ $id }): Goodreads மதிப்புரை { $size } MB-ஐ விடப் பெரியது, அதனால் தவிர்க்கப்பட்டது
importer-description-cut = { $title } ({ $id }): விளக்கம் { $size } MB-ஐ விட நீளமானது, அதனால் வெட்டப்பட்டது
importer-description-skipped = { $title } ({ $id }): விளக்கத்தைப் படிக்க முடியவில்லை, அதனால் தவிர்க்கப்பட்டது
importer-column-value-skipped = { $title } ({ $id }): { $column } தனிப்பயன் நெடுவரிசையின் மதிப்பு மிகப் பெரியது, அதனால் தவிர்க்கப்பட்டது
importer-shelves-cut = { $title } ({ $id }): புத்தகம் { $count } Goodreads அலமாரிகளில் உள்ளது, முதல் { $kept } அலமாரிகளை மட்டும் வைத்திருக்கிறது
importer-book-number-changed = { $title } ({ $id }): calibre-இல் உள்ள எண் வரம்புக்கு வெளியே உள்ளது, அதனால் புத்தகத்துக்கு { $number } என்ற எண் வழங்கப்படுகிறது
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): புத்தகம் பற்றிய மேலும் 1 எச்சரிக்கை காட்டப்படவில்லை
   *[other] { $title } ({ $id }): புத்தகம் பற்றிய மேலும் { $count } எச்சரிக்கைகள் காட்டப்படவில்லை
}
importer-table-skipped = calibre தரவுத்தளத்தின் { $table } அட்டவணையைப் படிக்க முடியாது; அது இல்லாமல் இறக்குமதி தொடர்கிறது
importer-column-skipped = calibre தரவுத்தளத்தின் { $column } தனிப்பயன் நெடுவரிசையைப் படிக்க முடியாது; அது இல்லாமல் இறக்குமதி தொடர்கிறது
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = calibre தரவுத்தளத்தின் { $table } அட்டவணையில் உள்ள { $column } நெடுவரிசை தன் மதிப்புகளைக் கணக்கிடுகிறது; அது இல்லாமல் இறக்குமதி தொடர்கிறது
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = calibre ஒரு மாற்றத்தின் நடுவில் நின்றுவிட்டதால், calibre நூலகம் படிக்கப்படவில்லை. நூலகத்தை calibre-இல் திறந்துவிட்டு, மீண்டும் முயலவும்.
