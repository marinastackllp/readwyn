## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Qualsiasi dispositivo sulle tue reti può raggiungere il catalogo, e le app di lettura inviano la password in chiaro. Condividi solo su una rete di cui ti fidi.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Qualsiasi dispositivo sulla tua rete { $network } può raggiungere il catalogo, e le app di lettura inviano la password in chiaro. Condividi solo su una rete di cui ti fidi.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Qualsiasi dispositivo sulla rete di { $address } può raggiungere il catalogo, e le app di lettura inviano la password in chiaro. Condividi solo su una rete di cui ti fidi.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Solo le app su questo Mac possono raggiungere il catalogo. Per raggiungerlo da un telefono o da un e-⁠reader, scegli una rete in “Rete”.
   *[other] Solo le app su questo computer possono raggiungere il catalogo. Per raggiungerlo da un telefono o da un e-⁠reader, scegli una rete in “Rete”.
}
