//! The program of an eject runs without the lock of the ejector: a device ejects while the
//! eject of another device waits for its program.

use std::sync::mpsc;
use std::time::Duration;

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

/// How long the test waits for a step that must come. A regression fails the test, and
/// does not hang it.
const WAIT: Duration = Duration::from_secs(10);

#[test]
fn a_device_ejects_while_the_eject_of_another_device_runs() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("Volumes")];
    let x = host.paths.mount_roots[0].join("KOBO_X");
    let y = host.paths.mount_roots[0].join("KOBO_Y");
    ryn_fixtures::kobo::write_device(&x, &[]);
    ryn_fixtures::kobo::write_device(&y, &[]);
    let host = TestDeviceSyncHost::new(host);
    let core = DeviceSync::new(&host);

    // The program of the eject of X sends on the first channel, then waits until the
    // second channel sends or drops.
    let (entered_tx, entered_rx) = mpsc::channel();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate_rx);
    let blocked = x.clone();
    core.set_ejector(Box::new(move |mount| {
        if mount == blocked.as_path() {
            let _ = entered_tx.send(());
            let _ = gate.lock().unwrap().recv();
        }
        Ok(())
    }));

    std::thread::scope(|scope| {
        // A failed assertion drops the gate: the eject of X ends, and the scope does not hang.
        let gate = gate_tx;
        let (core, x, y) = (&core, &x, &y);
        let first = scope.spawn(move || core.eject(x));
        entered_rx
            .recv_timeout(WAIT)
            .expect("the eject of X runs its program");

        let (second_tx, second_rx) = mpsc::channel();
        scope.spawn(move || {
            let _ = second_tx.send(core.eject(y));
        });
        second_rx
            .recv_timeout(WAIT)
            .expect("Y ejects while the program of X runs")
            .unwrap();

        drop(gate);
        first.join().unwrap().unwrap();
    });
}
