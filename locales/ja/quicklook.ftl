## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
   *[other] { $shown }語
}
quicklook-about-words = 約{ $shown }語
quicklook-pages = { $count ->
   *[other] { $shown }ページ
}
# The names of the rows of the details.
quicklook-format = 形式
quicklook-length = 長さ
quicklook-language = 言語
quicklook-publisher = 出版社
