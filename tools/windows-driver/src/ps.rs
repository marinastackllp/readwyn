//! PowerShell text for the VMs.

/// The lines before each script: stop at the first error, read the environment of the
/// machine again (the agent keeps the environment of its own start), and give cargo no
/// colors. `incus exec` runs a command as `SYSTEM`, with the environment of the start of
/// the agent: a variable of the machine that a setup step sets is missing until the agent
/// restarts.
///
/// `param()` must be the first statement of a script, and the prelude comes before it. A
/// script that the driver runs therefore takes its values from placeholders that the driver
/// replaces (for example `__TOOLCHAIN__` of `tools/linux-driver/guest/setup-build.sh`), not
/// from `param()`. A comment must not hold a placeholder.
const PRELUDE: &str = r#"$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
foreach ($scope in "Machine") {
    $vars = [Environment]::GetEnvironmentVariables($scope)
    foreach ($k in $vars.Keys) { if ($k -ne "Path") { Set-Item -Path "env:$k" -Value $vars[$k] } }
}
$env:Path = [Environment]::GetEnvironmentVariable("Path", "Machine")
$env:CARGO_TERM_COLOR = "never"
"#;

/// The script with the prelude before it.
pub fn with_prelude(script: &str) -> String {
    format!("{PRELUDE}{script}\n")
}

/// A PowerShell literal of a string: single quotes, and each `'` doubled.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
/// A PowerShell command that runs a program with arguments, each argument a literal, and
/// stops the script only if the program fails. With `$ErrorActionPreference = "Stop"`, a
/// native program that writes to stderr stops the script: the command sets `Continue`
/// before the program, and the step reads `$LASTEXITCODE`. Call a native program through it.
pub fn step(program: &str, args: &[String]) -> String {
    format!(
        "{}\nif ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}",
        command(program, args)
    )
}

fn command(program: &str, args: &[String]) -> String {
    // A native program that writes to stderr must not stop the script.
    let mut out = format!(
        "$ErrorActionPreference = \"Continue\"\n& {}",
        quote(program)
    );
    for a in args {
        out.push(' ');
        out.push_str(&quote(a));
    }
    out
}

#[cfg(test)]
#[path = "ps_tests.rs"]
mod tests;
