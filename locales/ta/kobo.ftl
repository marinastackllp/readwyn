## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] Kobo இன்னும் { $files } என்ற புத்தகத்தைச் சேர்க்கிறது; Kobo-ஐ வெளியேற்றி, சேர்த்து முடிக்க விட்டு, மீண்டும் இணைக்கவும்
   *[other] Kobo இன்னும் { $count } புத்தகங்களைச் சேர்க்கிறது ({ $files }); Kobo-ஐ வெளியேற்றி, சேர்த்து முடிக்க விட்டு, மீண்டும் இணைக்கவும்
}
kobo-still-adding-highlights-files = { $count ->
    [one] Kobo இன்னும் { $files } என்ற புத்தகத்தைச் சேர்க்கிறது; அடுத்த ஒத்திசைவில் ஹைலைட்டுகள் எழுதப்படும்
   *[other] Kobo இன்னும் { $count } புத்தகங்களைச் சேர்க்கிறது ({ $files }); அடுத்த ஒத்திசைவில் ஹைலைட்டுகள் எழுதப்படும்
}
kobo-card-not-mounted = கார்டு மவுண்ட் செய்யப்படவில்லை
kobo-book-not-on-device = புத்தகக் கோப்பு சாதனத்தில் இல்லை
kobo-not-opened = Kobo இன்னும் புத்தகத்தைத் திறக்கவில்லை, அதனால் அதன் அத்தியாயங்கள் Kobo-இன் தரவுத்தளத்தில் இல்லை
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } ஒரு கோப்புறை அல்ல; { -brand-name } இந்தச் சாதனத் தரவுத்தளத்தைத் திறக்காது
kobo-not-a-file-open = { $path } ஒரு கோப்பு அல்ல; { -brand-name } இந்தச் சாதனத் தரவுத்தளத்தைத் திறக்காது
kobo-not-a-file-write = { $path } ஒரு கோப்பு அல்ல; { -brand-name } இந்தச் சாதனத்தில் எழுதாது
kobo-too-large-write = { $path } { $size } MB-ஐவிடப் பெரியது; { -brand-name } இந்தச் சாதனத்தில் எழுதாது
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name }-ஆல் சாதனத் தரவுத்தளத்தைப் படிக்க முடியாது
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = { -brand-name } படிக்கக்கூடிய புத்தகங்களின் அட்டவணை எதுவும் சாதனத் தரவுத்தளத்தில் இல்லை; { -brand-name } அதைத் திறக்காது
kobo-linked-file-open = சாதனத்தில் { $path }-க்கு வேறொரு பெயர் உள்ளது; { -brand-name } இந்தச் சாதனத் தரவுத்தளத்தைத் திறக்காது
# The check of the pages of the device database fails before a write.
kobo-damaged-write = சாதனத் தரவுத்தளம் சேதமடைந்துள்ளது; { -brand-name } இந்தச் சாதனத்தில் எழுதாது
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = இந்தக் காப்புப்பிரதியின் தரவுத்தளம் சேதமடைந்துள்ளது; { -brand-name } அதை Kobo-இல் மீட்டமைக்காது
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = இந்த Kobo-இன் தரவுத்தளத்தில் தரவுத்தளப் பதிப்பு இல்லை, அதனால் { -brand-name } அதில் எதையும் எழுதாது.
kobo-layout-too-old = இந்த Kobo-இன் ஃபர்ம்வேர் 3.19-ஐ விடப் பழையது (தரவுத்தளப் பதிப்பு { $version }), அதனால் { -brand-name } அதன் தரவுத்தளத்தில் எதையும் எழுதாது. Kobo-ஐப் புதுப்பிக்கவும்.
kobo-layout-too-new = இந்த Kobo-இன் தரவுத்தளம் (தரவுத்தளப் பதிப்பு { $version }) { -brand-name }-க்குத் தெரியாது, அதனால் அது அதில் எதையும் எழுதாது. { -brand-name }-ஐப் புதுப்பிக்கவும்.
kobo-layout-table = இந்த Kobo-இன் தரவுத்தளத்தில் (தரவுத்தளப் பதிப்பு { $version }) உள்ள { $table } அட்டவணை { -brand-name }-க்குத் தெரியாது, அதனால் அது அந்தத் தரவுத்தளத்தில் எதையும் எழுதாது. { -brand-name }-ஐப் புதுப்பிக்கவும்.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = இந்த Kobo படித்த நேரத்தை வைத்திருப்பதில்லை: அதன் தரவுத்தளம் ஃபர்ம்வேர் 3.19-இலிருந்து வருகிறது, அது அந்த நெடுவரிசையை விலக்கியது.
kobo-lacks-colours = இந்த Kobo ஃபர்ம்வேர் ஹைலைட்டின் நிறத்தை வைத்திருப்பதில்லை. ஹைலைட்டுகள் மஞ்சள் நிறத்தில் வருகின்றன, { -brand-name }-இல் அமைத்த நிறம் அப்படியே இருக்கிறது.
kobo-lacks-words = 4.3-ஐ விடப் பழைய Kobo ஃபர்ம்வேரில் என் சொற்கள் இல்லை.
kobo-lacks-collections = இந்த Kobo-இன் தரவுத்தளத்தில் தொகுப்புகள் இல்லை.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = “{ $name }” தொகுப்பை Kobo தனக்கென வைத்திருக்கிறது, அதனால் { -brand-name } அதை எழுதாது.
