## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = Le disque est plein. Libérez de l’espace sur le disque, puis réessayez.
fault-disk-error = Le disque n’a pas pu lire ou écrire un fichier. Vérifiez le disque, puis réessayez.
fault-no-access = { -brand-name } n’a pas l’autorisation d’écrire dans un fichier ou un dossier dont il a besoin. Donnez l’accès à { -brand-name }, puis réessayez.
fault-read-only = Le disque est en lecture seule : { -brand-name } ne peut donc pas y enregistrer. Rendez le disque accessible en écriture, puis réessayez.
fault-folder-gone = Un dossier dont { -brand-name } a besoin a disparu. Rebranchez son disque ou remettez le dossier en place, puis réessayez.
fault-file-gone = Un fichier dont { -brand-name } a besoin a disparu. Remettez le fichier en place, puis réessayez.
fault-file-in-use = Un autre programme utilise un fichier dont { -brand-name } a besoin. Fermez ce programme, puis réessayez.
fault-low-memory = La mémoire est insuffisante. Quittez d’autres apps, puis réessayez.

### The network.

fault-network-lost = La connexion a été perdue. Réessayez quand la connexion fonctionnera.
fault-network-slow = La connexion est trop lente. Réessayez plus tard.
fault-network-offline = { $system ->
    [mac] Ce Mac n’est pas connecté à Internet. Connectez-vous à Internet, puis réessayez.
   *[other] Cet ordinateur n’est pas connecté à Internet. Connectez-vous à Internet, puis réessayez.
}
fault-network-portal = Le réseau demande une connexion. Connectez-vous au réseau dans un navigateur, puis réessayez.

### An e-reader.

fault-device-gone = La liseuse a été déconnectée. Rebranchez-la, puis réessayez.
fault-device-read-only = La liseuse est en lecture seule : { -brand-name } ne peut donc pas y enregistrer. Rendez la liseuse accessible en écriture, puis réessayez.
