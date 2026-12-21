//! The recorded runs of the app (`docs/library/3d.md`, "Recorded runs"): the app plays
//! them in the VM (`tools/readwyn-vm 3d-runs`). This test checks that each file reads, and
//! that each run of a tier walks, runs, jumps, turns fast, glides, takes a book out,
//! crouches, stands on tiptoe, and reads a book at a table.

use ryn_library3d::movement::run::{Action, Run};

#[test]
fn every_recorded_run_reads_and_walks_glides_takes_books_out_and_reads_one() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/runs");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "run") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let run = Run::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let has = |f: &dyn Fn(&Action) -> bool| run.actions.iter().any(|(_, a)| f(a));
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        names.push(name.clone());
        // The runs of the opening and of the noise floor only wait; the run of the signs clicks on
        // signs and directories; the run of the stair walks up a stair.
        if name == "open.run" || name == "idle.run" {
            continue;
        }
        // The run of a short visit glides to a book, for the memory after the visit.
        if name == "visit.run" {
            assert!(has(&|a| matches!(a, Action::Glide(_))));
            continue;
        }
        // The run of "Read" takes pictures of the walk to the table and of the book there.
        if name == "read.run" {
            assert!(
                has(&|a| matches!(a, Action::Read)) && has(&|a| matches!(a, Action::Snapshot(_)))
            );
            continue;
        }
        if name == "stair.run" {
            assert!(has(
                &|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::W))
            ));
            continue;
        }
        if name == "signs.run" {
            assert!(has(&|a| matches!(a, Action::Aim(_))) && has(&|a| matches!(a, Action::Click)));
            continue;
        }
        assert!(
            has(&|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::W))),
            "{name}: no walk"
        );
        assert!(
            has(
                &|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::Shift))
            ),
            "{name}: no run"
        );
        assert!(
            has(
                &|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::Space))
            ),
            "{name}: no jump"
        );
        assert!(
            has(&|a| matches!(a, Action::Sweep { .. })),
            "{name}: no fast turn"
        );
        assert!(has(&|a| matches!(a, Action::Glide(_))), "{name}: no glide");
        assert!(has(&|a| matches!(a, Action::Take)), "{name}: no take-out");
        assert!(
            has(&|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::C))),
            "{name}: no crouch"
        );
        assert!(
            has(&|a| matches!(a, Action::Down(k) if k.contains(&ryn_library3d::movement::Key::V))),
            "{name}: no tiptoe"
        );
        assert!(
            has(&|a| matches!(a, Action::Read)),
            "{name}: no read at a table"
        );
    }
    names.sort();
    assert_eq!(
        names,
        [
            "gallery.run",
            "hall-upper.run",
            "hall.run",
            "home.run",
            "idle.run",
            "nook.run",
            "open.run",
            "read.run",
            "signs.run",
            "stair.run",
            "visit.run"
        ]
    );
}
