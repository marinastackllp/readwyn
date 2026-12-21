## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
   *[other] { $shown } 字
}
quicklook-about-words = 大約 { $shown } 字
quicklook-pages = { $count ->
   *[other] { $shown } 頁
}
# The names of the rows of the details.
quicklook-format = 格式
quicklook-length = 長度
quicklook-language = 語言
quicklook-publisher = 出版社
