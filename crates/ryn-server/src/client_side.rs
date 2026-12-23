use std::io::{self, Read, Write};

use ryn_protocol::cpace::Role;
use ryn_protocol::keys::{self, HybridKey};
use ryn_protocol::tls::{self, ClientChannel};
use ryn_protocol::wire::{
    Admission, Greeting, Hello, Opening, PROTOCOL, PairStep, read_handshake_frame, write_frame,
};

use crate::pairing;

pub fn open<S: Read + Write>(io: S) -> io::Result<ClientChannel<S>> {
    tls::open_client(io)
}

fn bad(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

pub fn hello<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    mac_id: &str,
    mac_name: &str,
) -> io::Result<Greeting> {
    let hello = Hello {
        protocol: PROTOCOL,
        mac_id: mac_id.to_owned(),
        mac_name: mac_name.to_owned(),
        version: ryn_core::updates::VERSION.to_owned(),
        build: ryn_core::updates::build().to_owned(),
    };
    write_frame(channel, &hello, &[])?;
    read_handshake_frame::<Greeting>(channel).map(|(greeting, _)| greeting)
}

pub fn step<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    frame: &impl serde::Serialize,
) -> io::Result<Admission> {
    write_frame(channel, frame, &[])?;
    read_handshake_frame::<Admission>(channel).map(|(admission, _)| admission)
}

pub fn prove<S: Read + Write>(
    channel: &ClientChannel<S>,
    mac_id: &str,
    key: &HybridKey,
) -> Opening {
    Opening::Prove {
        signature: key.sign(&keys::login_message(
            &channel.exporter,
            &channel.proof.server_id,
            mac_id,
        )),
    }
}

pub fn sign_in<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    mac_id: &str,
    mac_name: &str,
    key: &HybridKey,
) -> io::Result<(Greeting, Admission)> {
    let greeting = hello(channel, mac_id, mac_name)?;
    let opening = prove(channel, mac_id, key);
    let admission = step(channel, &opening)?;
    Ok((greeting, admission))
}

pub fn pair_with_code<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    mac_id: &str,
    mac_name: &str,
    key: &HybridKey,
    code: &str,
) -> io::Result<(Greeting, Admission)> {
    let greeting = hello(channel, mac_id, mac_name)?;
    let admission = pair_after_hello(channel, mac_id, key, code)?;
    Ok((greeting, admission))
}

pub fn pair_after_hello<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    mac_id: &str,
    key: &HybridKey,
    code: &str,
) -> io::Result<Admission> {
    let exporter = channel.exporter;
    let server_id = channel.proof.server_id.clone();
    let (state, ya) = pairing::start(code, &server_id, mac_id, &exporter, Role::Initiator);
    let opening = Opening::PairWithCode {
        message: hex::encode(ya),
    };
    let yb = match step(channel, &opening)? {
        // Not UI text: an error of the protocol, for developers.
        Admission::Cpace { message } => hex::decode(message).map_err(|_| bad("not hex"))?,
        other => return Ok(other),
    };
    let shared = pairing::finish(state, Role::Initiator, &yb).map_err(|e| bad(&e.to_string()))?;
    let confirm = PairStep::Confirm {
        confirmation: hex::encode(shared.confirmation(Role::Initiator)),
    };
    match step(channel, &confirm)? {
        Admission::Confirmed {
            confirmation,
            proof,
        } => {
            // Not UI text: the same error.
            let tag = hex::decode(confirmation).map_err(|_| bad("not hex"))?;
            // Not UI text: the same error.
            let proof = hex::decode(proof).map_err(|_| bad("not hex"))?;
            if !shared.verify_confirmation(Role::Responder, &tag)
                || !pairing::verify_server_key_proof(
                    &shared,
                    &exporter,
                    &server_id,
                    &channel.proof.public_key,
                    &proof,
                )
            {
                // Not UI text: an error of the protocol: a server of Readwyn confirms the code.
                return Err(bad("the server did not confirm the code"));
            }
        }
        other => return Ok(other),
    }
    let public_key = key.public();
    let keys = PairStep::Keys {
        proof: hex::encode(pairing::mac_key_proof(
            &shared,
            &exporter,
            mac_id,
            &public_key,
        )),
        signature: key.sign(&keys::login_message(&exporter, &server_id, mac_id)),
        public_key,
    };
    step(channel, &keys)
}

pub fn ask_to_pair<S: Read + Write>(
    channel: &mut ClientChannel<S>,
    mac_id: &str,
    mac_name: &str,
    key: &HybridKey,
) -> io::Result<(Greeting, Admission, Option<String>)> {
    let greeting = hello(channel, mac_id, mac_name)?;
    let opening = Opening::AskToPair {
        public_key: key.public(),
    };
    let commitment = match step(channel, &opening)? {
        Admission::Commitment { commitment } => {
            // Not UI text: an error of the protocol, for developers.
            hex::decode(commitment).map_err(|_| bad("not hex"))?
        }
        other => return Ok((greeting, other, None)),
    };
    let value = keys::random_bytes::<{ pairing::VALUE_LEN }>();
    let theirs = match step(
        channel,
        &PairStep::Value {
            value: hex::encode(value),
        },
    )? {
        // Not UI text: the same error.
        Admission::Reveal { value } => hex::decode(value).map_err(|_| bad("not hex"))?,
        other => return Ok((greeting, other, None)),
    };
    if !pairing::opens(&commitment, &channel.exporter, &theirs) {
        // Not UI text: an error of the protocol: a server of Readwyn keeps its commitment.
        return Err(bad("the server did not keep its commitment"));
    }
    let number = pairing::pairing_number(&channel.exporter, &theirs, &value);
    let (admission, _) = read_handshake_frame::<Admission>(channel)?;
    Ok((greeting, admission, Some(number)))
}
