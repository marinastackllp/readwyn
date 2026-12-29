use super::*;

impl Server {
    pub fn set_handshake_deadline(&self, limit: std::time::Duration) -> std::time::Duration {
        std::mem::replace(&mut *self.handshake_deadline.lock(), limit)
    }

    pub fn serve(
        self: &Arc<Self>,
        read: impl Read + Timeout,
        write: impl Write + Timeout,
        peer: Peer,
    ) {
        self.serve_with(read, write, peer, None, None);
    }

    pub(super) fn serve_with(
        self: &Arc<Self>,
        read: impl Read + Timeout,
        write: impl Write + Timeout,
        peer: Peer,
        ticket: Option<Ticket>,
        closer: Option<TcpStream>,
    ) {
        // Windows keeps the timeout for each handle of a socket, so both get it.
        let limit = match peer {
            Peer::Network(_) => {
                let _ = read.set_write_timeout(Some(SESSION_WRITE_TIMEOUT));
                let _ = write.set_write_timeout(Some(SESSION_WRITE_TIMEOUT));
                Some(SESSION_WRITE_TIMEOUT)
            }
            _ => None,
        };
        let write = WriteStall::new(write, limit);
        let deadline = *self.handshake_deadline.lock();
        let read = Deadline::new(read, std::time::Instant::now() + deadline);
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
        let identity = self.identity();
        if identity.fault.is_some() {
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
        // Before the ticket passes: else `close_connections` can miss the connection.
        let place = match (&session.mac, closer) {
            (Some(mac), Some(closer)) => Some(self.sign_in(mac, closer)),
            _ => None,
        };
        if let Some(ticket) = ticket {
            ticket.pass();
        }
        if let Some(mac) = &session.mac {
            self.macs.lock().connected(mac, self.clock.now());
            self.changed();
        }
        loop {
            // The level counts when the call starts to come, not before the wait for it.
            let head = read_call_head(&mut read, || {
                self.level_of(&session).unwrap_or(Level::Guest)
            });
            // The bytes of a call over the limit are skipped after the answer, so the Mac gets the
            // answer also if they never come.
            let mut skip = None;
            // The call counts until its answer is sent: the drain waits for it.
            let mut running = None;
            let (answer, out) = match head {
                Ok(CallHead::Call { call, body }) => match self.begin_call() {
                    None => (RawReply::Err(ryn_core::call_not_run()), None),
                    Some(call_runs) => {
                        running = Some(call_runs);
                        // What the call did not read goes to nothing, so the next call starts at
                        // its frame.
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
                Ok(CallHead::Unknown { body }) => {
                    if Body::new(&mut read, body).drain().is_err() {
                        break;
                    }
                    (RawReply::Err(self.unknown_call()), None)
                }
                Err(_) => break,
            };
            let ends = ends_connection(&answer);
            let written = match out {
                None => write_frame(&mut Held(&mut write), &answer, &[]),
                Some(mut body) => {
                    write_frame_from(&mut Held(&mut write), &answer, body.len, &mut body.file)
                }
            };
            // The answers of calls that came together go out together: a few writes, not one for
            // each answer.
            // While the server drains, each answer goes out at once: the process may end after the
            // drain.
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
        let _ = write.flush();
        if let (Some(mac), Some(place)) = (&session.mac, place) {
            self.sign_out(mac, place);
        }
        if let Some(mac) = &session.mac {
            self.connection_closed(mac);
        }
    }

    pub(super) fn connection_closed(&self, mac: &str) {
        let (last, retired) = {
            // Under the lock of the Macs: a new connection of the Mac counts first, and uploads
            // only after that.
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
            self.core.end_sessions_of(
                &ryn_core::reading_time::SessionOwner::Mac(mac.to_owned()),
                &|| !self.macs.lock().is_connected(mac),
            );
        }
        self.changed();
    }

    /// `None` if the Mac was removed, or paired again with another key than the key of this
    /// connection.
    pub(super) fn level_of(&self, session: &Session) -> Option<Level> {
        let Some(mac) = &session.mac else {
            return Some(Level::Admin);
        };
        let macs = self.macs.lock();
        let record = macs.get(mac)?;
        (session.key.as_ref() == Some(&record.public_key)).then_some(record.level)
    }

    pub(super) fn sign_in(&self, mac: &str, closer: TcpStream) -> u64 {
        let mut signed_in = self.signed_in.lock();
        let place = signed_in.next;
        signed_in.next += 1;
        let streams = signed_in.macs.entry(mac.to_owned()).or_default();
        streams.push_back((place, closer));
        while streams.len() > MAX_CONNECTIONS_PER_MAC {
            if let Some((_, oldest)) = streams.pop_front() {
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

    /// A new pairing of an ID never takes over what an earlier key of that ID left.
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

    pub(super) fn removed(&self) -> ApiError {
        ApiError::new(
            ErrorKind::NotConnected,
            text!("server-removed-this-mac", name = self.name.as_str()),
        )
    }

    pub(super) fn unknown_call(&self) -> ApiError {
        ApiError::invalid(text!("server-call-unknown", name = self.name.as_str()))
            .marked(ryn_api::ErrorMark::UnknownCall)
    }
}
