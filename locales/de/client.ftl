client-server-needs-app = Der { -brand-name }-Server benötigt { -brand-name }.app: macOS startet ihn aus dem App-Bundle.
client-server-did-not-start = Der { -brand-name }-Server konnte nicht starten. Versuche es erneut.
client-bad-answer = { $name } hat eine Antwort gesendet, die diese Version von { -brand-name } nicht lesen kann. Aktualisiere { -brand-name } auf beiden Geräten.
client-server-did-not-stop = Der { -brand-name }-Server konnte nicht gestoppt werden. Beende ihn in der Aktivitätsanzeige.
client-server-switch-in-the-app = Aktiviere oder deaktiviere den { -brand-name }-Server in { -brand-name }: readwyn-cli verwaltet die Bibliotheken nicht.
client-choose-this-mac-for-server = { $system ->
    [mac] Wähle „Dieser Mac“ unter „Bibliotheken anzeigen von“, um den { -brand-name }-Server zu aktivieren.
   *[other] Wähle „Dieser Computer“ unter „Bibliotheken anzeigen von“, um den { -brand-name }-Server zu aktivieren.
}
client-libraries-held = { $system ->
    [mac] Ein anderer Prozess belegt die Bibliotheken dieses Macs.
   *[other] Ein anderer Prozess belegt die Bibliotheken dieses Computers.
}
client-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}

client-enter-address = { $system ->
    [mac] Gib die Adresse des anderen Macs ein.
   *[other] Gib die Adresse des anderen Computers ein.
}
client-cant-reach = { $name } ist nicht erreichbar. Prüfe, ob { $name } eingeschaltet ist, und versuche es dann erneut.
client-cant-reach-address = { $address } ist nicht erreichbar. Prüfe, ob beide Geräte im selben Netzwerk sind und der { -brand-name }-Server dort aktiviert ist.
client-not-readwyn = Das Gerät unter { $address } hat nicht wie ein { -brand-name }-Server geantwortet. Prüfe die Adresse und versuche es dann erneut.
client-socket-of-another-user = { $path }: Der Socket gehört einem anderen Benutzer
client-stopped-answering = das andere Gerät antwortet nicht mehr
client-queue-newer = Eine Änderung, die auf das andere Gerät wartet, stammt von einer neueren Version von { -brand-name }. Aktualisiere { -brand-name }, um sie und die Änderungen danach zu senden.
client-other-mac-unreachable = { $system ->
    [mac] Der andere Mac ist nicht erreichbar. Prüfe, ob er eingeschaltet ist, und versuche es dann erneut.
   *[other] Der andere Computer ist nicht erreichbar. Prüfe, ob er eingeschaltet ist, und versuche es dann erneut.
}
client-connect-first = { $system ->
    [mac] Verbinde dich zuerst mit dem anderen Mac.
   *[other] Verbinde dich zuerst mit dem anderen Computer.
}
client-not-here = { $system ->
    [mac] Das beantwortet dieser Mac, nicht der Mac mit den Bibliotheken. Versuche es erneut.
   *[other] Das beantwortet dieser Computer, nicht der Computer mit den Bibliotheken. Versuche es erneut.
}

client-waiting-to-allow = { $system ->
    [mac] Es wird gewartet, bis { $name } diesem Mac den Zugriff erlaubt.
   *[other] Es wird gewartet, bis { $name } diesem Computer den Zugriff erlaubt.
}
client-needs-to-know = { $system ->
    [mac] { $name } gefunden. Das Gerät muss diesen Mac zuerst kennen.
   *[other] { $name } gefunden. Das Gerät muss diesen Computer zuerst kennen.
}
client-did-not-allow = { $name } hat { $access } nicht erlaubt.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } hat diesem Mac den Zugriff nicht erlaubt.
   *[other] { $name } hat diesem Computer den Zugriff nicht erlaubt.
}
client-removed-this-mac = { $system ->
    [mac] { $name } hat diesen Mac entfernt. Kopple ihn erneut.
   *[other] { $name } hat diesen Computer entfernt. Kopple ihn erneut.
}
client-not-the-paired = { $system ->
    [mac] Das ist nicht das Gerät { $name }, mit dem dieser Mac gekoppelt ist.
   *[other] Das ist nicht das Gerät { $name }, mit dem dieser Computer gekoppelt ist.
}
client-not-the-asked = { $system ->
    [mac] Das ist nicht das Gerät { $name }, mit dem sich dieser Mac koppeln wollte. Prüfe die Adresse und kopple dann erneut.
   *[other] Das ist nicht das Gerät { $name }, mit dem sich dieser Computer koppeln wollte. Prüfe die Adresse und kopple dann erneut.
}
client-code-not-right = Der Code ist nicht richtig. Prüfe ihn auf { $name }.
client-mac-paired = Der Mac ist gekoppelt.
client-forget-only-another-key = { $system ->
    [mac] Dieser Mac kann nur ein Gerät vergessen, das einen anderen Schlüssel gezeigt hat.
   *[other] Dieser Computer kann nur ein Gerät vergessen, das einen anderen Schlüssel gezeigt hat.
}
client-no-access-request-here = { $system ->
    [mac] Die Bibliotheken dieses Macs brauchen keine Zugriffsanfrage: Dieser Mac hat jede Stufe.
   *[other] Die Bibliotheken dieses Computers brauchen keine Zugriffsanfrage: Dieser Computer hat jede Stufe.
}
client-guest-needs-read = { $system ->
    [mac] Dieser Mac hat auf { $name } die Stufe „Gast“. Dafür ist die Stufe „Lesen“ nötig.
   *[other] Dieser Computer hat auf { $name } die Stufe „Gast“. Dafür ist die Stufe „Lesen“ nötig.
}

client-books-always-available = { $system ->
    [mac] Die Bücher dieses Macs sind immer verfügbar.
   *[other] Die Bücher dieses Computers sind immer verfügbar.
}
client-not-offline = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
client-book-not-open = Das Buch ist nicht geöffnet. Öffne das Buch erneut.
client-highlight-cannot-come-back = { $system ->
    [mac] Die Markierung kann nicht wiederhergestellt werden, solange der andere Mac nicht erreichbar ist. Versuche es erneut, wenn er wieder erreichbar ist.
   *[other] Die Markierung kann nicht wiederhergestellt werden, solange der andere Computer nicht erreichbar ist. Versuche es erneut, wenn er wieder erreichbar ist.
}
client-choose-calibre-folder = Wähle den Ordner der calibre-Bibliothek.
client-folder-empty = { $folder } ist leer
client-file-too-large = „{ $name }“ ist zu groß, um an das andere Gerät gesendet zu werden: Die Grenze liegt bei { $size } GB.
client-no-device = Es ist kein Gerät verbunden.
client-preview-out-of-date = Diese Vorschau ist veraltet. Öffne die Synchronisierung erneut.
client-copy-not-uploaded = Die Kopie des Geräts wurde nicht hochgeladen.
client-device-changed = Das Gerät hat sich während der Synchronisierung geändert. Öffne die Synchronisierung erneut.
client-device-link = Eine Datei oder ein Ordner auf dem Gerät ist ein Link zu einem anderen Ort. { -brand-name } schreibt nicht über einen Link. Entferne den Link und versuche es dann erneut.
client-device-copy-gone = { $system ->
    [mac] Der andere Mac hat die Kopie des E-⁠Readers nicht mehr. Versuche es erneut.
   *[other] Der andere Computer hat die Kopie des E-⁠Readers nicht mehr. Versuche es erneut.
}
client-connect-page-not-web = Das andere Gerät hat keine Webseite genannt, auf der der Zugriff erlaubt werden kann.
client-device-name-too-long = { $system ->
    [mac] Der Name seiner Datei auf dem Gerät ist zu lang für eine Kopie auf dem anderen Mac, daher lässt { -brand-name } die Datei unverändert. Um das ganze Buch zu synchronisieren, verbinde das Gerät mit dem Mac der Bibliothek.
   *[other] Der Name seiner Datei auf dem Gerät ist zu lang für eine Kopie auf dem anderen Computer, daher lässt { -brand-name } die Datei unverändert. Um das ganze Buch zu synchronisieren, verbinde das Gerät mit dem Computer der Bibliothek.
}
