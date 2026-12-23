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
quicklook-format = Format
quicklook-length = Longueur
quicklook-language = Langue
quicklook-publisher = Éditeur
