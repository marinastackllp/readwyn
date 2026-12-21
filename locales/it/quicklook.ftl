## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}
quicklook-about-words = Circa { $shown } parole
quicklook-pages = { $count ->
    [one] 1 pagina
    [many] { $shown } di pagine
   *[other] { $shown } pagine
}
# The names of the rows of the details.
quicklook-format = Formato
quicklook-length = Lunghezza
quicklook-language = Lingua
quicklook-publisher = Editore
