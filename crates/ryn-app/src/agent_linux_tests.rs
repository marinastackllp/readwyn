use super::*;

fn process(proc: &Path, pid: u32, exe: &str, args: &[&str]) {
    let dir = proc.join(pid.to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink(exe, dir.join("exe")).unwrap();
    let mut cmdline = Vec::new();
    for arg in std::iter::once(exe).chain(args.iter().copied()) {
        cmdline.extend_from_slice(arg.as_bytes());
        cmdline.push(0);
    }
    std::fs::write(dir.join("cmdline"), cmdline).unwrap();
}

#[test]
fn the_app_is_a_process_of_this_binary_without_server() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    process(proc, 10, "/usr/bin/readwyn", &["--server"]);
    process(proc, 11, "/usr/bin/readwyn", &["--server"]);
    process(proc, 12, "/usr/bin/ryn-check", &["status"]);
    process(proc, 13, "/usr/bin/readwyn (deleted)", &[]);
    process(
        proc,
        14,
        "/usr/bin/readwyn",
        &["--open", "readwyn://server"],
    );
    process(proc, 15, "/usr/bin/readwyn", &["--cli", "books"]);
    process(proc, 16, "/usr/bin/readwyn", &["--cli-host"]);
    process(
        proc,
        17,
        "/usr/bin/readwyn",
        &["--start-failed", "Readwyn could not start", "No window."],
    );
    process(proc, 18, "/usr/bin/readwyn", &["--svg-images"]);
    std::fs::create_dir_all(proc.join("self")).unwrap();
    std::fs::write(proc.join("uptime"), "1").unwrap();
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    let exe = Path::new("/usr/bin/readwyn");
    assert_eq!(app_processes(proc, exe, uid, 10), [13, 14]);
    assert!(app_processes(proc, Path::new("/opt/readwyn"), uid, 10).is_empty());
    assert!(app_processes(proc, exe, uid + 1, 10).is_empty());
}

fn start_time(proc: &Path, pid: u32, ticks: u64) {
    let fields = "0 ".repeat(18);
    let stat = format!("{pid} (read ) wyn) S {fields}{ticks} 1000 10\n");
    std::fs::write(proc.join(pid.to_string()).join("stat"), stat).unwrap();
}

#[test]
fn of_two_starts_at_the_same_moment_one_opens_its_window() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    let exe = Path::new("/usr/bin/readwyn");
    let hands_over = |me| older_app_among(proc, exe, uid, me);
    process(proc, 9, "/usr/bin/readwyn", &["--server"]);
    start_time(proc, 9, 100);
    for pid in [20, 21, 7] {
        process(proc, pid, "/usr/bin/readwyn", &["a.epub"]);
    }
    start_time(proc, 20, 500);
    start_time(proc, 21, 500);
    start_time(proc, 7, 501);
    assert_eq!([20, 21, 7].map(hands_over), [false, true, true]);
}

#[test]
fn the_buttons_of_a_notification_answer_the_request() {
    let key = "pair:1:192.168.1.31:mac-x";
    let actions = request_actions(key);
    assert_eq!(
        answer_of_action(&actions[4]),
        Some((Answer::Allow, Some(key)))
    );
    assert_eq!(
        answer_of_action(&actions[2]),
        Some((Answer::Deny, Some(key)))
    );
    assert_eq!(answer_of_action("default"), Some((Answer::Open, None)));
    assert_eq!(answer_of_action("__closed"), None);
}

#[test]
fn the_mailbox_of_a_waiter_is_its_channel() {
    let (mailbox, mail) = async_channel::unbounded();
    let content = Content {
        kind: RequestKind::Pair,
        id: "mac-x".into(),
        key: "pair:1:192.168.1.31:mac-x".into(),
        title: "Mac X asks to connect.".into(),
        body: String::new(),
    };
    assert!(!mailbox.has_mail());
    assert_eq!(mailbox.deliver(content.clone()), Ok(()));
    assert!(mailbox.has_mail());
    let newer = Content {
        key: "pair:2:192.168.1.31:mac-x".into(),
        ..content.clone()
    };
    mailbox.deliver(newer.clone()).unwrap();
    let first = mail.try_recv().unwrap();
    assert_eq!(newest(first, &mail), newer);
    assert!(!mailbox.has_mail());
    drop(mail);
    assert_eq!(mailbox.deliver(content.clone()), Err(content));
}

fn answers_around_a_replacement(click: Option<&str>) -> Vec<(Option<String>, Answer)> {
    use futures_lite::StreamExt;

    async fn connect(socket: std::os::unix::net::UnixStream) -> zbus::Connection {
        zbus::connection::Builder::authenticated_socket(
            async_io::Async::new(socket).unwrap(),
            "0123456789abcdef0123456789abcdef",
        )
        .unwrap()
        .build()
        .await
        .unwrap()
    }

    async fn shown(calls: &mut zbus::MessageStream) -> (zbus::Message, HashMap<String, String>) {
        type Notify = (
            String,
            u32,
            String,
            String,
            String,
            Vec<String>,
            HashMap<String, zbus::zvariant::OwnedValue>,
            i32,
        );
        let call = calls.next().await.unwrap().unwrap();
        let notify: Notify = call.body().deserialize().unwrap();
        let (pairs, _) = notify.5.as_chunks::<2>();
        let actions = pairs
            .iter()
            .map(|[action, label]| (label.clone(), action.clone()))
            .collect();
        (call, actions)
    }

    const ID: u32 = 7;
    let request = |key: &str| Content {
        kind: RequestKind::Access,
        id: "mac-x".into(),
        key: key.into(),
        title: "Mac X asks for access.".into(),
        body: String::new(),
    };
    let answers = std::cell::RefCell::new(Vec::new());
    let (mailbox, mail) = async_channel::unbounded();
    zbus::block_on(async {
        let (app, service) = std::os::unix::net::UnixStream::pair().unwrap();
        let (app, service) = (connect(app).await, connect(service).await);
        let mut calls = zbus::MessageStream::from(&service);
        let bus = RequestBus {
            signals: zbus::MessageStream::from(&app),
            connection: app.clone(),
        };
        let waiter = serve(
            "access-mac-x",
            0,
            request("old"),
            &mail,
            bus,
            |_, _, key, answer| {
                answers.borrow_mut().push((key.map(str::to_owned), answer));
            },
        );
        let user = async {
            let invoke = async |action: &str| {
                service
                    .emit_signal(
                        None::<&str>,
                        NOTIFICATIONS_PATH,
                        NOTIFICATIONS,
                        "ActionInvoked",
                        &(ID, action),
                    )
                    .await
                    .unwrap();
            };
            let (call, old) = shown(&mut calls).await;
            service.reply(&call.header(), &ID).await.unwrap();
            mailbox.send(request("new")).await.unwrap();
            let (call, new) = shown(&mut calls).await;
            if let Some(label) = click {
                invoke(&old[label]).await;
            }
            service
                .emit_signal(
                    None::<&str>,
                    NOTIFICATIONS_PATH,
                    NOTIFICATIONS,
                    "NotificationClosed",
                    &(ID, 2u32),
                )
                .await
                .unwrap();
            service.reply(&call.header(), &ID).await.unwrap();
            invoke(&new[ryn_text::text!("agent-allow")]).await;
        };
        let (served, ()) = futures_lite::future::zip(waiter, user).await;
        served.unwrap();
    });
    answers.into_inner()
}

#[test]
fn sec_a_click_on_a_replaced_notification_answers_the_request_that_it_showed() {
    assert_eq!(
        answers_around_a_replacement(Some(ryn_text::text!("agent-allow"))),
        [
            (Some("old".to_owned()), Answer::Allow),
            (Some("new".to_owned()), Answer::Allow),
        ]
    );
}

#[test]
fn the_end_of_a_replaced_notification_leaves_the_buttons_of_the_new_one() {
    for click in [None, Some(ryn_text::text!("agent-open-app"))] {
        let answers = answers_around_a_replacement(click);
        assert_eq!(
            answers.last(),
            Some(&(Some("new".to_owned()), Answer::Allow)),
            "{click:?}"
        );
    }
}

#[test]
fn the_tray_menu_has_the_items_of_the_design() {
    let status = ryn_api::ServerStatus {
        connected_macs: 2,
        requests: 1,
        ..Default::default()
    };
    let menu = tray_menu(super::super::menu_entries(&status));
    let items: Vec<String> = menu
        .iter()
        .map(|item| match item {
            ksni::MenuItem::Standard(item) => format!(
                "{}{}{}",
                item.label,
                if item.enabled { "" } else { " (off)" },
                if item.icon_data.is_empty() {
                    ""
                } else {
                    " (dot)"
                }
            ),
            ksni::MenuItem::Separator => "—".to_owned(),
            _ => "?".to_owned(),
        })
        .collect();
    assert_eq!(
        items,
        [
            "Readwyn server is running (dot)",
            "2 devices connected · 1 asks to connect (off)",
            "—",
            "Open Readwyn",
            "Pair a device…",
            "Connected devices…",
            "—",
            "Turn off Readwyn server",
            "Don’t show this icon",
        ]
    );
}

#[test]
fn the_icon_is_the_mark() {
    let svg = symbolic_svg();
    assert!(
        svg.contains("class=\"ColorScheme-Text\" fill=\"currentColor\""),
        "{svg}"
    );
    assert!(svg.contains("d=\"M17 4H47"), "{svg}");
    let pixels = mark_argb(16, [1, 2, 3]);
    let (pixels, _) = pixels.as_chunks::<4>();
    assert!(pixels.iter().all(|[_, rgb @ ..]| *rgb == [1, 2, 3]));
    let rows: Vec<String> = pixels
        .chunks(16)
        .map(|row| row.iter().map(|p| if p[0] > 108 { '#' } else { '.' }))
        .map(Iterator::collect)
        .collect();
    // The bookmark of `mark.svg`, drawn on a grid of 16 by 16 with another program.
    let mut mark = vec!["................"];
    mark.extend(["....########...."; 11]);
    mark.extend(["....##.##.##....", "....#......#...."]);
    mark.extend(["................"; 2]);
    assert_eq!(rows, mark);
    let alpha = |x: usize, y: usize| pixels[y * 16 + x][0];
    assert_eq!((alpha(8, 6), alpha(8, 14)), (255, 0), "no trace of an edge");
}

#[test]
fn the_dot_is_a_valid_png() {
    let png = live_dot_png();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!((info.width, info.height), (16, 16));
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let (pixels, _) = rgba.as_chunks::<4>();
    let green = |alpha| [0x28, 0xc8, 0x40, alpha];
    assert_eq!(pixels[8 * 16 + 8], green(255), "the middle");
    for (corner, at) in [("top left", 0), ("top right", 15), ("bottom right", 255)] {
        assert_eq!(pixels[at], green(0), "{corner}");
    }
    let shown = pixels.iter().filter(|pixel| pixel[3] > 127).count();
    assert!((45..=56).contains(&shown), "a disc of radius 4: {shown}");
}

#[test]
fn the_hidden_icon_notification_names_the_tray() {
    assert_eq!(
        hidden_notification(),
        (
            "The system tray icon is hidden",
            "To show it again, open Settings › Other devices."
        )
    );
}
