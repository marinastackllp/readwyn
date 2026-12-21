## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = お使いのネットワーク上のどの機器からもカタログにアクセスでき、リーダーアプリはパスワードを暗号化せずに送信します。信頼できるネットワークでのみ共有してください。
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = { $network }上のどの機器からもカタログにアクセスでき、リーダーアプリはパスワードを暗号化せずに送信します。信頼できるネットワークでのみ共有してください。
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = { $address }のネットワーク上のどの機器からもカタログにアクセスでき、リーダーアプリはパスワードを暗号化せずに送信します。信頼できるネットワークでのみ共有してください。
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] このMac上のアプリだけがカタログにアクセスできます。スマートフォンや電子書籍リーダーからアクセスするには、「ネットワーク」でネットワークを選択してください。
   *[other] このコンピューター上のアプリだけがカタログにアクセスできます。スマートフォンや電子書籍リーダーからアクセスするには、「ネットワーク」でネットワークを選択してください。
}
