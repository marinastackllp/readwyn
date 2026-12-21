//! A virtual relative mouse through uinput: `sudo ryn-uinput-mouse DELAY STEPS DX DY [INTERVAL]`.
//! `tools/readwyn-linux mouse` builds it, copies it into the guest, and runs it.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn run(args: &ryn_uinput_mouse::Args) -> std::io::Result<()> {
    use ryn_uinput_mouse::*;
    use std::fs::OpenOptions;
    use std::io::{BufRead, BufReader, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Duration;

    let mut device = OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NONBLOCK)
        .open("/dev/uinput")?;
    let fd = device.as_raw_fd();
    let ioctl = |request: u32, arg: libc::c_int| -> std::io::Result<()> {
        // SAFETY: `fd` is the open uinput device; each request takes an int argument (or none).
        if unsafe { libc::ioctl(fd, request as _, arg) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    };
    ioctl(UI_SET_EVBIT, EV_KEY.into())?;
    ioctl(UI_SET_EVBIT, EV_REL.into())?;
    ioctl(UI_SET_KEYBIT, BTN_LEFT.into())?;
    ioctl(UI_SET_RELBIT, REL_X.into())?;
    ioctl(UI_SET_RELBIT, REL_Y.into())?;
    device.write_all(&user_dev("readwyn test mouse"))?;
    ioctl(UI_DEV_CREATE, 0)?;

    std::thread::sleep(Duration::from_secs_f64(0.5));
    let lines: Vec<String> = BufReader::new(std::fs::File::open("/proc/bus/input/devices")?)
        .lines()
        .map_while(Result::ok)
        .filter(|l| l.contains("readwyn"))
        .map(|l| l.trim().to_string())
        .collect();
    println!("{}", py_list(&lines));
    std::thread::sleep(Duration::from_secs_f64(args.delay));
    for _ in 0..args.steps.max(0) {
        device.write_all(&event(EV_REL, REL_X, args.dx))?;
        device.write_all(&event(EV_REL, REL_Y, args.dy))?;
        device.write_all(&event(EV_SYN, 0, 0))?;
        std::thread::sleep(Duration::from_secs_f64(args.interval));
    }
    std::thread::sleep(Duration::from_secs(1));
    ioctl(UI_DEV_DESTROY, 0)?;
    drop(device);
    println!("sent {} moves of ({}, {})", args.steps, args.dx, args.dy);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn run(_: &ryn_uinput_mouse::Args) -> std::io::Result<()> {
    Err(std::io::Error::other("ryn-uinput-mouse runs only on Linux"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = match ryn_uinput_mouse::parse_args(&args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ryn-uinput-mouse: {e}");
            ExitCode::FAILURE
        }
    }
}
