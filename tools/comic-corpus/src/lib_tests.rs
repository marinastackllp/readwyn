use super::*;

#[test]
fn the_random_bytes_are_those_of_python_random_3() {
    let bytes = random_bytes(3, 4096);
    assert_eq!(bytes.len(), 4096);
    assert_eq!(
        bytes[..16],
        [
            0xfd, 0x3f, 0xeb, 0x3c, 0x92, 0x50, 0xb7, 0x97, 0x4a, 0x9b, 0x52, 0x8b, 0x69, 0x63,
            0x63, 0x21
        ]
    );
    assert_eq!(
        bytes[4080..],
        [
            0x9c, 0xdf, 0x10, 0x87, 0x24, 0xd5, 0x9a, 0x2b, 0x3b, 0x94, 0x80, 0x91, 0x33, 0xa9,
            0xcb, 0x2d
        ]
    );
}

#[test]
fn the_mersenne_twister_gives_the_reference_numbers() {
    let mut mt = Mt19937::from_key(&[0x123, 0x234, 0x345, 0x456]);
    let first: Vec<u32> = (0..5).map(|_| mt.next_u32()).collect();
    assert_eq!(
        first,
        [1067595299, 955945823, 477289528, 4107218783, 4228976476]
    );
}

#[test]
fn a_page_has_three_layouts_by_its_number() {
    let panels = layout(1000, 1500, 1, 130);
    assert_eq!(panels.len(), 6);
    assert_eq!(panels[0], (50, 50, 485, 453));
    assert_eq!(panels[5], (515, 916, 950, 1319));
    assert_eq!(
        layout(1000, 1500, 2, 130),
        [
            (50, 50, 398, 794),
            (428, 50, 950, 794),
            (50, 824, 950, 1320)
        ]
    );
    assert_eq!(
        layout(600, 900, 3, 130),
        [
            (50, 50, 550, 253),
            (50, 283, 285, 486),
            (315, 283, 550, 486),
            (50, 517, 550, 720)
        ]
    );
}

#[test]
fn a_spread_has_a_tall_panel_at_each_side() {
    let panels = layout(2000, 1500, 6, 130);
    assert_eq!(panels.len(), 5);
    assert_eq!(panels[0], (50, 50, 510, 1320));
    assert_eq!(panels[1], (540, 50, 1460, 453));
    assert_eq!(panels[3], (540, 916, 1460, 1319));
    assert_eq!(panels[4], (1490, 50, 1950, 1320));
}

#[test]
fn the_shapes_are_a_circle_a_square_and_a_triangle() {
    let panel = (50, 50, 485, 453);
    assert_eq!(
        shape(panel, "#e4572e", 0),
        "fill #e4572e stroke none circle 267,291 367,291"
    );
    assert_eq!(
        shape(panel, "#e4572e", 1),
        "fill #e4572e stroke none rectangle 167,191 367,391"
    );
    assert_eq!(
        shape(panel, "#e4572e", 2),
        "fill #e4572e stroke none polygon 267,191 367,391 167,391"
    );
}

#[test]
fn the_draw_arguments_of_a_page() {
    let page = Page {
        width: 600,
        height: 900,
        number: 2,
        title: "Broken Page",
        bubble: "Page 2",
        direction: Direction::Ltr,
        palette: &COLOURS,
        quality: 80,
    };
    let args = page.args(Path::new("/f/Manrope-Bold.ttf"), "jpg");
    let text = args.join("|");
    assert!(text.starts_with("-size|600x900|xc:white|-font|/f/Manrope-Bold.ttf|-draw|"));
    assert!(text.contains("|-draw|fill #f6f1e7 stroke none rectangle 50,50 238,434|"));
    assert!(text.contains("|-draw|fill #8e5572 stroke none rectangle 50,358 238,434|"));
    assert!(text.contains("|-draw|fill none stroke black stroke-width 8 rectangle 50,50 238,434|"));
    assert!(
        text.contains("|-draw|fill white stroke black stroke-width 5 ellipse 150,135 70,55 0,360|")
    );
    assert!(text.contains("|-draw|fill white stroke none polygon 130,184 170,184 200,240|"));
    assert!(text.contains(
        "|-draw|fill black stroke none polygon 190,782 280,782 280,760 330,800 280,840 280,818 190,818|"
    ));
    assert!(text.ends_with(
        "|-fill|black|-pointsize|34|-gravity|NorthWest|-annotate|+110+112|Page 2\
         |-pointsize|120|-gravity|SouthEast|-annotate|+50+20|2\
         |-pointsize|30|-gravity|SouthWest|-annotate|+50+60|Broken Page\
         |-strip|-sampling-factor|4:2:0|-quality|80"
    ));
}

#[test]
fn a_page_from_right_to_left_mirrors_the_bubble_and_the_footer() {
    let page = Page {
        width: 1000,
        height: 1500,
        number: 1,
        title: "T",
        bubble: "B",
        direction: Direction::Rtl,
        palette: &COLOURS,
        quality: 80,
    };
    let text = page.args(Path::new("f.ttf"), "webp").join("|");
    assert!(text.contains("|-draw|fill white stroke none polygon 272,184 312,184 242,240|"));
    assert!(text.contains(
        "|-draw|fill black stroke none polygon 410,1382 320,1382 320,1360 270,1400 320,1440 320,1418 410,1418|"
    ));
    assert!(text.contains("|-annotate|+159+112|B|"));
    assert!(text.contains("|-gravity|SouthWest|-annotate|+50+20|1|"));
    assert!(text.contains("|-gravity|SouthEast|-annotate|+50+60|T|"));
    assert!(text.ends_with("|-strip|-quality|80"));
}

#[test]
fn each_format_gets_its_own_options() {
    let page = |quality| Page {
        width: 600,
        height: 900,
        number: 4,
        title: "T",
        bubble: "B",
        direction: Direction::Ltr,
        palette: &GREYS,
        quality,
    };
    let tail = |ext: &str, quality| {
        let args = page(quality).args(Path::new("f.ttf"), ext);
        let strip = args.iter().position(|a| a == "-strip").unwrap();
        args[strip + 1..].join(" ")
    };
    assert_eq!(tail("jpg", 75), "-sampling-factor 4:2:0 -quality 75");
    assert_eq!(
        tail("png", 80),
        "-colors 64 -define png:exclude-chunks=date,time"
    );
    assert_eq!(tail("webp", 80), "-quality 80");
    assert_eq!(tail("gif", 80), "-colors 32");
}

#[test]
fn the_apple_double_file_starts_with_its_magic() {
    let bytes = apple_double();
    assert_eq!(bytes.len(), 8 + 16 + 64);
    assert_eq!(bytes[..8], [0, 5, 0x16, 7, 0, 2, 0, 0]);
    assert_eq!(&bytes[8..24], b"Mac OS X        ");
}

fn maker_with_tools_that_do_not_run(scratch: &Path, clone: &Path) -> Maker {
    let tool = scratch.join("tool");
    std::fs::write(&tool, "").unwrap();
    let mut maker = Maker::new(scratch, clone);
    maker.magick = tool.clone();
    maker.sevenzip = tool;
    maker
}

#[test]
fn without_the_clone_the_error_names_it_and_no_folder_takes_its_place() {
    let scratch = tempfile::tempdir().unwrap();
    let clone = scratch.path().join("readwyn-private");
    let maker = maker_with_tools_that_do_not_run(scratch.path(), &clone);
    let error = maker.make(&scratch.path().join("work")).unwrap_err();
    assert!(!clone.exists(), "{error}");
    assert!(
        error.contains(&clone.display().to_string()) && error.contains("git clone"),
        "{error}"
    );

    std::fs::create_dir(&clone).unwrap();
    maker.make(&scratch.path().join("work")).unwrap_err();
    assert!(!maker.out.exists());
}

#[test]
fn a_clone_gets_the_folder_of_the_comics() {
    let scratch = tempfile::tempdir().unwrap();
    let clone = scratch.path().join("readwyn-private");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let maker = maker_with_tools_that_do_not_run(scratch.path(), &clone);
    maker.make(&scratch.path().join("work")).unwrap_err();
    assert!(maker.out.is_dir());
}
