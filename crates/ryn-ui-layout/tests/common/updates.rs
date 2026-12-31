use super::*;

pub fn notice(kind: UpdateKind) -> UpdateNotice {
    UpdateNotice {
        kind,
        version: "0.2.0".into(),
        current: "0.1.0".into(),
        download: match kind {
            UpdateKind::App => "https://readwyn.com/download".into(),
            UpdateKind::Server => "https://readwyn.com/download/server".into(),
        },
        server_name: (kind == UpdateKind::Server).then(|| "Sid’s NAS".into()),
    }
}
