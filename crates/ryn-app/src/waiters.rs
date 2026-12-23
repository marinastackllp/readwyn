//! One waiter (a thread and a D-Bus connection) for each slot: a peer that asks again and again
//! with one device ID keeps one.

use std::collections::HashMap;

pub trait Mailbox {
    type Mail;
    fn deliver(&self, mail: Self::Mail) -> Result<(), Self::Mail>;
    fn has_mail(&self) -> bool;
}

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
    pub fn post(&mut self, slot: &str, mail: M::Mail) -> Result<(), M::Mail> {
        let Some(waiter) = self.slots.get(slot) else {
            return Err(mail);
        };
        waiter.mailbox.deliver(mail).inspect_err(|_| {
            self.slots.remove(slot);
        })
    }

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

    pub fn may_end(&mut self, slot: &str, generation: u64) -> bool {
        match self.slots.get(slot) {
            Some(waiter) if waiter.generation == generation => {
                if waiter.mailbox.has_mail() {
                    return false;
                }
                self.slots.remove(slot);
                true
            }
            _ => true,
        }
    }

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
