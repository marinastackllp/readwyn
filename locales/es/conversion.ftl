## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = el archivo está dañado o no es un libro completo
conversion-converter-failed = el conversor falló con este archivo
conversion-damaged = el archivo está dañado
conversion-drm = el archivo tiene DRM
conversion-unsupported = el conversor no convierte este tipo de archivo
# A reason that a newer version of the app recorded.
conversion-other = el archivo no se convirtió
conversion-note-kf8-part-left-out = la parte KF8 del archivo no se convirtió: se usó la parte MOBI 6
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } es demasiado grande: se omitió su texto después del límite
conversion-note-document-too-complex = { $document } es demasiado complejo: se omitió su texto después del límite
conversion-note-book-too-complex = el libro es demasiado complejo: se omitió el texto de { $document } después del límite
conversion-note-links-left-out = se omitieron algunos enlaces de la página { $page }
conversion-note-image-left-out = una imagen de la página { $page } no se convirtió
conversion-note-images-over-limit = { $count ->
    [one] { $count } imagen superó el límite y no se convirtió
    [many] { $count } de imágenes superaron el límite y no se convirtieron
   *[other] { $count } imágenes superaron el límite y no se convirtieron
}
# A note that a newer version of the app recorded.
conversion-note-other = una parte del libro no se convirtió
