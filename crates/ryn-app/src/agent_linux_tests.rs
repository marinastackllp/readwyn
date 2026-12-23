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
    let proc = std::env::temp_dir().join(format!("ryn-proc-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&proc);
    std::fs::create_dir_all(&proc).unwrap();
    // This process: the server.
    process(&proc, 10, "/usr/bin/readwyn", &["--server"]);
    // Another server, for example of a test home.
    process(&proc, 11, "/usr/bin/readwyn", &["--server"]);
    process(&proc, 12, "/usr/bin/ryn-check", &["status"]);
    // The app after a new build replaced its binary, and the app with a page.
    process(&proc, 13, "/usr/bin/readwyn (deleted)", &[]);
    process(
        &proc,
        14,
        "/usr/bin/readwyn",
        &["--open", "readwyn://server"],
    );
    // A command of readwyn-cli and its command host have no window.
    process(&proc, 15, "/usr/bin/readwyn", &["--cli", "books"]);
    process(&proc, 16, "/usr/bin/readwyn", &["--cli-host"]);
    std::fs::create_dir_all(proc.join("self")).unwrap();
    std::fs::write(proc.join("uptime"), "1").unwrap();
    // SAFETY: getuid has no preconditions.
    let uid = unsafe { libc::getuid() };
    let exe = Path::new("/usr/bin/readwyn");
    assert_eq!(app_processes(&proc, exe, uid, 10), [13, 14]);
    assert!(app_processes(&proc, Path::new("/opt/readwyn"), uid, 10).is_empty());
    assert!(app_processes(&proc, exe, uid + 1, 10).is_empty());
    let _ = std::fs::remove_dir_all(&proc);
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
    assert_eq!(
        ryn_parse::escape::text("Tom & Jerry <3"),
        "Tom &amp; Jerry &lt;3"
    );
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
    // The thread of the waiter ended: the mail comes back.
    drop(mail);
    assert_eq!(mailbox.deliver(content.clone()), Err(content));
}

/// The test plays the notification service on the other end of a socket. The user acts on
/// the notification of the request "old" (the button `click`, or a close) before the
/// service handles its replacement by the request "new", which gets the same ID. Then the
/// user clicks Allow of "new". Returns the answers, each with the key of its request.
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

    /// The next `Notify` call, and the action of each button by its label.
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
    // 16 px: the mark fills the middle, and the notch of the W is empty.
    let pixels = mark_argb(16, [1, 2, 3]);
    assert_eq!(pixels.len(), 16 * 16 * 4);
    let alpha = |x: usize, y: usize| pixels[(y * 16 + x) * 4];
    assert_eq!(alpha(8, 6), 255);
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(alpha(8, 14), 0);
    assert_eq!(&pixels[(6 * 16 + 8) * 4 + 1..][..3], [1, 2, 3]);
}

#[test]
fn the_dot_is_a_valid_png() {
    let png = live_dot_png();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let mut at = 8;
    let mut kinds = Vec::new();
    while at < png.len() {
        let len = ryn_parse::bytes::be_u32(&png, at).unwrap() as usize;
        let body = &png[at + 4..at + 8 + len];
        let crc = ryn_parse::bytes::be_u32(&png, at + 8 + len).unwrap();
        assert_eq!(crc32(body), crc);
        kinds.push(String::from_utf8_lossy(&body[..4]).into_owned());
        at += 12 + len;
    }
    assert_eq!(kinds, ["IHDR", "IDAT", "IEND"]);
    // The CRC of "123456789" is the check value of CRC-32.
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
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
