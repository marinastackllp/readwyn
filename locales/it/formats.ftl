## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = Nel file EPUB manca META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml non indica alcun file del pacchetto.
formats-epub-package-missing = Il file del pacchetto { $path } non si trova nel file EPUB.
formats-epub-manifest-missing = Il manifest elenca { $name }, che non si trova nel file EPUB.
formats-epub-not-in-manifest = Il file EPUB contiene { $name }, che il manifest non elenca.
formats-epub-link-missing = Un link dell’indice punta a { $target }, che non si trova nel file EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] E 1 altro problema.
    [many] E altri { $shown } di problemi.
   *[other] E altri { $shown } problemi.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Questo file non è un font. { -brand-name } legge i font TrueType e OpenType. Scegli un file di font.
formats-font-damaged = Questo file di font è danneggiato. Scegli un altro file di font.
formats-font-too-large = Questo file di font è troppo grande. Scegli un file di font più piccolo.
formats-font-no-latin = Questo font non ha lettere latine, quindi un libro non può usarlo.
formats-font-no-name = Questo font non ha un nome utilizzabile.
