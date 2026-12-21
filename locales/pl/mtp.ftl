## The messages of an e-reader that connects over MTP: crates/ryn-mtp. The Sync screen and
## the sheet of a sync show them (the boards SyncKindleMtp*.dc.html of design/quire/).
## $device is the name of the device, for example "Kindle".

# The device did not answer within the time limit, or it asked for a new session.
mtp-busy = Urządzenie { $device } jest zajęte i nie odpowiada. Poczekaj chwilę i spróbuj ponownie.
# Another program holds the device. Readwyn never stops that program: the user does.
mtp-held-mac = Inny program używa urządzenia { $device }: Pobieranie obrazów, Zdjęcia lub Android File Transfer. Zakończ ten program. Jeśli urządzenie { $device } nadal jest zajęte, odłącz je, podłącz z powrotem i spróbuj ponownie.
mtp-held-linux = Inny program używa urządzenia { $device }: otworzył je menedżer plików Twojego pulpitu. Odmontuj urządzenie { $device } w menedżerze plików, a potem spróbuj ponownie.
mtp-held-windows = Inny program używa urządzenia { $device }. Zamknij inne programy, które pokazują urządzenie { $device }, a potem spróbuj ponownie.
# Linux without the udev rule of the Readwyn package.
mtp-no-permission = Ten użytkownik nie może otworzyć urządzenia { $device }. Zainstaluj pakiet { -brand-name }, który dodaje regułę pozwalającą je otworzyć, a potem odłącz urządzenie { $device } i podłącz je ponownie.
mtp-refused = Urządzenie { $device } odrzuciło zmianę pliku { $file }. Odłącz urządzenie { $device }, podłącz je jeszcze raz, a potem spróbuj ponownie.
mtp-full = Pamięć urządzenia { $device } jest pełna. Usuń książki z urządzenia { $device }, a potem spróbuj ponownie.
# A fault of the device that no other message tells. Its words go to the log.
mtp-other = Urządzenie { $device } nie odpowiedziało zgodnie z oczekiwaniami. Odłącz urządzenie { $device }, podłącz je jeszcze raz, a potem spróbuj ponownie.
# A write-back leaves a file out: the file on the device changed after Readwyn read it.
mtp-changed = Plik { $file } zmienił się na urządzeniu { $device } po odczytaniu go przez aplikację { -brand-name }. { -brand-name } go nie zmienił. Zsynchronizuj ponownie, aby odczytać nowy plik.
# A write-back leaves a file out: the file left the device after Readwyn read it.
mtp-gone-file = Pliku { $file } nie ma już na urządzeniu { $device }. { -brand-name } go nie zapisał. Zsynchronizuj ponownie.
