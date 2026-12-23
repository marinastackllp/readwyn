quicklook-words = { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}
quicklook-about-words = Aprox. { $shown } palabras
quicklook-pages = { $count ->
    [one] 1 página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
quicklook-format = Formato
quicklook-length = Extensión
quicklook-language = Idioma
quicklook-publisher = Editorial
