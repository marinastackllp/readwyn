#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub pid: Option<i32>,
    pub name: String,
    pub command: Vec<String>,
}

pub fn options(mut args: Vec<String>) -> Result<Options, String> {
    let mut pid = None;
    let mut name = "readwyn".to_owned();
    while args.first().is_some_and(|a| a.starts_with("--")) {
        let flag = args.remove(0);
        if args.is_empty() {
            return Err(format!("{flag} needs a value"));
        }
        let value = args.remove(0);
        match flag.as_str() {
            "--pid" => match value.parse::<i32>() {
                Ok(id) if id > 0 => pid = Some(id),
                _ => return Err(format!("--pid needs a process ID, not {value:?}")),
            },
            "--name" => name = value,
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    Ok(Options {
        pid,
        name,
        command: args,
    })
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
