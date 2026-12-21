## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = Dysk jest pełny. Zwolnij miejsce na dysku, a potem spróbuj ponownie.
fault-disk-error = Nie udało się odczytać ani zapisać pliku na dysku. Sprawdź dysk, a potem spróbuj ponownie.
fault-no-access = { -brand-name } nie ma uprawnień do zmiany potrzebnego pliku lub folderu. Przyznaj aplikacji { -brand-name } dostęp, a potem spróbuj ponownie.
fault-read-only = Dysk jest tylko do odczytu, więc { -brand-name } nie może na nim zapisywać. Zezwól na zapis na dysku, a potem spróbuj ponownie.
fault-folder-gone = Folder, którego potrzebuje { -brand-name }, zniknął. Podłącz ponownie jego dysk lub przywróć folder na miejsce, a potem spróbuj ponownie.
fault-file-gone = Plik, którego potrzebuje { -brand-name }, zniknął. Przywróć plik na miejsce, a potem spróbuj ponownie.
fault-file-in-use = Inny program używa pliku, którego potrzebuje { -brand-name }. Zamknij ten program, a potem spróbuj ponownie.
fault-low-memory = Za mało pamięci. Zakończ inne aplikacje, a potem spróbuj ponownie.

### The network.

fault-network-lost = Połączenie zostało przerwane. Spróbuj ponownie, gdy połączenie zacznie działać.
fault-network-slow = Połączenie jest zbyt wolne. Spróbuj ponownie później.
fault-network-offline = { $system ->
    [mac] Ten Mac nie jest połączony z internetem. Połącz się z internetem, a potem spróbuj ponownie.
   *[other] Ten komputer nie jest połączony z internetem. Połącz się z internetem, a potem spróbuj ponownie.
}
fault-network-portal = Sieć wymaga zalogowania. Zaloguj się do sieci w przeglądarce, a potem spróbuj ponownie.

### An e-reader.

fault-device-gone = Czytnik został odłączony. Podłącz go jeszcze raz, a potem spróbuj ponownie.
fault-device-read-only = Czytnik jest tylko do odczytu, więc { -brand-name } nie może na nim zapisywać. Zezwól na zapis na czytniku, a potem spróbuj ponownie.
