## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = il file è danneggiato o non è un libro completo
conversion-converter-failed = il convertitore non è riuscito a elaborare questo file
conversion-damaged = il file è danneggiato
conversion-drm = il file ha il DRM
conversion-unsupported = il convertitore non converte questo tipo di file
# A reason that a newer version of the app recorded.
conversion-other = il file non è stato convertito
conversion-note-kf8-part-left-out = la parte KF8 del file non è stata convertita: è stata usata la parte MOBI 6
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } è troppo grande: il testo oltre il limite è escluso
conversion-note-document-too-complex = { $document } è troppo complesso: il testo oltre il limite è escluso
conversion-note-book-too-complex = il libro è troppo complesso: il testo di { $document } oltre il limite è escluso
conversion-note-links-left-out = alcuni link della pagina { $page } sono stati esclusi
conversion-note-image-left-out = un’immagine della pagina { $page } non è stata convertita
conversion-note-images-over-limit = { $count ->
    [one] { $count } immagine superava il limite e non è stata convertita
    [many] { $count } di immagini superavano il limite e non sono state convertite
   *[other] { $count } immagini superavano il limite e non sono state convertite
}
# A note that a newer version of the app recorded.
conversion-note-other = una parte del libro non è stata convertita
