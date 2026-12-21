//! A device that sends data containers without end for one request, over the PTP session
//! of `mtp-rs` (feature `unstable-raw`, tests only): `GetObjectHandles` (the start of each
//! listing) and `GetObjectInfo` (the start of each download, and each object of a listing)
//! go through the same buffered receive of `mtp-rs` as in the app. The test device sends
//! one data container of 64 KiB each millisecond: a little more than USB 2 at full speed.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use mtp_rs::ptp::{ObjectHandle, PtpError, PtpSession, StorageId};
use parking_lot::Mutex;

use super::*;

/// The size of each data container that the device sends, and of each read of `mtp-rs`.
const CONTAINER: usize = 64 << 10;
/// The time between two data containers.
const PACE: Duration = Duration::from_millis(1);
/// The limit of one request that reads no file in the tests ([`Bound::call`]): shorter than
/// [`crate::Limits::call`], so the tests are fast.
const LIMIT: Duration = Duration::from_millis(250);
/// The wait of the caller in the tests: the deadline of the job, far after [`LIMIT`].
const CALL: Duration = Duration::from_secs(20);
/// The device stops after this many bytes: without a drop, the request ends here with a
/// fault, and not with the end of the memory of the test.
const CAP: u64 = 96 << 20;

const OPEN_SESSION: u16 = 0x1002;
const GET_OBJECT_HANDLES: u16 = 0x1007;
const GET_OBJECT_INFO: u16 = 0x1008;
const GET_STORAGE_INFO: u16 = 0x1005;
const OK: u16 = 0x2001;

#[derive(Default)]
struct State {
    /// The request that the device answers without end: its operation code.
    endless: u16,
    /// The transaction that the device sends data for, without end.
    streaming: Option<(u16, u32)>,
    /// The containers that the device sends next.
    queue: std::collections::VecDeque<Vec<u8>>,
    /// What the host did: `command <code>` and `cancel`, in order.
    log: Vec<String>,
}

/// The test device.
struct Endless {
    state: Mutex<State>,
    /// The bytes of the data containers of the endless request that the device sent.
    sent: AtomicU64,
}

impl Endless {
    fn new(endless: u16) -> Arc<Endless> {
        Arc::new(Endless {
            state: Mutex::new(State {
                endless,
                ..State::default()
            }),
            sent: AtomicU64::new(0),
        })
    }
}

/// A container: the length, the type, the code, the transaction, then `payload`.
fn container(kind: u16, code: u16, transaction: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(12 + payload.len());
    bytes.extend_from_slice(&((12 + payload.len()) as u32).to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&code.to_le_bytes());
    bytes.extend_from_slice(&transaction.to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

/// Pending once: so the executor gets control between two containers, as with a USB link.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

#[async_trait::async_trait]
impl mtp_rs::transport::Transport for Endless {
    async fn send_bulk(&self, data: &[u8]) -> Result<(), PtpError> {
        let code = u16::from_le_bytes([data[6], data[7]]);
        let transaction = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let mut state = self.state.lock();
        state.log.push(format!("command {code:#06x}"));
        if code == OPEN_SESSION {
            state.queue.push_back(container(3, OK, transaction, &[]));
        } else if code == state.endless {
            // Once: after the cancel, the device answers.
            state.endless = 0;
            state.streaming = Some((code, transaction));
        } else if code == GET_OBJECT_HANDLES {
            let mut handles = 2u32.to_le_bytes().to_vec();
            handles.extend_from_slice(&7u32.to_le_bytes());
            handles.extend_from_slice(&8u32.to_le_bytes());
            state
                .queue
                .push_back(container(2, code, transaction, &handles));
            state.queue.push_back(container(3, OK, transaction, &[]));
        }
        Ok(())
    }

    async fn receive_bulk(&self, max_size: usize) -> Result<Vec<u8>, PtpError> {
        let streaming = self.state.lock().streaming;
        if let Some((code, transaction)) = streaming {
            if self.sent.load(Ordering::SeqCst) >= CAP {
                return Err(PtpError::Disconnected);
            }
            std::thread::sleep(PACE);
            YieldOnce(false).await;
            let data = container(
                2,
                code,
                transaction,
                &vec![7u8; CONTAINER.min(max_size) - 12],
            );
            self.sent.fetch_add(data.len() as u64, Ordering::SeqCst);
            return Ok(data);
        }
        self.state.lock().queue.pop_front().ok_or(PtpError::Timeout)
    }

    async fn receive_interrupt(&self) -> Result<Vec<u8>, PtpError> {
        Err(PtpError::Timeout)
    }

    async fn cancel_transfer(&self, _transaction: u32, _idle: Duration) -> Result<(), PtpError> {
        let mut state = self.state.lock();
        state.log.push("cancel".to_owned());
        state.streaming = None;
        state.queue.clear();
        Ok(())
    }
}

/// A session on the test device, on the thread of a worker.
fn session(device: &Arc<Endless>) -> Worker<PtpSession> {
    let transport: Arc<dyn mtp_rs::transport::Transport> = device.clone();
    let session = futures::executor::block_on(PtpSession::open(transport, 1)).unwrap();
    Worker::start(session).unwrap()
}

/// The bound of a job of the tests: the deadline of the call, and [`LIMIT`].
fn bound(deadline: Option<Instant>) -> Bound {
    Bound {
        deadline,
        call: LIMIT,
    }
}

/// The checks of one request that the device answers without end: (a) the caller gets
/// [`MtpError::Busy`], the fault of a device that does not answer, after [`LIMIT`] and long
/// before the deadline of the job; (b) the thread is free, and the next job on the same
/// session runs, after a cancel of the request that stopped; (c) the device sent at most
/// [`LIMIT`] of data at its speed, so the buffer of the request held no more.
fn check_endless(
    endless: u16,
    request: impl FnOnce(&mut PtpSession, Bound) -> Result<(), MtpError> + Send + 'static,
) {
    let device = Endless::new(endless);
    let worker = session(&device);

    let start = Instant::now();
    let answer = worker.run(CALL, move |session, deadline| {
        request(session, bound(deadline))
    });
    let took = start.elapsed();
    assert_eq!(answer, Err(MtpError::Busy));
    assert!(
        took < LIMIT + Duration::from_secs(2),
        "the drop took {took:?}"
    );
    assert!(!worker.busy(), "the thread is free after the drop");

    // One container each millisecond of the limit, and one more.
    let bound_bytes = (LIMIT.as_millis() as u64 + 1) * CONTAINER as u64;
    let sent = device.sent.load(Ordering::SeqCst);
    assert!(sent > 1 << 20, "the device sent {sent} bytes");
    assert!(sent <= bound_bytes, "{sent} bytes > {bound_bytes}");

    let handles = worker
        .run(CALL, |session, deadline| {
            bound(deadline)
                .ask(session.get_object_handles(StorageId(1), None, None))?
                .map_err(|e| MtpError::Other(e.to_string()))
        })
        .unwrap();
    assert_eq!(handles, vec![ObjectHandle(7), ObjectHandle(8)]);
    let log = device.state.lock().log.clone();
    let code = format!("command {endless:#06x}");
    let at = log.iter().position(|l| *l == code).unwrap();
    assert_eq!(
        log[at + 1..],
        [
            "cancel".to_owned(),
            format!("command {GET_OBJECT_HANDLES:#06x}")
        ],
        "{log:?}"
    );
}

#[test]
fn a_description_of_an_object_without_end_drops_at_the_limit() {
    check_endless(GET_OBJECT_INFO, |session, bound| {
        let info = bound.ask(session.get_object_info(ObjectHandle(7)))?;
        info.map(|_| ()).map_err(|e| MtpError::Other(e.to_string()))
    });
}

#[test]
fn a_list_of_handles_without_end_drops_at_the_limit() {
    check_endless(GET_OBJECT_HANDLES, |session, bound| {
        let handles = bound.ask(session.get_object_handles(StorageId(1), None, None))?;
        handles
            .map(|_| ())
            .map_err(|e| MtpError::Other(e.to_string()))
    });
}

/// The request that ends the edit of an upload that failed (`Session::settle`): a device
/// that refuses an upload and then answers its `GetStorageInfo` without end holds the
/// thread no longer than the call limit of a job that writes.
#[test]
fn the_storage_info_of_the_end_of_an_upload_without_end_drops_at_the_limit() {
    check_endless(GET_STORAGE_INFO, |session, _| {
        let info = crate::responder::settle_request(LIMIT, session.get_storage_info(StorageId(1)))?;
        info.map(|_| ()).map_err(|e| MtpError::Other(e.to_string()))
    });
}
