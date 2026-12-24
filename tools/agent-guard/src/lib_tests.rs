use super::*;
use serde_json::json;

fn bash(command: &str) -> Option<String> {
    let input = json!({ "command": command });
    verdict(&Call {
        tool: "Bash",
        input: &input,
        agent_type: None,
    })
}

fn tool(tool: &str, input: Value, agent_type: Option<&str>) -> Option<String> {
    verdict(&Call {
        tool,
        input: &input,
        agent_type,
    })
}

#[test]
fn the_window_variables_stay_off_the_host() {
    assert!(bash("RYN_WINDOW_TESTS=1 cargo test -p ryn-ui --test window").is_some());
    assert!(bash("export RYN_CAPTURE=1; cargo test -p ryn-ui --test capture").is_some());
    assert!(bash("tools/readwyn-vm test").is_none());
    assert!(bash("cargo test -p ryn-ui --test window").is_none());
    assert!(bash("grep -rn RYN_WINDOW_TESTS crates/").is_none());
}

#[test]
fn the_window_binaries_of_the_app_run_in_a_vm() {
    assert!(bash("cargo run -p ryn-app --release --test perf").is_some());
    assert!(bash("cargo test -p ryn-app --test read_capture").is_some());
    assert!(bash("tools/readwyn-vm cargo test -p ryn-app --test perf").is_none());
    assert!(bash("cargo test -p ryn-perf").is_none());
}

#[test]
fn no_synthetic_input_on_the_host() {
    assert!(bash("xdotool key ctrl+o").is_some());
    assert!(bash("tools/readwyn-linux do xdotool key Return").is_none());
}

#[test]
fn pulumi_runs_only_through_its_wrapper_and_never_changes_the_stack() {
    assert!(bash("pulumi preview --stack prod").is_some());
    assert!(bash("cd infrastructure/landing-page && pulumi up").is_some());
    assert!(bash("infrastructure/pulumi preview").is_none());
    assert!(bash("infrastructure/pulumi -C infrastructure/landing-page up --yes").is_some());
    assert!(bash("infrastructure/pulumi destroy").is_some());
    assert!(bash("infrastructure/pulumi stack init dev").is_some());
    assert!(bash("infrastructure/pulumi stack output siteUrl").is_none());
    assert!(bash("grep -n up infrastructure/pulumi").is_none());
}

#[test]
fn a_word_in_an_argument_is_no_command() {
    assert!(bash("grep -rn pulumi docs/information/website.md").is_none());
    assert!(bash("rg -n 'xdotool|zola' tools/").is_none());
    assert!(bash("grep -rn github.com/kovidgoyal/calibre docs/").is_none());
    assert!(bash("PULUMI_HOME=/tmp/p pulumi preview").is_some());
    assert!(bash("ls && sudo xdotool type x").is_some());
}

fn assert_verdicts(refused: &[&str], passed: &[&str]) {
    let wrong: Vec<&&str> = refused
        .iter()
        .filter(|c| bash(c).is_none())
        .chain(passed.iter().filter(|c| bash(c).is_some()))
        .collect();
    assert!(wrong.is_empty(), "wrong verdict: {wrong:#?}");
}

#[test]
fn quoted_text_is_no_command() {
    assert_verdicts(
        &[],
        &[
            "rg -n 'xdotool|zola|pulumi' tools/",
            "rg -c 'zola' docs/",
            "git commit -m \"Website: links (zola 0.20)\"",
            "git commit -m 'Two lines\nzola builds the pages'",
            "git commit -m \"$(cat <<'EOF'\nIt's the site:\nzola builds the pages\nEOF\n)\"",
            "cat > notes.md <<EOF\nzola builds the pages\nEOF",
            "ls # the site; zola builds it",
            "git grep -n hooksPath",
            "git commit -m 'core.hooksPath stays'",
            "echo 'the hook -> .git/hooks/pre-push'",
            "grep -rn 'RYN_CAPTURE=' crates/",
            "git commit -m \"RYN_WINDOW_TESTS=1 opens windows\"",
        ],
    );
}

#[test]
fn a_command_beside_or_inside_quoted_text_is_refused() {
    assert_verdicts(
        &[
            "echo \"$(zola build)\"",
            "echo \"`zola build`\"",
            "echo $(zola build)",
            "echo \"$(echo \")\"; zola build)\"",
            "(cd site; zola build)",
            "echo 'a' \"b\"; zola build",
            "echo \"a \\\" b\"; zola build",
            "echo $'it\\'s'; zola build",
            "echo it\\'s; zola build",
            "# It's the site\nzola build",
            "cat <<'EOF'\nIt's\nEOF\nzola build",
            "cat <<-EOF\n\tIt's\n\tEOF\nzola build",
            "cat <<EOF\nIt's $(zola build)\nEOF",
            "echo $((1<<4))\nzola build",
            "bash <<'EOF'\ncd site\nzola build\nEOF",
            "cat <<'EOF' | sh\nzola build\nEOF",
            "bash <<< 'cd site; zola build'",
            "bash -c 'cd site; zola build'",
            "bash -euo pipefail -c 'zola build'",
            "find . -name site -exec sh -c 'zola build' \\;",
            "eval 'zola build'",
            "ls 2>&1 | xargs zola",
            "ls &>/dev/null; zola build",
            "gh pr \\\n merge 12",
            "\"zola\" build",
            "git push origin \"HEAD:main\"",
            "git config core.hooksPath \"/tmp/my hooks\"",
            "git -c core.hooksPath=/dev/null commit -m x",
            "git --config-env=core.hooksPath=HOOKS commit -m x",
            "echo x > \"$(git rev-parse --git-common-dir)/hooks/pre-push\"",
            "cat < /opt/calibre/lib/reader.py",
            "python3 - <<'EOF'\nopen('/opt/calibre/lib/reader.py')\nEOF",
            "sqlite3 <<'EOF'\n.open /media/me/KOBOeReader/.kobo/KoboReader.sqlite\nEOF",
            "RYN_CAPTURE=\"1\" cargo test -p ryn-ui",
            "env -u HOME RYN_WINDOW_TESTS=1 cargo test -p ryn-ui",
        ],
        &[],
    );
}

#[test]
fn a_command_in_a_loop_or_a_condition_keeps_its_rule() {
    assert_verdicts(
        &[
            "for f in a b; do curl -sL https://raw.githubusercontent.com/kovidgoyal/calibre/master/$f; done",
            "if gh pr checks 12 --watch; then gh pr merge 12 --squash; fi",
            "if true\nthen\n  gh pr merge 12\nfi",
            "if false; then ls; elif gh pr merge 12; then ls; fi",
            "if false; then ls; else gh pr merge 12; fi",
            "if ! gh pr merge 12; then ls; fi",
            "while gh pr merge 12; do ls; done",
            "until gh pr merge 12; do sleep 5; done",
            "{ gh pr merge 12; }",
            "merge() { timeout 60 gh pr merge 12; }; merge",
            "for i in 1 2; do RYN_LAND_TOOL=checkout tools/land; done",
            "for i in 1 2; do RYN_CAPTURE=1 target/debug/capture; done",
        ],
        &[
            "for f in a b; do gh pr view $f; done",
            "for tool in zola pulumi; do command -v $tool; done",
            "if gh pr checks 12; then tools/land; fi",
        ],
    );
}

#[test]
fn each_command_of_a_line_runs_in_a_vm_or_on_the_host_on_its_own() {
    assert_verdicts(
        &[
            "tools/readwyn-vm up && RYN_WINDOW_TESTS=1 cargo test -p ryn-ui --test window",
            "tools/readwyn-vm up && cargo test -p ryn-app --test perf",
            "tools/readwyn-linux box sync; xdotool key Return",
            "tools/readwyn-linux box echo \"$(xdotool key Return)\"",
            "cd x && tools/readwyn-linux box cargo test -p ryn-render3d",
            "/home/me/readwyn/tools/readwyn-windows cargo test --workspace",
            "timeout 600 tools/readwyn-linux box bash -c 'cd x && cargo test -p ryn-render3d'",
        ],
        &[
            "cd x && tools/readwyn-linux box env RYN_CAPTURE=1 ./capture",
            "/home/me/readwyn/tools/readwyn-linux box env RYN_CAPTURE=1 ./capture",
            "cd x && tools/readwyn-vm cargo test -p ryn-app --test perf",
            "tools/readwyn-linux box bash -c 'RYN_CAPTURE=1 ./capture; xdotool key Return'",
            "tools/readwyn-linux box bash <<'EOF'\nRYN_CAPTURE=1 ./capture\nEOF",
            "tools/readwyn-linux box sync && cargo test -p ryn-render3d",
        ],
    );
}

#[test]
fn each_address_of_a_re_implemented_project_is_for_the_reader_only() {
    let commands = [
        "gh repo clone kovidgoyal/calibre",
        "gh api repos/kovidgoyal/calibre/contents/src",
        "gh search code \"repo:kovidgoyal/calibre mobi\"",
        "git clone git@github.com:kovidgoyal/calibre.git",
        "git clone https://github.com/KovidGoyal/Calibre",
        "git clone -b master git@github.com:kiwidude68/calibre_plugins.git",
        "git remote add other git@gitlab.freedesktop.org:poppler/poppler.git",
        "curl -s https://gitlab.freedesktop.org/api/v4/projects/poppler%2Fpoppler/repository/tree",
    ];
    assert_verdicts(&commands, &[]);
    for command in commands {
        let input = json!({ "command": command });
        assert!(tool("Bash", input, Some(READER)).is_none(), "{command}");
    }
    let fetch = json!({ "url": "https://api.github.com/repos/kovidgoyal/calibre/contents/src" });
    assert!(tool("WebFetch", fetch.clone(), None).is_some());
    assert!(tool("WebFetch", fetch, Some(READER)).is_none());
    assert_verdicts(
        &[],
        &[
            "git grep -n kovidgoyal/calibre docs/",
            "git commit -m \"The rule names github.com/kovidgoyal/calibre\"",
            "git log --oneline --grep kovidgoyal/calibre",
            "gh pr create --title x --body \"The rule names kovidgoyal/calibre\"",
        ],
    );
}

#[test]
fn the_website_is_built_by_its_tool() {
    assert!(bash("cd site && zola build").is_some());
    assert!(bash("tools/site build").is_none());
}

#[test]
fn the_gpu_tests_stay_out_of_containers() {
    assert!(bash("tools/readwyn-linux box cargo test -p ryn-render3d").is_some());
    assert!(bash("tools/readwyn-windows cargo test --workspace").is_some());
    assert!(
        bash(
            "tools/readwyn-linux box cargo test --workspace --exclude ryn-render3d \
             --exclude ryn-scene3d --exclude ryn-library3d"
        )
        .is_none()
    );
    assert!(bash("tools/readwyn-linux box cargo test -p ryn-ui-layout").is_none());
    assert!(bash("cargo test -p ryn-render3d").is_none());
}

#[test]
fn the_secrets_file_stays_untracked() {
    for command in [
        "git add -f .env",
        "git -C ../readwyn add -f .env",
        "git -c core.autocrlf=false add -f ../readwyn/.env",
        "git --no-pager --work-tree .. add -f .env",
        "git --config-env core.editor=EDITOR add -f .env",
        "git --attr-source HEAD add -f .env",
    ] {
        assert!(bash(command).is_some(), "{command} passed");
    }
    for command in [
        "git add docs/information/website.md",
        "git -C ../readwyn add docs/information/website.md",
        "git -C ../readwyn check-ignore .env",
    ] {
        assert!(bash(command).is_none(), "{command} was refused");
    }
}

#[test]
fn the_implementer_reads_no_source_of_a_re_implemented_project() {
    let fetch = json!({ "url": "https://github.com/kovidgoyal/calibre/blob/master/src/calibre/ebooks/mobi/reader.py" });
    assert!(tool("WebFetch", fetch.clone(), None).is_some());
    assert!(tool("WebFetch", fetch, Some("general-purpose")).is_some());
    assert!(bash("git clone https://github.com/kovidgoyal/calibre").is_some());
    assert!(
        bash("curl -sL https://gitlab.freedesktop.org/poppler/poppler/-/raw/master/x.cc").is_some()
    );
    let read = json!({ "file_path": "/usr/lib/calibre/calibre/ebooks/mobi/reader/mobi6.py" });
    assert!(tool("Read", read, None).is_some());
    let grep = json!({ "pattern": "def ", "path": "/Applications/calibre.app/Contents" });
    assert!(tool("Grep", grep, None).is_some());
    assert!(bash("rg flags /opt/calibre/lib").is_some());
    let manual = json!({ "url": "https://manual.calibre-ebook.com/conversion.html" });
    assert!(tool("WebFetch", manual, None).is_none());
}

#[test]
fn calibre_runs_as_a_black_box() {
    assert!(bash("/Applications/calibre.app/Contents/MacOS/ebook-convert a.epub a.azw3").is_none());
    assert!(bash("/opt/calibre/ebook-meta book.mobi").is_none());
}

#[test]
fn the_reader_may_study_the_other_project() {
    let fetch = json!({ "url": "https://github.com/kovidgoyal/calibre/blob/master/README.md" });
    assert!(tool("WebFetch", fetch, Some(READER)).is_none());
    let read = json!({ "file_path": "/usr/lib/calibre/calibre/devices/kobo/driver.py" });
    assert!(tool("Read", read, Some(READER)).is_none());
}

#[test]
fn a_physical_e_reader_is_never_touched() {
    assert!(bash("ls /Volumes/KOBOeReader/.kobo").is_some());
    let read = json!({ "file_path": "/media/ubuntu/Kindle/system/vocabulary/vocab.db" });
    assert!(tool("Read", read, None).is_some());
    assert!(bash("hdiutil attach ~/kobo/kobo-clone.img").is_none());
}

#[test]
fn a_push_to_main_goes_through_tools_land() {
    for command in [
        "git push origin main",
        "git push origin HEAD:main",
        "git push origin HEAD:refs/heads/main",
        "git push origin +main",
        "git push --force origin main",
        "git push -f origin sid/fix:main",
        "git push origin :main",
        "git push --all origin",
        "git push --mirror origin",
        "git -C ../readwyn push origin main",
        "git --config-env core.editor=EDITOR push origin main",
        "cargo fmt --all && git push origin HEAD:main",
    ] {
        assert!(bash(command).is_some(), "{command} passed");
    }
    let rule = bash("git push origin HEAD:main").unwrap();
    assert!(rule.contains("tools/land"), "{rule}");
    for command in [
        "git push origin sid/land",
        "git push -u origin HEAD",
        "git push origin main:sid/old-main",
        "git push origin sid/main-fix",
        "git push --force-with-lease origin sid/land",
        "tools/land",
        "tools/land --dry-run",
        "git log --oneline origin/main",
        "git merge origin/main",
    ] {
        assert!(bash(command).is_none(), "{command} was refused");
    }
}

#[test]
fn a_push_runs_its_hook() {
    assert!(bash("git push --no-verify origin sid/land").is_some());
    assert!(bash("git push origin sid/land --no-verify").is_some());
}

#[test]
fn the_hook_of_tools_land_stays_as_it_was_installed() {
    for command in [
        "git config core.hooksPath /tmp/hooks",
        "git -c core.hooksPath=/dev/null push origin sid/land",
        "rm .git/hooks/pre-push",
        "echo 'exit 0' > ../readwyn/.git/hooks/pre-push",
        "chmod -x \"$(git rev-parse --git-common-dir)/hooks/pre-push\"",
        "cp /tmp/x ../readwyn/.git/hooks/pre-push",
        "sh -c 'echo exit 0 >> .git/hooks/pre-push'",
    ] {
        assert!(bash(command).is_some(), "{command} passed");
    }
    for path in [
        "/home/me/readwyn/.git/hooks/pre-push",
        "/Users/me/readwyn/.git/hooks/post-merge",
    ] {
        assert!(tool("Write", json!({ "file_path": path }), None).is_some());
        assert!(tool("Edit", json!({ "file_path": path }), None).is_some());
    }
    for command in [
        "tools/land install",
        "cat .git/hooks/pre-push",
        "ls .git/hooks 2>/dev/null",
        "git config --get core.hooksPath",
        "git config --unset core.hooksPath",
        "git commit -q -m \"The guard keeps .git/hooks as tools/land made it\"",
    ] {
        assert!(bash(command).is_none(), "{command} was refused");
    }
    let source = json!({ "file_path": "tools/land-tool/src/pre-push" });
    assert!(tool("Edit", source, None).is_none());
    let read = json!({ "file_path": "/home/me/readwyn/.git/hooks/pre-push" });
    assert!(tool("Read", read, None).is_none());
}

#[test]
fn the_variables_of_tools_land_stay_out_of_an_agent_command() {
    assert!(bash("RYN_LAND_PUSH=1 git push origin HEAD:main").is_some());
    assert!(bash("export RYN_LAND_PUSH=1; git push origin sid/land").is_some());
    assert!(bash("RYN_LAND_GATE=true tools/land").is_some());
    assert!(bash("env RYN_LAND_MACOS=true tools/land").is_some());
    assert!(bash("RYN_LAND_JOURNEY=true tools/land").is_some());
    assert!(bash("cd x && RYN_LAND_QUICK=true tools/land").is_some());
    assert!(bash("bash -c 'RYN_LAND_PUSH=1 git push origin HEAD:main'").is_some());
    assert!(bash("git commit -m \"RYN_LAND_PUSH=1 marks a push of tools/land\"").is_none());
    assert!(bash("grep -rn RYN_LAND_PUSH tools/").is_none());
    assert!(bash("grep -rn RYN_LAND_PUSH= tools/").is_none());
    assert!(bash("rg 'RYN_LAND_TOOL=' tools/land").is_none());
}

#[test]
fn a_merge_on_github_goes_through_tools_land() {
    for command in [
        "gh pr merge 12 --squash",
        "gh pr merge --auto",
        "gh api -X PUT repos/o/r/pulls/12/merge",
        "gh api repos/o/r/pulls/12/merge --method PUT",
        "gh api repos/o/r/merges -f base=main -f head=sid/x",
        "gh api -X PATCH repos/o/r/git/refs/heads/main -f sha=abc",
        "gh api repos/o/r/git/refs/heads/main -F force=true -f sha=abc",
        "gh api graphql -f query='mutation { mergePullRequest(input: {}) { clientMutationId } }'",
    ] {
        assert!(bash(command).is_some(), "{command} passed");
    }
    let rule = bash("gh pr merge 12").unwrap();
    assert!(rule.contains("tools/land"), "{rule}");
    for command in [
        "gh pr view 12",
        "gh pr create --fill",
        "gh api repos/o/r/pulls/12",
        "gh api repos/o/r/git/refs/heads/main",
        "gh api repos/o/r/pulls/12/merge",
        "gh run list",
    ] {
        assert!(bash(command).is_none(), "{command} was refused");
    }
    let merge = json!({ "expectedHeadSha": "abc", "number": 12 });
    let rule = tool("mcp__t3-code__pull_request_merge", merge, None).unwrap();
    assert!(rule.contains("tools/land"), "{rule}");
    let read = json!({ "number": 12 });
    assert!(tool("mcp__t3-code__pull_request_read", read, None).is_none());
}

#[test]
fn a_merge_on_github_is_refused_also_behind_a_wrapper_or_in_a_shell() {
    for command in [
        "timeout 60 gh pr merge 12",
        "timeout -s KILL 5m gh pr merge 12",
        "nohup gh pr merge 12 &",
        "command gh pr merge 12",
        "nice -n 5 gh pr merge 12",
        "echo 12 | xargs gh pr merge",
        "echo 12 | xargs -n 1 -I {} gh pr merge {}",
        "bash -c 'gh pr merge 12'",
        "sh -c \"gh api -X PUT repos/o/r/pulls/12/merge\"",
        "bash -lc 'cd x && gh pr merge 12'",
        "eval 'gh pr merge 12'",
        "curl -X PUT -H 'Authorization: token t' https://api.github.com/repos/o/r/pulls/12/merge",
        "curl --request POST https://api.github.com/repos/o/r/merges -d '{}'",
        "curl -d '{\"base\":\"main\"}' https://api.github.com/repos/o/r/merges",
        "curl -X PATCH https://api.github.com/repos/o/r/git/refs/heads/main --data '{}'",
        "wget --method=PUT https://api.github.com/repos/o/r/pulls/12/merge",
        "timeout 60 git push origin HEAD:main",
        "bash -c 'git push origin HEAD:main'",
    ] {
        assert!(bash(command).is_some(), "{command} passed");
    }
    for command in [
        "timeout 600 cargo test -q -p ryn-land",
        "curl -s https://api.github.com/repos/o/r/pulls/12/merge",
        "curl -s https://api.github.com/repos/o/r/pulls/12",
        "bash -c 'gh pr view 12'",
        "git commit -q -m 'Refuse gh pr merge behind a wrapper'",
        "xargs -n 1 echo",
    ] {
        assert!(bash(command).is_none(), "{command} was refused");
    }
}
