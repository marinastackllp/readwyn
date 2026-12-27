use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Pulumi asks its server for the stack.
const PULUMI_LIMIT: Duration = Duration::from_secs(120);

/// It has no `Debug`, so that no message can hold the token.
pub struct Access {
    pub account: String,
    pub token: String,
}

impl Access {
    pub fn new(account: &str, token: &str) -> Result<Access, String> {
        let checked = |value: &str, what: &str| {
            let value = value.trim();
            let one_word = !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic());
            one_word
                .then(|| value.to_owned())
                .ok_or_else(|| format!("{what} of the stack is not one word"))
        };
        Ok(Access {
            account: checked(account, "the account")?,
            token: checked(token, "the token")?,
        })
    }

    pub fn hidden_in(&self, text: &str) -> String {
        text.replace(&self.token, "[token]")
            .replace(&self.account, "[account]")
    }
}

pub fn of_the_stack(repo: &Path) -> Result<Access, String> {
    Access::new(
        &config(repo, "accountId")?,
        &config(repo, "cloudflare:apiToken")?,
    )
}

fn config(repo: &Path, name: &str) -> Result<String, String> {
    let mut command = Command::new(repo.join("infrastructure/pulumi"));
    command
        .args(["-C", "infrastructure/landing-page"])
        .args(["config", "get", name, "--stack", "prod"])
        .current_dir(repo);
    let failed = |why: String| format!("infrastructure/pulumi gives no `{name}`: {why}");
    let finished =
        ryn_api::child::run(&mut command, None, PULUMI_LIMIT).map_err(|e| failed(e.to_string()))?;
    if !finished.status.success() {
        let why = String::from_utf8_lossy(&finished.stderr).trim().to_owned();
        return Err(failed(why));
    }
    String::from_utf8(finished.stdout).map_err(|_| failed("the value is not text".to_owned()))
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
