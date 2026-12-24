client-server-needs-app = Serwer { -brand-name } wymaga pakietu { -brand-name }.app: macOS uruchamia serwer z pakietu aplikacji.
client-server-did-not-start = Serwer { -brand-name } się nie uruchomił. Spróbuj ponownie.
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
client-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}

client-enter-address = { $system ->
    [mac] Wpisz adres drugiego Maca.
   *[other] Wpisz adres drugiego komputera.
}
client-cant-reach = Nie można połączyć się z urządzeniem { $name }. Sprawdź, czy urządzenie { $name } jest włączone, a potem spróbuj ponownie.
client-cant-reach-address = Nie można połączyć się z adresem { $address }. Sprawdź, czy oba urządzenia są w tej samej sieci i czy serwer { -brand-name } jest tam włączony.
client-not-readwyn = Urządzenie pod adresem { $address } nie odpowiada tak jak serwer { -brand-name }. Sprawdź adres, a potem spróbuj ponownie.
client-socket-of-another-user = { $path }: gniazdo należy do innego użytkownika
client-stopped-answering = drugie urządzenie przestało odpowiadać
client-queue-newer = Zmiana, która czeka na drugie urządzenie, pochodzi z nowszej wersji aplikacji { -brand-name }. Zaktualizuj aplikację { -brand-name }, aby wysłać tę zmianę i kolejne.
client-other-mac-unreachable = { $system ->
    [mac] Drugi Mac jest nieosiągalny. Sprawdź, czy jest włączony, a potem spróbuj ponownie.
   *[other] Drugi komputer jest nieosiągalny. Sprawdź, czy jest włączony, a potem spróbuj ponownie.
}
client-connect-first = { $system ->
    [mac] Najpierw połącz się z drugim Makiem.
   *[other] Najpierw połącz się z drugim komputerem.
}
client-not-here = { $system ->
    [mac] Na to odpowiada ten Mac, a nie Mac z bibliotekami. Spróbuj ponownie.
   *[other] Na to odpowiada ten komputer, a nie komputer z bibliotekami. Spróbuj ponownie.
}

client-waiting-to-allow = { $system ->
    [mac] Oczekiwanie, aż urządzenie { $name } zezwoli temu Macowi na połączenie.
   *[other] Oczekiwanie, aż urządzenie { $name } zezwoli temu komputerowi na połączenie.
}
client-needs-to-know = { $system ->
    [mac] Znaleziono urządzenie { $name }. Najpierw musi ono poznać tego Maca.
   *[other] Znaleziono urządzenie { $name }. Najpierw musi ono poznać ten komputer.
}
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

client-books-always-available = { $system ->
    [mac] Książki z tego Maca są zawsze dostępne.
   *[other] Książki z tego komputera są zawsze dostępne.
}
client-not-offline = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
client-book-not-open = Książka nie jest otwarta. Otwórz ją ponownie.
client-highlight-cannot-come-back = { $system ->
    [mac] Nie można przywrócić zakreślenia, dopóki drugi Mac jest poza zasięgiem. Spróbuj ponownie, gdy znów będzie dostępny.
   *[other] Nie można przywrócić zakreślenia, dopóki drugi komputer jest poza zasięgiem. Spróbuj ponownie, gdy znów będzie dostępny.
}
client-choose-calibre-folder = Wybierz folder biblioteki calibre.
client-folder-empty = { $folder }: folder jest pusty
client-file-too-large = Plik „{ $name }” jest za duży, aby wysłać go na drugie urządzenie: limit wynosi { $size } GB.
client-no-device = Nie podłączono żadnego urządzenia.
client-preview-out-of-date = Ten podgląd jest nieaktualny. Otwórz synchronizację ponownie.
client-copy-not-uploaded = Nie przesłano kopii urządzenia.
client-device-changed = Urządzenie zmieniło się podczas synchronizacji. Otwórz synchronizację ponownie.
client-device-link = Plik lub folder na urządzeniu jest dowiązaniem do innego miejsca. { -brand-name } nie zapisuje przez dowiązanie. Usuń dowiązanie, a potem spróbuj ponownie.
client-device-copy-gone = { $system ->
    [mac] Drugi Mac nie ma już kopii czytnika. Spróbuj ponownie.
   *[other] Drugi komputer nie ma już kopii czytnika. Spróbuj ponownie.
}
client-connect-page-not-web = Drugie urządzenie nie podało strony internetowej, na której można zezwolić na dostęp.
client-device-name-too-long = { $system ->
    [mac] Nazwa pliku tej książki na urządzeniu jest za długa dla kopii na drugim Macu, więc { -brand-name } pozostawia plik bez zmian. Aby zsynchronizować całą książkę, podłącz urządzenie do Maca z biblioteką.
   *[other] Nazwa pliku tej książki na urządzeniu jest za długa dla kopii na drugim komputerze, więc { -brand-name } pozostawia plik bez zmian. Aby zsynchronizować całą książkę, podłącz urządzenie do komputera z biblioteką.
}
