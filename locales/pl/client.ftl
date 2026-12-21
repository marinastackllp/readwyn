## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = Serwer { -brand-name } wymaga pakietu { -brand-name }.app: macOS uruchamia serwer z pakietu aplikacji.
client-server-did-not-start = Serwer { -brand-name } się nie uruchomił. Spróbuj ponownie.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = Urządzenie { $name } wysłało odpowiedź, której ta wersja aplikacji { -brand-name } nie może odczytać. Zaktualizuj aplikację { -brand-name } na obu urządzeniach.
client-server-did-not-stop = Nie udało się zatrzymać serwera { -brand-name }. Zakończ go w aplikacji Monitor aktywności.
client-server-switch-in-the-app = Włączaj i wyłączaj serwer { -brand-name } w aplikacji { -brand-name }: readwyn-cli nie przechowuje bibliotek.
client-choose-this-mac-for-server = { $system ->
    [mac] Wybierz „Ten Mac” w polu „Źródło bibliotek”, aby włączyć serwer { -brand-name }.
   *[other] Wybierz „Ten komputer” w polu „Źródło bibliotek”, aby włączyć serwer { -brand-name }.
}
client-libraries-held = { $system ->
    [mac] Inny proces blokuje biblioteki tego Maca.
   *[other] Inny proces blokuje biblioteki tego komputera.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Wpisz adres drugiego Maca.
   *[other] Wpisz adres drugiego komputera.
}
client-cant-reach = Nie można połączyć się z urządzeniem { $name }. Sprawdź, czy urządzenie { $name } jest włączone, a potem spróbuj ponownie.
client-cant-reach-address = Nie można połączyć się z adresem { $address }. Sprawdź, czy oba urządzenia są w tej samej sieci i czy serwer { -brand-name } jest tam włączony.
client-not-readwyn = Urządzenie pod adresem { $address } nie odpowiada tak jak serwer { -brand-name }. Sprawdź adres, a potem spróbuj ponownie.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: gniazdo należy do innego użytkownika
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = drugie urządzenie przestało odpowiadać
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Zmiana, która czeka na drugie urządzenie, pochodzi z nowszej wersji aplikacji { -brand-name }. Zaktualizuj aplikację { -brand-name }, aby wysłać tę zmianę i kolejne.
client-other-mac-unreachable = { $system ->
    [mac] Drugi Mac jest nieosiągalny. Sprawdź, czy jest włączony, a potem spróbuj ponownie.
   *[other] Drugi komputer jest nieosiągalny. Sprawdź, czy jest włączony, a potem spróbuj ponownie.
}
client-connect-first = { $system ->
    [mac] Najpierw połącz się z drugim Makiem.
   *[other] Najpierw połącz się z drugim komputerem.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] Na to odpowiada ten Mac, a nie Mac z bibliotekami. Spróbuj ponownie.
   *[other] Na to odpowiada ten komputer, a nie komputer z bibliotekami. Spróbuj ponownie.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Oczekiwanie, aż urządzenie { $name } zezwoli temu Macowi na połączenie.
   *[other] Oczekiwanie, aż urządzenie { $name } zezwoli temu komputerowi na połączenie.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] Znaleziono urządzenie { $name }. Najpierw musi ono poznać tego Maca.
   *[other] Znaleziono urządzenie { $name }. Najpierw musi ono poznać ten komputer.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = Urządzenie { $name } nie zezwala na { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] Urządzenie { $name } nie zezwala temu Macowi na połączenie.
   *[other] Urządzenie { $name } nie zezwala temu komputerowi na połączenie.
}
client-removed-this-mac = { $system ->
    [mac] Urządzenie { $name } usunęło tego Maca. Sparuj ponownie.
   *[other] Urządzenie { $name } usunęło ten komputer. Sparuj ponownie.
}
client-not-the-paired = { $system ->
    [mac] To nie jest urządzenie { $name }, z którym ten Mac jest sparowany.
   *[other] To nie jest urządzenie { $name }, z którym ten komputer jest sparowany.
}
client-not-the-asked = { $system ->
    [mac] To nie jest urządzenie { $name }, z którym ten Mac chciał się sparować. Sprawdź adres, a potem sparuj ponownie.
   *[other] To nie jest urządzenie { $name }, z którym ten komputer chciał się sparować. Sprawdź adres, a potem sparuj ponownie.
}
client-code-not-right = Kod jest nieprawidłowy. Sprawdź go na urządzeniu { $name }.
client-mac-paired = Mac jest sparowany.
client-forget-only-another-key = { $system ->
    [mac] Ten Mac może zapomnieć tylko urządzenie, które pokazało inny klucz.
   *[other] Ten komputer może zapomnieć tylko urządzenie, które pokazało inny klucz.
}
client-no-access-request-here = { $system ->
    [mac] Biblioteki tego Maca nie wymagają prośby o dostęp: ten Mac ma każdy poziom.
   *[other] Biblioteki tego komputera nie wymagają prośby o dostęp: ten komputer ma każdy poziom.
}
client-guest-needs-read = { $system ->
    [mac] Ten Mac ma poziom „Gość” na urządzeniu { $name }. To wymaga poziomu „Odczyt”.
   *[other] Ten komputer ma poziom „Gość” na urządzeniu { $name }. To wymaga poziomu „Odczyt”.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] Książki z tego Maca są zawsze dostępne.
   *[other] Książki z tego komputera są zawsze dostępne.
}
client-not-offline = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
client-book-not-open = Książka nie jest otwarta. Otwórz ją ponownie.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] Nie można przywrócić zakreślenia, dopóki drugi Mac jest poza zasięgiem. Spróbuj ponownie, gdy znów będzie dostępny.
   *[other] Nie można przywrócić zakreślenia, dopóki drugi komputer jest poza zasięgiem. Spróbuj ponownie, gdy znów będzie dostępny.
}
client-choose-calibre-folder = Wybierz folder biblioteki calibre.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder }: folder jest pusty
client-no-device = Nie podłączono żadnego urządzenia.
client-preview-out-of-date = Ten podgląd jest nieaktualny. Otwórz synchronizację ponownie.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = Nie przesłano kopii urządzenia.
client-device-changed = Urządzenie zmieniło się podczas synchronizacji. Otwórz synchronizację ponownie.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Plik lub folder na urządzeniu jest dowiązaniem do innego miejsca. { -brand-name } nie zapisuje przez dowiązanie. Usuń dowiązanie, a potem spróbuj ponownie.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] Drugi Mac nie ma już kopii czytnika. Spróbuj ponownie.
   *[other] Drugi komputer nie ma już kopii czytnika. Spróbuj ponownie.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = Drugie urządzenie nie podało strony internetowej, na której można zezwolić na dostęp.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] Nazwa pliku tej książki na urządzeniu jest za długa dla kopii na drugim Macu, więc { -brand-name } pozostawia plik bez zmian. Aby zsynchronizować całą książkę, podłącz urządzenie do Maca z biblioteką.
   *[other] Nazwa pliku tej książki na urządzeniu jest za długa dla kopii na drugim komputerze, więc { -brand-name } pozostawia plik bez zmian. Aby zsynchronizować całą książkę, podłącz urządzenie do komputera z biblioteką.
}
