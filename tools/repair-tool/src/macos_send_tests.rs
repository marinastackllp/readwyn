//! The send of the tree to a stand-in of the VM: a folder is its home, and `orchard` runs the
//! script there.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
use crate::detect::git;
use crate::detectors::tests::context;

const BLOB: usize = 20_000;

struct Vm {
    dir: tempfile::TempDir,
}

impl Vm {
    fn new() -> Vm {
        let dir = tempfile::tempdir().expect("temp");
        let at = dir.path().display().to_string();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).expect("bin");
        std::fs::create_dir_all(dir.path().join("home")).expect("home");
        let stand_in = |name: &str, text: &str| {
            ryn_test_rules::script::write(&bin.join(name), &format!("#!/bin/sh\n{text}\n"));
        };
        stand_in(
            "dc-lease",
            &format!(
                "while [ \"$1\" != -- ]; do shift; done\nshift\nPATH='{at}/bin':$PATH\nexport PATH\nexec \"$@\""
            ),
        );
        // The whole input comes into a file first, so that a cut and the count are exact.
        stand_in(
            "orchard",
            &format!(
                "cat > '{at}/input'\n\
                 if [ -e '{at}/cut' ]; then head -c \"$(cat '{at}/cut')\" '{at}/input' > '{at}/part'; mv '{at}/part' '{at}/input'; fi\n\
                 cat '{at}/input' >> '{at}/sent'\n\
                 HOME='{at}/home' exec sh -c \"$4\" < '{at}/input'"
            ),
        );
        stand_in("zsh", "shift\nexec sh -c \"$1\"");
        stand_in("cargo", "exit 0");
        stand_in("7zz", "exit 0");
        Vm { dir }
    }

    fn tree(&self) -> PathBuf {
        self.dir.path().join("home/readwyn-check/tree")
    }

    fn store(&self) -> PathBuf {
        self.dir.path().join("home/readwyn-check/objects.git")
    }

    fn cut(&self, bytes: usize) {
        std::fs::write(self.dir.path().join("cut"), bytes.to_string()).expect("cut");
    }

    fn no_cut(&self) {
        std::fs::remove_file(self.dir.path().join("cut")).expect("no cut");
    }

    fn send(&self, from: &Checkout) -> (Result<(), String>, usize) {
        let sent = self.dir.path().join("sent");
        let _ = std::fs::remove_file(&sent);
        let context = Context {
            commit: git(from.path(), &["rev-parse", "HEAD"]).expect("commit"),
            tree: from.path().to_owned(),
            logs: from.dir.path().join("logs"),
            dc_lease: self.dir.path().join("bin/dc-lease").display().to_string(),
            ..context(from.path())
        };
        let hold = Hold {
            context: &context,
            part: "tests x".into(),
            limit: PART_LIMIT,
            start: Instant::now(),
            waited: 0,
            released: true,
            closed: Cell::new(false),
        };
        let result = hold.send().map_err(|why| why.text);
        let bytes = std::fs::metadata(&sent).map_or(0, |m| m.len() as usize);
        (result, bytes)
    }

    fn assert_tree_of(&self, from: &Checkout) {
        let index = self.dir.path().join("index");
        let _ = std::fs::remove_file(&index);
        let run = |args: &[&str]| {
            let done = Command::new("git")
                .arg("--git-dir")
                .arg(from.path().join(".git"))
                .arg("--work-tree")
                .arg(self.tree())
                .args(args)
                .current_dir(self.tree())
                .env("GIT_INDEX_FILE", &index)
                .output()
                .expect("git");
            assert!(done.status.success(), "{done:?}");
            String::from_utf8(done.stdout).expect("text")
        };
        run(&["add", "-A", "-f", "--", ".", ":(exclude).tools"]);
        let expected = git(from.path(), &["rev-parse", "HEAD^{tree}"]).expect("tree");
        assert_eq!(run(&["write-tree"]).trim(), expected);
    }
}

struct Checkout {
    dir: tempfile::TempDir,
    repo: PathBuf,
}

impl Checkout {
    fn new() -> Checkout {
        let dir = tempfile::tempdir().expect("temp");
        std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
        let repo = dir.path().join("repo");
        let checkout = Checkout { dir, repo };
        let tools = checkout.path().join("tools");
        std::fs::create_dir_all(&tools).expect("tools");
        for script in ["fetch-tools", "fetch-library3d-assets"] {
            ryn_test_rules::script::write(&tools.join(script), "#!/bin/sh\nexit 0\n");
        }
        for seed in 0..4 {
            checkout.write(&format!("site/static/{seed}.bin"), seed);
        }
        git(checkout.path(), &["init", "-q"]).expect("init");
        checkout.commit();
        checkout
    }

    fn path(&self) -> &Path {
        &self.repo
    }

    /// The bytes of a hash do not compress, so the size of a file is the size of its send.
    fn write(&self, name: &str, seed: u64) {
        let mut state = seed + 1;
        let bytes: Vec<u8> = std::iter::repeat_with(|| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .take(BLOB)
        .collect();
        let file = self.path().join(name);
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(file, bytes).expect("file");
    }

    fn commit(&self) {
        git(self.path(), &["add", "-A"]).expect("add");
        let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let commit = ["commit", "-q", "-m", "x"];
        git(self.path(), &[&name[..], &commit].concat()).expect("commit");
    }
}

#[test]
fn a_new_vm_gets_the_tree_and_a_later_part_sends_no_file_again() {
    let (vm, checkout) = (Vm::new(), Checkout::new());
    let (first, bytes) = vm.send(&checkout);
    assert_eq!(first, Ok(()));
    assert!(bytes > 4 * BLOB, "{bytes}");
    vm.assert_tree_of(&checkout);

    std::fs::write(vm.tree().join("site/static/0.bin"), "changed").expect("change");
    std::fs::write(vm.tree().join("of-a-test"), "written").expect("write");
    std::fs::remove_file(vm.tree().join("site/static/1.bin")).expect("remove");
    let (again, bytes) = vm.send(&checkout);
    assert_eq!(again, Ok(()));
    assert!(bytes < BLOB, "{bytes}");
    vm.assert_tree_of(&checkout);

    std::fs::remove_dir_all(vm.tree()).expect("remove");
    std::fs::create_dir_all(vm.tree().join("of-another-session")).expect("replace");
    let (after, bytes) = vm.send(&checkout);
    assert_eq!(after, Ok(()));
    assert!(bytes < BLOB, "{bytes}");
    vm.assert_tree_of(&checkout);
}

#[test]
fn a_new_commit_sends_only_its_files_and_the_vm_keeps_no_old_object() {
    let (vm, checkout) = (Vm::new(), Checkout::new());
    assert_eq!(vm.send(&checkout).0, Ok(()));
    let old = git(checkout.path(), &["rev-parse", "HEAD:site/static/0.bin"]).expect("old");
    assert!(git(&vm.store(), &["cat-file", "-e", &old]).is_ok());

    std::fs::remove_file(checkout.path().join("site/static/0.bin")).expect("remove");
    checkout.write("site/static/new.bin", 9);
    checkout.commit();
    let (result, bytes) = vm.send(&checkout);
    assert_eq!(result, Ok(()));
    assert!((BLOB..2 * BLOB).contains(&bytes), "{bytes}");
    vm.assert_tree_of(&checkout);
    assert!(git(&vm.store(), &["cat-file", "-e", &old]).is_err());
}

#[test]
fn a_send_that_stops_in_the_middle_fails_and_the_next_send_goes_on_from_there() {
    let (vm, checkout) = (Vm::new(), Checkout::new());
    vm.cut(3 * BLOB);
    let (cut, _) = vm.send(&checkout);
    let why = cut.expect_err("a cut send");
    assert!(why.contains("the send of the tree"), "{why}");
    assert!(!vm.tree().exists());

    vm.no_cut();
    let (rest, bytes) = vm.send(&checkout);
    assert_eq!(rest, Ok(()));
    assert!(bytes < 3 * BLOB, "{bytes}");
    vm.assert_tree_of(&checkout);
}

#[test]
fn two_checkouts_use_the_vm_one_after_the_other() {
    let (vm, one, two) = (Vm::new(), Checkout::new(), Checkout::new());
    two.write("site/static/two.bin", 9);
    two.commit();
    for checkout in [&one, &two, &one] {
        assert_eq!(vm.send(checkout).0, Ok(()));
        vm.assert_tree_of(checkout);
    }
}

#[test]
fn a_damaged_store_of_the_vm_repairs_itself() {
    let (vm, checkout) = (Vm::new(), Checkout::new());
    assert_eq!(vm.send(&checkout).0, Ok(()));
    let pack = std::fs::read_dir(vm.store().join("objects/pack"))
        .expect("packs")
        .map(|entry| entry.expect("entry").path())
        .find(|path| path.extension().is_some_and(|e| e == "pack"))
        .expect("pack");
    std::fs::remove_file(&pack).expect("remove");
    std::fs::write(&pack, "damaged").expect("damage");

    let first = vm.send(&checkout).0;
    if first.is_err() {
        assert_eq!(vm.send(&checkout).0, Ok(()));
    }
    vm.assert_tree_of(&checkout);
}
