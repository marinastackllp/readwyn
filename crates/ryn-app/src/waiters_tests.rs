use super::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct Queue {
    mail: Rc<RefCell<Vec<&'static str>>>,
    gone: Rc<RefCell<bool>>,
}

impl Mailbox for Queue {
    type Mail = &'static str;
    fn deliver(&self, mail: &'static str) -> Result<(), &'static str> {
        if *self.gone.borrow() {
            return Err(mail);
        }
        self.mail.borrow_mut().push(mail);
        Ok(())
    }
    fn has_mail(&self) -> bool {
        !self.mail.borrow().is_empty()
    }
}

#[test]
fn many_notifications_of_one_request_keep_one_waiter() {
    let mut waiters = Waiters::default();
    let queue = Queue::default();
    assert_eq!(waiters.post("pair-mac-x", "first"), Err("first"));
    let generation = waiters.start("pair-mac-x", queue.clone());
    for _ in 0..2000 {
        assert_eq!(waiters.post("pair-mac-x", "again"), Ok(()));
    }
    assert_eq!(waiters.len(), 1);
    assert_eq!(queue.mail.borrow().len(), 2000);
    assert!(!waiters.may_end("pair-mac-x", generation));
    queue.mail.borrow_mut().clear();
    assert!(waiters.may_end("pair-mac-x", generation));
    assert_eq!(waiters.len(), 0);
    assert_eq!(waiters.post("pair-mac-x", "later"), Err("later"));
}

#[test]
fn each_slot_has_its_own_waiter() {
    let mut waiters = Waiters::default();
    let (pair, access) = (Queue::default(), Queue::default());
    let first = waiters.start("pair-b", pair.clone());
    let second = waiters.start("access-b", access.clone());
    assert_ne!(first, second);
    assert_eq!(waiters.post("access-b", "admin"), Ok(()));
    assert!(pair.mail.borrow().is_empty());
    assert_eq!(*access.mail.borrow(), ["admin"]);
    assert!(waiters.may_end("pair-b", first));
    assert_eq!(waiters.len(), 1);
}

#[test]
fn a_gone_waiter_leaves_its_slot_to_a_new_one() {
    let mut waiters = Waiters::default();
    let queue = Queue::default();
    let old = waiters.start("pair-c", queue.clone());
    // The thread of the waiter ended without its entry.
    *queue.gone.borrow_mut() = true;
    assert_eq!(waiters.post("pair-c", "new"), Err("new"));
    assert_eq!(waiters.len(), 0);
    let new = waiters.start("pair-c", Queue::default());
    // The old waiter, if it still runs, does not take the slot of the new one.
    assert!(waiters.may_end("pair-c", old));
    assert_eq!(waiters.len(), 1);
    assert!(waiters.may_end("pair-c", new));
    assert_eq!(waiters.len(), 0);
}

#[test]
fn a_failed_waiter_leaves_its_slot() {
    let mut waiters = Waiters::default();
    let queue = Queue::default();
    // Without a notification service, each device ID starts a waiter that fails:
    // no entry stays.
    for id in 0..100 {
        let slot = format!("pair-mac-{id}");
        let generation = waiters.start(&slot, queue.clone());
        waiters.post(&slot, "again").unwrap();
        waiters.forget(&slot, generation);
    }
    assert_eq!(waiters.len(), 0);
    let old = waiters.start("pair-d", Queue::default());
    let new = waiters.start("pair-d", Queue::default());
    waiters.forget("pair-d", old);
    assert_eq!(waiters.len(), 1);
    waiters.forget("pair-d", new);
    assert_eq!(waiters.len(), 0);
}
