## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Tout appareil connecté à vos réseaux peut joindre le catalogue, et les apps de lecture envoient leur mot de passe en clair. Ne partagez le catalogue que sur un réseau de confiance.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Listen on", for example Wi-Fi or Ethernet.
opds-notice-network = Tout appareil connecté à votre réseau { $network } peut joindre le catalogue, et les apps de lecture envoient leur mot de passe en clair. Ne partagez le catalogue que sur un réseau de confiance.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Tout appareil connecté au réseau de { $address } peut joindre le catalogue, et les apps de lecture envoient leur mot de passe en clair. Ne partagez le catalogue que sur un réseau de confiance.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Seules les apps de ce Mac peuvent joindre le catalogue. Pour le joindre depuis un téléphone ou une liseuse, choisissez un réseau dans « Réseau ».
   *[other] Seules les apps de cet ordinateur peuvent joindre le catalogue. Pour le joindre depuis un téléphone ou une liseuse, choisissez un réseau dans « Réseau ».
}
