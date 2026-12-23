//! A call that the guard cannot read passes: a fault of the guard never stops the work.

use std::io::Read;
use std::process::ExitCode;

use ryn_agent_guard::{Call, verdict};
use serde_json::Value;

fn main() -> ExitCode {
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        return ExitCode::SUCCESS;
    }
    let Ok(hook) = serde_json::from_str::<Value>(&text) else {
        return ExitCode::SUCCESS;
    };
    let call = Call {
        tool: hook["tool_name"].as_str().unwrap_or_default(),
        input: &hook["tool_input"],
        agent_type: hook["agent_type"].as_str(),
    };
    match verdict(&call) {
        Some(rule) => {
            eprintln!("{rule}");
            ExitCode::from(2)
        }
        None => ExitCode::SUCCESS,
    }
}
