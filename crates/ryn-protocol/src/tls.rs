//! TLS 1.3 of the protocol port.
//!
//! Every TCP connection of the protocol runs inside TLS 1.3. The only key exchange group
//! is `X25519MLKEM768`: X25519 and ML-KEM-768 together, so an attacker must break both.
//! `docs/information/server.md`, "Security of a connection and of pairing", gives the
//! reason for this one group.
//! The server authenticates TLS with the Ed25519 part of its key as a raw public key
//! (RFC 7250); TLS has no certificates. The client accepts any Ed25519 key in TLS: the
//! frames of the handshake then prove that the key is the key of the server
//! (`ServerProof` and the pinned key).
//!
//! Each config names its provider ([`provider`]). Readwyn never installs a provider for
//! the process: the other users of `rustls` in the workspace (the HTTP clients) choose
//! their own provider, and a process provider with the one group of this module would
//! change their connections.

use std::io::{self, Read, Write};
use std::sync::Arc;

use parking_lot::Mutex;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms, aws_lc_rs};
use rustls::pki_types::{
    CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, SubjectPublicKeyInfoDer,
    UnixTime,
};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::sign::CertifiedKey;
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, NamedGroup, ServerConfig,
    ServerConnection, SignatureScheme,
};

use crate::wire::ServerProof;

/// The label of the TLS exporter (RFC 8446, section 7.5) that binds the frames of the
/// handshake to the TLS channel.
pub const EXPORTER_LABEL: &[u8] = b"EXPORTER-readwyn-protocol-3";

pub const EXPORTER_LEN: usize = 32;

/// The value of the TLS exporter of one connection. Both ends of one TLS channel get the
/// same value; two TLS channels (for example the two channels of a peer in the middle)
/// get different values.
pub type Exporter = [u8; EXPORTER_LEN];

pub const GROUP: NamedGroup = NamedGroup::X25519MLKEM768;

/// The DER prefix of the `SubjectPublicKeyInfo` of an Ed25519 key (RFC 8410): the public
/// key follows, 32 bytes.
const ED25519_SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

/// The DER prefix of the PKCS #8 v1 private key of an Ed25519 key (RFC 8410): the seed
/// follows, 32 bytes.
const ED25519_PKCS8_PREFIX: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
];

/// The provider of every TLS config of the protocol: `aws-lc-rs` with TLS 1.3 cipher
/// suites only and the group `X25519MLKEM768` only.
pub fn provider() -> Arc<CryptoProvider> {
    let base = aws_lc_rs::default_provider();
    Arc::new(CryptoProvider {
        cipher_suites: vec![
            aws_lc_rs::cipher_suite::TLS13_AES_256_GCM_SHA384,
            aws_lc_rs::cipher_suite::TLS13_AES_128_GCM_SHA256,
            aws_lc_rs::cipher_suite::TLS13_CHACHA20_POLY1305_SHA256,
        ],
        kx_groups: vec![aws_lc_rs::kx_group::X25519MLKEM768],
        ..base
    })
}

pub fn ed25519_spki(public: &[u8; 32]) -> Vec<u8> {
    let mut der = ED25519_SPKI_PREFIX.to_vec();
    der.extend_from_slice(public);
    der
}

pub fn ed25519_of_spki(der: &[u8]) -> Option<[u8; 32]> {
    let key = der.strip_prefix(&ED25519_SPKI_PREFIX[..])?;
    key.try_into().ok()
}

/// The TLS config of the server: TLS 1.3, the Ed25519 key with the seed `seed` as its raw
/// public key, and no session tickets (a ticket after the handshake would look like an
/// answer to no call; `Link::closed` of `ryn-client`).
pub fn server_config(seed: &[u8; 32]) -> Arc<ServerConfig> {
    let provider = provider();
    let mut pkcs8 = ED25519_PKCS8_PREFIX.to_vec();
    pkcs8.extend_from_slice(seed);
    let key = provider
        .key_provider
        .load_private_key(PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pkcs8)))
        .expect("any 32 bytes after the PKCS #8 prefix are an Ed25519 key");
    let spki = key
        .public_key()
        .expect("the aws-lc-rs provider gives the public key of an Ed25519 key")
        .as_ref()
        .to_vec();
    let certified = CertifiedKey::new(vec![CertificateDer::from(spki)], key);
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("`provider` has TLS 1.3 cipher suites and a key exchange group")
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(Arc::new(
            certified,
        ))));
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    Arc::new(config)
}

/// The TLS config of the client: TLS 1.3, a raw public key of Ed25519 from the server, no
/// resumption, and no server name in the hello.
pub fn client_config() -> Arc<ClientConfig> {
    let provider = provider();
    let verifier = RawEd25519 {
        algorithms: provider.signature_verification_algorithms,
    };
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("`provider` has TLS 1.3 cipher suites and a key exchange group")
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    config.resumption = rustls::client::Resumption::disabled();
    config.enable_sni = false;
    Arc::new(config)
}

/// Accepts the raw public key of a server if it is an Ed25519 key, and checks the
/// signature of the TLS handshake with it. Which key is right is for the frames of the
/// handshake to tell.
#[derive(Debug)]
struct RawEd25519 {
    algorithms: WebPkiSupportedAlgorithms,
}

impl ServerCertVerifier for RawEd25519 {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if intermediates.is_empty() && ed25519_of_spki(end_entity.as_ref()).is_some() {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::UnknownIssuer,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General(
            // Not UI text: an error of the protocol, for developers.
            "the protocol uses TLS 1.3 only".into(),
        ))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        if dss.scheme != SignatureScheme::ED25519 {
            return Err(rustls::Error::PeerMisbehaved(
                rustls::PeerMisbehaved::SignedHandshakeWithUnadvertisedSigScheme,
            ));
        }
        rustls::crypto::verify_tls13_signature_with_raw_key(
            message,
            &SubjectPublicKeyInfoDer::from(cert.as_ref()),
            dss,
            &self.algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

pub fn client_exporter(conn: &ClientConnection) -> io::Result<Exporter> {
    let mut out = [0u8; EXPORTER_LEN];
    conn.export_keying_material(&mut out, EXPORTER_LABEL, None)
        .map_err(io::Error::other)?;
    Ok(out)
}

pub fn server_exporter(conn: &ServerConnection) -> io::Result<Exporter> {
    let mut out = [0u8; EXPORTER_LEN];
    conn.export_keying_material(&mut out, EXPORTER_LABEL, None)
        .map_err(io::Error::other)?;
    Ok(out)
}

/// The Ed25519 key with which the server of a client connection signed the TLS handshake.
pub fn server_tls_key(conn: &ClientConnection) -> Option<[u8; 32]> {
    let certs = conn.peer_certificates()?;
    match certs {
        [only] => ed25519_of_spki(only.as_ref()),
        _ => None,
    }
}

pub fn uses_protocol_group(conn: &rustls::CommonState) -> bool {
    conn.negotiated_key_exchange_group()
        .is_some_and(|group| group.name() == GROUP)
}

pub fn connect<S: Read + Write>(io: S) -> io::Result<rustls::StreamOwned<ClientConnection, S>> {
    let name = ServerName::try_from("readwyn").expect("the constant is a valid DNS name");
    let conn = ClientConnection::new(client_config(), name).map_err(io::Error::other)?;
    let mut stream = rustls::StreamOwned::new(conn, io);
    while stream.conn.is_handshaking() {
        stream.conn.complete_io(&mut stream.sock)?;
    }
    if !uses_protocol_group(&stream.conn) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            // Not UI text: an error of the protocol, for developers.
            "the other device did not use X25519MLKEM768",
        ));
    }
    Ok(stream)
}

pub fn accept<S: Read + Write>(
    config: Arc<ServerConfig>,
    io: S,
) -> io::Result<rustls::StreamOwned<ServerConnection, S>> {
    let conn = ServerConnection::new(config).map_err(io::Error::other)?;
    let mut stream = rustls::StreamOwned::new(conn, io);
    while stream.conn.is_handshaking() {
        stream.conn.complete_io(&mut stream.sock)?;
    }
    if !uses_protocol_group(&stream.conn) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            // Not UI text: an error of the protocol, for developers.
            "the other device did not use X25519MLKEM768",
        ));
    }
    Ok(stream)
}

/// One side of a TLS connection whose read side and write side are used apart (a
/// `BufReader` and a `BufWriter`). Both halves lock the one TLS state; the protocol reads
/// and writes in turn, so they never wait for each other.
pub struct Half<C, S: Read + Write>(Arc<Mutex<rustls::StreamOwned<C, S>>>);

impl<C, S: Read + Write> Half<C, S> {
    pub fn pair(stream: rustls::StreamOwned<C, S>) -> (Half<C, S>, Half<C, S>) {
        let shared = Arc::new(Mutex::new(stream));
        (Half(shared.clone()), Half(shared))
    }

    pub fn with<R>(&self, f: impl FnOnce(&mut rustls::StreamOwned<C, S>) -> R) -> R {
        f(&mut self.0.lock())
    }
}

impl<C, S: Read + Write> Read for Half<C, S>
where
    rustls::StreamOwned<C, S>: Read,
{
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.with(|stream| stream.read(buf))
    }
}

impl<C, S: Read + Write> Write for Half<C, S>
where
    rustls::StreamOwned<C, S>: Write,
{
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.with(|stream| stream.write(buf))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.with(|stream| stream.flush())
    }
}

/// A TLS connection to a server after its [`ServerProof`]: the TLS stream, the exporter
/// value, and the proof, whose signatures match the key of the TLS handshake.
pub struct ClientChannel<S: Read + Write> {
    pub stream: rustls::StreamOwned<ClientConnection, S>,
    pub exporter: Exporter,
    pub proof: ServerProof,
}

impl<S: Read + Write> Read for ClientChannel<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream.read(buf)
    }
}

impl<S: Read + Write> Write for ClientChannel<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Opens the client side of a protocol connection on `io`: TLS, then the [`ServerProof`]
/// of the server. The proof must be correct for the key of the TLS handshake; which key
/// is the right one (the pinned key) is for the caller to check before it sends a frame.
pub fn open_client<S: Read + Write>(io: S) -> io::Result<ClientChannel<S>> {
    let mut stream = connect(io)?;
    let exporter = client_exporter(&stream.conn)?;
    let tls_key = server_tls_key(&stream.conn).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            // Not UI text: an error of the protocol, for developers.
            "the other device has no Ed25519 key",
        )
    })?;
    let (proof, _) = crate::wire::read_handshake_frame::<ServerProof>(&mut stream)?;
    if !proof.proves(&exporter, &tls_key) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            // Not UI text: an error of the protocol, for developers.
            "the other device did not prove its key",
        ));
    }
    Ok(ClientChannel {
        stream,
        exporter,
        proof,
    })
}

pub type ServerHalves<S> = (Half<ServerConnection, S>, Half<ServerConnection, S>);

/// Runs the server side of a protocol connection on `io`: TLS with `config`, then the
/// [`ServerProof`] of `key` for `server_id`. Gives the halves of the stream and the
/// exporter value. The server and the fake servers of the tests use it.
pub fn accept_with_proof<S: Read + Write>(
    config: Arc<ServerConfig>,
    key: &crate::keys::HybridKey,
    server_id: &str,
    io: S,
) -> io::Result<(ServerHalves<S>, Exporter)> {
    let mut stream = accept(config, io)?;
    let exporter = server_exporter(&stream.conn)?;
    crate::wire::write_frame(
        &mut stream,
        &ServerProof::new(key, &exporter, server_id),
        &[],
    )?;
    Ok((Half::pair(stream), exporter))
}

#[cfg(test)]
#[path = "tls_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tls_large_header_speed_tests.rs"]
mod large_header_speed_tests;
