## The catalogue for reader apps (OPDS): crates/ryn-api/src/opds.rs, and Settings › Reader
## apps (the boards SettingsReaderApps*.dc.html of design/quire/).

# The warning under the address of the catalogue while it listens on all the networks of
# this computer.
opds-notice-all = 네트워크에 있는 모든 기기가 카탈로그에 접속할 수 있으며, 리더 앱은 암호를 암호화하지 않고 보냅니다. 신뢰하는 네트워크에서만 공유하십시오.
# The warning under the address of the catalogue while it listens on one network. $network is
# the name of the network of "Network", for example Wi-Fi or Ethernet.
opds-notice-network = { $network }에 있는 모든 기기가 카탈로그에 접속할 수 있으며, 리더 앱은 암호를 암호화하지 않고 보냅니다. 신뢰하는 네트워크에서만 공유하십시오.
# The warning under the address of the catalogue while it listens on an address that is not
# up now. $address is that address, for example 192.168.1.20.
opds-notice-address = { $address }의 네트워크에 있는 모든 기기가 카탈로그에 접속할 수 있으며, 리더 앱은 암호를 암호화하지 않고 보냅니다. 신뢰하는 네트워크에서만 공유하십시오.
# The note under the address of the catalogue while it listens on this computer only.
opds-notice-this-mac = { $system ->
    [mac] 이 Mac의 앱만 카탈로그에 접속할 수 있습니다. 휴대폰 또는 전자책 리더기에서 접속하려면 “네트워크”에서 네트워크를 선택하십시오.
   *[other] 이 컴퓨터의 앱만 카탈로그에 접속할 수 있습니다. 휴대폰 또는 전자책 리더기에서 접속하려면 “네트워크”에서 네트워크를 선택하십시오.
}
