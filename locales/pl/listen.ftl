listen-narration = Narracja
listen-narration-source = Z książki
listen-narration-line = Narracja · Z książki
listen-narration-spoken = Narracja, z książki
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice } (Automatycznie)

listen-getting-ready = Przygotowywanie · { $percent }%
listen-download = Pobierz
listen-try-again = Spróbuj ponownie
listen-no-voices = Nie ma jeszcze głosów (język { $language }).
listen-credit = { $voices }: { $source }, na licencji{ " " }
listen-credit-end = .
listen-picker-title = Głosy: { $language }
listen-picker-note = Książki (język { $language }) używają zaznaczonego głosu. Książka może mieć własny głos, ustawiony w oknie „Edytuj szczegóły”.
listen-picker-note-book = Książki (język { $language }) używają zaznaczonego głosu, także książka „{ $title }”. Książka może mieć własny głos, ustawiony w oknie „Edytuj szczegóły”.
listen-picker-note-own-voice = Książki (język { $language }) używają zaznaczonego głosu. Książka „{ $title }” ma własny głos { $voice }: zmienisz go w menu głosu odtwarzacza.
listen-picker-voice-reads = Książkę „{ $title }” czyta teraz głos { $voice }.
listen-picker-narration-plays = Książka „{ $title }” używa własnej narracji.
listen-natural-note = { $size } · dodaje też języki: { $languages }
listen-standard-note = { $sizes } na każdy głos
listen-prepares-ahead = { $system ->
    [mac] Wolniejszy na tym Macu: może się zatrzymywać podczas przygotowywania
   *[other] Wolniejszy na tym komputerze: może się zatrzymywać podczas przygotowywania
}
listen-speak-note = { $system ->
    [mac] Książki są czytane na głos na tym Macu, bez sieci.
   *[other] Książki są czytane na głos na tym komputerze, bez sieci.
}
listen-words-note = Słowa sprawdzane w słowniku też używają tych głosów. Jeśli nie ma takiego głosu, używają głosu systemowego. Niemieckie słowo lub krótkie wyrażenie zawsze używa głosu systemowego.

listen-chapter-left-under-minute = Do końca rozdziału: mniej niż 1 min
listen-chapter-left-hours = Do końca rozdziału: { $hours } godz. { $minutes } min
listen-chapter-left-minutes = Do końca rozdziału: { $minutes } min
listen-preparing = Przygotowywanie głosu…
listen-offer-title = { $quality ->
    [natural] Słuchać naturalnego głosu (język { $language })?
   *[standard] Słuchać standardowego głosu (język { $language })?
}
listen-offer-note = { $system ->
    [mac] Głos czyta na tym Macu, bez sieci.
   *[other] Głos czyta na tym komputerze, bez sieci.
}
listen-offer-note-adds = { $system ->
    [mac] Głos czyta na tym Macu, bez sieci, i dodaje języki: { $languages }.
   *[other] Głos czyta na tym komputerze, bez sieci, i dodaje języki: { $languages }.
}
listen-downloading-title = { $quality ->
    [natural] Pobieranie naturalnego głosu (język { $language })
   *[standard] Pobieranie standardowego głosu (język { $language })
}

listen-audiobook-creating = Tworzenie audiobooka · { $percent }%
listen-audiobook-starting = Rozpoczynanie…
listen-audiobook-left-hours = Pozostało ok. { $hours } godz.
listen-audiobook-left-minutes = Pozostało ok. { $minutes } min
listen-audiobook-stopped = { $percent ->
    [0] Audiobook zatrzymany blisko początku
   *[other] Audiobook zatrzymany przy { $percent }%
}
listen-audiobook-stopped-note = Dotychczasowe nagranie zostaje zachowane.
listen-audiobook-continue = Kontynuuj
listen-audiobook-ready = Audiobook gotowy · { $size }
listen-audiobook-creating-spoken = Tworzenie audiobooka
listen-audiobook-ready-spoken = Audiobook całej książki jest gotowy: { $size }. Odtworzy go przycisk „Słuchaj w widoku czytania”.
listen-audiobook-ready-of = Audiobook książki „{ $title }” jest gotowy: { $size }. Odtworzy go przycisk „Słuchaj w widoku czytania” na karcie tej książki.
listen-audiobook-failed-of = Audiobook książki „{ $title }” nie został utworzony. { $reason }
listen-audiobook-ready-note = Można go odtworzyć tylko w aplikacji { -brand-name }, nie w innych aplikacjach.
listen-audiobook-voice-note = Audiobook działa tylko z głosem { $voice }. Inny głos czyta bez audiobooka.
listen-read-by = Czyta: { $voice }
listen-voice-spoken = głos: { $voice }
listen-voice-automatic-spoken = głos: { $voice } (Automatycznie)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = Najpierw pobierz głos w Ustawieniach
listen-create-audiobook-ask = Utwórz audiobook…
listen-create-audiobook = Utwórz audiobook
listen-audiobook-remove-title = Usunąć audiobook książki „{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Audiobook ({ $size }) zostanie usunięty z tego Maca. Możesz utworzyć go ponownie.
   *[other] Audiobook ({ $size }) zostanie usunięty z tego komputera. Możesz utworzyć go ponownie.
}
listen-audiobook-stop = Zatrzymaj
listen-audiobook-listen = Słuchaj w widoku czytania
listen-audiobook-remove = Usuń…
listen-audiobook-alert-remove = Usuń audiobook
listen-audiobook-alert-cancel = Anuluj
listen-voice-sheet-title = Utwórz audiobook
listen-voice-sheet-note = { -brand-name } przygotowuje z wyprzedzeniem całą książkę tym głosem, więc przycisk „Słuchaj w widoku czytania” odtwarza ją od razu, także offline. Audiobook działa tylko w aplikacji { -brand-name }. Książka używa tego głosu także w widoku czytania.
listen-voice-sheet-note-kept = { -brand-name } przygotowuje z wyprzedzeniem całą książkę tym głosem, więc przycisk „Słuchaj w widoku czytania” odtwarza ją od razu, także offline. Audiobook działa tylko w aplikacji { -brand-name }. Książka używa tego głosu także w widoku czytania. Inny głos tworzy audiobook od nowa, a już utworzona część ({ $percent }%, głos { $voice }) zostaje usunięta.
listen-voice-sheet-other = Inne głosy: Ustawienia › Czytanie › Słuchanie.
listen-voice-sheet-cancel = Anuluj
listen-voice-sheet-create = Utwórz audiobook
listen-voice-sheet-spoken = { $book }. Głos, który czyta audiobook. Książka używa go także w widoku czytania. Audiobook zawiera całą książkę. Klawisze strzałek wybierają głos. Inne głosy: Ustawienia › Czytanie › Słuchanie.
listen-voice-sheet-create-spoken = Tworzy audiobook całej książki zaznaczonym głosem.

listen-picker-stop = Zatrzymaj
listen-picker-remove-ask = Usunąć { $size }?
listen-picker-cancel = Anuluj
listen-picker-remove = Usuń
listen-picker-remove-group = { $quality ->
    [natural] Usuń głosy naturalne…
   *[standard] Usuń głosy standardowe…
}
listen-picker-remove-voice = Usuń głos { $voice }…
listen-voices-not-removed = Głosy nie zostały usunięte. { $reason }
listen-language-not-added = Nie dodano języka. { $reason }
listen-audiobook-not-removed = Nie usunięto audiobooka. { $reason }
listen-picker-ready = Gotowe
listen-picker-stop-sample = Zatrzymaj próbkę
listen-picker-play-sample = Odtwórz próbkę
listen-picker-stop-sample-spoken = Zatrzymaj próbkę głosu { $voice }
listen-picker-play-sample-spoken = Odtwórz próbkę głosu { $voice }
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = Jeszcze nie pobrano. Klawisz Tab przechodzi do przycisku „Pobierz”.
listen-picker-download-voice-spoken = Pobierz głos { $voice }, { $size }
listen-picker-try-again-voice-spoken = Spróbuj ponownie pobrać głos { $voice }
listen-picker-note-spoken = Książki (język { $language }) używają głosu { $voice }, { $accent }, chyba że książka ma własny głos.
listen-picker-note-none-spoken = Nie ma jeszcze gotowego głosu (język { $language }).
listen-picker-keys-spoken = Klawisze strzałek w górę i w dół przechodzą od głosu do głosu, a spacja wybiera głos. Przycisk przed głosem odtwarza jego próbkę.
listen-picker-automatic-spoken = Dopóki nie wybierzesz tu głosu, książka w innej pisowni dostaje głos z akcentem tej pisowni.
listen-picker-natural-spoken = Głosy naturalne: jedno pobieranie ({ $size }), które dodaje też języki: { $languages }
listen-picker-natural-alone-spoken = Głosy naturalne: jedno pobieranie ({ $size })
listen-picker-standard-spoken = Głosy standardowe: { $sizes } na każdy głos
listen-picker-natural-ready-spoken = Głosy naturalne: gotowe
listen-picker-done = Gotowe
listen-audiobook-not-made = Audiobook nie został utworzony. { $reason }
listen-audiobook-not-stopped = Tworzenie audiobooka nie zostało zatrzymane. { $reason }
listen-audiobook-not-loaded = Aplikacja { -brand-name } nie mogła sprawdzić audiobooka. { $reason }
listen-sample-not-played = Próbka nie została odtworzona. { $reason }
listen-sample-not-stopped = Próbka nie została zatrzymana. { $reason }
listen-voices-not-loaded = Nie udało się wczytać głosów. { $reason }
