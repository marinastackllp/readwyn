use super::*;
use std::time::Duration;

#[test]
fn the_mip_levels_of_a_slot_halve_down_to_four_pixels() {
    let levels = mip_layout(128, 1024, 1);
    assert_eq!(
        levels.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(),
        vec![
            (128, 1024),
            (64, 512),
            (32, 256),
            (16, 128),
            (8, 64),
            (4, 32)
        ]
    );
    for l in &levels {
        assert_eq!(l.0 % crate::spine_image::ALIGN, 0);
    }
}

#[test]
fn mips_average_their_four_pixels() {
    let levels = mip_layout(8, 8, 1);
    let mut base = vec![0u8; 64];
    base[0] = 255;
    base[1] = 255;
    let mut out = vec![0u8; layout_size(&levels, 1) as usize];
    write_mips(&base, &levels, &mut out);
    let l1 = levels[1].0 as usize;
    assert_eq!(out[l1], 128);
    assert_eq!(out[l1 + 1], 0);
}

struct HeldSource {
    started: Sender<()>,
    release: Mutex<Receiver<()>>,
}

impl SpineImages for HeldSource {
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>> {
        let _ = self.started.send(());
        let _ = self.release.lock().recv();
        vec![None; books.len()]
    }
}

#[test]
fn the_drop_of_the_worker_does_not_wait_for_the_source_and_the_source_gets_no_other_call() {
    const LONG: Duration = Duration::from_secs(5);
    let (started_tx, started) = channel();
    let (release, held) = channel();
    let (ended_tx, ended) = channel();
    let source = HeldSource {
        started: started_tx,
        release: Mutex::new(held),
    };
    let worker = Worker::start(Some(Arc::new(source)), move |mut jobs, _| {
        while jobs.next().is_some() {}
        let _ = ended_tx.send(());
    });
    let spine = |book| {
        Job::Spine(SpineJob {
            atlas: 1,
            book,
            slot: 0,
            generation: 0,
            text: Arc::default(),
            style: 0,
            size: [0.03, 0.2, 0.13],
        })
    };
    worker.send(spine(0));
    started.recv_timeout(LONG).expect("a call of the source");
    worker.send(spine(1));

    let (dropped_tx, dropped) = channel();
    std::thread::spawn(move || {
        drop(worker);
        let _ = dropped_tx.send(());
    });
    let dropped = dropped.recv_timeout(LONG).is_ok();
    drop(release);
    ended.recv_timeout(LONG).expect("the end of the worker");
    let later_calls = started.try_iter().count();
    assert_eq!((dropped, later_calls), (true, 0));
}
