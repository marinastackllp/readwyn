quicklook-words = { $count ->
    [one] 1 word
   *[other] { $shown } words
}
quicklook-about-words = About { $shown } words
quicklook-pages = { $count ->
    [one] 1 page
   *[other] { $shown } pages
}
quicklook-format = Format
quicklook-length = Length
quicklook-language = Language
quicklook-publisher = Publisher
