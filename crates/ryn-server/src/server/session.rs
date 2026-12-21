//! The sessions of [`Server`]: a connection from its start to its end, and the paired Macs
//! that are signed in.

use super::*;

impl Server {
    /// Serves one connection until the other end closes it. A connection of
    /// [`Peer::Network`] runs inside TLS 1.3: the server runs the TLS handshake on the
    /// stream first, and sends [`ServerProof`]. The handshake, with TLS, must end within
    /// [`HANDSHAKE_DEADLINE`], with small frames ([`ryn_protocol::wire::MAX_HANDSHAKE_HEADER`]);
    /// after it, the reads wait without a limit.
    pub fn serve(
        self: &Arc<Self>,
        read: impl Read + Timeout,
        write: impl Write + Timeout,
        peer: Peer,
    ) {
        self.serve_with(read, write, peer, None, None);
    }

    /// [`Server::serve`] for a connection that holds `ticket` in the gate of the
    /// handshakes until it signs in. `closer` closes the TCP connection: a paired Mac
    /// keeps at most [`MAX_CONNECTIONS_PER_MAC`] of them.
    pub(super) fn serve_with(
        self: &Arc<Self>,
        read: impl Read + Timeout,
        write: impl Write + Timeout,
        peer: Peer,
        ticket: Option<Ticket>,
        closer: Option<TcpStream>,
    ) {
        // The writes to another device wait at most `SESSION_WRITE_TIMEOUT`. Both handles
        // get it: Windows keeps the timeout for each handle of a socket. The app of this
        // Mac keeps writes without a limit.
        // After a write that waited that long and sent only a part, the next write fails
        // ([`WriteStall`]): a peer that reads no answer does not get a wait for each part.
        let limit = match peer {
            Peer::Network(_) => {
                let _ = read.set_write_timeout(Some(SESSION_WRITE_TIMEOUT));
                let _ = write.set_write_timeout(Some(SESSION_WRITE_TIMEOUT));
                Some(SESSION_WRITE_TIMEOUT)
            }
            _ => None,
        };
        let write = WriteStall::new(write, limit);
        let read = Deadline::new(read, std::time::Instant::now() + HANDSHAKE_DEADLINE);
        if let Peer::Local { .. } = peer {
            let mut read = BufReader::new(read);
            let mut write = BufWriter::new(write);
            let Some(session) = self.handshake(&mut read, &mut write, &peer, None) else {
                return;
            };
            read.get_ref().clear();
            self.serve_session(read, write, session, ticket, closer);
            return;
        }
        // The TLS handshake reads through the deadline too. A connection that comes
        // before the key thread ends waits here for the key; the wait counts against
        // the deadline.
        let identity = self.identity();
        // A stored key that does not parse: no device connects with a key of this run.
        if identity.unreadable.is_some() {
            return;
        }
        let Ok(((read, write), exporter)) = tls::accept_with_proof(
            identity.tls.clone(),
            &identity.key,
            self.id(),
            Duplex { read, write },
        ) else {
            return;
        };
        let mut read = BufReader::new(read);
        let mut write = BufWriter::new(write);
        let Some(session) = self.handshake(&mut read, &mut write, &peer, Some(&exporter)) else {
            return;
        };
        read.get_ref().with(|stream| stream.sock.read.clear());
        self.serve_session(read, write, session, ticket, closer);
    }

    fn serve_session<R: Read>(
        self: &Arc<Self>,
        mut read: BufReader<R>,
        mut write: impl Write,
        session: Session,
        ticket: Option<Ticket>,
        closer: Option<TcpStream>,
    ) {
        if let Some(ticket) = ticket {
            ticket.pass();
        }
        let place = match (&session.mac, closer) {
            (Some(mac), Some(closer)) => Some(self.sign_in(mac, closer)),
            _ => None,
        };
        if let Some(mac) = &session.mac {
            self.macs.lock().connected(mac, self.clock.now());
            self.changed();
        }
        loop {
            // The limits of the call follow the level of the Mac when the call starts to
            // come, not before the wait for it. A Mac that is no longer paired with this
            // key reads with the limits of a Guest, and its call gets `NotConnected`.
            let head = read_call_head(&mut read, || {
                self.level_of(&session).unwrap_or(Level::Guest)
            });
            // The header of a call over the limit of its level: its bytes go to nothing
            // after the answer, so the Mac gets the answer also if they never come.
            let mut skip = None;
            // The call counts until its answer is sent: the drain waits for it.
            let mut running = None;
            let (answer, out) = match head {
                Ok(CallHead::Call { call, body }) => match self.begin_call() {
                    // The server drains: the call does not run, and its client sends it
                    // again to the next holder. The error ends the connection.
                    None => (RawReply::Err(ryn_core::call_not_run()), None),
                    Some(call_runs) => {
                        running = Some(call_runs);
                        // The body stays in the stream: `PutFile` writes it into its file.
                        // What the call did not read goes to nothing (a `PutFile` that the
                        // level does not allow gets `Forbidden`), so the next call starts
                        // at its frame. A body that ends early ends the connection.
                        // An answer that ends the connection needs no rest of the body.
                        let len = body;
                        let mut body = Body::new(&mut read, len);
                        let answer = self.answer(&session, *call, &mut body, len);
                        if !ends_connection(&answer.0) && body.drain().is_err() {
                            break;
                        }
                        answer
                    }
                },
                Ok(CallHead::TooLarge { level, len }) => {
                    skip = Some(len);
                    match self.level_of(&session) {
                        None => (RawReply::Err(self.removed()), None),
                        Some(_) => (
                            RawReply::Err(forbidden(text!(
                                "server-call-too-large",
                                level = level.to_string(),
                                name = self.name.as_str(),
                                size = ryn_protocol::wire::MAX_CALL_HEADER >> 20
                            ))),
                            None,
                        ),
                    }
                }
                Ok(CallHead::TooManyValues { body }) => {
                    if Body::new(&mut read, body).drain().is_err() {
                        break;
                    }
                    (
                        RawReply::Err(ApiError::invalid(text!(
                            "server-call-too-many-values",
                            name = self.name.as_str(),
                            count = ryn_protocol::wire::MAX_VALUES
                        ))),
                        None,
                    )
                }
                // A call of a newer app: the app reads the error, and the connection goes
                // on (`docs/engine/server.md`, "Versions").
                Ok(CallHead::Unknown { body }) => {
                    if Body::new(&mut read, body).drain().is_err() {
                        break;
                    }
                    (RawReply::Err(self.unknown_call()), None)
                }
                Err(_) => break,
            };
            let ends = ends_connection(&answer);
            // A file goes from the disk into the frame as the server writes it. A file
            // that ends early cuts the frame: the connection ends.
            let written = match out {
                None => write_frame(&mut Held(&mut write), &answer, &[]),
                Some(mut body) => {
                    write_frame_from(&mut Held(&mut write), &answer, body.len, &mut body.file)
                }
            };
            // The answers of calls that came together go out together: the server sends
            // the answers that it holds when no further call waits in its buffer. A peer
            // that sends many calls at once gets a few writes, not one for each answer, so
            // the answers take a few blocks of the socket, and the server goes on reading
            // the calls while the peer sends (`docs/security.md`). A peer that waits for
            // each answer gets it at once. An answer before the end of the connection, or
            // before the rest of a call goes to nothing, goes out at once.
            // While the server drains, each answer goes out at once: the process may end
            // after the drain.
            let sent = written.and_then(|()| {
                if ends || skip.is_some() || read.buffer().is_empty() || self.draining() {
                    write.flush()
                } else {
                    Ok(())
                }
            });
            drop(running);
            if sent.is_err() || ends {
                break;
            }
            if let Some(len) = skip
                && ryn_protocol::wire::skip_call(&mut read, len).is_err()
            {
                break;
            }
        }
        // The answers that the server still holds, before a frame that does not read.
        let _ = write.flush();
        if let (Some(mac), Some(place)) = (&session.mac, place) {
            self.sign_out(mac, place);
        }
        if let Some(mac) = &session.mac {
            self.connection_closed(mac);
        }
    }

    /// A signed-in connection of paired Mac `mac` closed. After its last connection, its
    /// uploads go (except those that a running import reads) and its open books close.
    pub(super) fn connection_closed(&self, mac: &str) {
        let (last, retired) = {
            // The uploads leave their place under the lock of the Macs: a new connection
            // of the Mac counts first, and uploads only after that.
            let mut macs = self.macs.lock();
            let last = macs.disconnected(mac, self.clock.now());
            let retired = if last {
                self.retire_uploads_of(mac)
            } else {
                Vec::new()
            };
            (last, retired)
        };
        for folder in retired {
            let _ = fs::remove_dir_all(folder);
        }
        if last {
            // The Mac went away: its open books close, and their time read is
            // written. If it connected again before the core ends them, they stay.
            self.core.end_sessions_of(
                &ryn_core::reading_time::SessionOwner::Mac(mac.to_owned()),
                &|| !self.macs.lock().is_connected(mac),
            );
        }
        self.changed();
    }

    /// The level of the Mac of a session now: Admin for the app of this Mac, else the
    /// level of the paired Mac. `None` if the Mac is no longer paired with the key that
    /// signed in on this connection (removed, or paired again with another key).
    pub(super) fn level_of(&self, session: &Session) -> Option<Level> {
        let Some(mac) = &session.mac else {
            return Some(Level::Admin);
        };
        let macs = self.macs.lock();
        let record = macs.get(mac)?;
        (session.key.as_ref() == Some(&record.public_key)).then_some(record.level)
    }

    /// Notes a signed-in TCP connection of paired Mac `mac`, and closes the oldest
    /// connection of the Mac over [`MAX_CONNECTIONS_PER_MAC`]. Returns the place of the
    /// connection for [`Server::sign_out`].
    pub(super) fn sign_in(&self, mac: &str, closer: TcpStream) -> u64 {
        let mut signed_in = self.signed_in.lock();
        let place = signed_in.next;
        signed_in.next += 1;
        let streams = signed_in.macs.entry(mac.to_owned()).or_default();
        streams.push_back((place, closer));
        while streams.len() > MAX_CONNECTIONS_PER_MAC {
            if let Some((_, oldest)) = streams.pop_front() {
                // Its thread reads the end of the stream and ends.
                let _ = oldest.shutdown(Shutdown::Both);
            }
        }
        place
    }

    pub(super) fn sign_out(&self, mac: &str, place: u64) {
        let mut signed_in = self.signed_in.lock();
        let empty = match signed_in.macs.get_mut(mac) {
            Some(streams) => {
                streams.retain(|(p, _)| *p != place);
                streams.is_empty()
            }
            None => false,
        };
        if empty {
            signed_in.macs.remove(mac);
        }
    }

    /// Forgets what the server keeps for Mac `id` when it pairs, also again with another
    /// key: its device previews, the notes of its device copies, and its upload folder. A
    /// new pairing of an ID never takes over what an earlier key of that ID left.
    pub(super) fn forget_state_of(&self, id: &str) {
        let uploads = self.uploads_of(id);
        self.write_copies.lock().remove(id);
        self.device_previews
            .lock()
            .retain(|_, (mac, _)| mac.as_str() != id);
        self.device_copies
            .lock()
            .retain(|path, _| !path.starts_with(&uploads));
        let names: Vec<String> = fs::read_dir(&uploads)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        let _ = fs::remove_dir_all(&uploads);
        self.upload_folders.lock().remove(&uploads);
        self.note_removed_uploads(id, names);
    }

    /// The error of a call of a Mac that is no longer paired with the key of its
    /// connection.
    pub(super) fn removed(&self) -> ApiError {
        ApiError::new(
            ErrorKind::NotConnected,
            text!("server-removed-this-mac", name = self.name.as_str()),
        )
    }

    /// The error of a call that this server does not know: the app is newer. The call did
    /// not run (`docs/engine/server.md`, "Versions").
    pub(super) fn unknown_call(&self) -> ApiError {
        ApiError::invalid(text!("server-call-unknown", name = self.name.as_str()))
            .marked(ryn_api::ErrorMark::UnknownCall)
    }
}
