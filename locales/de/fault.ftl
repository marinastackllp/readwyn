## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = Der Datenträger ist voll. Schaffe Platz auf dem Datenträger und versuche es dann erneut.
fault-disk-error = Der Datenträger konnte eine Datei nicht lesen oder schreiben. Prüfe den Datenträger und versuche es dann erneut.
fault-no-access = { -brand-name } hat keine Berechtigung, eine benötigte Datei oder einen benötigten Ordner zu ändern. Gewähre { -brand-name } Zugriff und versuche es dann erneut.
fault-read-only = Der Datenträger ist schreibgeschützt, daher kann { -brand-name } nichts darauf speichern. Hebe den Schreibschutz des Datenträgers auf und versuche es dann erneut.
fault-folder-gone = Ein Ordner, den { -brand-name } braucht, ist nicht mehr da. Verbinde seinen Datenträger wieder oder lege den Ordner zurück und versuche es dann erneut.
fault-file-gone = Eine Datei, die { -brand-name } braucht, ist nicht mehr da. Lege die Datei zurück und versuche es dann erneut.
fault-file-in-use = Ein anderes Programm verwendet eine Datei, die { -brand-name } braucht. Schließe dieses Programm und versuche es dann erneut.
fault-low-memory = Es ist nicht genug Arbeitsspeicher frei. Beende andere Apps und versuche es dann erneut.

### The network.

fault-network-lost = Die Verbindung wurde unterbrochen. Versuche es erneut, wenn die Verbindung wieder funktioniert.
fault-network-slow = Die Verbindung ist zu langsam. Versuche es später erneut.
fault-network-offline = { $system ->
    [mac] Dieser Mac ist nicht mit dem Internet verbunden. Verbinde dich mit dem Internet und versuche es dann erneut.
   *[other] Dieser Computer ist nicht mit dem Internet verbunden. Verbinde dich mit dem Internet und versuche es dann erneut.
}
fault-network-portal = Das Netzwerk verlangt eine Anmeldung. Melde dich in einem Browser beim Netzwerk an und versuche es dann erneut.

### An e-reader.

fault-device-gone = Die Verbindung zum E-⁠Reader wurde getrennt. Verbinde ihn wieder und versuche es dann erneut.
fault-device-read-only = Der E-⁠Reader ist schreibgeschützt, daher kann { -brand-name } nichts darauf speichern. Hebe den Schreibschutz des E-⁠Readers auf und versuche es dann erneut.
