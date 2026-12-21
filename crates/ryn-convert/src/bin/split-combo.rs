//! Cuts a combo file at its `BOUNDARY` record: `split-combo COMBO MOBI6_OUT KF8_OUT`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: split-combo COMBO MOBI6_OUT KF8_OUT");
        std::process::exit(2);
    }
    if let Err(error) = split(&args[1], &args[2], &args[3]) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn split(combo: &str, mobi6_out: &str, kf8_out: &str) -> Result<(), String> {
    let bytes = std::fs::read(combo).map_err(|e| format!("cannot read {combo}: {e}"))?;
    let (mobi6, kf8) = ryn_convert::split_combo(&bytes).map_err(|e| e.to_string())?;
    std::fs::write(mobi6_out, mobi6).map_err(|e| format!("cannot write {mobi6_out}: {e}"))?;
    std::fs::write(kf8_out, kf8).map_err(|e| format!("cannot write {kf8_out}: {e}"))?;
    Ok(())
}
