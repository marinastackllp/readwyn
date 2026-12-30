reader-image-no-description = Bild ohne Beschreibung

reader-page-document = Seite
reader-scroll-document = Ansicht „Scrollen“

reader-math-part = { $words } { $role }

reader-track = Lesestelle im Buch

reader-page-line = S. { $page } von { $total }
reader-page-line-counting = S. { $page } von …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Seite { $page } von { $total }
reader-spoken-page-counting = Seite { $page }
reader-spoken-pages-of = Seiten { $first } bis { $last } von { $total }
reader-spoken-pages-counting = Seiten { $first } bis { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. Die Seiten dieser Ansicht werden neu gezählt.
reader-pages-view = Ansicht „Seiten“
reader-spoken-place-caret = { $place }. Diese Zeile ist auf Seite { $page }.
reader-page-no-text = Kein Text auf dieser Seite
reader-page-images-no-text = { $count ->
    [one] Ein Bild und kein Text auf dieser Seite
   *[other] { $count } Bilder und kein Text auf dieser Seite
}

reader-add-target-books = { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
reader-add-to-library = Zu „{ $library }“ hinzufügen
reader-file-place-not-saved = Deine Lesestelle wird nicht gespeichert
reader-file-place-not-saved-until-add = Deine Lesestelle wird erst gespeichert, wenn du dieses Buch hinzufügst
reader-file-no-highlights = Füge das Buch hinzu, um Markierungen zu behalten
reader-file-no-bookmark-tip = Füge das Buch einer Bibliothek hinzu, um ein Lesezeichen zu behalten
reader-file-no-bookmarks = Füge das Buch einer Bibliothek hinzu, um ein Lesezeichen zu behalten.
reader-opened-from-own = Aus „{ $library }“ geöffnet.
reader-opened-from-named = Aus deiner Bibliothek „{ $library }“ geöffnet.
reader-opened-from = Aus deiner Bibliothek „{ $library }“ geöffnet.
reader-opened-at-device-place = An deiner Lesestelle vom Gerät ({ $device }) geöffnet.
reader-other-files = { $count ->
    [one] { -brand-name } öffnet jeweils nur ein Buch. Die andere Datei wurde nicht geöffnet. Öffne sie einzeln.
   *[other] { -brand-name } öffnet jeweils nur ein Buch. Die anderen { $count } Dateien wurden nicht geöffnet. Öffne jede einzeln.
}

reader-pages-left-chapter = { $count ->
    [one] 1 Seite im Kapitel übrig
   *[other] { $shown } Seiten im Kapitel übrig
}
reader-pages-left-chapter-last = Letzte Seite im Kapitel
reader-pages-left-book = { $count ->
    [one] 1 Seite im Buch übrig
   *[other] { $shown } Seiten im Buch übrig
}
reader-private-nothing-saved = Nichts wird gespeichert
reader-private-saved-page = Deine gespeicherte Lesestelle bleibt auf S. { $page }
reader-private-saved-place = Deine gespeicherte Lesestelle bleibt, wo sie war
reader-back-to-place = Zurück zu { $place }

reader-bookmark-page = S. { $page }
reader-bookmark-page-here = S. { $page } · diese Seite
reader-bookmark-here = diese Seite
reader-bookmark-tip-private = Keine Lesezeichen beim privaten Lesen
reader-bookmark-tip-remove = Lesezeichen entfernen · { $shortcut }
reader-bookmark-tip-add = Lesezeichen hinzufügen · { $shortcut }
reader-full-screen = Vollbild
reader-full-screen-tip = Vollbild · { $shortcut }
reader-full-screen-exit = Vollbild beenden
reader-full-screen-exit-tip = Vollbild beenden · { $shortcut }
reader-full-screen-spoken = Vollbild. Die Leisten sind ausgeblendet. { $shortcut } beendet das Vollbild.
reader-full-screen-left = Vollbild beendet.
reader-bookmark-marks-page = Setzt ein Lesezeichen auf Seite { $page }
reader-bookmarks-empty-private = Beim privaten Lesen werden keine Lesezeichen gespeichert.
reader-bookmarks-empty-place = Drücke { $shortcut }, um ein Lesezeichen für diese Stelle zu setzen.
reader-bookmarks-empty-page = Drücke { $shortcut }, um ein Lesezeichen für diese Seite zu setzen.

reader-contents-page-here = { $page } · du bist hier
reader-contents-here = du bist hier

reader-find-no-matches = Keine Treffer
reader-find-position = { $current } von { $count }
reader-find-matches = { $count ->
    [one] 1 Treffer
   *[other] { $shown } Treffer
}
reader-find-count = { $count ->
    [one] 1 Treffer · Groß-/Kleinschreibung ignoriert, auch in Wörtern
   *[other] { $shown } Treffer · Groß-/Kleinschreibung ignoriert, auch in Wörtern
}
reader-find-place-page = S. { $page }

reader-lookup-download = { $name } herunterladen
reader-lookup-stop = Stoppen
reader-lookup-try-again = Erneut versuchen
reader-lookup-not-ready = Kein Wörterbuch ist bereit
reader-lookup-downloading = { $name } wird heruntergeladen
reader-lookup-ready = { $name } ist bereit
reader-lookup-stop-spoken = Herunterladen von { $name } stoppen
reader-lookup-getting-ready-spoken = { $name } wird vorbereitet
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows hat kein eigenes Wörterbuch.
   *[other] Linux hat kein eigenes Wörterbuch.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows hat kein eigenes Wörterbuch. { $offer }
   *[other] Linux hat kein eigenes Wörterbuch. { $offer }
}
reader-lookup-offer = { $name } funktioniert offline.
reader-lookup-offer-language = { $name } funktioniert offline, auf { $language }.
reader-lookup-offer-size = { $name } funktioniert offline: etwa { $size }, einmalig.
reader-lookup-offer-language-size = { $name } funktioniert offline, auf { $language }: etwa { $size }, einmalig.
reader-lookup-speaking-voice = Wird vorgelesen, { $voice }
reader-lookup-speaking = Wird vorgelesen

reader-footnote-title-label = Fußnote { $label }
reader-footnote-title = Fußnote
reader-open-away = { $title } ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
reader-open-away-no-title = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
reader-key-selected = { $words }, ausgewählt
reader-end-of-book = Ende des Buchs
reader-start-of-book = Anfang des Buchs
reader-caret-cell = Zeile { $row }, Spalte { $column }
reader-caret-cell-header = Zeile { $row }, Spalte { $column }, { $header }
reader-caret-highlight = Markierung in { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = „{ $text }“ nachschlagen
reader-find-label = „{ $text }“ im Buch suchen

reader-text-size = { $size } pt
reader-spacing-normal = Normal
reader-spacing-custom = Angepasst
reader-font-failed = „{ $name }“ konnte nicht hinzugefügt werden. { $reason }

reader-private = Privates Lesen · nichts wird gespeichert
reader-private-spoken = Privates Lesen: Nichts wird gespeichert
reader-back-library = Bibliothek
reader-back-library-tip = Zurück zur Bibliothek
reader-back-book-tip = Zurück zum Buch
reader-back-book-spoken = Zurück zu { $title }
reader-back-book-spoken-tip = Schließt dieses Buch und führt dorthin zurück, wo du es geöffnet hast
reader-aa = Aa
reader-contents = Inhalt
reader-find = Suchen
reader-find-tip = In diesem Buch suchen { $shortcut }
reader-text = Text
reader-text-tip = Text und Layout
reader-contents-holds = Die Kapitel und die Lesezeichen
reader-text-holds = Größe, Seitenfarbe, Stil, Schrift, Abstand und Layout
reader-keys-spoken = Die Pfeiltasten nach oben und unten lesen eine Zeile vor. Die Taste „Bild ab“ blättert die Seite um. Tab führt zum nächsten Link oder zur nächsten Fußnote, und die Eingabetaste öffnet das Ziel. Die Umschalttaste mit einer Pfeiltaste wählt Text aus, und { $word } wählt ein Wort aus. { $start } führt zum Anfang des Buchs, und { $end } führt zum Ende des Buchs. { $page } führt anhand der Seitenzahl zu einer Seite. { $menu } öffnet das Menü des Texts. { $toolbar } führt zur Symbolleiste. { $tab ->
    [highlights] { $highlights } öffnet die Markierungen des Buchs. F1 nennt diese Tasten erneut.
   *[none] F1 nennt diese Tasten erneut.
}
reader-previous-page = Vorherige Seite
reader-next-page = Nächste Seite
reader-loading = Wird geladen …

reader-contents-close = Schließen
reader-contents-close-spoken = Bereich „Inhalt“ schließen
reader-contents-tab = Inhalt
reader-bookmarks-tab = Lesezeichen
reader-contents-no-match = Kein Kapitel hat diesen Namen
reader-contents-filter-spoken = { $count ->
    [one] 1 Kapitel: { $first }. Die Pfeiltaste nach unten führt dorthin.
   *[other] { $count } Kapitel, das erste: { $first }. Die Pfeiltaste nach unten führt zu ihnen.
}
reader-contents-panel = Inhalt
reader-contents-tabs = Inhalt und Lesezeichen
reader-contents-panel-spoken = Die Tabs „Inhalt“ und „Lesezeichen“ sind oben im Bereich.
reader-contents-row-page = { $title }, Seite { $page }
reader-contents-row-page-here = { $title }, Seite { $page }, du bist hier
reader-contents-row-here = { $title }, du bist hier
reader-contents-parts = Teile von { $title }
reader-bookmarks-none = Noch keine Lesezeichen
reader-bookmark-remove-tip = Lesezeichen entfernen
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab oder { $menu } führt zu „Entfernen“.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Lesezeichen entfernt
reader-bookmark-remove-spoken = Lesezeichen entfernen: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Lesezeichen entfernen: { $title }
reader-bookmark-added = Lesezeichen hinzugefügt
reader-bookmark-added-page = Lesezeichen auf Seite { $page } hinzugefügt
reader-bookmark-added-spread = Lesezeichen am Anfang von Seite { $page } hinzugefügt, auf der Doppelseite mit den Seiten { $page } bis { $last }
reader-bookmarks-none-spoken = Noch keine Lesezeichen. { $line }
reader-highlights-tab = Markierungen
reader-highlights-tab-tip = Markierungen { $shortcut }
reader-contents-panel-highlights = Inhalt, Lesezeichen und Markierungen
reader-contents-tabs-highlights = Inhalt, Lesezeichen und Markierungen
reader-contents-panel-highlights-spoken = Die Tabs „Inhalt“, „Lesezeichen“ und „Markierungen“ sind oben im Bereich.
reader-highlights-list = Markierungen in diesem Buch
reader-highlight-row-spoken = Markierung in { $colour }, { $chapter }, Seite { $page }: { $text }
reader-highlight-row-spoken-about = Markierung in { $colour }, { $chapter }, etwa Seite { $page }: { $text }
reader-highlight-row-spoken-no-page = Markierung in { $colour }, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Notiz: { $note }
reader-highlight-row-spoken-note-ended = { $row } Notiz: { $note }
reader-highlight-row-keys = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung. Die Eingabetaste zeigt die Markierung auf ihrer Seite, mit ihren Farben, ihrer Notiz, „Kopieren“ und „Löschen“.
reader-highlight-row-keys-private = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung. Die Eingabetaste zeigt die Markierung auf ihrer Seite.
reader-highlights-none = Noch keine Markierungen
reader-highlights-empty-line = Wähle Wörter auf der Seite aus und wähle dann eine Farbe.
reader-highlights-empty-private = Beim privaten Lesen entstehen keine Markierungen.
reader-highlights-none-spoken = Noch keine Markierungen. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Diese Kopie enthält deine Markierung nicht
   *[other] Diese Kopie enthält deine { $count } Markierungen nicht
}
reader-highlights-not-loaded = Die Markierungen konnten nicht geladen werden
reader-highlights-not-loaded-spoken = Die Markierungen konnten nicht geladen werden. { $reason }
reader-highlights-try-again = Erneut versuchen
reader-highlights-export = Exportieren
reader-highlights-open-in-notebook = Im Notizbuch öffnen

reader-find-previous-tip = Vorheriger Treffer { $shortcut }
reader-find-next-tip = Nächster Treffer { $shortcut }
reader-find-done = Fertig
reader-back-tip = Zurück zu deiner Lesestelle { $shortcut }
reader-back-spoken-tip = Führt dorthin zurück, wo du gelesen hast
reader-stay-here = Hier bleiben
reader-stay-spoken-tip = Macht diese Seite zu deiner Lesestelle, an der sich das Buch beim nächsten Mal öffnet
reader-back-kept = Deine Lesestelle bleibt bei { $place }. Drücke Esc und dann Tab, um „Zurück zu { $place }“ und „Hier bleiben“ in der Fußzeile zu erreichen.
reader-back-offered = Du warst bei { $place }. Drücke { $shortcut }, um dorthin zurückzugehen.
reader-stayed = Deine Lesestelle ist jetzt hier
reader-find-spoken-match = Treffer { $current } von { $count }: { $context }
reader-find-spoken-position = Treffer { $current } von { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Treffer { $current } von { $count }: { $context }. Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }: { $context }. Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}
reader-find-spoken-position-keys = { $total ->
    [one] Treffer { $current } von { $count }. Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }. Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Treffer { $current } von { $count }: { $context } Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }: { $context } Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}

reader-go-to-page-pages-tip = Gehe zu Seite … { $shortcut } · Seiten bei dieser Textgröße
reader-go-to-page-title = Gehe zu Seite
reader-go-to-page-field = Seite
reader-go-to-page-go = Los

reader-listen = Anhören
reader-listen-tip = Anhören · ein Wort auswählen, um dort zu beginnen
reader-listen-stop-tip = Anhören stoppen
reader-listen-back-to-voice = Zurück zur Stimme
reader-listen-back-to-voice-tip = Gerade vorgelesenen Satz anzeigen
reader-listen-here = Hier anhören
reader-listen-here-tip = Ab dem Anfang dieser Seite anhören
reader-listen-no-voices = Noch keine Stimmen für { $language }.
reader-listen-close = Schließen
reader-listen-offer-stop = Stoppen
reader-listen-offer-voices = Stimmen …
reader-listen-offer-later = Nicht jetzt
reader-listen-offer-try-again = Erneut versuchen
reader-listen-offer-download = Herunterladen
reader-listen-pause-tip = Pausieren · Leertaste
reader-listen-play-tip = Wiedergeben · Leertaste
reader-listen-ended = Das Ende des Buchs
reader-listen-started = Wird mit { $voice } vorgelesen. Die Wiedergabeleiste ist unter der Seite: Tab erreicht sie nach der Seitenzahl.
reader-listen-started-no-voice = Wird vorgelesen. Die Wiedergabeleiste ist unter der Seite: Tab erreicht sie nach der Seitenzahl.
reader-listen-chapter = Kapitel: { $title }
reader-listen-previous = Vorheriger Satz
reader-listen-next = Nächster Satz
reader-listen-speed = Geschwindigkeit
reader-listen-voices = Stimmen …
reader-listen-player = Wird vorgelesen
reader-listen-player-chapter-left = Wird vorgelesen, { $chapter }, { $left }
reader-listen-player-chapter = Wird vorgelesen, { $chapter }
reader-listen-player-left = Wird vorgelesen, { $left }
reader-listen-speed-spoken = Geschwindigkeit, { $speed }
reader-listen-voice-spoken = Stimme, { $voice }
reader-listen-voice-menu = Stimme
reader-listen-voice-menu-book = Die Stimme, die du hier wählst, wird zur Stimme dieses Buchs.
reader-listen-voice-automatic-tip = „Automatisch“ hat { $voice } gewählt: Dieses Buch hat keine eigene Stimme. Die Eingabetaste macht { $voice } zur Stimme dieses Buchs.
reader-listen-spoken-tip = Liest das Buch vor: seine aufgezeichnete Vertonung, falls es eine hat, sonst eine Stimme.

reader-lookup-phrases = Wendungen
reader-lookup-derivatives = Ableitungen
reader-lookup-origin = Herkunft
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Zum Beispiel: { $example }
reader-lookup-spoken-parent = Aus dem Eintrag { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = In „Meine Wörter“
reader-lookup-save = In „Meine Wörter“ speichern
reader-lookup-unsave-tip = Aus „Meine Wörter“ entfernen
reader-lookup-looked-up = Nachgeschlagen:{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Kein Eintrag in den Wörterbüchern auf diesem Mac.
   *[other] Kein Eintrag in den Wörterbüchern auf diesem Computer.
}
reader-lookup-turn-on-more = Aktiviere weitere Wörterbücher unter „Lexikon › Einstellungen“.
reader-lookup-settings-path = Einstellungen › Lesen › Nachschlagen
reader-lookup-listen-tip = Ab hier anhören
reader-menu-highlight = Markieren
reader-menu-add-note = Notiz hinzufügen
reader-menu-edit-note = Notiz bearbeiten
reader-menu-copy = Kopieren
reader-menu-delete-highlight = Markierung löschen
reader-menu-spoken = { $target }: „{ $text }“
reader-menu-spoken-long = { $target } von „{ $start }“ bis „{ $end }“
reader-menu-spoken-note = { $menu }, mit der Notiz „{ $note }“
reader-menu-spoken-no-note-first = { $target }, keine Notiz: „{ $text }“
reader-menu-spoken-long-no-note-first = { $target }, keine Notiz, von „{ $start }“ bis „{ $end }“
reader-menu-target-selection = Auswahl
reader-menu-target-highlight = Markierung
reader-menu-target-highlight-colour = Markierung in { $colour }
reader-menu-add-note-colour-spoken = Notiz hinzufügen oder Farbe ändern
reader-menu-edit-note-colour-spoken = Notiz bearbeiten oder Farbe ändern
reader-menu-look-up-spoken = Wort „{ $word }“ nachschlagen
reader-menu-no-text = Hier ist kein Text. Wähle mit der Umschalttaste und einer Pfeiltaste Text aus und drücke dann die Menütaste.
reader-note-placeholder = Notiz schreiben
reader-find-placeholder = Im Buch suchen
reader-contents-placeholder = Kapitel suchen

reader-highlight-colour = Farbe
reader-highlight-popover = Markierung
reader-highlight-popover-spoken = Esc führt zurück zur Seite; die Markierung bleibt.
reader-highlight-delete = Markierung löschen
reader-highlight-copy = Kopieren
reader-highlight-add-note = Notiz hinzufügen
reader-highlight-edit-note = Notiz bearbeiten
reader-highlight-edit-note-tip = Notiz bearbeiten
reader-note-new-line = { $shortcut } für eine neue Zeile
reader-note-editor-spoken = { $shortcut } für eine neue Zeile. Die Farbe der Markierung steht vor der Notiz: Drücke zweimal { $back }.
reader-note-cancel = Abbrechen
reader-note-save = Notiz speichern
reader-note-cancel-spoken-tip = Lässt die Notiz, wie sie war. Eine neue Farbe ist bereits gespeichert.
reader-note-save-spoken-tip = Speichert die Notiz. Eine neue Farbe ist bereits gespeichert.
reader-note-saved = Notiz gespeichert
reader-highlight-saved-no-note = Markierung ohne Notiz gespeichert
reader-highlight-colour-saved = Die Markierung hat jetzt die Farbe { $colour }
reader-highlight-made = Markierung in { $colour } erstellt: „{ $text }“
reader-highlight-made-no-text = Markierung in { $colour } erstellt
reader-highlight-not-saved = Die Markierung wurde nicht gespeichert. { $reason }
reader-highlight-colour-not-saved = Die Farbe der Markierung wurde nicht gespeichert. { $reason }
reader-highlight-not-deleted = Die Markierung wurde nicht gelöscht. { $reason }
reader-highlight-not-restored = Die Markierung wurde nicht wiederhergestellt. { $reason }
reader-note-not-saved = Die Notiz wurde nicht gespeichert. { $reason }
reader-setting-not-saved = Die Einstellung wurde nicht gespeichert. { $reason }
reader-font-not-removed = Die Schrift wurde nicht entfernt. { $reason }
reader-bookmark-not-saved = Das Lesezeichen wurde nicht gespeichert. { $reason }
reader-bookmark-not-removed = Das Lesezeichen wurde nicht entfernt. { $reason }
reader-word-not-saved = Das Wort wurde nicht gespeichert. { $reason }
reader-word-not-removed = Das Wort wurde nicht entfernt. { $reason }
reader-place-not-saved = Deine Lesestelle wurde nicht gespeichert. { $reason }
reader-chapter-not-loaded = Das Kapitel konnte nicht geladen werden. { $reason }
reader-word-not-looked-up = Das Wort wurde nicht nachgeschlagen. { $reason }
reader-search-stopped = Die Suche ist abgebrochen. { $reason }
reader-listen-not-started = Das Anhören wurde nicht gestartet. { $reason }
reader-listen-not-stopped = Das Anhören wurde nicht gestoppt. { $reason }
reader-listen-not-moved = Das Anhören ist nicht zur anderen Stelle gesprungen. { $reason }
reader-listen-voice-not-changed = Die Stimme wurde nicht geändert. { $reason }
reader-listen-not-followed = Die Seite ist der Stimme nicht gefolgt. { $reason }
reader-selection-add-note = Notiz hinzufügen
reader-selection-private = Keine Markierungen beim privaten Lesen
reader-selection-copy-tip = Kopieren { $shortcut }
reader-selection-find = Im Buch suchen
reader-selection-look-up = Nachschlagen · oder ein Wort gedrückt halten
reader-selection-listen = Ab hier anhören
reader-footnote-go-to-note = Zur Fußnote springen
reader-picture-title = Bild
reader-picture-opens = Öffnet das Bild im ganzen Fenster
reader-picture-back = Zurück zur Seite
reader-picture-back-tip = Zurück zur Seite · Esc
reader-picture-fit = Wieder einpassen · { $shortcut }
reader-picture-keys = Esc führt zurück zur Seite. { $larger } vergrößert das Bild, und die Pfeiltasten verschieben es.
reader-notes-heading = Fußnoten
reader-text-font = Schrift
reader-text-spacing = Abstand
reader-text-layout = Layout
reader-text-add-font-prompt = Hinzufügen
reader-text-remove-font = Schrift entfernen
reader-text-add-font = Schrift hinzufügen …
reader-text-font-missing = Nicht auf diesem Computer
reader-text-smaller = Kleinerer Text
reader-text-larger = Größerer Text
reader-text-page-colour = Seitenfarbe
reader-text-choice-place-spoken = { $index } von { $count }
reader-text-page-app-tip = Folgt dem hellen oder dunklen Design der App
reader-text-customize-row = Anpassen
reader-text-customize-title = Anpassen
reader-text-customize-spoken = Anpassen, Schrift { $font }, Ansicht { $view }
reader-text-customize-tip = Öffnet Schrift, Abstand und Layout.
reader-text-page = Seite
reader-text-style = Stil
reader-text-fonts-note = Atkinson wurde für Menschen mit Sehschwäche entwickelt. Lexend wurde für leichteres Lesen entwickelt.
reader-text-font-low-vision-spoken = Für Menschen mit Sehschwäche entwickelt, { $index } von { $count }
reader-text-font-easier-reading-spoken = Für leichteres Lesen entwickelt, { $index } von { $count }
reader-text-page-app-spoken = Folgt dem Design der App, hell oder dunkel, { $index } von { $count }
reader-text-line = Zeile
reader-text-letters = Buchstaben
reader-text-words = Wörter
reader-text-line-spoken = Zeilenabstand
reader-text-letters-spoken = Buchstabenabstand
reader-text-words-spoken = Wortabstand
reader-text-view = Ansicht
reader-text-margins = Ränder
reader-text-page-turn = Umblättern
reader-text-turn-spoken = Umblättern, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = „Weniger Bewegung“ ist aktiviert: Seiten werden überblendet.
reader-text-back = Text
reader-text-back-spoken = Zurück zu „Text und Layout“
reader-text-reset-to-style = Auf { $style } zurücksetzen
reader-text-applies = { $system ->
    [mac] Gilt für jedes Buch auf diesem Mac.
   *[other] Gilt für jedes Buch auf diesem Computer.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Anpassen: Schrift, Abstand und Layout. Gilt für jedes Buch auf diesem Mac.
   *[other] Anpassen: Schrift, Abstand und Layout. Gilt für jedes Buch auf diesem Computer.
}
reader-opening = Buch wird geöffnet
reader-file-not-in-library = Nicht in deiner Bibliothek
reader-file-not-in-library-tip = Nichts wird gespeichert, bis das Buch in einer Bibliothek ist
reader-add-menu-heading = Hinzufügen zu
reader-notice-dismiss = Schließen

reader-toc-section = Abschnitt { $number }
