## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Cualquier dispositivo de tus redes puede contactar con el catálogo, y las apps de lectura envían su contraseña sin cifrar. Comparte solo en una red de confianza.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Listen on", for example Wi-Fi or Ethernet.
opds-notice-network = Cualquier dispositivo de tu red { $network } puede contactar con el catálogo, y las apps de lectura envían su contraseña sin cifrar. Comparte solo en una red de confianza.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Cualquier dispositivo de la red de { $address } puede contactar con el catálogo, y las apps de lectura envían su contraseña sin cifrar. Comparte solo en una red de confianza.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Solo las apps de esta Mac pueden contactar con el catálogo. Para contactar con él desde un teléfono o un lector electrónico, elige una red en “Red”.
   *[other] Solo las apps de este equipo pueden contactar con el catálogo. Para contactar con él desde un teléfono o un lector electrónico, elige una red en “Red”.
}
