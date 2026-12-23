/// The agent keeps the environment of its own start: read the variables of the machine again.
/// A script cannot use `param()`: it must be the first statement, and the prelude comes before it.
const PRELUDE: &str = r#"$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
foreach ($scope in "Machine") {
    $vars = [Environment]::GetEnvironmentVariables($scope)
    foreach ($k in $vars.Keys) { if ($k -ne "Path") { Set-Item -Path "env:$k" -Value $vars[$k] } }
}
$env:Path = [Environment]::GetEnvironmentVariable("Path", "Machine")
$env:CARGO_TERM_COLOR = "never"
"#;

pub fn with_prelude(script: &str) -> String {
    format!("{PRELUDE}{script}\n")
}

pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
/// With `$ErrorActionPreference = "Stop"`, a native program that writes to stderr stops the script.
/// Call a native program through this function.
pub fn step(program: &str, args: &[String]) -> String {
    format!(
        "{}\nif ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}",
        command(program, args)
    )
}

fn command(program: &str, args: &[String]) -> String {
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
