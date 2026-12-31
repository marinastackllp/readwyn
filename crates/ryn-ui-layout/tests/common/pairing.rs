use super::*;

pub fn server_with_request(backend: &mut Fake) {
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        requests: 1,
        ..ServerStatus::default()
    });
    backend.macs.lock().unwrap().requests = vec![PairRequest {
        id: "macbook-air".into(),
        name: "Sid’s MacBook Air".into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: Timestamp(0),
    }];
}
