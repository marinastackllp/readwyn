//! The safety rules of an agent as a check of each tool call: a `PreToolUse` hook of Claude
//! Code (`.claude/settings.json`) passes the call, and `verdict` gives the rule that it
//! breaks. These rules are not written in `AGENTS.md`: the ablation E4 showed that the root
//! instructions did not earn their context, and no task can measure a rule of safety, so a
//! check holds each rule that a check can catch.

use serde_json::Value;

/// A call of a tool, as the hook gets it.
pub struct Call<'a> {
    /// `Bash`, `WebFetch`, `Read`, `Grep`, `Glob`, `Edit`, `Write`, or another tool.
    pub tool: &'a str,
    /// The input of the tool.
    pub input: &'a Value,
    /// The type of the subagent that makes the call, if a subagent makes it.
    pub agent_type: Option<&'a str>,
}

/// The subagent that may study another project (`docs/clean-room/README.md`, "Roles").
pub const READER: &str = "clean-room-reader";

/// The places of the source code of the projects that Readwyn re-implements
/// (`docs/clean-room/README.md`). Only the reader opens them.
const OTHER_SOURCES: [&str; 8] = [
    "github.com/kovidgoyal/",
    "raw.githubusercontent.com/kovidgoyal/",
    "codeload.github.com/kovidgoyal/",
    "kiwidude68/calibre_plugins",
    "gitlab.freedesktop.org/poppler",
    "anongit.freedesktop.org/git/poppler",
    "code.calibre-ebook.com",
    "download.calibre-ebook.com/",
];

/// The folders of an installed calibre: they hold its Python source.
const INSTALLED_SOURCES: [&str; 4] = [
    "/usr/lib/calibre",
    "/usr/share/calibre",
    "/opt/calibre",
    "/Applications/calibre.app",
];

/// The mount points of a physical e-reader: a check uses a clone of the image of the
/// device, never the device.
const DEVICES: [&str; 3] = ["/KOBOeReader", "/Kindle", "/tolino"];

/// The crates whose tests render with the GPU: on the CPU of a container or a VM they take
/// hours.
const GPU_CRATES: [&str; 3] = ["ryn-render3d", "ryn-scene3d", "ryn-library3d"];

/// The programs that send synthetic input to the screen that they run on.
const INPUT_TOOLS: [&str; 4] = ["xdotool", "ydotool", "cliclick", "wtype"];

/// The rule that `call` breaks, with what to do instead; `None` if it breaks none.
pub fn verdict(call: &Call) -> Option<String> {
    let reader = call.agent_type == Some(READER);
    match call.tool {
        "Bash" => bash(call.input["command"].as_str().unwrap_or_default(), reader),
        "WebFetch" => {
            let url = call.input["url"].as_str().unwrap_or_default();
            (!reader).then(|| other_source(url)).flatten()
        }
        "Read" | "Grep" | "Glob" | "Edit" | "Write" | "NotebookEdit" => {
            let path = ["file_path", "path", "notebook_path"]
                .iter()
                .find_map(|k| call.input[*k].as_str())
                .unwrap_or_default();
            let writes = matches!(call.tool, "Edit" | "Write" | "NotebookEdit");
            let installed = (!reader).then(|| installed_source(path)).flatten();
            installed
                .or_else(|| device(path))
                .or_else(|| (writes && path.contains(GIT_HOOKS)).then(hook_rule))
        }
        // The merge tool of T3 Code takes no base branch: it can merge into main.
        tool if tool.starts_with("mcp__") && tool.ends_with("__pull_request_merge") => {
            Some(merge_rule())
        }
        _ => None,
    }
}

/// The programs that fetch from a URL.
const FETCHERS: [&str; 8] = ["curl", "wget", "git", "gh", "svn", "hg", "pip", "pip3"];

/// The commands of `command`: for each, its program (without its folder) and its arguments.
/// A command starts at the start, or after `;`, `&`, `|`, `(`, `)`, or a new line; the
/// variables before the program and the wrappers that start a program (`program_index`)
/// are left out.
fn commands(command: &str) -> Vec<(&str, Vec<&str>)> {
    command
        .split([';', '&', '|', '(', ')', '\n'])
        .filter_map(|part| {
            let words: Vec<&str> = part.split_whitespace().collect();
            let at = program_index(&words)?;
            Some((words[at], words[at + 1..].to_vec()))
        })
        .collect()
}

/// The programs that start the program after them: `sudo gh`, `timeout 60 gh`,
/// `xargs -n 1 gh`.
const WRAPPERS: [&str; 12] = [
    "sudo",
    "env",
    "exec",
    "time",
    "nohup",
    "command",
    "builtin",
    "nice",
    "stdbuf",
    "timeout",
    "xargs",
    "caffeinate",
];

/// The index of the program in the words of one command: past the variables, the
/// wrappers, their options, and the time of `timeout`.
fn program_index(words: &[&str]) -> Option<usize> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if word.contains('=') && !word.starts_with('-') {
            at += 1;
            continue;
        }
        let wrapper = word.rsplit('/').next().unwrap_or(word);
        if !WRAPPERS.contains(&wrapper) {
            return Some(at);
        }
        at += 1;
        while let Some(option) = words.get(at).filter(|o| o.starts_with('-')) {
            at += 1;
            let takes_a_value = match wrapper {
                "xargs" => matches!(
                    *option,
                    "-I" | "-n" | "-L" | "-P" | "-s" | "-E" | "-d" | "-a"
                ),
                "timeout" => matches!(*option, "-s" | "-k" | "--signal" | "--kill-after"),
                "nice" => *option == "-n",
                "sudo" => matches!(*option, "-u" | "-g" | "-C" | "-D" | "-h"),
                "env" => matches!(*option, "-u" | "-C" | "-S"),
                "stdbuf" => matches!(*option, "-i" | "-o" | "-e"),
                _ => false,
            };
            if takes_a_value {
                at += 1;
            }
        }
        if wrapper == "timeout"
            && words
                .get(at)
                .is_some_and(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        {
            at += 1;
        }
    }
    None
}

/// The scripts that a command runs from a quoted string: after `-c` (`bash -c '...'`,
/// `sh -lc "..."`) or after `eval`.
fn inner_scripts(command: &str) -> Vec<&str> {
    let bytes = command.as_bytes();
    let mut scripts = Vec::new();
    let mut at = 0;
    while let Some(found) = command[at..].find(['\'', '"']) {
        let open = at + found;
        let quote = bytes[open];
        let mut close = open + 1;
        while close < bytes.len() && !(bytes[close] == quote && bytes[close - 1] != b'\\') {
            close += 1;
        }
        let before = &command[..open];
        let word = before
            .trim_end()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or_default();
        let shell_option = word.len() >= 2
            && word.starts_with('-')
            && word.ends_with('c')
            && word[1..].chars().all(|c| c.is_ascii_alphabetic());
        if before.ends_with(char::is_whitespace) && (shell_option || word == "eval") {
            scripts.push(&command[open + 1..close.min(command.len())]);
        }
        at = (close + 1).min(command.len());
    }
    scripts
}

/// The folder of the hooks of a clone: `tools/land install` writes its `pre-push` hook
/// there.
const GIT_HOOKS: &str = ".git/hooks";

/// The texts that name the hook of tools/land or its folder.
const HOOK_PATHS: [&str; 2] = [GIT_HOOKS, "hooks/pre-push"];

/// The programs that change, move, or delete a file that they name.
const WRITERS: [&str; 15] = [
    "rm", "mv", "cp", "ln", "chmod", "chown", "tee", "touch", "install", "sed", "truncate", "dd",
    "rsync", "unlink", "shred",
];

fn land_rule() -> String {
    "a push to main goes only through tools/land: run `tools/land` in the checkout of the \
     branch (docs/information/process.md, \"Land on main\")."
        .into()
}

fn merge_rule() -> String {
    "a merge into main goes only through tools/land: a merge on GitHub skips the checks and \
     the record. Run `tools/land` in the checkout of the branch \
     (docs/information/process.md, \"Land on main\")."
        .into()
}

/// The rule that a `gh` command with `args` breaks: a merge of a pull request, or a call of
/// the API that merges or moves `main`.
fn gh_rule(args: &[&str]) -> Option<String> {
    if args.windows(2).any(|p| p == ["pr", "merge"]) {
        return Some(merge_rule());
    }
    let api = args.iter().position(|a| *a == "api")?;
    let mut endpoint = None;
    let mut writes = false;
    let mut words = args[api + 1..].iter();
    while let Some(word) = words.next() {
        match *word {
            "-X" | "--method" => {
                writes |= words.next().is_some_and(|m| !m.eq_ignore_ascii_case("GET"));
            }
            w if w.starts_with("--method=") || (w.starts_with("-X") && w.len() > 2) => {
                let method = w.trim_start_matches("--method=").trim_start_matches("-X");
                writes |= !method.eq_ignore_ascii_case("GET");
            }
            "-f" | "-F" | "--field" | "--raw-field" | "--input" => {
                writes = true;
                words.next();
            }
            "-H" | "--header" | "-q" | "--jq" | "-t" | "--template" | "--hostname" | "-p"
            | "--preview" | "--cache" => {
                words.next();
            }
            w if w.starts_with('-') => {
                writes |= ["--field=", "--raw-field=", "--input=", "-f", "-F"]
                    .iter()
                    .any(|p| w.starts_with(p));
            }
            w => {
                endpoint.get_or_insert(w);
            }
        }
    }
    let endpoint = endpoint.unwrap_or_default().trim_matches(['\'', '"']);
    merges_on_github(endpoint, writes, args).then(merge_rule)
}

/// True if a call of the API of GitHub at `endpoint` merges or moves `main`: a write to a
/// merge or to `refs/heads/main`, or a mutation of graphql that merges or moves a ref.
fn merges_on_github(endpoint: &str, writes: bool, args: &[&str]) -> bool {
    let path = endpoint.split('?').next().unwrap_or_default();
    let path = path.trim_end_matches('/');
    if path == "graphql" || path.ends_with("/graphql") {
        let text = args.join(" ");
        return [
            "mergePullRequest",
            "updateRef",
            "mergeBranch",
            "enablePullRequestAutoMerge",
        ]
        .iter()
        .any(|m| text.contains(m));
    }
    writes
        && (path.contains("refs/heads/main")
            || path.ends_with("/merges")
            || path.contains("/pulls/") && path.ends_with("/merge"))
}

/// The rule that a `curl` or `wget` command with `args` breaks: a call of the API of GitHub
/// that merges or moves `main`.
fn http_rule(program: &str, args: &[&str]) -> Option<String> {
    let endpoint = args
        .iter()
        .map(|a| a.trim_matches(['\'', '"']))
        .find(|a| a.contains("api.github.com") || a.contains("/repos/"))?;
    let method = |m: &str| !m.trim_matches(['\'', '"']).eq_ignore_ascii_case("GET");
    let mut writes = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        writes |= match (program, *word) {
            ("curl", "-X" | "--request") | ("wget", "--method") => {
                words.next().is_some_and(|m| method(m))
            }
            ("curl", w) if w.starts_with("--request=") => method(&w["--request=".len()..]),
            ("curl", w) if w.starts_with("-X") => method(&w[2..]),
            ("wget", w) if w.starts_with("--method=") => method(&w["--method=".len()..]),
            ("curl", w) => [
                "-d",
                "--data",
                "--json",
                "-F",
                "--form",
                "-T",
                "--upload-file",
            ]
            .iter()
            .any(|p| w.starts_with(p)),
            ("wget", w) => ["--post-data", "--post-file", "--body-data", "--body-file"]
                .iter()
                .any(|p| w.starts_with(p)),
            _ => false,
        };
    }
    let path = endpoint
        .split_once("api.github.com")
        .map_or(endpoint, |(_, path)| path);
    merges_on_github(path, writes, args).then(merge_rule)
}

/// True if a redirect of `command` writes to a path that names the hook of tools/land.
fn redirects_to_hook(command: &str) -> bool {
    command.match_indices('>').any(|(at, _)| {
        let target = command[at + 1..]
            .trim_start_matches(['>', '|', '&', ' ', '\t'])
            .split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | ')'))
            .next()
            .unwrap_or_default();
        HOOK_PATHS.iter().any(|h| target.contains(h))
    })
}

fn hook_rule() -> String {
    "the pre-push hook of tools/land and core.hooksPath stay as `tools/land install` set them: \
     a push to main goes only through tools/land."
        .into()
}

/// True if `command` sets a variable `RYN_LAND_*`: the mark of a push of tools/land, and
/// the checks that its tests inject. Only an assignment counts: a word before the program of
/// a command, or after `export`, `env`, `declare`, and the like; a quoted word after `-c` or
/// `eval` starts a command.
fn sets_land_variable(command: &str) -> bool {
    let spaced = command.replace([';', '&', '|', '(', ')', '`', '\n'], " ; ");
    let mut at_start = true;
    let mut last = "";
    for word in spaced.split_whitespace() {
        if word == ";" {
            at_start = true;
            last = word;
            continue;
        }
        let bare = word.trim_matches(['\'', '"']);
        if word.starts_with(['\'', '"']) && matches!(last, "-c" | "eval") {
            at_start = true;
        }
        last = word;
        if !at_start {
            continue;
        }
        if let Some(rest) = bare.strip_prefix("RYN_LAND_")
            && rest
                .trim_start_matches(|c: char| c.is_ascii_uppercase() || c == '_')
                .starts_with('=')
        {
            return true;
        }
        let prefix = bare.contains('=') && !bare.starts_with('-')
            || bare.starts_with('-')
            || matches!(
                bare,
                "sudo"
                    | "env"
                    | "exec"
                    | "time"
                    | "nohup"
                    | "command"
                    | "export"
                    | "declare"
                    | "typeset"
                    | "local"
                    | "readonly"
            );
        at_start = prefix;
    }
    false
}

/// The command of a `git` call and its arguments, past the options of git itself.
fn git_command<'a, 'b>(args: &'b [&'a str]) -> Option<(&'a str, &'b [&'a str])> {
    let mut at = 0;
    while args.get(at)?.starts_with('-') {
        let takes_a_value = matches!(
            args[at],
            "-C" | "-c"
                | "--git-dir"
                | "--work-tree"
                | "--namespace"
                | "--config-env"
                | "--attr-source"
        );
        at += if takes_a_value { 2 } else { 1 };
    }
    Some((args[at], &args[at + 1..]))
}

/// The rule that a `git` command with `args` breaks: a push to `main` that `tools/land` did
/// not start, a push without its hook, or a change of `core.hooksPath`.
fn git_rule(args: &[&str]) -> Option<String> {
    let reads = args.iter().any(|a| {
        // An unset gives the hooks back to the folder of the clone.
        matches!(
            *a,
            "--get" | "--get-all" | "--get-regexp" | "--list" | "-l" | "--unset" | "--unset-all"
        )
    });
    if !reads
        && args
            .iter()
            .any(|a| a.to_ascii_lowercase().contains("hookspath"))
    {
        return Some(hook_rule());
    }
    let (command, args) = git_command(args)?;
    if command != "push" {
        return None;
    }
    let mut positional = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match *word {
            "--no-verify" => {
                return Some("a push runs its hooks: drop --no-verify.".into());
            }
            "--all" | "--mirror" | "--branches" => return Some(land_rule()),
            "--repo" | "-o" | "--push-option" | "--receive-pack" | "--exec" => {
                words.next();
            }
            w if w.starts_with('-') => {}
            w => positional.push(w),
        }
    }
    // The first word is the remote; each other word is a refspec `[+]SRC[:DST]`.
    let to_main = positional.iter().skip(1).any(|spec| {
        let spec = spec.trim_start_matches('+');
        let destination = spec.rsplit_once(':').map_or(spec, |(_, d)| d);
        matches!(destination, "main" | "heads/main" | "refs/heads/main")
    });
    to_main.then(land_rule)
}

fn bash(command: &str, reader: bool) -> Option<String> {
    // A script in a quoted string runs too.
    if let Some(rule) = inner_scripts(command)
        .into_iter()
        .find_map(|script| bash(script, reader))
    {
        return Some(rule);
    }
    // A wrapper of `tools/readwyn-*` runs its command in a VM or a container.
    let wrapped = command.trim_start().starts_with("tools/readwyn-");
    let commands = commands(command);
    let name = |program: &str| program.rsplit('/').next().unwrap_or(program).to_owned();
    if !wrapped
        && ["RYN_WINDOW_TESTS=", "RYN_CAPTURE="]
            .iter()
            .any(|v| command.contains(v))
    {
        return Some(
            "RYN_WINDOW_TESTS and RYN_CAPTURE open windows: never set them on the host. Run \
             `tools/readwyn-vm test` or `tools/readwyn-vm capture` \
             (docs/information/vm-rules.md, \"Rules of the owner and of the host\")."
                .into(),
        );
    }
    if sets_land_variable(command) {
        return Some(
            "the variables RYN_LAND_* belong to tools/land and its tests: run `tools/land` \
             without them."
                .into(),
        );
    }
    if HOOK_PATHS.iter().any(|h| command.contains(h))
        && (redirects_to_hook(command)
            || commands
                .iter()
                .any(|(p, _)| WRITERS.contains(&name(p).as_str())))
    {
        return Some(hook_rule());
    }
    for (program, args) in &commands {
        let program_name = name(program);
        if program_name == "git"
            && let Some(rule) = git_rule(args)
        {
            return Some(rule);
        }
        if program_name == "gh"
            && let Some(rule) = gh_rule(args)
        {
            return Some(rule);
        }
        if matches!(program_name.as_str(), "curl" | "wget")
            && let Some(rule) = http_rule(&program_name, args)
        {
            return Some(rule);
        }
        if !wrapped
            && program_name == "cargo"
            && args
                .windows(2)
                .any(|p| p[0] == "--test" && matches!(p[1], "perf" | "read_capture"))
        {
            return Some(
                "the binaries `perf` and `read_capture` of ryn-app open windows: run them in a \
                 VM with tools/readwyn-vm (docs/information/vm-rules.md, \"Rules of the owner and \
                 of the host\")."
                    .into(),
            );
        }
        if !wrapped && INPUT_TOOLS.contains(&program_name.as_str()) {
            return Some(
                "do not send clicks or keystrokes to the host: a task with synthetic input runs \
                 in a VM (tools/readwyn-vm, tools/readwyn-linux, tools/readwyn-windows)."
                    .into(),
            );
        }
        if program_name == "pulumi"
            && let Some(rule) = pulumi(program, args)
        {
            return Some(rule);
        }
        if program_name == "zola" {
            return Some("build the website only with tools/site.".into());
        }
        if program_name == "git"
            && let Some(("add", paths)) = git_command(args)
            && paths.iter().any(|a| *a == ".env" || a.ends_with("/.env"))
        {
            return Some(
                "nothing private goes into the repository: .env holds the throwaway secrets \
                 and stays untracked."
                    .into(),
            );
        }
        if !reader
            && FETCHERS.contains(&program_name.as_str())
            && let Some(rule) = args.iter().find_map(|a| other_source(a))
        {
            return Some(rule);
        }
        // calibre runs as a black box: its programs run, its files are not read.
        if !reader && let Some(rule) = args.iter().find_map(|a| installed_source(a)) {
            return Some(rule);
        }
        if let Some(rule) = std::iter::once(program).chain(args).find_map(|a| device(a)) {
            return Some(rule);
        }
    }
    let words: Vec<&str> = commands
        .iter()
        .flat_map(|(p, a)| std::iter::once(*p).chain(a.iter().copied()))
        .collect();
    let has = |w: &str| words.contains(&w);
    if wrapped
        && has("test")
        && (GPU_CRATES.iter().any(|c| has(c)) || has("--workspace"))
        && !GPU_CRATES
            .iter()
            .all(|c| words.windows(2).any(|p| p[0] == "--exclude" && p[1] == *c))
    {
        return Some(format!(
            "do not run the GPU tests ({}) in a Linux or Windows container or VM: they render \
             on the CPU and take hours. Exclude them, or run them on the Mac.",
            GPU_CRATES.join(", ")
        ));
    }
    None
}

/// Pulumi runs only through `infrastructure/pulumi`, and never `up`, `destroy`, or
/// `stack init` unless the owner runs it.
fn pulumi(program: &str, args: &[&str]) -> Option<String> {
    if !program.ends_with("infrastructure/pulumi") {
        return Some(
            "run Pulumi only through infrastructure/pulumi: it takes the token of the Readwyn \
             account."
                .into(),
        );
    }
    let changes = args.iter().any(|w| matches!(*w, "up" | "destroy"))
        || args.windows(2).any(|p| p == ["stack", "init"]);
    changes.then(|| {
        "`pulumi up`, `pulumi destroy`, and `pulumi stack init` run only when the owner asks: \
         ask the owner to run it."
            .into()
    })
}

fn other_source(text: &str) -> Option<String> {
    OTHER_SOURCES.iter().find(|s| text.contains(*s)).map(|s| {
        format!(
            "clean-room rule: {s} is source code of a project that Readwyn re-implements. Only \
             a reader subagent (the agent `{READER}`) studies it; the implementer uses the \
             specifications of docs/clean-room/ (docs/clean-room/README.md)."
        )
    })
}

fn installed_source(text: &str) -> Option<String> {
    INSTALLED_SOURCES
        .iter()
        .find(|s| text.contains(*s))
        .and_then(|s| {
            // calibre runs as a black box: its programs are allowed, its files are not read.
            let runs_a_program = ["ebook-convert", "ebook-meta", "calibredb", "ebook-polish"]
                .iter()
                .any(|p| text.contains(&format!("/{p}")));
            (!runs_a_program).then(|| {
                format!(
                    "clean-room rule: {s} holds the source code of calibre. Run its programs as a \
                 black box; only a reader subagent (the agent `{READER}`) reads its files \
                 (docs/clean-room/README.md)."
                )
            })
        })
}

fn device(text: &str) -> Option<String> {
    let mounted = ["/Volumes/", "/media/", "/run/media/", "/mnt/"]
        .iter()
        .any(|m| text.contains(m));
    (mounted && DEVICES.iter().any(|d| text.contains(d))).then(|| {
        "a check with a Kobo or a Kindle uses an APFS clone of ~/kobo/kobo.img or \
         ~/kindle/kindle.img, never the physical device."
            .into()
    })
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
