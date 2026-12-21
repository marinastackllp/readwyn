## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = le fichier est endommagé, ou ce n’est pas un livre complet
conversion-converter-failed = le convertisseur a échoué sur ce fichier
conversion-damaged = le fichier est endommagé
conversion-drm = le fichier est protégé par DRM
conversion-unsupported = le convertisseur ne convertit pas ce type de fichier
# A reason that a newer version of the app recorded.
conversion-other = le fichier n’a pas été converti
conversion-note-kf8-part-left-out = la partie KF8 du fichier n’a pas été convertie : la partie MOBI 6 a été utilisée
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } est trop volumineux : son texte au-delà de la limite est laissé de côté
conversion-note-document-too-complex = { $document } est trop complexe : son texte au-delà de la limite est laissé de côté
conversion-note-book-too-complex = le livre est trop complexe : le texte de { $document } au-delà de la limite est laissé de côté
conversion-note-links-left-out = certains liens de la page { $page } ont été laissés de côté
conversion-note-image-left-out = une image de la page { $page } n’a pas été convertie
conversion-note-images-over-limit = { $count ->
    [one] { $count } image dépassait la limite et n’a pas été convertie
    [many] { $count } d’images dépassaient la limite et n’ont pas été converties
   *[other] { $count } images dépassaient la limite et n’ont pas été converties
}
# A note that a newer version of the app recorded.
conversion-note-other = une partie du livre n’a pas été convertie
