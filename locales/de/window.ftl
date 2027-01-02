window-place-library = Bibliothek
window-place-notebook = Notizbuch
window-place-stats = Statistik
window-place-health = Aufräumen
window-place-sync = Synchronisierung
window-place-settings = Einstellungen
window-place-library-spoken = { $count ->
    [one] Bibliothek, 1 Buch
   *[other] Bibliothek, { $shown } Bücher
}
window-place-notebook-spoken = { $count ->
    [one] Notizbuch, 1 Markierung
   *[other] Notizbuch, { $shown } Markierungen
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 Wort
   *[other] { $shown } Wörter
}
window-place-notebook-description = „Meine Wörter“ und deine Notizen zu den Büchern
window-place-year-review-description = Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
window-place-year-review-description-books = { $count ->
    [one] 1 Buch ausgelesen. Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
   *[other] { $count } Bücher ausgelesen. Eine kurze Geschichte deines Jahres, Karte für Karte. Alle Jahre findest du unter „Statistik“.
}
window-year-review-line = { $count ->
    [one] 1 Buch · Jahr ansehen
   *[other] { $count } Bücher · Jahr ansehen
}
window-year-review-line-see = Dein Jahr ansehen
window-sync-description = { $device }: „Gerät auswerfen“, die Optionen dieses Geräts und die Prüfung seiner Änderungen.
window-place-health-spoken = { $count ->
    [one] Aufräumen, 1 Befund
   *[other] Aufräumen, { $shown } Befunde
}
window-show-sidebar = Seitenleiste einblenden
window-sidebar = Seitenleiste
window-title = { -brand-name }
window-search-placeholder = Titel, Autoren, Reihen suchen
window-search-spoken = Titel, Autoren, Reihen suchen
window-shelf-name-placeholder = Neues Regal
window-find-author-placeholder = Autor suchen
window-find-tag-placeholder = Tag suchen
window-review-placeholder = Wie fandest du das Buch?
window-search-description = F1 nennt die Tasten des Fensters.

window-no-library = Keine Bibliothek
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, eine Bibliothek von { $device }, Zugriff: { $level }
window-switcher-switch-or-create = Zu einer anderen wechseln oder eine neue erstellen
window-switcher-description-remote = Bibliothek wählen. Dein Zugriff: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotheken auf diesem Mac
   *[other] Bibliotheken auf diesem Computer
}
window-create-library = Bibliothek erstellen …
window-import-calibre = Aus calibre importieren …
window-use-libraries-here = { $system ->
    [mac] Bibliotheken auf diesem Mac verwenden
   *[other] Bibliotheken auf diesem Computer verwenden
}
window-use-libraries-other = Bibliotheken auf einem anderen Computer verwenden …
window-manage-libraries = Bibliotheken verwalten …
window-no-device = Kein Gerät
window-pair-deny = Ablehnen
window-pair-allow = Erlauben
window-device-access = Zugriff gewähren …
window-device-open-sync = Synchronisierung öffnen
window-device-review = Änderungen prüfen
window-device-more = Mehr für dieses Gerät
window-device-more-spoken = Mehr für { $device }
window-device-menu-sync = Synchronisieren
window-eject-device = { $name } auswerfen
window-importing-calibre = Wird aus calibre importiert
window-quit-importing-title = Import aus calibre stoppen und die App beenden?
window-quit-importing-device-title = Import von { $device } stoppen und die App beenden?
window-quit-importing-text = { $count ->
    [one] Der Import stoppt nach dem aktuellen Buch. Das angekommene Buch bleibt in „{ $library }“.
   *[other] Der Import stoppt nach dem aktuellen Buch. Die { $count } angekommenen Bücher bleiben in „{ $library }“.
}
window-quit-imports-title = Importe stoppen und die App beenden?
window-quit-imports-text = Jeder Import stoppt nach seinem aktuellen Buch. Die angekommenen Bücher bleiben in ihren Bibliotheken.
window-quit-importing-keep = Weiter importieren
window-quit-importing-quit = Stoppen und beenden
window-quit-stopping-import = Import wird gestoppt …
window-quit-merge-title = Zusammenführen stoppen und die App beenden?
window-quit-split-title = Aufteilen stoppen und die App beenden?
window-quit-add-title = Hinzufügen von Büchern stoppen und die App beenden?
window-quit-fetch-title = Abrufen von Buchdetails stoppen und die App beenden?
window-quit-covers-title = Suche nach Covern stoppen und die App beenden?
window-quit-count-title = Zählen der Wörter stoppen und die App beenden?
window-quit-convert-title = Konvertieren von Büchern stoppen und die App beenden?
window-quit-check-title = Prüfen der Buchdateien stoppen und die App beenden?
window-quit-sync-title = Synchronisierung stoppen und die App beenden?
window-quit-send-title = Senden an das Gerät stoppen und die App beenden?
window-quit-remove-title = Entfernen des Buchs vom Gerät stoppen und die App beenden?
window-quit-eject-title = Auswerfen des Geräts stoppen und die App beenden?
window-quit-restore-title = Wiederherstellen der Sicherung stoppen und die App beenden?
window-quit-goodreads-title = Import aus Goodreads stoppen und die App beenden?
window-quit-offline-title = Herunterladen des Buchs stoppen und die App beenden?
window-quit-tasks-title = Diese Vorgänge stoppen und die App beenden?
window-quit-whole-text = Wenn der Vorgang nicht abgeschlossen ist, bleiben deine Bücher, wie sie sind.
window-quit-parts-text = Was bisher erledigt ist, bleibt erhalten.
window-quit-search-text = Was eine Suche bisher gefunden hat, wird nicht in deine Bücher übernommen. Du kannst später erneut suchen.
window-quit-device-text = { -brand-name } schließt zuerst das Schreiben auf das Gerät ab, höchstens eine Minute lang. Lass das Gerät verbunden, bis { -brand-name } beendet ist.
window-quit-tasks-device-text = Was bisher erledigt ist, bleibt erhalten. Wenn ein Gerät verbunden ist, lass es verbunden, bis { -brand-name } beendet ist.
window-quit-tasks-keep = Weiterarbeiten
window-quit-tasks-quit = Stoppen und beenden
window-quit-stopping-tasks = Vorgänge werden gestoppt …
window-quit-lost-notes-title = { $count ->
    [one] Deine Notiz ist nicht gespeichert.
   *[other] Deine Notizen sind nicht gespeichert.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } kann sie weder in der Bibliothek noch auf diesem Computer speichern. Wenn du die App jetzt beendest, geht die Notiz verloren.
   *[other] { -brand-name } kann sie weder in der Bibliothek noch auf diesem Computer speichern. Wenn du die App jetzt beendest, gehen die Notizen verloren.
}
window-quit-lost-reviews-title = { $count ->
    [one] Deine Rezension ist nicht gespeichert.
   *[other] Deine Rezensionen sind nicht gespeichert.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } kann sie weder in der Bibliothek noch auf diesem Computer speichern. Wenn du die App jetzt beendest, geht die Rezension verloren.
   *[other] { -brand-name } kann sie weder in der Bibliothek noch auf diesem Computer speichern. Wenn du die App jetzt beendest, gehen die Rezensionen verloren.
}
window-quit-lost-both-title = Deine Notizen und Rezensionen sind nicht gespeichert.
window-quit-lost-both-text = { -brand-name } kann sie weder in der Bibliothek noch auf diesem Computer speichern. Wenn du die App jetzt beendest, gehen die Notizen und Rezensionen verloren.
window-quit-lost-quit = Trotzdem beenden
window-quit-lost-cancel = Abbrechen
window-quit-saving-title = Deine Änderungen werden noch gespeichert
window-quit-saving-text = Wenn du die App jetzt beendest, gehen nicht gespeicherte Änderungen verloren.
window-quit-saving-keep = Weiter warten
window-quit-saving-quit = Trotzdem beenden
window-waiting-to-send = Senden ausstehend

window-guest-private = Privates Lesen
window-guest-badge = GAST
window-guest-connected-line = Verbunden mit { $name }
window-guest-unreachable-line = Keine Verbindung zu { $name }
window-guest-open = Jedes Buch öffnen und lesen
window-guest-nothing-saved = Nichts wird gespeichert: kein Fortschritt, keine Markierungen, keine Bewertungen

window-toast-error = Fehler
window-toast-dismiss = Schließen
window-toast-undo = Widerrufen
window-toast-held-spoken = { $text } „Widerrufen“ ist in der Meldung.
window-toast-more-failures = { $more ->
    [one] { $shown } Und 1 weiteres Problem.
   *[other] { $shown } Und { $more } weitere Probleme.
}
window-chooser-opens = Dateiauswahl wird geöffnet …
window-chooser-failed = { $system ->
    [mac] Die Dateiauswahl wurde nicht geöffnet. Starte { -brand-name } neu und versuche es dann erneut.
    [windows] { -brand-name } hat von der Dateiauswahl keine Datei und keinen Ordner erhalten. Wähle etwas auf einem Datenträger dieses Computers aus und versuche es dann erneut.
   *[other] Die Dateiauswahl wurde nicht geöffnet. Installiere xdg-desktop-portal-gtk und versuche es dann erneut.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, Bibliotheken auf { $name }
window-switcher-description-remote-read = Bibliothek wählen. Mit „Lesen“ kannst du den Lesestatus eines Buchs festlegen, deine Lesestelle behalten, markieren, Bücher offline verfügbar halten und einen E-⁠Reader synchronisieren.
window-connection-description = Öffnet „Andere Geräte“ in den Einstellungen: die Verbindung, deinen Zugriff und „Trennen“.
window-device-status-spoken = { $device }, { $line }. „{ $action }“ ist in der Seitenleiste: von der Suche aus dreimal { $back }.
window-pair-request-spoken = { $name } möchte sich verbinden, mit der Kopplungsnummer { $number }. „Erlauben“ und „Ablehnen“ sind in der Seitenleiste: { $back } führt von der Suche aus dorthin. Unter „Andere Geräte“ in den Einstellungen kannst du auch den Zugriff wählen.
window-remote-status-spoken = Die Bibliotheken auf { $name } werden angezeigt.
window-library-opened-spoken = Das Fenster zeigt jetzt { $place }.
window-keys-spoken = Tab führt von der Seitenleiste zur Suche und zu den Büchern, und { $back } führt zurück. Die Seitenleiste enthält die Bibliothek, das Notizbuch mit deinen Markierungen und „Meine Wörter“, die Statistik und die Synchronisierung mit der Prüfung eines E-⁠Readers und „Gerät auswerfen“. Die Pfeiltasten führen von Buch zu Buch, und die Eingabetaste öffnet die Buchansicht. { $menu } öffnet das Menü eines Buchs. { $search } führt zur Suche. { $add } fügt Bücher hinzu. { $settings } öffnet die Einstellungen mit den Stimmen, den E-⁠Readern und den anderen Geräten. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
window-keys-notebook-spoken = Auf den Tabs zeigen die Pfeiltasten nach links und rechts „Markierungen“ oder „Meine Wörter“. Tab führt zur Suche, zu den Büchern und zur Liste. In der Liste führen die Pfeiltasten nach oben und unten von Eintrag zu Eintrag. Auf einer Markierung führt die Eingabetaste zu ihren Aktionen. Auf einem Wort zeigt die Eingabetaste seinen vollständigen Eintrag, und Tab führt zu „Entfernen“. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
window-keys-book-spoken = Tab führt durch die Aktionen des Buchs und zu seinen Tabs, und { $back } führt zurück. Auf den Tabs zeigen die Pfeiltasten nach links und rechts „Übersicht“, „Markierungen“, „Rezension“ und „Details“. „Übersicht“ enthält die Regale des Buchs. Esc führt zurück zur Bibliothek. F1 nennt diese Tasten erneut.
window-keys-filter-spoken = Tab führt zum nächsten Kontrollkästchen oder Abschnitt, und { $back } führt zurück. Die Leertaste hakt ein Kontrollkästchen ab oder wählt einen Chip. In einem Abschnitt mit Chips führen die Pfeiltasten nach links und rechts von Chip zu Chip. Esc schließt den Filter. F1 nennt diese Tasten erneut.
window-keys-place-spoken = Tab führt durch diese Seite und dann durch die Seitenleiste, und { $back } führt zurück. Esc führt zurück zur Bibliothek. { $search } führt zur Suche. { $settings } öffnet die Einstellungen. F1 nennt diese Tasten erneut.
window-start-failed-title = { -brand-name } konnte nicht starten
window-start-failed-text = { $reason } Beende { -brand-name } und öffne es erneut.
window-start-failed-quit = Beenden
window-start-failed-no-window = Das System hat kein Fenster für { -brand-name } geöffnet.
