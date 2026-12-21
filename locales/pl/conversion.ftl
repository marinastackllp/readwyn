## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = plik jest uszkodzony albo nie zawiera całej książki
conversion-converter-failed = konwersja tego pliku nie powiodła się
conversion-damaged = plik jest uszkodzony
conversion-drm = plik ma zabezpieczenie DRM
conversion-unsupported = konwerter nie konwertuje tego rodzaju plików
# A reason that a newer version of the app recorded.
conversion-other = nie udało się przekonwertować pliku
conversion-note-kf8-part-left-out = nie udało się przekonwertować części KF8 pliku: użyto części MOBI 6
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = dokument { $document } jest za duży: tekst po przekroczeniu limitu pominięto
conversion-note-document-too-complex = dokument { $document } jest zbyt złożony: tekst po przekroczeniu limitu pominięto
conversion-note-book-too-complex = książka jest zbyt złożona: tekst dokumentu { $document } po przekroczeniu limitu pominięto
conversion-note-links-left-out = pominięto niektóre linki ze strony { $page }
conversion-note-image-left-out = nie udało się przekonwertować obrazu ze strony { $page }
conversion-note-images-over-limit = { $count ->
    [one] { $count } obraz przekroczył limit i nie został przekonwertowany
    [few] { $count } obrazy przekroczyły limit i nie zostały przekonwertowane
    [many] { $count } obrazów przekroczyło limit i nie zostało przekonwertowanych
   *[other] { $count } obrazu przekroczyło limit i nie zostało przekonwertowanych
}
# A note that a newer version of the app recorded.
conversion-note-other = nie udało się przekonwertować części książki
