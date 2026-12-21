## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] { $shown } mot
    [many] { $shown } mots
   *[other] { $shown } mots
}
quicklook-about-words = Environ { $shown } mots
quicklook-pages = { $count ->
    [one] { $shown } page
    [many] { $shown } pages
   *[other] { $shown } pages
}
# The names of the rows of the details.
quicklook-format = Format
quicklook-length = Longueur
quicklook-language = Langue
quicklook-publisher = Éditeur
