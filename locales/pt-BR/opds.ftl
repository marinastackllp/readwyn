## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = Qualquer dispositivo nas suas redes pode contatar o catálogo, e os apps de leitura enviam a senha sem criptografia. Compartilhe somente em uma rede confiável.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = Qualquer dispositivo na sua rede { $network } pode contatar o catálogo, e os apps de leitura enviam a senha sem criptografia. Compartilhe somente em uma rede confiável.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = Qualquer dispositivo na rede de { $address } pode contatar o catálogo, e os apps de leitura enviam a senha sem criptografia. Compartilhe somente em uma rede confiável.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] Somente apps neste Mac podem contatar o catálogo. Para contatá-⁠lo de um celular ou de um e-⁠reader, escolha uma rede em “Rede”.
   *[other] Somente apps neste computador podem contatar o catálogo. Para contatá-⁠lo de um celular ou de um e-⁠reader, escolha uma rede em “Rede”.
}
