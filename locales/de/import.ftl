import-add-prompt = Hinzufügen
import-adding-books = Bücher werden hinzugefügt
import-adding-progress = Buch { $current } von { $total } wird hinzugefügt
import-converting-progress = Buch { $current } von { $total } wird in EPUB 3 konvertiert
import-uploading-progress = Buch { $current } von { $total } wird hochgeladen
import-added = { $count ->
    [0] Keine Bücher hinzugefügt.
    [one] 1 Buch hinzugefügt.
   *[other] { $count } Bücher hinzugefügt.
}
import-added-to = { $count ->
    [0] Keine Bücher hinzugefügt.
    [one] 1 Buch zur Bibliothek „{ $library }“ hinzugefügt.
   *[other] { $count } Bücher zur Bibliothek „{ $library }“ hinzugefügt.
}
import-files-skipped = { $count ->
    [one] 1 Datei übersprungen.
   *[other] { $count } Dateien übersprungen.
}
import-already = { $count } bereits in der Bibliothek.
import-no-pages = „{ $name }“ übersprungen: Das Archiv enthält keine Seitenbilder.
import-failed = { $name } konnte nicht hinzugefügt werden: { $reason }
import-more-failed = { $count } weitere fehlgeschlagen.
import-not-reviewed = { $count ->
    [one] 1 Datei sieht wie ein Buch aus, das du hast, und wurde daher nicht hinzugefügt.
   *[other] { $count } Dateien sehen wie Bücher aus, die du hast, und wurden daher nicht hinzugefügt.
}
import-the-library = Ohne Namen

import-drop-accepted = { -brand-name } fügt EPUB-, MOBI-, AZW3-, PDF- und OEB-Dateien sowie CBZ-, CB7- und CBT-Comics hinzu und konvertiert MOBI, AZW3, PDF und OEB in EPUB 3.
import-drop-unsaved = Speichere oder verwirf zuerst deine Änderungen
import-drop-no-library = Öffne eine Bibliothek, um Bücher hinzuzufügen
import-drop-no-library-note = Erstelle zuerst eine Bibliothek oder importiere eine aus calibre.
import-drop-cant-add = { -brand-name } kann diese Dateien nicht hinzufügen
import-drop-cant-add-books = { $system ->
    [mac] Dieser Mac kann keine Bücher hinzufügen
   *[other] Dieser Computer kann keine Bücher hinzufügen
}
import-drop-needs-admin = Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $name } nötig.
import-drop-add = Ablegen, um { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
} zur Bibliothek „{ $library }“ hinzuzufügen
import-drop-skipped = { $count ->
    [one] 1 Datei wird übersprungen.
   *[other] { $count } Dateien werden übersprungen.
}
import-drop-details = { $files ->
    [one] { -brand-name } liest die Details der Datei.
   *[other] { -brand-name } liest die Details der Dateien.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } liest die Details der Datei und konvertiert { $formats } in EPUB 3.
   *[other] { -brand-name } liest die Details der Dateien und konvertiert { $formats } in EPUB 3.
}
import-drop-list-and = { $rest } und { $last }
import-drop-row-skipped = Übersprungen
import-drop-folder = Ordner
import-drop-file = Datei
import-drop-more = und { $count } weitere

import-title = Aus calibre importieren
import-subtitle = { -brand-name } kopiert deine calibre-Bibliothek einmal. calibre bleibt genau so, wie es ist.
import-field-source = calibre-Bibliothek
import-field-into = Importieren in
import-field-keeps = Was übernommen wird
import-keeps-spoken = Was übernommen wird: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Titel, Autoren, Reihen und Tags
import-keep-files = Buchdateien und Cover
import-keep-ids = Buch-IDs und Kennungen
import-keep-ratings = Bewertungen und Rezensionen
import-keep-kobo = Kobo-Lesedaten
import-keep-goodreads = Goodreads-Regale und -⁠Datumsangaben
import-keep-converted = MOBI, AZW3 und PDF in EPUB 3 konvertiert
import-choose = Wählen …
import-choose-name = Andere calibre-Bibliothek wählen …
import-choose-spoken = Aktuelle calibre-Bibliothek: { $folder }
import-scan-spoken = { $line } in { $folder }
import-scan-renamed-spoken = { $found }. Die neue Bibliothek heißt jetzt { $name }.
import-choose-prompt = Wählen
import-reading = Bibliothek wird gelesen …
import-new-library = Neue Bibliothek
import-into-new-spoken = In eine neue Bibliothek importieren
import-name-placeholder = Name der Bibliothek
import-empty = Leer
import-into-empty-spoken = { $name }, leer
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } von { $count }
import-keep-identifiers = Kennungen
import-field-books = Bücher
import-books-comparing = Es wird geprüft, welche Bücher die Bibliothek „{ $library }“ schon hat …
import-books-new = { $new ->
    [0] Die Bibliothek „{ $library }“ hat jedes Buch dieser calibre-Bibliothek.
    [one] 1 Buch ist noch nicht in der Bibliothek „{ $library }“.
   *[other] { $new } Bücher sind noch nicht in der Bibliothek „{ $library }“.
}
import-books-have-note = Hake ein Buch am Ende ab, um eine weitere Kopie zu importieren.
import-books-have = Bereits in „{ $library }“ · { $count }
import-time-after-choose = Die Dauer wird angezeigt, sobald du die Bibliothek gewählt hast.
import-keep-using = Du kannst { -brand-name } weiter verwenden, während der Import läuft. Bücher erscheinen, sobald sie ankommen.
import-cancel = Abbrechen
import-starting = Import wird gestartet
import-window-shows-library = Das Fenster zeigt jetzt die Bibliothek, in die die Bücher kommen.
import-sandbox-choose = Wähle den Ordner deiner calibre-Bibliothek.
import-sandbox-note = { $system ->
    [mac] { -brand-name } kann nur einen Ordner öffnen, den du auswählst. Der Finder öffnet sich in { $default }.
   *[other] { -brand-name } kann nur einen Ordner öffnen, den du auswählst. Das Fenster zum Wählen des Ordners öffnet sich in { $default }.
}
import-sandbox-button = calibre-Bibliothek wählen …

import-device-title = Von { $device } importieren
import-device-menu = Von { $device } importieren …
import-device-welcome-line = Kopiert die Bücher in diese Bibliothek. Der E-⁠Reader bleibt, wie er ist.
import-device-subtitle = { -brand-name } kopiert die Bücher. Der E-⁠Reader bleibt, wie er ist.
import-device-books = Bücher
import-device-reading = E-⁠Reader wird gelesen …
import-device-new = { $count ->
    [one] 1 Buch auf dem E-⁠Reader ist nicht in der Bibliothek „{ $library }“.
   *[other] { $count } Bücher auf dem E-⁠Reader sind nicht in der Bibliothek „{ $library }“.
}
import-device-have = { $count ->
    [one] 1 weiteres ist schon darin.
   *[other] { $count } weitere sind schon darin.
}
import-device-all = Alle Bücher
import-device-chosen = { $chosen } von { $total } ausgewählt
import-device-cannot = Diese Bücher können nicht importiert werden · { $count }
import-device-protected = Hat einen Kopierschutz
import-device-needs-password = Braucht ein Passwort
import-device-cloud = Nur in der Cloud, nicht auf dem E-⁠Reader
import-device-format = { -brand-name } liest keine { $format }-Dateien
import-device-gone = Die Datei fehlt auf dem E-⁠Reader
import-device-damaged = Die Datei ist beschädigt
import-device-read = { $percent } gelesen
import-device-finished = fertig gelesen
import-device-not-opened = nicht geöffnet
import-device-row-spoken = von { $author }. { $facts }
import-device-sync = Fortschritt, Markierungen und Notizen kommen mit einer Synchronisierung.
import-device-sync-offer = Sobald die Bücher da sind, bietet { -brand-name } sie an.
import-device-none = Jedes Buch auf { $device } ist schon in der Bibliothek „{ $library }“.
import-device-no-books = Auf { $device } sind keine Bücher.
import-device-cancel = Abbrechen
import-device-done = Fertig
import-device-running = Wird von { $device } importiert
import-device-note = Lass { $device } verbunden. Du kannst lesen, während der Import läuft.
import-device-imported = { $books } von { $device } in die Bibliothek „{ $library }“ importiert.
import-device-imported-none = Von { $device } kamen keine neuen Bücher.
import-device-left-out = { $count ->
    [one] 1 Buch wurde nicht importiert.
   *[other] { $count } Bücher wurden nicht importiert.
}
import-device-why-protected = { $title }: hat einen Kopierschutz
import-device-why-needs-password = { $title }: braucht ein Passwort
import-device-why-cloud = { $title }: nur in der Cloud, nicht auf dem E-⁠Reader
import-device-why-format = { $title }: { -brand-name } liest keine { $format }-Dateien
import-device-why-gone = { $title }: die Datei fehlt auf dem E-⁠Reader
import-device-why-damaged = { $title }: die Datei ist beschädigt
import-device-more = { $count ->
    [one] 1 weiteres Buch wurde nicht importiert.
   *[other] { $count } weitere Bücher wurden nicht importiert.
}
import-device-show = Neue Bücher anzeigen
import-device-bring = Fortschritt und Markierungen holen …
import-device-unplugged = Der Import wurde gestoppt: Die Verbindung zum E-⁠Reader wurde getrennt.
import-device-stopped = Der Import wurde gestoppt.
import-device-connect-again = In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt. Verbinde den E-⁠Reader und importiere noch einmal, um den Rest zu holen.
import-device-again = In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt. Importiere noch einmal, um den Rest zu holen.

import-goodreads-title = Aus Goodreads importieren
import-goodreads-subtitle = Deine Regale, Bewertungen, Rezensionen und Lesezeiträume aus einem Goodreads-Export.
import-goodreads-step-open = Öffne auf goodreads.com { $books } und dann { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Klicke auf { $button }. Lade den Export herunter, sobald er bereit ist.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Wähle hier die Datei. Sie heißt { $file }.
import-goodreads-notice = Es ändern sich nur Bücher, die schon in „{ $library }“ sind.
import-goodreads-notice-note = Du siehst jede Änderung vorher. Rezensionen werden vollständig übernommen, auch die langen.
import-goodreads-choose = Datei wählen …
import-goodreads-prompt = Wählen
import-goodreads-not-read = { -brand-name } konnte diese Datei nicht lesen. Wähle die Datei, die „Export Library“ liefert.
import-goodreads-too-large = Diese Datei ist zu groß für einen Import: { -brand-name } liest bis zu { $size } MB. Es wurde nichts importiert. Teile die Datei und importiere dann jeden Teil.
import-goodreads-not-text = Diese Datei ist kein Goodreads-Bibliotheksexport: Es ist keine Textdatei. Wähle die Datei, die „Export Library“ liefert.
import-goodreads-reading = Export wird gelesen …
import-goodreads-reading-note = { -brand-name } sucht jedes Buch des Exports in „{ $library }“.
import-goodreads-review-subtitle = { $file } · hake die Änderungen ab, die importiert werden sollen. Erst beim Import ändert sich etwas.
import-goodreads-found-by-id = gefunden über die Goodreads-ID
import-goodreads-found-by-isbn = gefunden über die ISBN
import-goodreads-found-by-title = gefunden über Titel und Autor
import-goodreads-whole-review = Die ganze Rezension, { $length } Zeichen. „{ $library }“ hat die ersten { $start }: Mehr liefert eine Synchronisierung mit Goodreads nicht.
import-goodreads-linked = Diese werden gemeinsam übernommen.
import-goodreads-import-changes = { $count ->
    [one] 1 Änderung importieren
   *[other] { $count } Änderungen importieren
}
import-goodreads-import = Importieren
import-goodreads-importing = Wird importiert …
import-goodreads-not-imported = Nicht importiert
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 Buch des Exports
   *[other] { $count } Bücher des Exports
}
import-goodreads-not-in-library = Nicht in „{ $library }“
import-goodreads-several-books = Passt zu { $count } Büchern in „{ $library }“
import-goodreads-another-edition = Eine andere Ausgabe im Export passt schon zu diesem Buch
import-goodreads-same = { $count ->
    [one] 1 weiteres Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] { $count } weitere Bücher des Exports stimmen mit „{ $library }“ überein.
}
import-goodreads-nothing = Nichts zu importieren
import-goodreads-nothing-other-same = { $count ->
    [one] Das andere Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] Die anderen { $count } Bücher des Exports stimmen mit „{ $library }“ überein.
}
import-goodreads-nothing-all-same = { $count ->
    [one] Das Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] Die { $count } Bücher des Exports stimmen mit „{ $library }“ überein.
}
import-goodreads-nothing-none = Kein Buch des Exports ist in „{ $library }“.
import-goodreads-nothing-reasons = Kein Buch des Exports kann in „{ $library }“ importiert werden. Die Liste nennt die Gründe.
import-goodreads-done-title = Aus Goodreads importiert
import-goodreads-done-changed = { $count ->
    [one] 1 Buch in „{ $library }“ geändert
   *[other] { $count } Bücher in „{ $library }“ geändert
}
import-goodreads-done-nothing = In „{ $library }“ hat sich nichts geändert.
import-goodreads-done-didnt-come = { " " }· diese wurden nicht übernommen
import-goodreads-left-unticked = Nicht abgehakt.
import-goodreads-state-imported = { $count ->
    [one] Die Änderungen von 1 Buch wurden aus Goodreads importiert.
   *[other] Die Änderungen von { $count } Büchern wurden aus Goodreads importiert.
}
import-device-not-loaded = Die Bücher des Geräts konnten nicht geladen werden. { $reason }
import-goodreads-not-complete = Der Import aus Goodreads wurde nicht abgeschlossen. { $reason }
import-library-not-read = Die calibre-Bibliothek wurde nicht gelesen. { $reason }
import-not-compared = Die Bücher wurden nicht mit der Bibliothek verglichen. { $reason }
import-not-started = Der Import wurde nicht gestartet. { $reason }
import-not-stopped = Der Import wurde nicht gestoppt. { $reason }
