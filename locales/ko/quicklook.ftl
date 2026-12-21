## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
   *[other] { $shown }단어
}
quicklook-about-words = 약 { $shown }단어
quicklook-pages = { $count ->
   *[other] { $shown }페이지
}
# The names of the rows of the details.
quicklook-format = 형식
quicklook-length = 길이
quicklook-language = 언어
quicklook-publisher = 출판사
