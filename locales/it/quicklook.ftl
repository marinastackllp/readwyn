quicklook-words = { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}
quicklook-about-words = Circa { $shown } parole
quicklook-pages = { $count ->
    [one] 1 pagina
    [many] { $shown } di pagine
   *[other] { $shown } pagine
}
quicklook-format = Formato
quicklook-length = Lunghezza
quicklook-language = Lingua
quicklook-publisher = Editore
