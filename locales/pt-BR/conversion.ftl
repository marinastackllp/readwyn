## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = o arquivo está danificado ou não é um livro completo
conversion-converter-failed = o conversor falhou neste arquivo
conversion-damaged = o arquivo está danificado
conversion-drm = o arquivo tem DRM
conversion-unsupported = o conversor não converte este tipo de arquivo
# A reason that a newer version of the app recorded.
conversion-other = o arquivo não foi convertido
conversion-note-kf8-part-left-out = a parte KF8 do arquivo não foi convertida: a parte MOBI 6 foi usada
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } é grande demais: o texto depois do limite foi deixado de fora
conversion-note-document-too-complex = { $document } é complexo demais: o texto depois do limite foi deixado de fora
conversion-note-book-too-complex = o livro é complexo demais: o texto de { $document } depois do limite foi deixado de fora
conversion-note-links-left-out = alguns links da página { $page } foram deixados de fora
conversion-note-image-left-out = uma imagem da página { $page } não foi convertida
conversion-note-images-over-limit = { $count ->
    [one] { $count } imagem passou do limite e não foi convertida
    [many] { $count } de imagens passaram do limite e não foram convertidas
   *[other] { $count } imagens passaram do limite e não foram convertidas
}
# A note that a newer version of the app recorded.
conversion-note-other = uma parte do livro não foi convertida
