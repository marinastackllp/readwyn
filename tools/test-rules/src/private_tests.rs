use super::*;

use std::sync::atomic::{AtomicUsize, Ordering};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// An empty folder of this test, which the test removes at its end.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "ryn-private-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        );
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir.canonicalize().unwrap())
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs git in `dir` and gives its output. Panics if git fails.
fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=A test",
            "-c",
            "user.email=test@example.com",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A stand-in for the private repository in `scratch/origin`, with one commit that holds
/// `AGENTS.md` and `corpus/a.epub`. Gives the hash of the commit.
fn origin(scratch: &Scratch) -> String {
    scratch.write("origin/AGENTS.md", "The private files\n");
    scratch.write("origin/corpus/a.epub", "a book\n");
    let origin = scratch.path("origin");
    git_in(&origin, &["init", "--quiet", "--initial-branch=main"]);
    commit_all(&origin)
}

fn commit_all(repository: &Path) -> String {
    git_in(repository, &["add", "-A"]);
    git_in(repository, &["commit", "--quiet", "-m", "files"]);
    git_in(repository, &["rev-parse", "HEAD"])
}

#[test]
fn the_commit_of_a_tree_is_the_hash_of_its_file() {
    let tree = Scratch::new();
    tree.write(COMMIT_FILE, &format!("{}\n", COMMIT.to_uppercase()));
    assert_eq!(commit(&tree.0).unwrap(), COMMIT);
}

#[test]
fn a_file_without_a_whole_hash_is_an_error_that_names_the_file() {
    let tree = Scratch::new();
    assert!(commit(&tree.0).unwrap_err().contains(COMMIT_FILE));
    for text in ["", "main\n", &COMMIT[..39], &format!("{COMMIT}0")] {
        tree.write(COMMIT_FILE, text);
        let reason = commit(&tree.0).unwrap_err();
        assert!(reason.contains(COMMIT_FILE), "{text:?}: {reason}");
    }
}

/// The tree of this test names a commit: each checkout says which private files it needs.
#[test]
fn this_tree_names_a_commit() {
    let root = crate::tree::root().unwrap();
    assert_eq!(commit(&root).unwrap().len(), 40);
}

#[test]
fn the_store_is_in_the_data_folder_of_the_user() {
    assert_eq!(
        store_of(Some("/data".into()), Some("/home/a".into())).unwrap(),
        Path::new("/data/readwyn-private")
    );
    assert_eq!(
        store_of(None, Some("/home/a".into())).unwrap(),
        Path::new("/home/a/.local/share/readwyn-private")
    );
    assert!(store_of(None, None).is_err());
}

#[test]
fn the_folder_is_the_folder_of_the_commit_in_the_store() {
    let scratch = Scratch::new();
    scratch.write(&format!("tree/{COMMIT_FILE}"), COMMIT);
    scratch.write(&format!("store/{COMMIT}/AGENTS.md"), "");
    assert_eq!(
        folder_of(&scratch.path("tree"), None, &scratch.path("store")).unwrap(),
        scratch.path(&format!("store/{COMMIT}"))
    );
}

/// The cause that the gate prints: what is missing, and the command that brings it.
#[test]
fn without_the_folder_of_the_commit_the_reason_names_the_folder_and_the_command() {
    let scratch = Scratch::new();
    scratch.write(&format!("tree/{COMMIT_FILE}"), COMMIT);
    // The files of another commit are not the files of this tree.
    scratch.write(
        "store/89abcdef0123456789abcdef0123456789abcdef/AGENTS.md",
        "",
    );
    let reason = folder_of(&scratch.path("tree"), None, &scratch.path("store")).unwrap_err();
    assert!(
        reason.contains("the private files of Readwyn are not on this machine")
            && reason.contains(COMMIT)
            && reason.contains(FETCH),
        "{reason}"
    );
}

#[test]
fn the_variable_wins_over_the_store_and_must_hold_the_files() {
    let scratch = Scratch::new();
    scratch.write(&format!("tree/{COMMIT_FILE}"), COMMIT);
    scratch.write(&format!("store/{COMMIT}/AGENTS.md"), "");
    scratch.write("named/AGENTS.md", "");
    let tree = scratch.path("tree");
    let store = scratch.path("store");
    assert_eq!(
        folder_of(&tree, Some(scratch.path("named")), &store).unwrap(),
        scratch.path("named")
    );
    // A wrong value is a fault of the run: the store does not hide it.
    let reason = folder_of(&tree, Some(scratch.path("absent")), &store).unwrap_err();
    assert!(reason.contains(VARIABLE), "{reason}");
}

#[test]
fn a_file_that_the_commit_does_not_hold_is_an_error_that_names_the_commit_file() {
    let scratch = Scratch::new();
    scratch.write("AGENTS.md", "");
    scratch.write("corpus/a.epub", "");
    assert_eq!(
        present(&scratch.0, "corpus/a.epub").unwrap(),
        scratch.path("corpus/a.epub")
    );
    assert_eq!(
        present(&scratch.0, "corpus").unwrap(),
        scratch.path("corpus")
    );
    let reason = present(&scratch.0, "corpus/b.epub").unwrap_err();
    assert!(
        reason.contains("corpus/b.epub") && reason.contains(COMMIT_FILE),
        "{reason}"
    );
}

#[test]
fn a_fetch_clones_the_repository_and_writes_the_files_of_the_commit() {
    let scratch = Scratch::new();
    let commit = origin(&scratch);
    let repository = scratch.path("origin");
    let folder = fetch_from(
        repository.to_str().unwrap(),
        &scratch.path("clone"),
        &commit,
        &scratch.path("store"),
    )
    .unwrap();
    assert_eq!(folder, scratch.path(&format!("store/{commit}")));
    assert_eq!(
        std::fs::read_to_string(folder.join("corpus/a.epub")).unwrap(),
        "a book\n"
    );
    assert!(scratch.path("clone/.git").exists());
    // The store holds the one folder of the commit, and no folder of a fetch in work.
    let names: Vec<_> = std::fs::read_dir(scratch.path("store"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names, [commit]);
}

/// A folder of a commit never changes, so a second fetch needs no repository and no clone.
#[test]
fn a_fetch_of_a_commit_that_the_store_holds_runs_nothing() {
    let scratch = Scratch::new();
    scratch.write(&format!("store/{COMMIT}/AGENTS.md"), "kept");
    let folder = fetch_from(
        "/no-such-repository",
        &scratch.path("no-clone"),
        COMMIT,
        &scratch.path("store"),
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("AGENTS.md")).unwrap(),
        "kept"
    );
    assert!(!scratch.path("no-clone").exists());
}

#[test]
fn a_fetch_of_a_newer_commit_fetches_the_clone_and_keeps_the_older_folder() {
    let scratch = Scratch::new();
    let first = origin(&scratch);
    let repository = scratch.path("origin");
    let fetch = |commit: &str| {
        fetch_from(
            repository.to_str().unwrap(),
            &scratch.path("clone"),
            commit,
            &scratch.path("store"),
        )
    };
    fetch(&first).unwrap();
    scratch.write("origin/corpus/b.epub", "a second book\n");
    let second = commit_all(&repository);
    let folder = fetch(&second).unwrap();
    assert!(folder.join("corpus/b.epub").is_file());
    let older = scratch.path(&format!("store/{first}"));
    assert!(older.join("corpus/a.epub").is_file() && !older.join("corpus/b.epub").exists());
}

#[test]
fn a_commit_that_the_repository_does_not_hold_is_an_error_and_leaves_no_folder() {
    let scratch = Scratch::new();
    origin(&scratch);
    let reason = fetch_from(
        scratch.path("origin").to_str().unwrap(),
        &scratch.path("clone"),
        COMMIT,
        &scratch.path("store"),
    )
    .unwrap_err();
    assert!(
        reason.contains(COMMIT) && reason.contains(COMMIT_FILE),
        "{reason}"
    );
    assert!(!scratch.path(&format!("store/{COMMIT}")).exists());
}

#[test]
fn a_repository_without_access_is_an_error_that_names_it() {
    let scratch = Scratch::new();
    let reason = fetch_from(
        scratch.path("no-such-repository").to_str().unwrap(),
        &scratch.path("clone"),
        COMMIT,
        &scratch.path("store"),
    )
    .unwrap_err();
    assert!(
        reason.contains("no-such-repository") && reason.contains("access"),
        "{reason}"
    );
}

/// The clone of the private repository is beside the main checkout, also for a worktree.
#[test]
fn the_clone_is_beside_the_main_checkout() {
    let scratch = Scratch::new();
    scratch.write("main/a", "");
    let main = scratch.path("main");
    git_in(&main, &["init", "--quiet"]);
    commit_all(&main);
    let worktree = scratch.path("elsewhere/worktree");
    git_in(
        &main,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().unwrap(),
        ],
    );
    for checkout in [&main, &worktree] {
        assert_eq!(clone_folder(checkout).unwrap(), scratch.path(CLONE));
    }
}

/// The private files of a tree are in the folder of its commit, beside the tree of the work
/// container: the files of a commit never change, so a container that holds the folder
/// needs no copy, and a copy shows under its name only when it is whole and each user can
/// read it.
#[test]
fn the_private_files_of_a_work_container_are_in_the_folder_of_their_commit() {
    let repo = crate::tree::root().unwrap();
    let commit = commit(&repo).unwrap();
    assert_eq!(
        work_folder(&repo).unwrap(),
        format!("/work/readwyn-private/{commit}")
    );
    assert_eq!(
        work_present_script("/work/readwyn-private/0123"),
        "test -f /work/readwyn-private/0123/AGENTS.md || { mkdir -p /work/readwyn-private; exit 1; }"
    );
    assert_eq!(
        work_done_script("/work/readwyn-private/0123"),
        "chmod -R a+rX /work/readwyn-private/0123.partial && rm -rf /work/readwyn-private/0123 \
         && mv -T /work/readwyn-private/0123.partial /work/readwyn-private/0123"
    );
}
