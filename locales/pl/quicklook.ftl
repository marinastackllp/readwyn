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
quicklook-format = Format
quicklook-length = Objętość
quicklook-language = Język
quicklook-publisher = Wydawca
