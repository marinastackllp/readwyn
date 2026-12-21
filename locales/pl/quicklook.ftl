## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 słowo
    [few] { $shown } słowa
    [many] { $shown } słów
   *[other] { $shown } słowa
}
quicklook-about-words = Około { $shown } słów
quicklook-pages = { $count ->
    [one] 1 strona
    [few] { $shown } strony
    [many] { $shown } stron
   *[other] { $shown } strony
}
# The names of the rows of the details.
quicklook-format = Format
quicklook-length = Objętość
quicklook-language = Język
quicklook-publisher = Wydawca
