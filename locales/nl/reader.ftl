reader-image-no-description = Afbeelding zonder beschrijving

reader-page-document = Pagina
reader-scroll-document = Scrollweergave

reader-math-part = { $words } { $role }

reader-track = Leespositie in het boek

reader-page-line = p. { $page } van { $total }
reader-page-line-counting = p. { $page } van …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Pagina { $page } van { $total }
reader-spoken-page-counting = Pagina { $page }
reader-spoken-pages-of = Pagina’s { $first } tot en met { $last } van { $total }
reader-spoken-pages-counting = Pagina’s { $first } tot en met { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. De pagina’s van deze weergave worden opnieuw geteld.
reader-pages-view = Paginaweergave
reader-spoken-place-caret = { $place }. Deze regel staat op pagina { $page }.
reader-page-no-text = Geen tekst op deze pagina
reader-page-images-no-text = { $count ->
    [one] Eén afbeelding en geen tekst op deze pagina
   *[other] { $count } afbeeldingen en geen tekst op deze pagina
}

reader-add-target-books = { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
reader-add-to-library = Voeg toe aan { $library }
reader-file-place-not-saved = Je leespositie wordt niet bewaard
reader-file-place-not-saved-until-add = Je leespositie wordt pas bewaard als je dit boek toevoegt
reader-file-no-highlights = Voeg het boek toe om markeringen te bewaren
reader-file-no-bookmark-tip = Voeg het boek toe aan een bibliotheek om een bladwijzer te bewaren
reader-file-no-bookmarks = Voeg het boek toe aan een bibliotheek om een bladwijzer te bewaren.
reader-opened-from-own = Geopend vanuit { $library }.
reader-opened-from-named = Geopend vanuit je { $library }.
reader-opened-from = Geopend vanuit je bibliotheek ‘{ $library }’.
reader-opened-at-device-place = Geopend op je leespositie van { $device }.
reader-other-files = { $count ->
    [one] { -brand-name } opent één boek tegelijk. Het andere bestand is niet geopend. Open het afzonderlijk.
   *[other] { -brand-name } opent één boek tegelijk. De andere { $count } bestanden zijn niet geopend. Open elk bestand afzonderlijk.
}

reader-pages-left-chapter = { $count ->
    [one] Nog 1 pagina in dit hoofdstuk
   *[other] Nog { $shown } pagina’s in dit hoofdstuk
}
reader-pages-left-chapter-last = Laatste pagina van dit hoofdstuk
reader-pages-left-book = { $count ->
    [one] Nog 1 pagina in dit boek
   *[other] Nog { $shown } pagina’s in dit boek
}
reader-private-nothing-saved = Er wordt niets bewaard
reader-private-saved-page = Je bewaarde leespositie blijft op p. { $page }
reader-private-saved-place = Je bewaarde leespositie blijft ongewijzigd
reader-back-to-place = Terug naar { $place }

reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · deze pagina
reader-bookmark-here = deze pagina
reader-bookmark-tip-private = Geen bladwijzers bij privé lezen
reader-bookmark-tip-remove = Haal bladwijzer weg · { $shortcut }
reader-bookmark-tip-add = Voeg bladwijzer toe · { $shortcut }
reader-full-screen = Volledig scherm
reader-full-screen-tip = Volledig scherm · { $shortcut }
reader-full-screen-exit = Verlaat volledig scherm
reader-full-screen-exit-tip = Verlaat volledig scherm · { $shortcut }
reader-full-screen-spoken = Volledig scherm. De balken zijn verborgen. Met { $shortcut } verlaat je volledig scherm.
reader-full-screen-left = Volledig scherm uit.
reader-bookmark-marks-page = Zet een bladwijzer bij pagina { $page }
reader-bookmarks-empty-private = Bij privé lezen wordt geen bladwijzer bewaard.
reader-bookmarks-empty-place = Druk op { $shortcut } om een bladwijzer op deze plek te zetten.
reader-bookmarks-empty-page = Druk op { $shortcut } om een bladwijzer bij deze pagina te zetten.

reader-contents-page-here = { $page } · je bent hier
reader-contents-here = je bent hier

reader-find-no-matches = Geen resultaten
reader-find-position = { $current } van { $count }
reader-find-matches = { $count ->
    [one] 1 resultaat
   *[other] { $shown } resultaten
}
reader-find-count = { $count ->
    [one] 1 resultaat · hoofdletterongevoelig, ook binnen woorden
   *[other] { $shown } resultaten · hoofdletterongevoelig, ook binnen woorden
}
reader-find-place-page = p. { $page }

reader-lookup-download = Download { $name }
reader-lookup-stop = Stop
reader-lookup-try-again = Probeer opnieuw
reader-lookup-not-ready = Geen woordenboek klaar voor gebruik
reader-lookup-downloading = { $name } wordt gedownload
reader-lookup-ready = { $name } is klaar voor gebruik
reader-lookup-stop-spoken = Stop de download van { $name }
reader-lookup-getting-ready-spoken = { $name } wordt voorbereid
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows heeft geen eigen woordenboek.
   *[other] Linux heeft geen eigen woordenboek.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows heeft geen eigen woordenboek. { $offer }
   *[other] Linux heeft geen eigen woordenboek. { $offer }
}
reader-lookup-offer = { $name } werkt offline.
reader-lookup-offer-language = { $name } werkt offline, in het { $language }.
reader-lookup-offer-size = { $name } werkt offline: eenmalig een download van ongeveer { $size }.
reader-lookup-offer-language-size = { $name } werkt offline, in het { $language }: eenmalig een download van ongeveer { $size }.
reader-lookup-speaking-voice = Voorlezen, { $voice }
reader-lookup-speaking = Voorlezen

reader-footnote-title-label = Voetnoot { $label }
reader-footnote-title = Voetnoot
reader-open-away = { $title } is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
reader-open-away-no-title = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
reader-key-selected = { $words }, geselecteerd
reader-end-of-book = Einde van het boek
reader-start-of-book = Begin van het boek
reader-caret-cell = Rij { $row }, kolom { $column }
reader-caret-cell-header = Rij { $row }, kolom { $column }, { $header }
reader-caret-highlight = Markering ({ $colour })
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Zoek ‘{ $text }’ op
reader-find-label = Zoek ‘{ $text }’ in het boek

reader-text-size = { $size } pt
reader-spacing-normal = Normaal
reader-spacing-custom = Aangepast
reader-font-failed = ‘{ $name }’ kon niet worden toegevoegd. { $reason }

reader-private = Privé lezen · er wordt niets bewaard
reader-private-spoken = Privé lezen: er wordt niets bewaard
reader-back-library = Bibliotheek
reader-back-library-tip = Terug naar de bibliotheek
reader-back-book-tip = Terug naar het boek
reader-back-book-spoken = Terug naar { $title }
reader-back-book-spoken-tip = Sluit dit boek en gaat terug naar waar je het opende
reader-aa = Aa
reader-contents = Inhoud
reader-find = Zoek
reader-find-tip = Zoek in dit boek { $shortcut }
reader-text = Tekst
reader-text-tip = Tekst en opmaak
reader-contents-holds = De hoofdstukken en de bladwijzers
reader-text-holds = De grootte, de paginakleur, de stijl, het lettertype, de afstand en de opmaak
reader-keys-spoken = Met de pijltoetsen omhoog en omlaag lees je een regel. Met de Page Down-toets sla je de pagina om. Met de Tab-toets ga je naar de volgende link of voetnoot, en met de Return-toets volg je die. Met de Shift-toets en een pijltoets selecteer je tekst, en met { $word } selecteer je een woord. Met { $start } ga je naar het begin van het boek, en met { $end } naar het einde van het boek. Met { $page } ga je naar een pagina op nummer. Met { $menu } open je het menu van de tekst. Met { $toolbar } ga je naar de knoppenbalk. { $tab ->
    [highlights] Met { $highlights } open je de markeringen van het boek. F1 zegt deze toetsen opnieuw.
   *[none] F1 zegt deze toetsen opnieuw.
}
reader-previous-page = Vorige pagina
reader-next-page = Volgende pagina
reader-loading = Laden…

reader-contents-close = Sluit
reader-contents-close-spoken = Sluit het paneel Inhoud
reader-contents-tab = Inhoud
reader-bookmarks-tab = Bladwijzers
reader-contents-no-match = Geen hoofdstuk met deze naam
reader-contents-filter-spoken = { $count ->
    [one] 1 hoofdstuk: { $first }. Met de pijltoets omlaag ga je ernaartoe.
   *[other] { $count } hoofdstukken, het eerste: { $first }. Met de pijltoets omlaag ga je ernaartoe.
}
reader-contents-panel = Inhoud
reader-contents-tabs = Inhoud en bladwijzers
reader-contents-panel-spoken = De tabbladen Inhoud en Bladwijzers staan boven aan het paneel.
reader-contents-row-page = { $title }, pagina { $page }
reader-contents-row-page-here = { $title }, pagina { $page }, je bent hier
reader-contents-row-here = { $title }, je bent hier
reader-contents-parts = Onderdelen van { $title }
reader-bookmarks-none = Nog geen bladwijzers
reader-bookmark-remove-tip = Haal bladwijzer weg
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Met de Tab-toets of { $menu } ga je naar ‘Haal weg’.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Bladwijzer weggehaald
reader-bookmark-remove-spoken = Haal bladwijzer weg: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Haal bladwijzer weg: { $title }
reader-bookmark-added = Bladwijzer toegevoegd
reader-bookmark-added-page = Bladwijzer toegevoegd op pagina { $page }
reader-bookmark-added-spread = Bladwijzer toegevoegd aan het begin van pagina { $page }, op de pagina’s { $page } tot en met { $last }
reader-bookmarks-none-spoken = Nog geen bladwijzers. { $line }
reader-highlights-tab = Markeringen
reader-highlights-tab-tip = Markeringen { $shortcut }
reader-contents-panel-highlights = Inhoud, bladwijzers en markeringen
reader-contents-tabs-highlights = Inhoud, bladwijzers en markeringen
reader-contents-panel-highlights-spoken = De tabbladen Inhoud, Bladwijzers en Markeringen staan boven aan het paneel.
reader-highlights-list = Markeringen van dit boek
reader-highlight-row-spoken = Markering ({ $colour }), { $chapter }, pagina { $page }: { $text }
reader-highlight-row-spoken-about = Markering ({ $colour }), { $chapter }, ongeveer pagina { $page }: { $text }
reader-highlight-row-spoken-no-page = Markering ({ $colour }), { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Notitie: { $note }
reader-highlight-row-spoken-note-ended = { $row } Notitie: { $note }
reader-highlight-row-keys = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering. Met de Return-toets toon je de markering op de pagina, met de kleuren, de notitie, ‘Kopieer’ en ‘Verwijder markering’.
reader-highlight-row-keys-private = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering. Met de Return-toets toon je de markering op de pagina.
reader-highlights-none = Nog geen markeringen
reader-highlights-empty-line = Selecteer woorden op de pagina en kies daarna een kleur.
reader-highlights-empty-private = Bij privé lezen worden geen markeringen gemaakt.
reader-highlights-none-spoken = Nog geen markeringen. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Deze kopie heeft je markering niet
   *[other] Deze kopie heeft je { $count } markeringen niet
}
reader-highlights-not-loaded = De markeringen konden niet worden geladen
reader-highlights-not-loaded-spoken = De markeringen konden niet worden geladen. { $reason }
reader-highlights-try-again = Probeer opnieuw
reader-highlights-export = Exporteer
reader-highlights-open-in-notebook = Open in Notitieboek

reader-find-previous-tip = Vorig resultaat { $shortcut }
reader-find-next-tip = Volgend resultaat { $shortcut }
reader-find-done = Gereed
reader-back-tip = Terug naar waar je las { $shortcut }
reader-back-spoken-tip = Gaat terug naar waar je las
reader-stay-here = Blijf hier
reader-stay-spoken-tip = Maakt deze pagina je leespositie, waar het boek de volgende keer opent
reader-back-kept = Je leespositie blijft op { $place }. Druk op de Esc-toets en daarna op de Tab-toets om ‘Terug naar { $place }’ en ‘Blijf hier’ in de onderbalk te bereiken.
reader-back-offered = Je was bij { $place }. Druk op { $shortcut } om daarheen terug te gaan.
reader-stayed = Je leespositie is nu hier
reader-find-spoken-match = Resultaat { $current } van { $count }: { $context }
reader-find-spoken-position = Resultaat { $current } van { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Resultaat { $current } van { $count }: { $context }. Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }: { $context }. Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}
reader-find-spoken-position-keys = { $total ->
    [one] Resultaat { $current } van { $count }. Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }. Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Resultaat { $current } van { $count }: { $context } Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }: { $context } Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}

reader-go-to-page-pages-tip = Ga naar pagina… { $shortcut } · Pagina’s bij deze tekstgrootte
reader-go-to-page-title = Ga naar pagina
reader-go-to-page-field = Pagina
reader-go-to-page-go = Ga

reader-listen = Luister
reader-listen-tip = Luister · selecteer een woord om daar te beginnen
reader-listen-stop-tip = Stop met luisteren
reader-listen-back-to-voice = Terug naar voorlezen
reader-listen-back-to-voice-tip = Toon de zin die wordt voorgelezen
reader-listen-here = Luister vanaf hier
reader-listen-here-tip = Luister vanaf het begin van deze pagina
reader-listen-no-voices = Nog geen stemmen in het { $language }.
reader-listen-close = Sluit
reader-listen-offer-stop = Stop
reader-listen-offer-voices = Stemmen…
reader-listen-offer-later = Niet nu
reader-listen-offer-try-again = Probeer opnieuw
reader-listen-offer-download = Download
reader-listen-pause-tip = Pauzeer · Spatiebalk
reader-listen-play-tip = Speel af · Spatiebalk
reader-listen-ended = Het einde van het boek
reader-listen-started = Luisteren met { $voice }. De afspeelbalk staat onder de pagina: met de Tab-toets bereik je die na het paginanummer.
reader-listen-started-no-voice = Luisteren. De afspeelbalk staat onder de pagina: met de Tab-toets bereik je die na het paginanummer.
reader-listen-chapter = Hoofdstuk: { $title }
reader-listen-previous = Vorige zin
reader-listen-next = Volgende zin
reader-listen-speed = Snelheid
reader-listen-voices = Stemmen…
reader-listen-player = Luisteren
reader-listen-player-chapter-left = Luisteren, { $chapter }, { $left }
reader-listen-player-chapter = Luisteren, { $chapter }
reader-listen-player-left = Luisteren, { $left }
reader-listen-speed-spoken = Snelheid, { $speed }
reader-listen-voice-spoken = Stem, { $voice }
reader-listen-voice-menu = Stem
reader-listen-voice-menu-book = De stem die je hier kiest, wordt de stem van dit boek.
reader-listen-voice-automatic-tip = ‘Automatisch’ heeft { $voice } gekozen: dit boek heeft geen eigen stem. Met de Return-toets wordt { $voice } de stem van dit boek.
reader-listen-spoken-tip = Leest het boek voor: de ingesproken audio als het boek die heeft, anders een stem.

reader-lookup-phrases = Uitdrukkingen
reader-lookup-derivatives = Afleidingen
reader-lookup-origin = Herkomst
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Bijvoorbeeld: { $example }
reader-lookup-spoken-parent = Uit het item { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = In Mijn woorden
reader-lookup-save = Bewaar in Mijn woorden
reader-lookup-unsave-tip = Haal weg uit Mijn woorden
reader-lookup-looked-up = Opgezocht{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Geen item in de woordenboeken op deze Mac.
   *[other] Geen item in de woordenboeken op deze computer.
}
reader-lookup-turn-on-more = Schakel meer woordenboeken in via Woordenboek › Instellingen.
reader-lookup-settings-path = Instellingen › Lezen › Opzoeken
reader-lookup-listen-tip = Luister vanaf hier
reader-menu-highlight = Markeer
reader-menu-add-note = Voeg notitie toe
reader-menu-edit-note = Wijzig notitie
reader-menu-copy = Kopieer
reader-menu-delete-highlight = Verwijder markering
reader-menu-spoken = { $target }: ‘{ $text }’
reader-menu-spoken-long = { $target } van ‘{ $start }’ tot ‘{ $end }’
reader-menu-spoken-note = { $menu }, met de notitie ‘{ $note }’
reader-menu-spoken-no-note-first = { $target }, geen notitie: ‘{ $text }’
reader-menu-spoken-long-no-note-first = { $target }, geen notitie, van ‘{ $start }’ tot ‘{ $end }’
reader-menu-target-selection = Selectie
reader-menu-target-highlight = Markering
reader-menu-target-highlight-colour = Markering ({ $colour })
reader-menu-add-note-colour-spoken = Voeg notitie toe of wijzig de kleur
reader-menu-edit-note-colour-spoken = Wijzig notitie of kleur
reader-menu-look-up-spoken = Zoek het woord ‘{ $word }’ op
reader-menu-no-text = Hier is geen tekst. Selecteer tekst met de Shift-toets en een pijltoets en druk daarna op de menutoets.
reader-note-placeholder = Schrijf notitie.
reader-find-placeholder = Zoek in het boek
reader-contents-placeholder = Zoek hoofdstuk

reader-highlight-colour = Kleur
reader-highlight-popover = Markering
reader-highlight-popover-spoken = Met de Esc-toets ga je terug naar de pagina; de markering blijft.
reader-highlight-delete = Verwijder markering
reader-highlight-copy = Kopieer
reader-highlight-add-note = Voeg notitie toe
reader-highlight-edit-note = Wijzig notitie
reader-highlight-edit-note-tip = Wijzig notitie
reader-note-new-line = { $shortcut } voor een nieuwe regel
reader-note-editor-spoken = { $shortcut } voor een nieuwe regel. De kleur van de markering staat vóór de notitie: druk twee keer op { $back }.
reader-note-cancel = Annuleer
reader-note-save = Bewaar notitie
reader-note-cancel-spoken-tip = Laat de notitie zoals die was. Een nieuwe kleur is al bewaard.
reader-note-save-spoken-tip = Bewaart de notitie. Een nieuwe kleur is al bewaard.
reader-note-saved = Notitie bewaard
reader-highlight-saved-no-note = Markering bewaard zonder notitie
reader-highlight-colour-saved = Kleur van de markering: { $colour }
reader-highlight-made = Markering ({ $colour }) gemaakt: ‘{ $text }’
reader-highlight-made-no-text = Markering ({ $colour }) gemaakt
reader-highlight-not-saved = De markering is niet bewaard. { $reason }
reader-highlight-colour-not-saved = De kleur van de markering is niet bewaard. { $reason }
reader-highlight-not-deleted = De markering is niet verwijderd. { $reason }
reader-highlight-not-restored = De markering is niet teruggezet. { $reason }
reader-note-not-saved = De notitie is niet bewaard. { $reason }
reader-setting-not-saved = De instelling is niet bewaard. { $reason }
reader-font-not-removed = Het lettertype is niet weggehaald. { $reason }
reader-bookmark-not-saved = De bladwijzer is niet bewaard. { $reason }
reader-bookmark-not-removed = De bladwijzer is niet weggehaald. { $reason }
reader-word-not-saved = Het woord is niet bewaard. { $reason }
reader-word-not-removed = Het woord is niet weggehaald. { $reason }
reader-place-not-saved = Je leespositie is niet bewaard. { $reason }
reader-chapter-not-loaded = Het hoofdstuk kon niet worden geladen. { $reason }
reader-word-not-looked-up = Het woord is niet opgezocht. { $reason }
reader-search-stopped = De zoekopdracht is gestopt. { $reason }
reader-listen-not-started = Het luisteren is niet gestart. { $reason }
reader-listen-not-stopped = Het luisteren is niet gestopt. { $reason }
reader-listen-not-moved = Het luisteren is niet naar de andere plaats gegaan. { $reason }
reader-listen-voice-not-changed = De stem is niet gewijzigd. { $reason }
reader-listen-not-followed = De pagina heeft de stem niet gevolgd. { $reason }
reader-selection-add-note = Voeg notitie toe
reader-selection-private = Geen markeringen bij privé lezen
reader-selection-copy-tip = Kopieer { $shortcut }
reader-selection-find = Zoek in het boek
reader-selection-look-up = Zoek op · of houd een woord ingedrukt
reader-selection-listen = Luister vanaf hier
reader-footnote-go-to-note = Ga naar voetnoot
reader-picture-title = Afbeelding
reader-picture-opens = Opent de afbeelding in het hele venster
reader-picture-back = Terug naar de pagina
reader-picture-back-tip = Terug naar de pagina · Esc
reader-picture-fit = Terug naar passend formaat · { $shortcut }
reader-picture-keys = Met de Esc-toets ga je terug naar de pagina. Met { $larger } vergroot je de afbeelding, en met de pijltoetsen verschuif je die.
reader-notes-heading = Voetnoten
reader-text-font = Lettertype
reader-text-spacing = Afstand
reader-text-layout = Opmaak
reader-text-add-font-prompt = Voeg toe
reader-text-remove-font = Haal lettertype weg
reader-text-add-font = Voeg lettertype toe…
reader-text-font-missing = Niet op deze computer
reader-text-smaller = Kleinere tekst
reader-text-larger = Grotere tekst
reader-text-page-colour = Paginakleur
reader-text-choice-place-spoken = { $index } van { $count }
reader-text-page-app-tip = Volgt de lichte of donkere weergave van de app
reader-text-customize-row = Pas aan
reader-text-customize-title = Pas aan
reader-text-customize-spoken = Pas aan, lettertype { $font }, weergave { $view }
reader-text-customize-tip = Opent het lettertype, de afstand en de opmaak.
reader-text-page = Pagina
reader-text-style = Stijl
reader-text-fonts-note = Atkinson is gemaakt voor slechtzienden. Lexend is gemaakt om makkelijker te lezen.
reader-text-font-low-vision-spoken = Gemaakt voor slechtzienden, { $index } van { $count }
reader-text-font-easier-reading-spoken = Gemaakt om makkelijker te lezen, { $index } van { $count }
reader-text-page-app-spoken = Volgt het thema van de app, licht of donker, { $index } van { $count }
reader-text-line = Regels
reader-text-letters = Letters
reader-text-words = Woorden
reader-text-line-spoken = Regelafstand
reader-text-letters-spoken = Letterafstand
reader-text-words-spoken = Woordafstand
reader-text-view = Weergave
reader-text-margins = Marges
reader-text-page-turn = Bladeren
reader-text-turn-spoken = Bladeren, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = ‘Minder beweging’ staat aan: pagina’s vervagen.
reader-text-back = Tekst
reader-text-back-spoken = Terug naar Tekst en opmaak
reader-text-reset-to-style = Zet terug naar { $style }
reader-text-applies = { $system ->
    [mac] Geldt voor elk boek op deze Mac.
   *[other] Geldt voor elk boek op deze computer.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Pas aan: het lettertype, de afstand en de opmaak. Geldt voor elk boek op deze Mac.
   *[other] Pas aan: het lettertype, de afstand en de opmaak. Geldt voor elk boek op deze computer.
}
reader-opening = Het boek wordt geopend
reader-file-not-in-library = Niet in je bibliotheek
reader-file-not-in-library-tip = Er wordt niets bewaard tot het boek in een bibliotheek staat
reader-add-menu-heading = Voeg toe aan
reader-notice-dismiss = Sluit

reader-toc-section = Sectie { $number }
