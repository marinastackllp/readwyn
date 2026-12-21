## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = Plik EPUB nie zawiera pliku META-INF/container.xml.
formats-epub-no-package = Plik META-INF/container.xml nie wskazuje pliku pakietu.
formats-epub-package-missing = Pliku pakietu { $path } nie ma w pliku EPUB.
formats-epub-manifest-missing = Manifest wymienia plik { $name }, którego nie ma w pliku EPUB.
formats-epub-not-in-manifest = Plik EPUB zawiera plik { $name }, którego manifest nie wymienia.
formats-epub-link-missing = Link spisu treści prowadzi do miejsca { $target }, którego nie ma w pliku EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] I jeszcze 1 problem.
    [few] I jeszcze { $shown } problemy.
    [many] I jeszcze { $shown } problemów.
   *[other] I jeszcze { $shown } problemu.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = Ten plik nie jest czcionką. { -brand-name } odczytuje czcionki TrueType i OpenType. Wybierz plik czcionki.
formats-font-damaged = Ten plik czcionki jest uszkodzony. Wybierz inny plik czcionki.
formats-font-too-large = Ten plik czcionki jest za duży. Wybierz mniejszy plik czcionki.
formats-font-no-latin = Ta czcionka nie ma liter łacińskich, więc książka nie może jej użyć.
formats-font-no-name = Ta czcionka nie ma nazwy, której można użyć.
