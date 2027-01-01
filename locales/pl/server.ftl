server-level-guest = Gość
server-level-read = Odczyt
server-level-admin = Administrator
server-level-guest-summary = Czytanie książek. Nic nie jest zapisywane; każda książka otwiera się prywatnie.
server-level-read-summary = Także zapisywanie postępu, zakreśleń, notatek i listy „Moje słowa”, przechowywanie książek offline i synchronizacja czytnika.
server-level-admin-summary = Wszystko, także dodawanie i usuwanie książek oraz edytowanie szczegółów, bibliotek i tych ustawień.
server-level-read-summary-spoken = Czytanie książek, zachowywanie postępu, zakreśleń, notatek i listy „Moje słowa”, przechowywanie książek offline i synchronizacja czytnika.
server-level-admin-caution = Tylko dla Twojego urządzenia. Może ono usuwać książki i biblioteki dla wszystkich urządzeń.
server-access = dostęp: { $level }
server-ask-for = Poproś o { $access }…
server-ask-name-for = Poproś urządzenie { $name } o { $access }…
server-your-access-guest = Prywatne czytanie każdej książki. Nic nie jest zapisywane.
server-your-access-read = Czytanie, zachowywanie miejsca w książce, zakreślanie, przechowywanie książek offline i synchronizacja czytnika.
server-your-access-admin = Wszystko, także dodawanie i usuwanie książek oraz edytowanie szczegółów, bibliotek i ustawień serwera.

server-key-unreadable = { -brand-name } nie może odczytać zapisanego klucza tego serwera, więc inne urządzenia nie mogą się połączyć. Mogła go zapisać nowsza wersja aplikacji { -brand-name } albo klucz jest uszkodzony. { -brand-name } zachowuje klucz bez zmian.
server-key-not-stored = { -brand-name } nie może odczytać lub zapisać klucza tego serwera, więc inne urządzenia nie mogą się połączyć. { $reason }
server-key-reset-reads = { -brand-name } może już odczytać zapisany klucz tego serwera, więc nie tworzy nowego klucza.
server-devices-connected = { $count ->
    [0] Brak połączonych urządzeń
    [one] 1 połączone urządzenie
    [few] { $count } połączone urządzenia
    [many] { $count } połączonych urządzeń
   *[other] { $count } połączonego urządzenia
}
server-requests = { $count ->
    [one] 1 prosi o połączenie
    [few] { $count } proszą o połączenie
    [many] { $count } prosi o połączenie
   *[other] { $count } prosi o połączenie
}
server-access-requests = { $count ->
    [one] 1 prosi o większy dostęp
    [few] { $count } proszą o większy dostęp
    [many] { $count } prosi o większy dostęp
   *[other] { $count } prosi o większy dostęp
}
server-requests-spoken = { $count ->
    [one] 1 urządzenie prosi o połączenie
    [few] { $count } urządzenia proszą o połączenie
    [many] { $count } urządzeń prosi o połączenie
   *[other] { $count } urządzenia prosi o połączenie
}
server-access-requests-spoken = { $count ->
    [one] 1 urządzenie prosi o większy dostęp
    [few] { $count } urządzenia proszą o większy dostęp
    [many] { $count } urządzeń prosi o większy dostęp
   *[other] { $count } urządzenia prosi o większy dostęp
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Tylko ten Mac
   *[other] Tylko ten komputer
}
server-listen-all = Wszystkie sieci
server-listen-warning-all = { $system ->
    [mac] Każde urządzenie w Twoich sieciach może połączyć się z tym Makiem. Tylko sparowane urządzenia mogą otwierać biblioteki.
   *[other] Każde urządzenie w Twoich sieciach może połączyć się z tym komputerem. Tylko sparowane urządzenia mogą otwierać biblioteki.
}
server-listen-warning-network = { $system ->
    [mac] Każde urządzenie w Twojej sieci { $network } może połączyć się z tym Makiem. Tylko sparowane urządzenia mogą otwierać biblioteki.
   *[other] Każde urządzenie w Twojej sieci { $network } może połączyć się z tym komputerem. Tylko sparowane urządzenia mogą otwierać biblioteki.
}
server-listen-warning-address = { $system ->
    [mac] Każde urządzenie w sieci, do której należy adres { $address }, może połączyć się z tym Makiem. Tylko sparowane urządzenia mogą otwierać biblioteki.
   *[other] Każde urządzenie w sieci, do której należy adres { $address }, może połączyć się z tym komputerem. Tylko sparowane urządzenia mogą otwierać biblioteki.
}

server-too-many-wrong-codes = Zbyt wiele błędnych kodów. Utwórz nowy kod.
server-same-number = Zezwól tylko wtedy, gdy urządzenie { $name } pokazuje ten sam numer.
server-sent-nothing = { -brand-name } zamknął połączenie, nie wysyłając niczego temu urządzeniu.
server-pair-title-headless = Wpisz kod podany przez urządzenie { $name }
server-pair-title = Wpisz kod wyświetlany na urządzeniu { $name }
server-pair-hint-headless = Na urządzeniu { $name } uruchom
server-pair-hint = Na urządzeniu { $name }: Ustawienia › Inne urządzenia › Sparuj urządzenie…

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Brak książek przechowywanych na tym Macu
       *[other] Brak książek przechowywanych na tym komputerze
    }
    [one] { $system ->
        [mac] 1 książka przechowywana na tym Macu · { $size }
       *[other] 1 książka przechowywana na tym komputerze · { $size }
    }
    [few] { $system ->
        [mac] { $count } książki przechowywane na tym Macu · { $size }
       *[other] { $count } książki przechowywane na tym komputerze · { $size }
    }
    [many] { $system ->
        [mac] { $count } książek przechowywanych na tym Macu · { $size }
       *[other] { $count } książek przechowywanych na tym komputerze · { $size }
    }
   *[other] { $system ->
        [mac] { $count } książki przechowywanej na tym Macu · { $size }
       *[other] { $count } książki przechowywanej na tym komputerze · { $size }
    }
}
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
server-pending-books = { $count ->
    [one] postęp w 1 książce
    [few] postęp w { $count } książkach
    [many] postęp w { $count } książkach
   *[other] postęp w { $count } książki
}
server-pending-highlights = { $count ->
    [one] 1 zakreślenie
    [few] { $count } zakreślenia
    [many] { $count } zakreśleń
   *[other] { $count } zakreślenia
}
server-pending-bookmarks = { $count ->
    [one] 1 zakładka
    [few] { $count } zakładki
    [many] { $count } zakładek
   *[other] { $count } zakładki
}
server-pending-words = { $count ->
    [one] 1 zapisane słowo
    [few] { $count } zapisane słowa
    [many] { $count } zapisanych słów
   *[other] { $count } zapisanego słowa
}
server-list-and = { $rest } i { $last }
server-pending-one = Gdy urządzenie { $name } będzie znów dostępne, otrzyma: { $list }.
server-pending-many = Gdy urządzenie { $name } będzie znów dostępne, otrzyma: { $list }.
server-offline-refused = { $more ->
    [0] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }”. Książka pokazuje to, co ma urządzenie { $name }.
    [one] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i 1 innej książce. Książki pokazują to, co ma urządzenie { $name }.
    [few] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
    [many] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
   *[other] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
}
server-offline-refused-untitled = { $count ->
    [one] Urządzenie { $name } nie przyjęło Twoich zmian offline w 1 książce. Książka pokazuje to, co ma urządzenie { $name }.
    [few] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
    [many] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
   *[other] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
}
server-note-refused = Urządzenie { $name } nie przyjęło notatki napisanej offline w książce „{ $title }”. Notatka pozostanie tutaj, dopóki jej nie skopiujesz lub nie zamkniesz.
server-notes-refused = { $count ->
    [one] Urządzenie { $name } nie przyjęło 1 notatki napisanej offline. Notatka pozostanie tutaj, dopóki jej nie skopiujesz lub nie zamkniesz.
    [few] Urządzenie { $name } nie przyjęło { $count } notatek napisanych offline. Notatki pozostaną tutaj, dopóki ich nie skopiujesz lub nie zamkniesz.
    [many] Urządzenie { $name } nie przyjęło { $count } notatek napisanych offline. Notatki pozostaną tutaj, dopóki ich nie skopiujesz lub nie zamkniesz.
   *[other] Urządzenie { $name } nie przyjęło { $count } notatki napisanej offline. Notatki pozostaną tutaj, dopóki ich nie skopiujesz lub nie zamkniesz.
}
server-note-refused-copy = Kopiuj

server-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
server-not-offline = Książka „{ $title }” nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
server-not-offline-untitled = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
server-waiting-for = Oczekiwanie na urządzenie { $name }…
server-cant-reach = Nie można połączyć się z urządzeniem { $name }. Sprawdź, czy urządzenie { $name } jest włączone, a potem spróbuj ponownie.
server-connecting = Łączenie

server-fallback-name = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Inna kopia aplikacji { -brand-name } używa bibliotek tego Maca.
   *[other] Inna kopia aplikacji { -brand-name } używa bibliotek tego komputera.
}
server-cannot-listen = Serwer { -brand-name } nie może użyć portu { $port }. Zamknij program, który go używa, albo wybierz inny port.
server-catalogue-cannot-listen = Katalog nie może użyć portu { $port }. Zamknij program, który go używa, albo wybierz inny port.
server-socket-folder-not-private = Folder, którego potrzebuje { -brand-name }, jest dostępny dla innego użytkownika tego komputera. Uruchom ponownie ten komputer.
server-turn-on-to-connect = Włącz serwer { -brand-name }, aby inne urządzenia mogły się połączyć.
server-sharing-paused = { $system ->
    [mac] Udostępnianie jest wstrzymane: ten Mac jest w sieci, w której nie udostępniasz bibliotek. Aby sparować urządzenie, najpierw kliknij „Udostępniaj w tej sieci” w: Ustawienia › Inne urządzenia.
   *[other] Udostępnianie jest wstrzymane: ten komputer jest w sieci, w której nie udostępniasz bibliotek. Aby sparować urządzenie, najpierw kliknij „Udostępniaj w tej sieci” w: Ustawienia › Inne urządzenia.
}
server-not-the-command-host = Ten proces nie jest hostem poleceń readwyn-cli. Uruchom readwyn-cli ponownie, a potem spróbuj ponownie.
server-command-host-no-network = Teraz biblioteki przechowuje host poleceń readwyn-cli: nie otwiera on żadnego portu sieciowego. Otwórz aplikację { -brand-name }, aby włączyć serwer { -brand-name }.
server-port-range = Port musi mieścić się w zakresie od 1 do 65535.
server-not-an-ip = { $ip } nie jest adresem IP. Wpisz adres, na przykład 192.168.1.20.
server-upload-interrupted = Przesyłanie zostało przerwane. Rozpocznij je ponownie.
server-too-many-uploads = Liczba przesyłań w toku na tym urządzeniu: { $count }. Poczekaj, aż zostaną dodane, a potem wyślij kolejne.
server-answer-not-sent = Serwer { -brand-name } nie mógł wysłać odpowiedzi. Spróbuj ponownie.
server-almost-out-of-space = Na urządzeniu { $name } prawie brakuje miejsca.
server-removed-this-mac = Urządzenie { $name } usunęło to urządzenie.
server-stopped-sharing = Urządzenie { $name } przestało udostępniać swoje biblioteki. Włącz serwer { -brand-name } na urządzeniu { $name }, a potem spróbuj ponownie.
server-only-the-app = Tylko aplikacja na komputerze { $name } może to zrobić.
server-app-has-every-level = Aplikacja tego urządzenia ma każdy poziom dostępu.
server-level-too-low = To urządzenie ma na urządzeniu { $name } poziom „{ $level }”. To wymaga poziomu „{ $needed }”. Poproś urządzenie { $name } o poziom „{ $needed }”.
server-call-too-large = To urządzenie ma na urządzeniu { $name } poziom „{ $level }”. Wywołanie na tym poziomie może mieć najwyżej { $size } MiB. Wysyłaj mniej naraz.
server-call-too-many-values = To wywołanie zawiera zbyt wiele wartości dla urządzenia { $name }. Wywołanie może zawierać najwyżej { $count } wartości. Wysyłaj mniej naraz.
server-other-version = To urządzenie ma inną wersję aplikacji { -brand-name }.
server-call-unknown = Urządzenie { $name } ma starszą wersję aplikacji { -brand-name } i nie może tego zrobić. Zaktualizuj aplikację { -brand-name } na urządzeniu { $name }.
server-device-name-too-long = Nazwa tego urządzenia jest za długa. Nadaj mu krótszą nazwę.
server-device-id-not-valid = Identyfikator tego urządzenia jest nieprawidłowy. Sparuj to urządzenie ponownie.
server-other-macos-user = { $system ->
    [mac] Inny użytkownik macOS nie może używać tych bibliotek.
    [windows] Inny użytkownik systemu Windows nie może używać tych bibliotek.
   *[other] Inny użytkownik tego komputera nie może używać tych bibliotek.
}
server-must-pair-first = To urządzenie musi najpierw zostać sparowane.
server-code-not-right-headless = Kod jest nieprawidłowy. Uruchom jeszcze raz polecenie ryn-server code na urządzeniu { $name }.
server-code-not-right = Kod jest nieprawidłowy. Sprawdź go na urządzeniu { $name }.
server-no-code-headless = Urządzenie { $name } nie ma kodu parowania. Najpierw uruchom tam polecenie ryn-server code.
server-no-code = Urządzenie { $name } nie pokazuje kodu parowania. Najpierw wybierz tam „Sparuj urządzenie”.
server-blocked-headless = Zbyt wiele błędnych kodów z tego urządzenia. Uruchom jeszcze raz polecenie ryn-server code na urządzeniu { $name }.
server-blocked = Zbyt wiele błędnych kodów z tego urządzenia. Utwórz nowy kod na urządzeniu { $name }.
server-key-did-not-match = Klucz tego urządzenia nie pasował do kodu. Utwórz nowy kod, a potem sparuj ponownie.
server-key-not-valid = Klucz tego urządzenia jest nieprawidłowy. Sparuj to urządzenie ponownie.
server-too-many-requests = Urządzenie { $name } ma zbyt wiele próśb o sparowanie. Zamiast tego sparuj je za pomocą kodu.
server-request-waits = Na urządzeniu { $name } czeka już inna prośba tego urządzenia. Najpierw odpowiedz na nią tam.
server-request-not-open = Ta prośba nie jest już otwarta. Poproś ponownie.
server-request-changed = Prośba się zmieniła.
server-mac-not-paired = Urządzenie nie jest sparowane. Najpierw je sparuj.
server-has-access-already = To urządzenie ma już { $access }.
server-sync-not-previewed = To urządzenie nie wyświetliło podglądu tej synchronizacji. Otwórz synchronizację ponownie.
server-only-files-it-sends = To urządzenie może używać tylko plików, które samo wysyła. Nie może użyć pliku z urządzenia { $name }.
server-device-of-another-mac = Urządzenie działa z komputerem, do którego jest podłączone. Ten komputer nie może używać urządzenia podłączonego do komputera { $name }.
server-device-copy-unknown = Ta kopia urządzenia jest nieznana.
server-file-does-not-exist = Tego pliku nie ma już w bibliotekach. Zsynchronizuj ponownie, a potem spróbuj ponownie.
server-not-a-file-of-libraries = Ten plik nie należy do bibliotek, więc serwer { -brand-name } go nie wysyła.
server-not-a-plain-file-name = „{ $name }” nie jest zwykłą nazwą pliku. Użyj nazwy bez folderu.
server-file-name-too-long = Nazwa pliku „{ $name }” jest za długa. Nadaj plikowi krótszą nazwę, a potem spróbuj ponownie.
server-upload-folder-not-valid = Folder przesyłania tego żądania jest nieprawidłowy. Spróbuj ponownie.

server-reader-app-needs-name = Nadaj nazwę aplikacji do czytania.
server-reader-app-removed = Ta aplikacja do czytania została usunięta.
server-catalogue-not-found = Tej strony nie ma w katalogu. Wróć na początek katalogu.
server-catalogue-could-not-answer = Katalog nie mógł odpowiedzieć na to żądanie. Spróbuj ponownie.
server-catalogue-no-page = Tej strony nie ma w katalogu. Wróć na początek katalogu.
server-catalogue-sign-in = Ten katalog wymaga nazwy użytkownika i hasła aplikacji do czytania. Utworzysz je w: { -brand-name } › Ustawienia › Inne urządzenia › Aplikacje do czytania.
server-catalogue-too-many = Zbyt wiele połączeń. Spróbuj ponownie później.
server-catalogue-bad-request = Katalog nie zna tego żądania. Wróć na początek katalogu.
server-catalogue-moved = Katalog został przeniesiony. Połącz się ponownie.
server-catalogue-other-name = { $system ->
    [mac] Ten Mac nie udostępnia katalogu pod tą nazwą. Użyj jego adresu lub dodaj tę nazwę w: { -brand-name } › Ustawienia › Inne urządzenia › Aplikacje do czytania › Inne nazwy.
   *[other] Ten komputer nie udostępnia katalogu pod tą nazwą. Użyj jego adresu lub dodaj tę nazwę w: { -brand-name } › Ustawienia › Inne urządzenia › Aplikacje do czytania › Inne nazwy.
}
server-catalogue-name-bad = „{ $name }” nie jest nazwą komputera. Nazwa składa się z liter, cyfr i łączników, z kropkami między częściami, na przykład mac.home.
server-catalogue-names-too-many = Maksymalna liczba nazw na liście: { $count }.
server-catalogue-off = Katalog jest wyłączony.
server-catalogue-read-only = Katalog jest tylko do odczytu.
server-catalogue-other-site = Katalog odpowiada aplikacjom do czytania, a nie stronom internetowym.
server-catalogue-books = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
server-catalogue-recent = Ostatnio dodane
server-catalogue-recent-summary = Książki dodane jako ostatnie.
server-catalogue-reading = Obecnie czytane
server-catalogue-all = Wszystkie książki
server-catalogue-all-summary = { $books }, według tytułu.
server-catalogue-search = Wyszukiwanie: { $words }
server-catalogue-search-library = Przeszukaj bibliotekę „{ $library }” na urządzeniu { $name }
server-catalogue-by-author = Według autora
server-catalogue-by-author-summary = Książki każdego autora.
server-catalogue-by-series = Według serii
server-catalogue-by-series-summary = Książki każdej serii, w kolejności.
server-catalogue-by-shelf = Według półki
server-catalogue-by-shelf-summary = Książki z każdej półki.
server-catalogue-series-book = { $series }, tom { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (oryginał)
server-showing-this-device-libraries = { $system ->
    [mac] Wyświetlane są biblioteki na tym Macu.
   *[other] Wyświetlane są biblioteki na tym komputerze.
}
server-code-not-made = Kod nie został utworzony. { $reason }
server-connection-not-changed = Połączenie nie zostało zmienione. { $reason }
server-not-connected = { -brand-name } nie nawiązał połączenia. { $reason }
server-not-loaded = Aplikacja { -brand-name } nie mogła sprawdzić połączenia. { $reason }
server-request-not-answered = Nie odpowiedziano na prośbę. { $reason }
server-request-not-sent = Prośba nie została wysłana. { $reason }
