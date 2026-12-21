//! The waiters of the request notifications on Linux (`agent_linux.rs`).
//!
//! A waiter is one thread with one D-Bus connection. It shows the notification of one
//! request slot (`<kind>-<device ID>`) and waits for the action of the user. A new
//! notification of the same slot goes to the mailbox of its waiter, which updates the
//! notification that it shows: it opens no D-Bus connection and starts no thread. So a
//! peer on the network that asks again and again with one device ID keeps one thread and
//! one connection (docs/security.md).
//!
//! This file holds only the bookkeeping, without D-Bus, so that its tests run on every
//! system.

use std::collections::HashMap;

/// The mailbox of a waiter: the sending side of its channel.
pub trait Mailbox {
    type Mail;
    /// Gives `mail` to the waiter. Gives it back if the waiter is gone (its thread ended
    /// without its entry, for example after a panic).
    fn deliver(&self, mail: Self::Mail) -> Result<(), Self::Mail>;
    fn has_mail(&self) -> bool;
}

/// One waiter: the number that tells it from an earlier waiter of the same slot, and its
/// mailbox.
struct Waiter<M> {
    generation: u64,
    mailbox: M,
}

pub struct Waiters<M> {
    slots: HashMap<String, Waiter<M>>,
    next: u64,
}

impl<M> Default for Waiters<M> {
    fn default() -> Self {
        Waiters {
            slots: HashMap::new(),
            next: 0,
        }
    }
}

impl<M: Mailbox> Waiters<M> {
    /// Gives `mail` to the waiter of `slot`. If no waiter of the slot runs, gives `mail`
    /// back: the caller starts a waiter with it ([`Waiters::start`]).
    pub fn post(&mut self, slot: &str, mail: M::Mail) -> Result<(), M::Mail> {
        let Some(waiter) = self.slots.get(slot) else {
            return Err(mail);
        };
        waiter.mailbox.deliver(mail).inspect_err(|_| {
            // The waiter is gone without its entry: a new waiter takes the slot.
            self.slots.remove(slot);
        })
    }

    /// Records the new waiter of `slot` with its mailbox. Returns its generation, which
    /// the waiter gives to [`Waiters::may_end`].
    pub fn start(&mut self, slot: &str, mailbox: M) -> u64 {
        let generation = self.next;
        self.next += 1;
        self.slots.insert(
            slot.to_owned(),
            Waiter {
                generation,
                mailbox,
            },
        );
        generation
    }

    /// The waiter `generation` of `slot` is done with its notification (an answer, a
    /// close, or an error). If mail waits in its mailbox, it must go on with that mail, and
    /// this gives false. Else the waiter leaves the slot, and this gives true: a later
    /// notification of the slot starts a new waiter. The caller holds the lock of the
    /// waiters, so that no mail arrives between the check and the end.
    pub fn may_end(&mut self, slot: &str, generation: u64) -> bool {
        match self.slots.get(slot) {
            Some(waiter) if waiter.generation == generation => {
                if waiter.mailbox.has_mail() {
                    return false;
                }
                self.slots.remove(slot);
                true
            }
            // A later waiter took the slot: this one ends.
            _ => true,
        }
    }

    /// The waiter `generation` of `slot` ends because of an error (no D-Bus, no
    /// notification service): it leaves the slot also with mail in its mailbox.
    pub fn forget(&mut self, slot: &str, generation: u64) {
        if self
            .slots
            .get(slot)
            .is_some_and(|waiter| waiter.generation == generation)
        {
            self.slots.remove(slot);
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.slots.len()
    }
}

#[cfg(test)]
#[path = "waiters_tests.rs"]
mod tests;
