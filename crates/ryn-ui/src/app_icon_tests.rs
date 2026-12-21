use super::*;

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "not a PNG");
    assert_eq!(&bytes[12..16], b"IHDR");
    let be = |at: usize| ryn_parse::bytes::be_u32(bytes, at).unwrap();
    (be(16), be(20))
}

/// The plug-in finds the accent by its id, in `settings.json` or in the
/// notification. A bare binary embeds
/// `design/brand/app-icon/<id>/readwyn-<id>-512.png`, and About Readwyn embeds
/// `design/brand/app-icon/<id>/readwyn-<id>-256.png`.
#[test]
fn each_accent_id_is_its_stored_name_and_its_icon_folder() {
    let icons =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/brand/app-icon");
    for accent in Accent::ALL {
        assert_eq!(serde_json::to_value(accent).unwrap(), accent.id());
        for size in [1024, 512, 256] {
            let png = icons
                .join(accent.id())
                .join(format!("readwyn-{}-{size}.png", accent.id()));
            assert!(png.is_file(), "{}", png.display());
        }
    }
}

/// About Readwyn draws the icon at 128 pt: 256 px is 128 pt at 2x. The 1024 px
/// icon would keep 4 MB of decoded pixels in the image cache of GPUI.
#[test]
fn each_accent_has_its_own_256_px_icon_for_about() {
    for accent in Accent::ALL {
        assert_eq!(png_size(png_256(accent)), (256, 256), "{accent:?}");
    }
    for (i, a) in Accent::ALL.iter().enumerate() {
        for b in &Accent::ALL[i + 1..] {
            assert_ne!(png_256(*a), png_256(*b), "{a:?} and {b:?} share an icon");
        }
    }
}

#[test]
fn cobalt_shows_the_bundle_icon_if_the_app_has_one() {
    assert_eq!(source(Accent::Cobalt, true, true), Source::Bundle);
    assert_eq!(source(Accent::Cobalt, true, false), Source::Bundle);
    assert_eq!(source(Accent::Cobalt, false, false), Source::Png);
}

#[test]
fn other_accents_show_their_helper_icon_once_it_is_ready() {
    for accent in [Accent::Mint, Accent::Ember, Accent::Lime, Accent::Magenta] {
        assert_eq!(source(accent, true, true), Source::Helper, "{accent:?}");
        assert_eq!(source(accent, true, false), Source::Png, "{accent:?}");
        assert_eq!(source(accent, false, false), Source::Png, "{accent:?}");
    }
}

/// `tools/make-app` puts the program of the helpers into `Contents/Helpers/` of the app.
#[test]
fn the_program_of_the_helpers_is_in_the_helpers_folder_of_the_app() {
    assert_eq!(
        program_in("/Applications/Readwyn.app"),
        std::path::Path::new("/Applications/Readwyn.app/Contents/Helpers/readwyn-icon")
    );
}

/// The app downloads the icon of an accent only where it can show it: on macOS 26 and later,
/// in an app with a bundle icon, for an accent other than Cobalt whose helper is not ready.
#[test]
fn the_app_downloads_the_icon_of_an_accent_only_on_macos_26_and_later() {
    for accent in [Accent::Mint, Accent::Ember, Accent::Lime, Accent::Magenta] {
        assert!(downloads_icon(accent, true, true, false), "{accent:?}");
        assert!(
            !downloads_icon(accent, true, true, true),
            "{accent:?}: ready"
        );
        assert!(
            !downloads_icon(accent, true, false, false),
            "{accent:?}: macOS 15"
        );
        assert!(
            !downloads_icon(accent, false, true, false),
            "{accent:?}: a bare binary"
        );
    }
    assert!(!downloads_icon(Accent::Cobalt, true, true, false));
}

#[test]
fn each_accent_has_its_own_512_px_icon() {
    for accent in Accent::ALL {
        assert_eq!(png_size(png(accent)), (512, 512), "{accent:?}");
    }
    for (i, a) in Accent::ALL.iter().enumerate() {
        for b in &Accent::ALL[i + 1..] {
            assert_ne!(png(*a), png(*b), "{a:?} and {b:?} share an icon");
        }
    }
}
