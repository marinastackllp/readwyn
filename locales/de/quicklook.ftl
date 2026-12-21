## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 Wort
   *[other] { $shown } Wörter
}
quicklook-about-words = Etwa { $shown } Wörter
quicklook-pages = { $count ->
    [one] 1 Seite
   *[other] { $shown } Seiten
}
# The names of the rows of the details.
quicklook-format = Format
quicklook-length = Umfang
quicklook-language = Sprache
quicklook-publisher = Verlag
