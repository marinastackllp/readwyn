## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] { $shown } palavra
    [many] { $shown } de palavras
   *[other] { $shown } palavras
}
quicklook-about-words = Cerca de { $shown } palavras
quicklook-pages = { $count ->
    [one] { $shown } página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
# The names of the rows of the details.
quicklook-format = Formato
quicklook-length = Comprimento
quicklook-language = Idioma
quicklook-publisher = Editora
