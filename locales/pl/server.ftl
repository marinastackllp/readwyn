## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Gość
server-level-read = Odczyt
server-level-admin = Administrator
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Czytanie książek. Nic nie jest zapisywane; każda książka otwiera się prywatnie.
server-level-read-summary = Także zapisywanie postępu, zakreśleń, notatek i listy „Moje słowa”, przechowywanie książek offline i synchronizacja czytnika Kobo.
server-level-admin-summary = Wszystko, także dodawanie i usuwanie książek oraz edytowanie szczegółów, bibliotek i tych ustawień.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Czytanie książek, zachowywanie postępu, zakreśleń, notatek i listy „Moje słowa”, przechowywanie książek offline i synchronizacja czytnika Kobo.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Tylko dla Twojego urządzenia. Może ono usuwać książki i biblioteki dla wszystkich urządzeń.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = dostęp: { $level }
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Poproś o { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Poproś urządzenie { $name } o { $access }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Prywatne czytanie każdej książki. Nic nie jest zapisywane.
server-your-access-read = Czytanie, zachowywanie miejsca w książce, zakreślanie, przechowywanie książek offline i synchronizacja czytnika Kobo.
server-your-access-admin = Wszystko, także dodawanie i usuwanie książek oraz edytowanie szczegółów, bibliotek i ustawień serwera.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } nie może odczytać zapisanego klucza tego serwera, więc inne urządzenia nie mogą się połączyć. Mogła go zapisać nowsza wersja aplikacji { -brand-name } albo klucz jest uszkodzony. { -brand-name } zachowuje klucz bez zmian.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } może już odczytać zapisany klucz tego serwera, więc nie tworzy nowego klucza.
server-devices-connected = { $count ->
    [0] Brak połączonych urządzeń
    [one] 1 połączone urządzenie
    [few] { $count } połączone urządzenia
    [many] { $count } połączonych urządzeń
   *[other] { $count } połączonego urządzenia
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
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
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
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
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Tylko ten Mac
   *[other] Tylko ten komputer
}
server-listen-all = Wszystkie sieci
# The warning under "Network" while other computers can reach the server.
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

### Pairing.

server-too-many-wrong-codes = Zbyt wiele błędnych kodów. Utwórz nowy kod.
# The check of a pairing number before Allow.
server-same-number = Zezwól tylko wtedy, gdy urządzenie { $name } pokazuje ten sam numer.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } zamknął połączenie, nie wysyłając niczego temu urządzeniu.
# The heading of the code entry.
server-pair-title-headless = Wpisz kod podany przez urządzenie { $name }
server-pair-title = Wpisz kod wyświetlany na urządzeniu { $name }
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Na urządzeniu { $name } uruchom
server-pair-hint = Na urządzeniu { $name }: Ustawienia › Inne urządzenia › Sparuj urządzenie…

### The books and the changes on this computer.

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
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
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
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } i { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = Gdy urządzenie { $name } będzie znów dostępne, otrzyma: { $list }.
server-pending-many = Gdy urządzenie { $name } będzie znów dostępne, otrzyma: { $list }.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }”. Książka pokazuje to, co ma urządzenie { $name }.
    [one] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i 1 innej książce. Książki pokazują to, co ma urządzenie { $name }.
    [few] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
    [many] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
   *[other] Urządzenie { $name } nie przyjęło Twoich zmian offline w książce „{ $title }” i { $more } innych książkach. Książki pokazują to, co ma urządzenie { $name }.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] Urządzenie { $name } nie przyjęło Twoich zmian offline w 1 książce. Książka pokazuje to, co ma urządzenie { $name }.
    [few] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
    [many] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
   *[other] Urządzenie { $name } nie przyjęło Twoich zmian offline w { $count } książkach. Książki pokazują to, co ma urządzenie { $name }.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
# The toast of a book that is not available offline.
server-not-offline = Książka „{ $title }” nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
# The same toast for a book without a known title.
server-not-offline-untitled = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Oczekiwanie na urządzenie { $name }…
# The error of Try Again.
server-cant-reach = Nie można połączyć się z urządzeniem { $name }. Sprawdź, czy urządzenie { $name } jest włączone, a potem spróbuj ponownie.
# The status while the app connects again.
server-connecting = Łączenie

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Ten Mac
   *[other] Ten komputer
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Inny proces blokuje biblioteki tego Maca.
   *[other] Inny proces blokuje biblioteki tego komputera.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = Serwer { -brand-name } nie może użyć portu { $port }. Zamknij program, który go używa, albo wybierz inny port.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = Katalog nie może użyć portu { $port }. Zamknij program, który go używa, albo wybierz inny port.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Folder, którego potrzebuje { -brand-name }, jest dostępny dla innego użytkownika tego komputera. Uruchom ponownie ten komputer.
server-turn-on-to-connect = Włącz serwer { -brand-name }, aby inne urządzenia mogły się połączyć.
server-not-the-command-host = Ten proces nie jest hostem poleceń readwyn-cli. Uruchom readwyn-cli ponownie, a potem spróbuj ponownie.
server-command-host-no-network = Teraz biblioteki przechowuje host poleceń readwyn-cli: nie otwiera on żadnego portu sieciowego. Otwórz aplikację { -brand-name }, aby włączyć serwer { -brand-name }.
server-port-range = Port musi mieścić się w zakresie od 1 do 65535.
server-not-an-ip = { $ip } nie jest adresem IP. Wpisz adres, na przykład 192.168.1.20.
server-upload-interrupted = Przesyłanie zostało przerwane. Rozpocznij je ponownie.
server-too-many-uploads = Liczba przesyłań w toku na tym Macu: { $count }. Poczekaj, aż zostaną dodane, a potem wyślij kolejne.
server-answer-not-sent = Serwer { -brand-name } nie mógł wysłać odpowiedzi. Spróbuj ponownie.
server-almost-out-of-space = Na urządzeniu { $name } prawie brakuje miejsca.
server-removed-this-mac = Urządzenie { $name } usunęło tego Maca.
server-stopped-sharing = Urządzenie { $name } przestało udostępniać swoje biblioteki. Włącz serwer { -brand-name } na urządzeniu { $name }, a potem spróbuj ponownie.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Tylko aplikacja na komputerze { $name } może to zrobić.
server-app-has-every-level = Aplikacja tego Maca ma każdy poziom dostępu.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Ten Mac ma na urządzeniu { $name } poziom „{ $level }”. To wymaga poziomu „{ $needed }”. Poproś urządzenie { $name } o poziom „{ $needed }”.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Ten Mac ma na urządzeniu { $name } poziom „{ $level }”. Wywołanie na tym poziomie może mieć najwyżej { $size } MiB. Wysyłaj mniej naraz.
server-call-too-many-values = To wywołanie zawiera zbyt wiele wartości dla urządzenia { $name }. Wywołanie może zawierać najwyżej { $count } wartości. Wysyłaj mniej naraz.
server-other-version = Ten Mac ma inną wersję aplikacji { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = Urządzenie { $name } ma starszą wersję aplikacji { -brand-name } i nie może tego zrobić. Zaktualizuj aplikację { -brand-name } na urządzeniu { $name }.
server-device-name-too-long = Nazwa tego urządzenia jest za długa. Nadaj mu krótszą nazwę.
server-device-id-not-valid = Identyfikator tego urządzenia jest nieprawidłowy. Sparuj to urządzenie ponownie.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Inny użytkownik macOS nie może używać tych bibliotek.
    [windows] Inny użytkownik systemu Windows nie może używać tych bibliotek.
   *[other] Inny użytkownik tego komputera nie może używać tych bibliotek.
}
server-must-pair-first = Ten Mac musi najpierw zostać sparowany.
server-code-not-right-headless = Kod jest nieprawidłowy. Uruchom jeszcze raz polecenie ryn-server code na urządzeniu { $name }.
server-code-not-right = Kod jest nieprawidłowy. Sprawdź go na urządzeniu { $name }.
server-no-code-headless = Urządzenie { $name } nie ma kodu parowania. Najpierw uruchom tam polecenie ryn-server code.
server-no-code = Urządzenie { $name } nie pokazuje kodu parowania. Najpierw wybierz tam „Sparuj urządzenie”.
server-blocked-headless = Zbyt wiele błędnych kodów z tego Maca. Uruchom jeszcze raz polecenie ryn-server code na urządzeniu { $name }.
server-blocked = Zbyt wiele błędnych kodów z tego Maca. Utwórz nowy kod na urządzeniu { $name }.
server-key-did-not-match = Klucz tego Maca nie pasował do kodu. Utwórz nowy kod, a potem sparuj ponownie.
server-key-not-valid = Klucz tego Maca jest nieprawidłowy. Sparuj tego Maca ponownie.
server-too-many-requests = Urządzenie { $name } ma zbyt wiele próśb o sparowanie. Zamiast tego sparuj je za pomocą kodu.
server-request-waits = Na urządzeniu { $name } czeka już inna prośba tego Maca. Najpierw odpowiedz na nią tam.
server-request-not-open = Ta prośba nie jest już otwarta. Poproś ponownie.
server-request-changed = Prośba się zmieniła.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Mac nie jest sparowany. Najpierw go sparuj.
   *[other] Komputer nie jest sparowany. Najpierw go sparuj.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Ten Mac ma już { $access }.
server-sync-not-previewed = Ten Mac nie wyświetlił podglądu tej synchronizacji. Otwórz synchronizację ponownie.
server-only-files-it-sends = Ten Mac może używać tylko plików, które sam wysyła. Nie może użyć pliku z urządzenia { $name }.
server-device-of-another-mac = Urządzenie działa z komputerem, do którego jest podłączone. Ten Mac nie może używać urządzenia podłączonego do komputera { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Ta kopia urządzenia jest nieznana.
server-file-does-not-exist = Tego pliku nie ma już w bibliotekach. Zsynchronizuj ponownie, a potem spróbuj ponownie.
server-not-a-file-of-libraries = Ten plik nie należy do bibliotek, więc serwer { -brand-name } go nie wysyła.
server-not-a-plain-file-name = „{ $name }” nie jest zwykłą nazwą pliku. Użyj nazwy bez folderu.
server-upload-folder-not-valid = Folder przesyłania tego żądania jest nieprawidłowy. Spróbuj ponownie.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Nadaj nazwę aplikacji do czytania.
server-reader-app-removed = Ta aplikacja do czytania została usunięta.
server-catalogue-not-found = Tej strony nie ma w katalogu. Wróć na początek katalogu.
server-catalogue-could-not-answer = Katalog nie mógł odpowiedzieć na to żądanie. Spróbuj ponownie.
server-catalogue-no-page = Tej strony nie ma w katalogu. Wróć na początek katalogu.
server-catalogue-sign-in = Ten katalog wymaga nazwy użytkownika i hasła aplikacji do czytania. Utworzysz je w: { -brand-name } › Ustawienia › Inne urządzenia › Aplikacje do czytania.
server-catalogue-too-many = Zbyt wiele połączeń. Spróbuj ponownie później.
server-catalogue-bad-request = Katalog nie zna tego żądania. Wróć na początek katalogu.
server-catalogue-moved = Katalog został przeniesiony. Połącz się ponownie.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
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
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, według tytułu.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Wyszukiwanie: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Przeszukaj bibliotekę „{ $library }” na urządzeniu { $name }
server-catalogue-by-author = Według autora
server-catalogue-by-author-summary = Książki każdego autora.
server-catalogue-by-series = Według serii
server-catalogue-by-series-summary = Książki każdej serii, w kolejności.
server-catalogue-by-shelf = Według półki
server-catalogue-by-shelf-summary = Książki z każdej półki.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, tom { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (oryginał)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Wyświetlane są biblioteki na tym Macu.
   *[other] Wyświetlane są biblioteki na tym komputerze.
}
