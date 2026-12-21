//! The "Reduce motion" setting of the system. On macOS it is Reduce motion in System
//! Settings › Accessibility › Display. On Linux it is the setting of the desktop that
//! turns animations off, read through the settings portal (`docs/platforms/linux.md`, "Reduce
//! motion"). On Windows it is "Animation effects" in Settings › Accessibility › Visual
//! effects (`SPI_GETCLIENTAREAANIMATION`), and high contrast is a contrast theme
//! (`SPI_GETHIGHCONTRAST`). Windows asks at each call, as macOS does: the window draws
//! again at a change of the settings of the system (`WM_SETTINGCHANGE`).

pub fn reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    return mac::reduce_motion();
    #[cfg(target_os = "linux")]
    return linux::reduce_motion();
    #[cfg(windows)]
    return win::reduce_motion();
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    false
}

/// High contrast of the system on Linux: the `contrast` of the settings portal
/// (`org.freedesktop.appearance`) is 1. macOS asks NSWorkspace (`crate::a11y`).
#[cfg(target_os = "linux")]
pub fn high_contrast() -> bool {
    linux::high_contrast()
}

/// High contrast of the system on Windows: a contrast theme is on.
#[cfg(windows)]
pub fn high_contrast() -> bool {
    win::high_contrast()
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub fn high_contrast() -> bool {
    false
}

/// Starts to follow the setting: on Linux, the first read of the portal and its changes
/// run on a thread of their own. macOS asks at each call.
pub fn watch() {
    #[cfg(target_os = "linux")]
    linux::watch();
}

/// Reduce motion from the settings of a Linux desktop: GNOME `enable-animations` false
/// (`org.gnome.desktop.interface`), or KDE `AnimationDurationFactor` 0
/// (`org.kde.kdeglobals.KDE`). Without either setting, motion is on.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn linux_reduce(gnome_animations: Option<bool>, kde_factor: Option<f64>) -> bool {
    gnome_animations == Some(false) || kde_factor.is_some_and(|factor| factor <= 0.0)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Once;
    use std::sync::atomic::{AtomicBool, Ordering};

    use ashpd::desktop::settings::Settings;
    use futures::StreamExt;

    const GNOME: (&str, &str) = ("org.gnome.desktop.interface", "enable-animations");
    const KDE: (&str, &str) = ("org.kde.kdeglobals.KDE", "AnimationDurationFactor");
    const CONTRAST: (&str, &str) = ("org.freedesktop.appearance", "contrast");

    /// The last value that the portal gave; false until then, and without the portal.
    static REDUCE: AtomicBool = AtomicBool::new(false);
    static HIGH: AtomicBool = AtomicBool::new(false);

    pub fn high_contrast() -> bool {
        watch();
        HIGH.load(Ordering::Relaxed)
    }
    static WATCH: Once = Once::new();

    pub fn reduce_motion() -> bool {
        watch();
        REDUCE.load(Ordering::Relaxed)
    }

    /// Reads the setting once, then at each change, on a thread of its own. Without the
    /// portal (no D-Bus session, no portal service) the thread ends, and motion is on.
    pub fn watch() {
        WATCH.call_once(|| {
            let _ = std::thread::Builder::new()
                .name("readwyn-motion".into())
                .spawn(|| {
                    let _ = futures::executor::block_on(follow());
                });
        });
    }

    async fn follow() -> ashpd::Result<()> {
        let settings = Settings::new().await?;
        REDUCE.store(read(&settings).await, Ordering::Relaxed);
        HIGH.store(read_contrast(&settings).await, Ordering::Relaxed);
        let mut changes = settings.receive_setting_changed().await?;
        while let Some(change) = changes.next().await {
            let setting = (change.namespace(), change.key());
            if setting == GNOME || setting == KDE {
                REDUCE.store(read(&settings).await, Ordering::Relaxed);
            }
            if setting == CONTRAST {
                HIGH.store(read_contrast(&settings).await, Ordering::Relaxed);
            }
        }
        Ok(())
    }

    async fn read_contrast(settings: &Settings<'_>) -> bool {
        settings
            .read::<u32>(CONTRAST.0, CONTRAST.1)
            .await
            .is_ok_and(|contrast| contrast == 1)
    }

    async fn read(settings: &Settings<'_>) -> bool {
        let gnome = settings.read::<bool>(GNOME.0, GNOME.1).await.ok();
        let kde = settings.read::<f64>(KDE.0, KDE.1).await.ok();
        super::linux_reduce(gnome, kde)
    }
}

#[cfg(windows)]
mod win {
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        SystemParametersInfoW,
    };
    use windows::core::BOOL;

    pub fn reduce_motion() -> bool {
        let mut animate = BOOL(1);
        // SAFETY: the call writes a BOOL to `animate`.
        let read = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some((&mut animate as *mut BOOL).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        read.is_ok() && !animate.as_bool()
    }

    pub fn high_contrast() -> bool {
        let mut contrast = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        // SAFETY: the call writes a HIGHCONTRASTW of the size in `cbSize`.
        let read = unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contrast.cbSize,
                Some((&mut contrast as *mut HIGHCONTRASTW).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        read.is_ok() && contrast.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use objc::runtime::{BOOL, NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    pub fn reduce_motion() -> bool {
        unsafe {
            let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
            if workspace.is_null() {
                return false;
            }
            let reduce: BOOL = msg_send![workspace, accessibilityDisplayShouldReduceMotion];
            reduce != NO
        }
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
