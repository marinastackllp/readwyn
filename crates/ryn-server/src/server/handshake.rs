//! The handshake of a connection to [`Server`]: the greeting, the pairing with a code, and
//! the request to pair.

use super::*;

impl Server {
    /// The handshake after TLS: [`Hello`], [`Greeting`], the [`Opening`], and the frames
    /// of a pairing. `exporter` is the TLS exporter of a network connection; the Unix
    /// socket has none.
    pub(super) fn handshake(
        &self,
        read: &mut impl Read,
        write: &mut impl Write,
        peer: &Peer,
        exporter: Option<&Exporter>,
    ) -> Option<Session> {
        let (hello, _) = read_handshake_frame::<Hello>(read).ok()?;
        let now = self.clock.now();
        let (status, local) = match peer {
            Peer::Local { same_user: true } => (MacStatus::Paired, true),
            Peer::Local { same_user: false } => (MacStatus::Unknown, false),
            Peer::Network(_) => (self.macs.lock().status(&hello.mac_id, now), false),
        };
        // A process of another user of the computer gets a greeting without the ID, the
        // name, the version, and the system of the server, and then the refusal.
        let greeting = if matches!(peer, Peer::Local { same_user: false }) {
            Greeting {
                protocol: PROTOCOL,
                server_id: String::new(),
                server_name: String::new(),
                status,
                local,
                version: String::new(),
                platform: String::new(),
                headless: false,
                build: String::new(),
            }
        } else {
            Greeting {
                protocol: PROTOCOL,
                server_id: self.id().to_owned(),
                server_name: self.name.clone(),
                status,
                local,
                version: env!("CARGO_PKG_VERSION").to_owned(),
                platform: std::env::consts::OS.to_owned(),
                headless: self.is_headless(),
                build: self.greeting_build(),
            }
        };
        write_frame(write, &greeting, &[]).ok()?;
        if hello.protocol != PROTOCOL {
            refuse(write, status, text!("server-other-version"));
            return None;
        }
        let (opening, _) = read_handshake_frame::<Opening>(read).ok()?;
        let address = match peer {
            Peer::Network(addr) => addr.ip().to_string(),
            Peer::Local { .. } => String::new(),
        };
        // The ID and the name of a device that pairs go into the notification of the
        // owner, the list of devices, `ryn-server devices`, and `macs.json`: never a name
        // over the limit, and no control character (`shown_name` in `macs.rs`), so the
        // device cannot add a line or a pairing number to what the owner reads, or send a
        // terminal code (`docs/security.md`).
        if matches!(peer, Peer::Network(_))
            && matches!(
                opening,
                Opening::PairWithCode { .. } | Opening::AskToPair { .. }
            )
            && hello.mac_name.len() > MAX_MAC_NAME
        {
            refuse(
                write,
                MacStatus::Unknown,
                text!("server-device-name-too-long"),
            );
            return None;
        }
        // The Mac ID becomes a key of `macs.json`, of the requests, of the reading sessions,
        // and of the upload folders: only a plain ID pairs, as the client checks the ID of
        // a server.
        if matches!(peer, Peer::Network(_))
            && matches!(
                opening,
                Opening::PairWithCode { .. } | Opening::AskToPair { .. }
            )
            && !ryn_protocol::wire::plain_id(&hello.mac_id)
        {
            refuse(
                write,
                MacStatus::Unknown,
                text!("server-device-id-not-valid"),
            );
            return None;
        }
        match (peer, exporter, opening) {
            (Peer::Local { same_user: true }, _, Opening::Local) => {
                write_frame(
                    write,
                    &Admission::Welcome {
                        level: Level::Admin,
                    },
                    &[],
                )
                .ok()?;
                Some(Session {
                    mac: None,
                    key: None,
                })
            }
            (Peer::Local { .. }, _, _) => {
                refuse(write, MacStatus::Unknown, text!("server-other-macos-user"));
                None
            }
            // A network connection always runs inside TLS.
            (Peer::Network(_), None, _) => None,
            (Peer::Network(_), Some(exporter), Opening::Prove { signature }) => {
                let (level, key) = {
                    let macs = self.macs.lock();
                    let level = macs.verify(&hello.mac_id, exporter, self.id(), &signature);
                    let key = macs.get(&hello.mac_id).map(|m| m.public_key.clone());
                    (level, key)
                };
                match level {
                    Some(level) => {
                        write_frame(write, &Admission::Welcome { level }, &[]).ok()?;
                        Some(Session {
                            mac: Some(hello.mac_id),
                            key,
                        })
                    }
                    None => {
                        refuse(write, status, text!("server-must-pair-first"));
                        None
                    }
                }
            }
            (Peer::Network(_), Some(exporter), Opening::PairWithCode { message }) => {
                self.pair_with_code(read, write, &hello, &address, exporter, &message)
            }
            (Peer::Network(_), Some(exporter), Opening::AskToPair { public_key }) => {
                self.ask_to_pair(read, write, &hello, &address, exporter, public_key);
                None
            }
            (Peer::Network(_), Some(_), Opening::Local) => {
                refuse(write, status, text!("server-must-pair-first"));
                None
            }
        }
    }

    fn pair_message(&self, error: &PairError) -> String {
        let headless = self.is_headless();
        let name = self.name.as_str();
        match error {
            PairError::WrongCode if headless => {
                text!("server-code-not-right-headless", name = name)
            }
            PairError::WrongCode => text!("server-code-not-right", name = name),
            PairError::NoCode if headless => text!("server-no-code-headless", name = name),
            PairError::NoCode => text!("server-no-code", name = name),
            PairError::Blocked if headless => text!("server-blocked-headless", name = name),
            PairError::Blocked => text!("server-blocked", name = name),
            PairError::Save(message) => message.clone(),
        }
    }

    /// Pair with a code (`docs/engine/server.md`, "Pairing"): CPace keyed by the open code,
    /// with the TLS exporter as its session identifier. The Mac at `address` sends Ya
    /// (`message`); the server answers with Yb; the Mac sends its key confirmation. A
    /// wrong confirmation counts as a wrong code of the address. After a correct one, the
    /// server sends its own confirmation and a MAC of its key under the key of CPace, and
    /// the Mac sends its public key with a MAC under the key of CPace and the signatures
    /// of the login message. Only then does the code pair the Mac.
    pub(super) fn pair_with_code(
        &self,
        read: &mut impl Read,
        write: &mut impl Write,
        hello: &Hello,
        address: &str,
        exporter: &Exporter,
        message: &str,
    ) -> Option<Session> {
        let unknown = |write: &mut dyn Write, message: &str| {
            refuse(write, MacStatus::Unknown, message);
        };
        let code = match self.macs.lock().code_for(address, self.clock.now()) {
            Ok(code) => code,
            Err(error) => {
                unknown(write, &self.pair_message(&error));
                return None;
            }
        };
        // The run counts as a wrong proof of the address until it ends: a return without
        // a wrong proof or a pairing ends it.
        let mut run = CodeRun {
            server: self,
            address,
            code: &code,
            open: true,
        };
        let (state, yb) =
            pairing::start(&code, self.id(), &hello.mac_id, exporter, Role::Responder);
        // A message that is not a point of ristretto255 tests no code.
        let Some(key) = hex::decode(message)
            .ok()
            .and_then(|ya| pairing::finish(state, Role::Responder, &ya).ok())
        else {
            unknown(write, &self.pair_message(&PairError::WrongCode));
            return None;
        };
        write_frame(
            write,
            &Admission::Cpace {
                message: hex::encode(yb),
            },
            &[],
        )
        .ok()?;
        let (PairStep::Confirm { confirmation }, _) =
            read_handshake_frame::<PairStep>(read).ok()?
        else {
            return None;
        };
        let right = hex::decode(&confirmation)
            .is_ok_and(|tag| key.verify_confirmation(Role::Initiator, &tag));
        if !right {
            run.open = false;
            self.macs
                .lock()
                .wrong_code(address, &code, self.clock.now());
            self.changed();
            unknown(write, &self.pair_message(&PairError::WrongCode));
            return None;
        }
        let proof =
            pairing::server_key_proof(&key, exporter, self.id(), &self.identity().key.public());
        write_frame(
            write,
            &Admission::Confirmed {
                confirmation: hex::encode(key.confirmation(Role::Responder)),
                proof: hex::encode(proof),
            },
            &[],
        )
        .ok()?;
        let (
            PairStep::Keys {
                public_key,
                proof,
                signature,
            },
            _,
        ) = read_handshake_frame::<PairStep>(read).ok()?
        else {
            return None;
        };
        let proven = public_key.is_valid()
            && hex::decode(&proof).is_ok_and(|proof| {
                pairing::verify_mac_key_proof(&key, exporter, &hello.mac_id, &public_key, &proof)
            })
            && keys::verify(
                &public_key,
                &keys::login_message(exporter, self.id(), &hello.mac_id),
                &signature,
            );
        if !proven {
            unknown(write, text!("server-key-did-not-match"));
            return None;
        }
        // `Macs::pair_with_code` ends the run.
        run.open = false;
        let result = self.macs.lock().pair_with_code(
            &hello.mac_id,
            &hello.mac_name,
            &public_key,
            address,
            &code,
            self.clock.now(),
        );
        if result.is_ok() {
            self.forget_state_of(&hello.mac_id);
        }
        self.changed();
        match result {
            Ok(level) => {
                write_frame(write, &Admission::Welcome { level }, &[]).ok()?;
                Some(Session {
                    mac: Some(hello.mac_id.clone()),
                    key: Some(public_key),
                })
            }
            Err(error) => {
                unknown(write, &self.pair_message(&error));
                None
            }
        }
    }

    /// Ask to pair (`docs/engine/server.md`, "Pairing"): the commit and reveal of the pairing
    /// number. The server commits to a random value, the Mac sends its random value, the
    /// server stores the request with the number, reveals its value, and says
    /// [`Admission::Waiting`].
    pub(super) fn ask_to_pair(
        &self,
        read: &mut impl Read,
        write: &mut impl Write,
        hello: &Hello,
        address: &str,
        exporter: &Exporter,
        public_key: PublicKey,
    ) {
        if !public_key.is_valid() {
            refuse(write, MacStatus::Unknown, text!("server-key-not-valid"));
            return;
        }
        let value = keys::random_bytes::<{ pairing::VALUE_LEN }>();
        let commitment = Admission::Commitment {
            commitment: hex::encode(pairing::commitment(exporter, &value)),
        };
        if write_frame(write, &commitment, &[]).is_err() {
            return;
        }
        let Ok((PairStep::Value { value: theirs }, _)) = read_handshake_frame::<PairStep>(read)
        else {
            return;
        };
        let Some(theirs) = hex::decode(&theirs)
            .ok()
            .filter(|v| v.len() == pairing::VALUE_LEN)
        else {
            return;
        };
        let number = pairing::pairing_number(exporter, &value, &theirs);
        let asked = self.macs.lock().ask(
            &hello.mac_id,
            &hello.mac_name,
            address,
            &public_key,
            &number,
            self.clock.now(),
        );
        match asked {
            Asked::Full => refuse(
                write,
                MacStatus::Unknown,
                &text!("server-too-many-requests", name = self.name.as_str()),
            ),
            Asked::Taken => refuse(
                write,
                MacStatus::Waiting,
                &text!("server-request-waits", name = self.name.as_str()),
            ),
            Asked::Waits => {
                self.changed();
                let reveal = Admission::Reveal {
                    value: hex::encode(value),
                };
                if write_frame(write, &reveal, &[]).is_ok() {
                    let _ = write_frame(write, &Admission::Waiting, &[]);
                }
            }
        }
    }
}
