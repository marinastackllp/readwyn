use ryn_view::reader::layout::{Fragment, FragmentFont, Line, Page};

use super::*;

fn look(dark: bool) -> PageLook {
    let (paper, text) = if dark {
        (gpui::rgb(0x1b1a18), gpui::rgb(0xe8e4dc))
    } else {
        (gpui::rgb(0xfbfaf7), gpui::rgb(0x1f1d1a))
    };
    PageLook {
        family: "Georgia".into(),
        spacing: ryn_view::reader::layout::Spacing::NONE,
        folio_family: "Helvetica Neue".into(),
        paper: paper.into(),
        text: text.into(),
        link: text.into(),
        rule: text.into(),
        muted: text.into(),
        spine: gpui::rgba(0x0d10170e).into(),
        ribbon: gpui::transparent_black(),
        page_width: 200.0,
        page_height: 300.0,
        margin_x: 20.0,
        margin_top: 20.0,
        head_top: 2.0,
        head_height: 16.0,
        number_top: 270.0,
        number_height: 20.0,
        scale: 1.0,
    }
}

fn art(text: &str) -> OwnedArt {
    let fragment = Fragment {
        text: text.into(),
        start: 0,
        x: 0.0,
        width: 150.0,
        size: 16.0,
        font: FragmentFont::default(),
        shift: 0.0,
        underline: false,
        strikethrough: false,
        overline: false,
        link: None,
        math: None,
        generated: false,
        ruby: None,
        picture: None,
    };
    OwnedArt {
        page: Some(Arc::new(Page {
            lines: (0..10)
                .map(|i| Line {
                    top: i as f32 * 24.0,
                    height: 20.0,
                    baseline: 16.0,
                    fragments: vec![fragment.clone()],
                    marker: None,
                    hyphen: None,
                    goes_on: false,
                    generated: Vec::new(),
                })
                .collect(),
            ..Page::default()
        })),
        marks: vec![],
        notes: vec![],
        head: None,
        number: Some(12),
        spine: None,
        ribbon: false,
    }
}

fn small_print(job: impl FnOnce() -> PrintJob) -> Print {
    PRINT_HEIGHT.store(384, Ordering::Relaxed);
    job().paint()
}

fn range(print: &Print, x0: usize, x1: usize, y0: usize, y1: usize) -> (u32, u32) {
    let mut out = (u32::MAX, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * print.width + x) * 4;
            let sum = print.rgba[i] as u32 + print.rgba[i + 1] as u32 + print.rgba[i + 2] as u32;
            out = (out.0.min(sum), out.1.max(sum));
        }
    }
    out
}

#[test]
fn the_print_of_a_dark_page_is_dark_ink_on_white_paper() {
    let theme = Theme::of(true, crate::theme::Theme::default_theme().accent);
    let print = small_print(|| {
        PrintJob::new(
            print_look(look(true), theme),
            None,
            Some(art("MMMM MMMM MMMM")),
            Arc::new(Pictures::default()),
            [150.0, 225.0],
        )
    });
    let (pw, ph) = (256, 384);
    assert_eq!((print.width, print.height), (2 * pw, ph));
    assert_eq!(range(&print, 0, pw, 0, ph), (765, 765));
    assert_eq!(range(&print, pw, pw + 10, 0, 10).0, 765);
    let (darkest, _) = range(&print, pw, 2 * pw, 0, ph / 2);
    assert!(darkest < 200, "no dark ink: {darkest}");
}

#[test]
fn each_page_fits_its_half_in_the_middle() {
    let theme = Theme::of(false, crate::theme::Theme::default_theme().accent);
    let print = small_print(|| {
        PrintJob::new(
            print_look(look(false), theme),
            Some(art("MMMM")),
            Some(art("MMMM")),
            Arc::new(Pictures::default()),
            [150.0, 225.0],
        )
    });
    let ink_left = range(&print, 0, 256, 25, 100).0;
    let ink_right = range(&print, 256, 512, 25, 100).0;
    assert!(ink_left < 400 && ink_right < 400, "{ink_left} {ink_right}");
    assert_eq!(range(&print, 256, 256 + 22, 25, 300).0, 765);
}
