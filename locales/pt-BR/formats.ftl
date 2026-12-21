## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = O EPUB não tem o arquivo META-INF/container.xml.
formats-epub-no-package = O arquivo META-INF/container.xml não indica nenhum arquivo de pacote.
formats-epub-package-missing = O arquivo de pacote { $path } não está no EPUB.
formats-epub-manifest-missing = O manifesto lista { $name }, que não está no EPUB.
formats-epub-not-in-manifest = O EPUB contém { $name }, que o manifesto não lista.
formats-epub-link-missing = Um link do sumário aponta para { $target }, que não está no EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] E mais { $shown } problema.
    [many] E mais { $shown } de problemas.
   *[other] E mais { $shown } problemas.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Este arquivo não é uma fonte. O { -brand-name } lê fontes TrueType e OpenType. Escolha um arquivo de fonte.
formats-font-damaged = Este arquivo de fonte está danificado. Escolha outro arquivo de fonte.
formats-font-too-large = Este arquivo de fonte é grande demais. Escolha um arquivo de fonte menor.
formats-font-no-latin = Esta fonte não tem letras latinas, então nenhum livro pode usá-⁠la.
formats-font-no-name = Esta fonte não tem um nome utilizável.
