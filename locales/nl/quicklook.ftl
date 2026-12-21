## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 woord
   *[other] { $shown } woorden
}
quicklook-about-words = Ongeveer { $shown } woorden
quicklook-pages = { $count ->
    [one] 1 pagina
   *[other] { $shown } pagina’s
}
# The names of the rows of the details.
quicklook-format = Formaat
quicklook-length = Lengte
quicklook-language = Taal
quicklook-publisher = Uitgever
