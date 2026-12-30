use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use ryn_api::{ApiError, ApiResult};
use serde_json::Value;

use crate::commands::{Ctx, Waited};
use crate::{CliError, CliResult, KINDS, host};

const STEP: Duration = Duration::from_millis(100);

pub type StartCommand = Box<dyn Fn(&[&str]) -> ApiResult<Started>>;

pub struct Started {
    child: Child,
    errors: PathBuf,
}

pub(crate) fn start(folder: &Path, args: &[&str]) -> ApiResult<Started> {
    let failed = |e: std::io::Error| {
        ApiError::other(format!(
            "cannot start a command that works in the background: {e}"
        ))
    };
    let program = host::program()?;
    std::fs::create_dir_all(folder).map_err(failed)?;
    // Not a pipe: a write to the pipe of an ended command would fail in the process that goes on.
    let errors = folder.join(ryn_api::fs_temp::temporary_name("readwyn-cli"));
    let file = std::fs::File::create(&errors).map_err(failed)?;
    #[cfg(windows)]
    host::keep_standard_handles();
    let child = host::detached(&program)
        .arg("--cli")
        .args(args)
        .stderr(file)
        .spawn();
    match child {
        Ok(child) => Ok(Started { child, errors }),
        Err(error) => {
            let _ = std::fs::remove_file(&errors);
            Err(failed(error))
        }
    }
}

impl Started {
    fn has_ended(&mut self) -> CliResult<bool> {
        let ended = self.child.try_wait();
        let Some(status) = ended.map_err(|e| ApiError::other(e.to_string()))? else {
            return Ok(false);
        };
        if status.success() {
            return Ok(true);
        }
        let errors = std::fs::read_to_string(&self.errors).unwrap_or_default();
        let error = errors.lines().rev().find_map(printed_error);
        Err(error.unwrap_or_else(|| {
            ApiError::other(format!("the command in the background ended: {status}")).into()
        }))
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.errors);
    }
}

fn printed_error(line: &str) -> Option<CliError> {
    let value: Value = serde_json::from_str(line).ok()?;
    let kind = value["error"]["kind"].as_str()?;
    Some(CliError {
        kind: KINDS.iter().find(|known| **known == kind)?,
        message: value["error"]["message"].as_str()?.to_owned(),
    })
}

pub(crate) struct Work<'a, H, F, R, S> {
    pub here: H,
    pub forget_failure: F,
    /// `false` if a work runs that `here` would end.
    pub runs: R,
    pub step: S,
    pub args: &'a [&'a str],
    pub again: &'a str,
}

impl Ctx<'_> {
    /// `None` with `--no-wait`. A command that can end before the work leaves the work to a process
    /// of its own.
    pub(crate) fn work<T>(
        &self,
        work: Work<
            '_,
            impl FnOnce() -> CliResult<()>,
            impl FnOnce() -> CliResult<()>,
            impl Fn() -> bool,
            impl Fn() -> CliResult<Waited<T>>,
        >,
    ) -> CliResult<Option<T>> {
        let deadline = self.deadline()?;
        let no_wait = self.flag("--no-wait");
        let runs = work.runs;
        match &self.env.start {
            Some(start) if no_wait || deadline.is_some() => {
                if !runs() {
                    if !matches!((work.step)(), Ok(Waited::Running(_))) {
                        (work.forget_failure)()?;
                    }
                    let mut started = start(work.args)?;
                    while !started.has_ended()? && !runs() {
                        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                            return Err(CliError::timeout(work.again));
                        }
                        std::thread::sleep(STEP);
                    }
                }
            }
            _ => (work.here)()?,
        }
        if no_wait {
            return Ok(None);
        }
        self.wait_until(deadline, work.again, work.step).map(Some)
    }
}
