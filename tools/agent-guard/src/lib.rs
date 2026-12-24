//! The safety rules of an agent as a check of each tool call: a `PreToolUse` hook of Claude
//! Code (`.claude/settings.json`) passes the call, and `verdict` gives the rule that it
//! breaks.

mod shell;

use serde_json::Value;

pub struct Call<'a> {
    pub tool: &'a str,
    pub input: &'a Value,
    pub agent_type: Option<&'a str>,
}

pub const READER: &str = "clean-room-reader";

const OTHER_SOURCES: [&str; 8] = [
    "kovidgoyal/",
    "kiwidude68/calibre_plugins",
    "gitlab.freedesktop.org/poppler",
    "gitlab.freedesktop.org:poppler",
    "gitlab.freedesktop.org/api/v4/projects/poppler",
    "anongit.freedesktop.org/git/poppler",
    "code.calibre-ebook.com",
    "download.calibre-ebook.com/",
];

const INSTALLED_SOURCES: [&str; 4] = [
    "/usr/lib/calibre",
    "/usr/share/calibre",
    "/opt/calibre",
    "/Applications/calibre.app",
];

const DEVICES: [&str; 3] = ["/KOBOeReader", "/Kindle", "/tolino"];

const GPU_CRATES: [&str; 3] = ["ryn-render3d", "ryn-scene3d", "ryn-library3d"];

const INPUT_TOOLS: [&str; 4] = ["xdotool", "ydotool", "cliclick", "wtype"];

pub fn verdict(call: &Call) -> Option<String> {
    let reader = call.agent_type == Some(READER);
    match call.tool {
        "Bash" => bash(
            call.input["command"].as_str().unwrap_or_default(),
            reader,
            false,
        ),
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

const FETCHERS: [&str; 6] = ["curl", "wget", "svn", "hg", "pip", "pip3"];

const GIT_FETCHERS: [&str; 9] = [
    "archive",
    "clone",
    "config",
    "fetch",
    "ls-remote",
    "pull",
    "remote",
    "submodule",
    "subtree",
];

fn fetches(program: &str, args: &[&str]) -> bool {
    match program {
        "git" => git_command(args).is_some_and(|(command, _)| GIT_FETCHERS.contains(&command)),
        "gh" => !matches!(
            args,
            [
                "pr" | "issue" | "release",
                "create" | "edit" | "comment" | "review" | "close",
                ..
            ]
        ),
        _ => FETCHERS.contains(&program),
    }
}

fn name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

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

const KEYWORDS: [&str; 9] = [
    "if", "then", "elif", "else", "while", "until", "do", "!", "{",
];

fn program_index(words: &[&str]) -> Option<usize> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if word.contains('=') && !word.starts_with('-') || KEYWORDS.contains(word) {
            at += 1;
            continue;
        }
        let wrapper = name(word);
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

const TAKES_A_SCRIPT: [&str; 9] = [
    "sh", "bash", "zsh", "dash", "ksh", "fish", "su", "script", "flock",
];

fn inner_scripts(words: &[&str], here_documents: &[String]) -> Vec<String> {
    let mut scripts = Vec::new();
    if let Some(at) = program_index(words)
        && words[at] == "eval"
    {
        scripts.push(words[at + 1..].join(" "));
    }
    if let Some(shell) = words.iter().position(|w| TAKES_A_SCRIPT.contains(&name(w))) {
        let is_script_option = |option: &str| {
            option.strip_prefix('-').is_some_and(|letters| {
                letters.ends_with('c') && letters.chars().all(|c| c.is_ascii_alphabetic())
            })
        };
        let pairs = words[shell..].windows(2);
        scripts.extend(
            pairs
                .filter(|p| is_script_option(p[0]))
                .map(|p| p[1].to_owned()),
        );
        scripts.extend_from_slice(here_documents);
    }
    scripts
}

const GIT_HOOKS: &str = ".git/hooks";

const HOOK_PATHS: [&str; 2] = [GIT_HOOKS, "hooks/pre-push"];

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
    let endpoint = endpoint.unwrap_or_default();
    merges_on_github(endpoint, writes, args).then(merge_rule)
}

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

fn http_rule(program: &str, args: &[&str]) -> Option<String> {
    let endpoint = args
        .iter()
        .copied()
        .find(|a| a.contains("api.github.com") || a.contains("/repos/"))?;
    let method = |m: &str| !m.eq_ignore_ascii_case("GET");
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

fn hook_rule() -> String {
    "the pre-push hook of tools/land and core.hooksPath stay as `tools/land install` set them: \
     a push to main goes only through tools/land."
        .into()
}

fn sets_variable(words: &[&str], is_ours: impl Fn(&str) -> bool) -> bool {
    let program = program_index(words).unwrap_or(words.len());
    let declares = words
        .get(program)
        .is_some_and(|p| matches!(*p, "export" | "declare" | "typeset" | "local" | "readonly"));
    let end = if declares { words.len() } else { program };
    words[..end]
        .iter()
        .filter_map(|w| w.split_once('='))
        .any(|(variable, _)| is_ours(variable))
}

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

fn git_rule(args: &[&str]) -> Option<String> {
    let (command, rest) = git_command(args)?;
    let names_hooks = |words: &[&str]| {
        words
            .iter()
            .any(|w| w.to_ascii_lowercase().contains("hookspath"))
    };
    let reads = rest.iter().any(|a| {
        matches!(
            *a,
            "--get" | "--get-all" | "--get-regexp" | "--list" | "-l" | "--unset" | "--unset-all"
        )
    });
    let options = &args[..args.len() - rest.len() - 1];
    if names_hooks(options) || command == "config" && !reads && names_hooks(rest) {
        return Some(hook_rule());
    }
    if command != "push" {
        return None;
    }
    let mut positional = Vec::new();
    let mut words = rest.iter();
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
    let to_main = positional.iter().skip(1).any(|spec| {
        let spec = spec.trim_start_matches('+');
        let destination = spec.rsplit_once(':').map_or(spec, |(_, d)| d);
        matches!(destination, "main" | "heads/main" | "refs/heads/main")
    });
    to_main.then(land_rule)
}

fn is_vm_tool(program: &str) -> bool {
    program
        .rsplit_once('/')
        .is_some_and(|(folder, tool)| name(folder) == "tools" && tool.starts_with("readwyn-"))
}

fn bash(text: &str, reader: bool, in_a_vm: bool) -> Option<String> {
    let shell::Script {
        commands,
        here_documents,
    } = shell::parse(text);
    let commands: Vec<(Vec<&str>, &[String])> = commands
        .iter()
        .map(|c| {
            let words = c.words.iter().map(String::as_str).collect();
            (words, c.redirects.as_slice())
        })
        .collect();
    let runs_in_a_vm =
        |words: &[&str]| in_a_vm || program_index(words).is_some_and(|at| is_vm_tool(words[at]));
    for (words, _) in &commands {
        if let Some(rule) = inner_scripts(words, &here_documents)
            .iter()
            .find_map(|script| bash(script, reader, runs_in_a_vm(words)))
        {
            return Some(rule);
        }
    }
    let sets = |is_ours: fn(&str) -> bool| {
        commands
            .iter()
            .any(|(words, _)| sets_variable(words, is_ours))
    };
    if !in_a_vm && sets(|v| matches!(v, "RYN_WINDOW_TESTS" | "RYN_CAPTURE")) {
        return Some(
            "RYN_WINDOW_TESTS and RYN_CAPTURE open windows: never set them on the host. Run \
             `tools/readwyn-vm test` or `tools/readwyn-vm capture` \
             (docs/information/vm-rules.md, \"Rules of the owner and of the host\")."
                .into(),
        );
    }
    if sets(|v| v.starts_with("RYN_LAND_")) {
        return Some(
            "the variables RYN_LAND_* belong to tools/land and its tests: run `tools/land` \
             without them."
                .into(),
        );
    }
    let names_a_hook = |text: &str| HOOK_PATHS.iter().any(|h| text.contains(h));
    if names_a_hook(text)
        && commands.iter().any(|(words, redirects)| {
            program_index(words).is_some_and(|at| WRITERS.contains(&name(words[at])))
                || redirects
                    .iter()
                    .any(|r| r.starts_with('>') && names_a_hook(r))
        })
    {
        return Some(hook_rule());
    }
    for (words, redirects) in &commands {
        let at = program_index(words).unwrap_or(words.len());
        let program = words.get(at).copied().unwrap_or_default();
        let args = words.get(at + 1..).unwrap_or_default();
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
        if matches!(program_name, "curl" | "wget")
            && let Some(rule) = http_rule(program_name, args)
        {
            return Some(rule);
        }
        if !in_a_vm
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
        if !in_a_vm && INPUT_TOOLS.contains(&program_name) {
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
            && fetches(program_name, args)
            && let Some(rule) = args.iter().find_map(|a| other_source(a))
        {
            return Some(rule);
        }
        let paths = || {
            args.iter()
                .copied()
                .chain(redirects.iter().map(String::as_str))
                .chain(here_documents.iter().map(String::as_str))
                .flat_map(str::split_whitespace)
        };
        if !reader && let Some(rule) = paths().find_map(installed_source) {
            return Some(rule);
        }
        if let Some(rule) = std::iter::once(program).chain(paths()).find_map(device) {
            return Some(rule);
        }
    }
    let runs_gpu_tests = |words: &[&str]| {
        let has = |w: &str| words.contains(&w);
        has("test")
            && (GPU_CRATES.iter().any(|c| has(c)) || has("--workspace"))
            && !GPU_CRATES
                .iter()
                .all(|c| words.windows(2).any(|p| p[0] == "--exclude" && p[1] == *c))
    };
    if commands
        .iter()
        .any(|(words, _)| runs_in_a_vm(words) && runs_gpu_tests(words))
    {
        return Some(format!(
            "do not run the GPU tests ({}) in a Linux or Windows container or VM: they render \
             on the CPU and take hours. Exclude them, or run them on the Mac.",
            GPU_CRATES.join(", ")
        ));
    }
    None
}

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
    let text = text.to_ascii_lowercase();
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
