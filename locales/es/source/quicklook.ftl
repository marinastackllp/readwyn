## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 word
   *[other] { $shown } words
}
quicklook-about-words = About { $shown } words
quicklook-pages = { $count ->
    [one] 1 page
   *[other] { $shown } pages
}
# The names of the rows of the details.
quicklook-format = Format
quicklook-length = Length
quicklook-language = Language
quicklook-publisher = Publisher
