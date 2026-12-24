use std::sync::mpsc;
use std::time::Duration;

pub const APP_ID: &str = "com.readwyn.Readwyn";

/// A desktop can keep a notification in its list and never say that it closed.
const SHOWN_AT_MOST: Duration = Duration::from_secs(300);

/// GNOME removes the notification of an app when its D-Bus connection ends.
pub fn show_until_closed(title: &str, body: &str) -> notify_rust::error::Result<()> {
    let shown = notify_rust::Notification::new()
        .appname(ryn_text::text!("agent-app-name"))
        .icon(APP_ID)
        .hint(notify_rust::Hint::DesktopEntry(APP_ID.to_owned()))
        .summary(title)
        .body(&ryn_parse::escape::text(body))
        .show()?;
    let (open, closed) = mpsc::channel::<()>();
    let _ = std::thread::Builder::new()
        .name("readwyn-notification".into())
        .spawn(move || {
            shown.on_close(|_| ());
            drop(open);
        });
    let _ = closed.recv_timeout(SHOWN_AT_MOST);
    Ok(())
}
