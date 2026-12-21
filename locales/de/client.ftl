## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = Der { -brand-name }-Server benötigt { -brand-name }.app: macOS startet ihn aus dem App-Bundle.
client-server-did-not-start = Der { -brand-name }-Server konnte nicht starten. Versuche es erneut.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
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
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Dieser Mac
   *[other] Dieser Computer
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Gib die Adresse des anderen Macs ein.
   *[other] Gib die Adresse des anderen Computers ein.
}
client-cant-reach = { $name } ist nicht erreichbar. Prüfe, ob { $name } eingeschaltet ist, und versuche es dann erneut.
client-cant-reach-address = { $address } ist nicht erreichbar. Prüfe, ob beide Geräte im selben Netzwerk sind und der { -brand-name }-Server dort aktiviert ist.
client-not-readwyn = Das Gerät unter { $address } hat nicht wie ein { -brand-name }-Server geantwortet. Prüfe die Adresse und versuche es dann erneut.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: Der Socket gehört einem anderen Benutzer
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = das andere Gerät antwortet nicht mehr
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Eine Änderung, die auf das andere Gerät wartet, stammt von einer neueren Version von { -brand-name }. Aktualisiere { -brand-name }, um sie und die Änderungen danach zu senden.
client-other-mac-unreachable = { $system ->
    [mac] Der andere Mac ist nicht erreichbar. Prüfe, ob er eingeschaltet ist, und versuche es dann erneut.
   *[other] Der andere Computer ist nicht erreichbar. Prüfe, ob er eingeschaltet ist, und versuche es dann erneut.
}
client-connect-first = { $system ->
    [mac] Verbinde dich zuerst mit dem anderen Mac.
   *[other] Verbinde dich zuerst mit dem anderen Computer.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] Das beantwortet dieser Mac, nicht der Mac mit den Bibliotheken. Versuche es erneut.
   *[other] Das beantwortet dieser Computer, nicht der Computer mit den Bibliotheken. Versuche es erneut.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Es wird gewartet, bis { $name } diesem Mac den Zugriff erlaubt.
   *[other] Es wird gewartet, bis { $name } diesem Computer den Zugriff erlaubt.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] { $name } gefunden. Das Gerät muss diesen Mac zuerst kennen.
   *[other] { $name } gefunden. Das Gerät muss diesen Computer zuerst kennen.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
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

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] Die Bücher dieses Macs sind immer verfügbar.
   *[other] Die Bücher dieses Computers sind immer verfügbar.
}
client-not-offline = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
client-book-not-open = Das Buch ist nicht geöffnet. Öffne das Buch erneut.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] Die Markierung kann nicht wiederhergestellt werden, solange der andere Mac nicht erreichbar ist. Versuche es erneut, wenn er wieder erreichbar ist.
   *[other] Die Markierung kann nicht wiederhergestellt werden, solange der andere Computer nicht erreichbar ist. Versuche es erneut, wenn er wieder erreichbar ist.
}
client-choose-calibre-folder = Wähle den Ordner der calibre-Bibliothek.
# The folder of an import from calibre has no file.
client-folder-empty = { $folder } ist leer
client-no-device = Es ist kein Gerät verbunden.
client-preview-out-of-date = Diese Vorschau ist veraltet. Öffne die Synchronisierung erneut.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = Die Kopie des Geräts wurde nicht hochgeladen.
client-device-changed = Das Gerät hat sich während der Synchronisierung geändert. Öffne die Synchronisierung erneut.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Eine Datei oder ein Ordner auf dem Gerät ist ein Link zu einem anderen Ort. { -brand-name } schreibt nicht über einen Link. Entferne den Link und versuche es dann erneut.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] Der andere Mac hat die Kopie des E-⁠Readers nicht mehr. Versuche es erneut.
   *[other] Der andere Computer hat die Kopie des E-⁠Readers nicht mehr. Versuche es erneut.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = Das andere Gerät hat keine Webseite genannt, auf der der Zugriff erlaubt werden kann.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] Der Name seiner Datei auf dem Gerät ist zu lang für eine Kopie auf dem anderen Mac, daher lässt { -brand-name } die Datei unverändert. Um das ganze Buch zu synchronisieren, verbinde das Gerät mit dem Mac der Bibliothek.
   *[other] Der Name seiner Datei auf dem Gerät ist zu lang für eine Kopie auf dem anderen Computer, daher lässt { -brand-name } die Datei unverändert. Um das ganze Buch zu synchronisieren, verbinde das Gerät mit dem Computer der Bibliothek.
}
