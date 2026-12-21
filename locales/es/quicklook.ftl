## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}
quicklook-about-words = Aprox. { $shown } palabras
quicklook-pages = { $count ->
    [one] 1 página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
# The names of the rows of the details.
quicklook-format = Formato
quicklook-length = Extensión
quicklook-language = Idioma
quicklook-publisher = Editorial
