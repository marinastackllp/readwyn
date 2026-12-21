## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = het bestand is beschadigd, of het is geen volledig boek
conversion-converter-failed = de converter kon dit bestand niet verwerken
conversion-damaged = het bestand is beschadigd
conversion-drm = het bestand heeft DRM
conversion-unsupported = de converter converteert dit soort bestand niet
# A reason that a newer version of the app recorded.
conversion-other = het bestand is niet geconverteerd
conversion-note-kf8-part-left-out = het KF8-deel van het bestand is niet geconverteerd: het MOBI 6-deel is gebruikt
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } is te groot: de tekst na de limiet is weggelaten
conversion-note-document-too-complex = { $document } is te complex: de tekst na de limiet is weggelaten
conversion-note-book-too-complex = het boek is te complex: de tekst van { $document } na de limiet is weggelaten
conversion-note-links-left-out = sommige links van pagina { $page } zijn weggelaten
conversion-note-image-left-out = een afbeelding van pagina { $page } is niet geconverteerd
conversion-note-images-over-limit = { $count ->
    [one] { $count } afbeelding ging over de limiet en is niet geconverteerd
   *[other] { $count } afbeeldingen gingen over de limiet en zijn niet geconverteerd
}
# A note that a newer version of the app recorded.
conversion-note-other = een deel van het boek is niet geconverteerd
