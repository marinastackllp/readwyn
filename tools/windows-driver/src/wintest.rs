use crate::xwin::{Artifact, vm_path};
use crate::{job, ps};

pub const DIR: &str = r"C:\work\tests";

pub const JOB: &str = "test";

pub const VERDICT: &str = "verdict.txt";

pub const BLOCK: &str = "==== ";

/// Without `RYN_WINDOW_TESTS` or `RYN_CAPTURE` they print only a skip line, and the run fails on a
/// skip.
pub const NOT_IN_A_RUN: [(&str, &str); 2] = [("ryn-ui", "window"), ("ryn-ui", "capture")];

pub fn in_a_run(artifact: &Artifact) -> bool {
    let package = artifact.package_dir.rsplit('/').next().unwrap_or_default();
    artifact.test
        && !NOT_IN_A_RUN
            .iter()
            .any(|(p, t)| *p == package && *t == artifact.target)
}

pub const LIMIT_MINUTES: u64 = 20;

pub fn label(executable: &str) -> String {
    let name = executable.rsplit('/').next().unwrap_or(executable);
    name.strip_suffix(".exe").unwrap_or(name).to_owned()
}

pub fn plan(artifacts: &[Artifact]) -> String {
    artifacts
        .iter()
        .filter(|a| in_a_run(a))
        .map(|a| {
            format!(
                "{}\t{}\t{}\r\n",
                vm_path(&a.executable),
                vm_path(&a.package_dir),
                label(&a.executable)
            )
        })
        .collect()
}

/// `Start-Process` joins the arguments with spaces.
pub fn argument(arg: &str) -> String {
    if arg.is_empty() || arg.contains([' ', '"', '\t']) {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_owned()
    }
}

pub fn reset_script() -> String {
    format!(
        "{stop}\nRemove-Item -Recurse -Force -ErrorAction SilentlyContinue {dir}\nNew-Item -ItemType Directory -Force -Path {dir} | Out-Null\nexit 0",
        stop = job::stop_script(JOB),
        dir = ps::quote(DIR)
    )
}

pub const NEEDS_CARGO: [&str; 3] = [
    "the_business_logic_has_no_macos_dependency_on_linux",
    "the_ui_crate_has_no_storage_sync_device_or_importer_dependency",
    "the_documentation_of_the_crate_has_no_warning",
];

pub fn test_args(args: &[String]) -> Vec<String> {
    let mut out = args.to_vec();
    for name in NEEDS_CARGO {
        out.push("--skip".to_owned());
        out.push(name.to_owned());
    }
    out
}

pub fn runner_script(args: &[String], threads: &str, private: &str) -> String {
    let list: Vec<String> = args.iter().map(|a| ps::quote(&argument(a))).collect();
    format!(
        r#"$ErrorActionPreference = "Continue"
$dir = {dir}
$plan = Join-Path $dir "plan.tsv"
$results = Join-Path $dir "results.tsv"
$running = Join-Path $dir "running.txt"
$logs = Join-Path $dir "logs"
New-Item -ItemType Directory -Force -Path $logs | Out-Null
if (-not (Test-Path $results)) {{ New-Item -ItemType File -Path $results | Out-Null }}
$done = @{{}}
foreach ($line in Get-Content $results) {{
    $f = $line -split "`t"
    if ($f.Count -ge 2) {{ $done[$f[0]] = $f[1] }}
}}
# A binary that ran when the VM stopped.
if (Test-Path $running) {{
    $label = (Get-Content $running -Raw).Trim()
    if ($label -and -not $done.ContainsKey($label)) {{
        Add-Content -Path $results -Value "$label`tHANG"
        $done[$label] = "HANG"
    }}
    Remove-Item -Force $running
}}
$env:RUST_TEST_THREADS = {threads}
$env:RYN_REQUIRE_ALL = "1"
$env:{variable} = {private}
$testArgs = @({list})
foreach ($line in Get-Content $plan) {{
    $f = $line -split "`t"
    if ($f.Count -lt 3) {{ continue }}
    $exe = $f[0]; $package = $f[1]; $label = $f[2]
    if ($done.ContainsKey($label)) {{ continue }}
    Set-Content -Path $running -Value $label
    $env:CARGO_MANIFEST_DIR = $package
    $start = @{{
        FilePath = $exe; WorkingDirectory = $package; NoNewWindow = $true; PassThru = $true
        RedirectStandardOutput = (Join-Path $logs "$label.out"); RedirectStandardError = (Join-Path $logs "$label.err")
    }}
    if ($testArgs.Count -gt 0) {{ $start.ArgumentList = $testArgs }}
    $p = Start-Process @start
    # The handle keeps the exit code of the process.
    $null = $p.Handle
    if ($p.WaitForExit({limit_ms})) {{
        $status = "$($p.ExitCode)"
    }} else {{
        & taskkill.exe /T /F /PID $p.Id | Out-Null
        $status = "TIMEOUT"
    }}
    Add-Content -Path $results -Value "$label`t$status"
    $done[$label] = $status
    Remove-Item -Force $running
}}
$bad = @()
$passed = 0; $failed = 0; $ignored = 0
$verdict = New-Object System.Collections.Generic.List[string]
foreach ($line in Get-Content $plan) {{
    $label = ($line -split "`t")[2]
    if (-not $label) {{ continue }}
    $status = $done[$label]
    if (-not $status) {{ $status = "NONE" }}
    $out = Join-Path $logs "$label.out"
    $err = Join-Path $logs "$label.err"
    $result = Select-String -Path $out -Pattern "^test result:" -ErrorAction SilentlyContinue | Select-Object -Last 1
    if ($result -and $result.Line -match "(\d+) passed; (\d+) failed; (\d+) ignored") {{
        $passed += [int]$Matches[1]; $failed += [int]$Matches[2]; $ignored += [int]$Matches[3]
    }}
    $shown = if ($status -eq "0") {{ "ok" }} elseif ($status -match '^-?\d+$') {{ "FAILED" }} else {{ $status }}
    Write-Output ("{{0,-8}} {{1}}  {{2}}" -f $shown, $label, $(if ($result) {{ $result.Line }} else {{ "" }}))
    if ($status -ne "0") {{ $bad += $label }}
    $verdict.Add("{block}$label")
    $verdict.Add("EXIT:$status")
    if ($result) {{ $verdict.Add($result.Line) }}
    foreach ($skip in @(Select-String -Path $out, $err -Pattern '^\s*skipped: |: skipped: ' -ErrorAction SilentlyContinue)) {{
        $verdict.Add($skip.Line)
    }}
}}
# UTF-8 without a byte order mark.
[System.IO.File]::WriteAllLines((Join-Path $dir "{verdict}"), $verdict.ToArray())
foreach ($label in $bad) {{
    Write-Output ""
    Write-Output "---- $label ($($done[$label]))"
    Get-Content (Join-Path $logs "$label.out") -ErrorAction SilentlyContinue
    Get-Content (Join-Path $logs "$label.err") -Tail 40 -ErrorAction SilentlyContinue
}}
Write-Output ""
Write-Output "tests: $passed passed, $failed failed, $ignored ignored; binaries that did not exit with 0: $($bad.Count)"
if ($bad.Count -gt 0) {{ exit 1 }}
exit 0"#,
        dir = ps::quote(DIR),
        block = BLOCK,
        verdict = VERDICT,
        threads = ps::quote(threads),
        variable = ryn_test_rules::private::VARIABLE,
        private = ps::quote(private),
        list = list.join(", "),
        limit_ms = LIMIT_MINUTES * 60 * 1000,
    )
}

pub fn blocks(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim_end_matches('\r');
        if let Some(label) = line.strip_prefix(BLOCK) {
            out.push((label.trim().to_owned(), String::new()));
        } else if let Some((_, log)) = out.last_mut() {
            log.push_str(line);
            log.push('\n');
        }
    }
    out
}

pub fn verdict(job_status: i32, text: &str) -> (i32, String) {
    let blocks = blocks(text);
    let logs = blocks.iter().map(|(l, g)| (l.as_str(), g.as_str()));
    match ryn_test_rules::log::check_run(logs) {
        Ok(passed) if job_status == 0 => (
            0,
            format!(
                "verdict: {} test binaries passed, {passed} tests passed",
                blocks.len()
            ),
        ),
        Ok(_) => (
            1,
            format!("verdict: FAILED: the job of the run ended with {job_status}"),
        ),
        Err(reason) => (1, format!("verdict: FAILED: {reason}")),
    }
}

#[cfg(test)]
#[path = "wintest_tests.rs"]
mod tests;
