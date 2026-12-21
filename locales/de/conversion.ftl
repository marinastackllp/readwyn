## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = die Datei ist beschädigt oder kein vollständiges Buch
conversion-converter-failed = der Konverter ist bei dieser Datei fehlgeschlagen
conversion-damaged = die Datei ist beschädigt
conversion-drm = die Datei hat DRM
conversion-unsupported = der Konverter konvertiert diese Art von Datei nicht
# A reason that a newer version of the app recorded.
conversion-other = die Datei wurde nicht konvertiert
conversion-note-kf8-part-left-out = der KF8-Teil der Datei wurde nicht konvertiert: Der MOBI-6-Teil wurde verwendet
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } ist zu groß: Der Text nach der Grenze ist ausgelassen
conversion-note-document-too-complex = { $document } ist zu komplex: Der Text nach der Grenze ist ausgelassen
conversion-note-book-too-complex = das Buch ist zu komplex: Der Text von { $document } nach der Grenze ist ausgelassen
conversion-note-links-left-out = einige Links von Seite { $page } wurden ausgelassen
conversion-note-image-left-out = ein Bild von Seite { $page } wurde nicht konvertiert
conversion-note-images-over-limit = { $count ->
    [one] { $count } Bild lag über der Grenze und wurde nicht konvertiert
   *[other] { $count } Bilder lagen über der Grenze und wurden nicht konvertiert
}
# A note that a newer version of the app recorded.
conversion-note-other = ein Teil des Buchs wurde nicht konvertiert
