## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = Het EPUB-bestand heeft geen META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml noemt geen pakketbestand.
formats-epub-package-missing = Het pakketbestand { $path } staat niet in het EPUB-bestand.
formats-epub-manifest-missing = Het manifest vermeldt { $name }, maar dat staat niet in het EPUB-bestand.
formats-epub-not-in-manifest = Het EPUB-bestand bevat { $name }, maar het manifest vermeldt dat niet.
formats-epub-link-missing = Een link in de inhoudsopgave verwijst naar { $target }, maar dat staat niet in het EPUB-bestand.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] En nog 1 probleem.
   *[other] En nog { $shown } problemen.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Dit bestand is geen lettertype. { -brand-name } leest TrueType- en OpenType-lettertypen. Kies een lettertypebestand.
formats-font-damaged = Dit lettertypebestand is beschadigd. Kies een ander lettertypebestand.
formats-font-too-large = Dit lettertypebestand is te groot. Kies een kleiner lettertypebestand.
formats-font-no-latin = Dit lettertype heeft geen Latijnse letters, dus een boek kan het niet gebruiken.
formats-font-no-name = Dit lettertype heeft geen bruikbare naam.
