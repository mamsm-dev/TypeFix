use std::{
    io::Write,
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

// These integration tests share one Xvfb server and mutate its global XKB/focus state.
static X11_TEST_LOCK: Mutex<()> = Mutex::new(());

use x11rb::{
    connection::Connection,
    protocol::{
        xinput::{ConnectionExt as XInputConnectionExt, DeviceType, EventMask, XIEventMask},
        xkb::{ConnectionExt as XkbConnectionExt, Group},
        xtest::ConnectionExt as XTestConnectionExt,
        xproto::{ConnectionExt as XprotoConnectionExt, CreateWindowAux, InputFocus, WindowClass},
        Event,
    },
};

fn run_xdotool(args: &[&str]) {
    let status = Command::new("xdotool")
        .args(args)
        .status()
        .expect("xdotool installed");
    assert!(status.success(), "xdotool command failed: {args:?}");
}

fn master_keyboard_id() -> u16 {
    let (connection, _) = x11rb::connect(None).expect("connect to Xvfb");
    let devices = connection
        .xinput_xi_query_device(1u16) // XIAllMasterDevices
        .unwrap()
        .reply()
        .unwrap();
    devices
        .infos
        .iter()
        .find(|device| device.type_ == DeviceType::MASTER_KEYBOARD)
        .map(|device| device.deviceid)
        .expect("Xvfb exposes a master keyboard")
}

fn wait_for_layouts(device_id: u16, expected: &[&str]) {
    use typefix_core::x11::XkbConfig;

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut last = Vec::new();
    while Instant::now() < deadline {
        if let Ok(config) = XkbConfig::from_current_session(device_id) {
            last = config.layouts.clone();
            let matches = config.layouts.len() == expected.len()
                && config.layouts.iter().zip(expected).all(|(actual, wanted)| {
                    let actual = actual.to_ascii_lowercase();
                    match *wanted {
                        "us" => actual == "us" || actual.contains("english") || actual.contains("united states"),
                        "ir" => actual == "ir" || actual.contains("persian") || actual.contains("farsi"),
                        "de" => actual == "de" || actual.contains("german"),
                        other => actual == other,
                    }
                });
            if matches {
                return;
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("XKB groups for master keyboard {device_id} did not settle to {expected:?}; last xkbcomp group names: {last:?}");
}

fn set_layout_for_master(layout: &str) -> u16 {
    let device_id = master_keyboard_id();
    let map = Command::new("setxkbmap")
        .args(["-layout", layout, "-option", "", "-print"])
        .output()
        .expect("setxkbmap installed");
    assert!(
        map.status.success(),
        "could not compile XKB layout {layout:?}: {}",
        String::from_utf8_lossy(&map.stderr)
    );

    let device = device_id.to_string();
    let display = std::env::var("DISPLAY").expect("Xvfb DISPLAY is set");
    let mut loader = Command::new("xkbcomp")
        .args(["-w", "0", "-i", &device, "-", &display])
        .stdin(Stdio::piped())
        .spawn()
        .expect("xkbcomp installed");
    loader
        .stdin
        .take()
        .expect("xkbcomp stdin")
        .write_all(&map.stdout)
        .expect("write generated keymap to xkbcomp");
    let status = loader.wait().expect("wait for xkbcomp");
    assert!(status.success(), "could not load XKB layout {layout:?} on master keyboard {device_id}");

    let expected = layout.split(',').collect::<Vec<_>>();
    wait_for_layouts(device_id, &expected);
    device_id
}

#[test]
fn xvfb_delivers_xi2_device_key_events_and_tracks_layout_group_switch() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // Generate a two-group map. It is loaded onto the XI2 source keyboard
    // after the first event reveals the actual device ID used by Xvfb.
    let map = Command::new("setxkbmap")
        .args(["-layout", "us,ir", "-option", "", "-print"])
        .output()
        .expect("setxkbmap installed");
    assert!(
        map.status.success(),
        "could not compile us,ir XKB map: {}",
        String::from_utf8_lossy(&map.stderr)
    );

    let (connection, screen) = x11rb::connect(None).expect("connect to Xvfb");
    let version = connection.xinput_xi_query_version(2, 0).unwrap().reply().unwrap();
    assert!(version.major_version >= 2, "XInput2 2.0 is required");
    let xkb_version = connection.xkb_use_extension(1, 0).unwrap().reply().unwrap();
    assert!(xkb_version.supported, "XKB extension is required");

    let root = connection.setup().roots[screen].root;
    let mask = XIEventMask::KEY_PRESS | XIEventMask::KEY_RELEASE;
    connection.xinput_xi_select_events(
        root,
        &[EventMask { deviceid: 1, mask: vec![mask] }],
    ).unwrap().check().unwrap();
    connection.flush().unwrap();

    // XTest is used only by this isolated CI test to synthesize keystrokes.
    // The production application does not inject input.
    thread::sleep(Duration::from_millis(150));
    run_xdotool(&["keydown", "Shift_L"]);
    run_xdotool(&["keydown", "a"]);
    run_xdotool(&["keyup", "a"]);
    run_xdotool(&["keyup", "Shift_L"]);

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut saw_shifted_a_press = false;
    let mut saw_a_release = false;
    let mut source_keyboard_id = None;
    let mut master_keyboard_id = None;
    while Instant::now() < deadline && !(saw_shifted_a_press && saw_a_release) {
        if let Some(event) = connection.poll_for_event().unwrap() {
            match event {
                Event::XinputKeyPress(e) if e.detail == 38 => {
                    source_keyboard_id = Some(e.sourceid);
                    master_keyboard_id = Some(e.deviceid);
                    saw_shifted_a_press |= e.mods.effective & 1 != 0 && e.group.effective == 0;
                }
                Event::XinputKeyRelease(e) if e.detail == 38 => {
                    saw_a_release |= e.group.effective == 0;
                }
                _ => {}
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }
    assert!(saw_shifted_a_press, "XI2 did not deliver Shift+A with effective Shift modifier and group 0");
    assert!(saw_a_release, "XI2 did not deliver A release with group 0");

    let source_keyboard_id = source_keyboard_id.expect("XI2 key event exposed source keyboard ID");
    let master_keyboard_id = master_keyboard_id.expect("XI2 key event exposed master keyboard ID");
    assert_ne!(source_keyboard_id, master_keyboard_id, "XI2 source and master devices should be distinct in this test");
    let display = std::env::var("DISPLAY").expect("Xvfb DISPLAY is set");
    let mut loader = Command::new("xkbcomp")
        .args(["-w", "0", "-i", &master_keyboard_id.to_string(), "-", &display])
        .stdin(Stdio::piped())
        .spawn()
        .expect("xkbcomp installed");
    loader.stdin.take().expect("xkbcomp stdin").write_all(&map.stdout).unwrap();
    let loaded = loader.wait().expect("wait for xkbcomp");
    assert!(loaded.success(), "xkbcomp could not load the two-group map on XI2 master keyboard");

    // XI2 reports effective group state for the master keyboard (deviceid),
    // while sourceid identifies the physical/virtual slave that generated input.
    // Configure and lock the master device whose group snapshot is in XI2 events.
    let state_before = connection.xkb_get_state(u16::from(master_keyboard_id)).unwrap().reply().unwrap();
    eprintln!("XKB group before lock on XI2 master device {} (source {}): {:?}", master_keyboard_id, source_keyboard_id, state_before.group);
    connection.xkb_latch_lock_state(
        u16::from(master_keyboard_id),
        x11rb::protocol::xproto::ModMask::from(0u16),
        x11rb::protocol::xproto::ModMask::from(0u16),
        true,
        Group::from(1),
        x11rb::protocol::xproto::ModMask::from(0u16),
        false,
        0u16,
    ).unwrap().check().unwrap();
    connection.flush().unwrap();
    let state_after = connection.xkb_get_state(u16::from(master_keyboard_id)).unwrap().reply().unwrap();
    eprintln!("XKB group after lock on XI2 master device {}: {:?}", master_keyboard_id, state_after.group);
    assert_eq!(state_after.group, Group::from(1), "XKB master keyboard did not lock to group 1");

    // Use the XTEST 2.2 device-aware request so the synthetic key is sent to
    // the exact XI2 source keyboard whose XKB group was locked above.
    let xtest_version = connection.xtest_get_version(2, 2).unwrap().reply().unwrap();
    assert!(
        xtest_version.major_version > 2
            || (xtest_version.major_version == 2 && xtest_version.minor_version >= 2),
        "XTEST 2.2 device-aware input is required"
    );
    let xtest_device_id = u8::try_from(source_keyboard_id).expect("XTEST device IDs are represented as u8");
    connection.xtest_fake_input(2, 38, 0, root, 0, 0, xtest_device_id).unwrap().check().unwrap();
    connection.xtest_fake_input(3, 38, 0, root, 0, 0, xtest_device_id).unwrap().check().unwrap();
    connection.flush().unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut press_groups = Vec::new();
    let mut release_groups = Vec::new();
    while Instant::now() < deadline && !(press_groups.contains(&1) && release_groups.contains(&1)) {
        if let Some(event) = connection.poll_for_event().unwrap() {
            match event {
                Event::XinputKeyPress(e) if e.detail == 38 => {
                    eprintln!("post-switch XI2 press: device={} source={} group base={} latched={} locked={} effective={}",
                        e.deviceid, e.sourceid, e.group.base, e.group.latched, e.group.locked, e.group.effective);
                    press_groups.push(e.group.effective);
                }
                Event::XinputKeyRelease(e) if e.detail == 38 => {
                    eprintln!("post-switch XI2 release: device={} source={} group base={} latched={} locked={} effective={}",
                        e.deviceid, e.sourceid, e.group.base, e.group.latched, e.group.locked, e.group.effective);
                    release_groups.push(e.group.effective);
                }
                _ => {}
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }
    let final_state = connection.xkb_get_state(u16::from(master_keyboard_id)).unwrap().reply().unwrap();
    eprintln!("XKB group after synthetic key on XI2 master device {}: {:?}", master_keyboard_id, final_state.group);
    assert_eq!(final_state.group, Group::from(1), "synthetic input unexpectedly changed the master keyboard group");
    assert!(press_groups.contains(&1), "XI2 did not report Persian group 1 on key press; observed groups: {press_groups:?}");
    assert!(release_groups.contains(&1), "XI2 did not report Persian group 1 on key release; observed groups: {release_groups:?}");

    // Compile the same US/Persian RMLVO configuration and verify keycode 38
    // resolves differently in the two groups.
    let config = typefix_core::x11::XkbConfig {
        rules: "evdev".into(),
        model: "pc105".into(),
        layouts: vec!["us".into(), "ir".into()],
        variants: vec!["".into(), "".into()],
        options: String::new(),
            keymap_source: None,
    };
    let keymap = config.compile().expect("compile US/Persian XKB keymap");
    assert_eq!(keymap.translate_keycode(38, 0, 0).as_deref(), Some("a"));
    assert_eq!(keymap.translate_keycode(38, 1, 0).as_deref(), Some("ش"));
}

#[test]
fn xvfb_xi2_focus_selection_on_root_observes_child_focus_transitions() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let (connection, screen) = x11rb::connect(None).expect("connect to Xvfb");
    let version = connection.xinput_xi_query_version(2, 0).unwrap().reply().unwrap();
    assert!(version.major_version >= 2, "XInput2 2.0 is required");

    let root = connection.setup().roots[screen].root;
    // XI2 FocusIn and FocusOut are event numbers 9 and 10 in XI2.
    let focus_mask = XIEventMask::from((1u32 << 9) | (1u32 << 10));
    connection.xinput_xi_select_events(
        root,
        &[EventMask { deviceid: 1, mask: vec![focus_mask] }],
    ).unwrap().check().unwrap();

    let child = connection.generate_id().unwrap();
    connection.create_window(
        0,
        child,
        root,
        0,
        0,
        120,
        80,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new(),
    ).unwrap().check().unwrap();
    connection.map_window(child).unwrap().check().unwrap();
    connection.flush().unwrap();

    connection.set_input_focus(InputFocus::PARENT, child, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    connection.flush().unwrap();

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut saw_root_focus_event = false;
    let mut observed = Vec::new();
    while Instant::now() < deadline && !saw_root_focus_event {
        if let Some(event) = connection.poll_for_event().unwrap() {
            match event {
                Event::XinputFocusIn(e) => {
                    observed.push(("in", e.event, e.detail));
                    saw_root_focus_event |= e.event == root;
                }
                Event::XinputFocusOut(e) => {
                    observed.push(("out", e.event, e.detail));
                    saw_root_focus_event |= e.event == root;
                },
                _ => {}
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    connection.destroy_window(child).unwrap().check().unwrap();
    connection.flush().unwrap();

    assert!(
        saw_root_focus_event,
        "selecting XI2 FocusIn/FocusOut on root did not report a child focus transition; observed: {observed:?}"
    );
}

#[test]
fn x11_session_api_polls_root_propagated_focus_transitions() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::x11::{X11SessionConnection, X11SessionEvent};

    set_layout_for_master("us,ir");

let session = X11SessionConnection::connect().expect("connect X11 session API");
    session.subscribe_session_events().expect("subscribe to XI2 key and focus events");

    let (client, screen) = x11rb::connect(None).expect("connect second X11 client");
    let root = client.setup().roots[screen].root;
    let child = client.generate_id().unwrap();
    client.create_window(
        0,
        child,
        root,
        0,
        0,
        100,
        60,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new(),
    ).unwrap().check().unwrap();
    client.map_window(child).unwrap().check().unwrap();
    client.set_input_focus(InputFocus::PARENT, child, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();
    let focus_deadline = Instant::now() + Duration::from_secs(3);
    let mut observed_focus = false;
    while Instant::now() < focus_deadline && !observed_focus {
        if let Some(event) = session.poll_for_session_event().expect("poll focus event") {
            if let X11SessionEvent::Focus(focus) = event {
                observed_focus = focus.event_window == root;
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    // Send the key while focus is explicitly on the root window. The test
    // separately verifies focus propagation from the child and key delivery
    // from the root, without assuming all child-window key events propagate.
    client.set_input_focus(InputFocus::PARENT, root, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();
    run_xdotool(&["key", "a"]);

    let key_deadline = Instant::now() + Duration::from_secs(3);
    let mut observed_key_press = false;
    while Instant::now() < key_deadline && !observed_key_press {
        if let Some(event) = session.poll_for_session_event().expect("poll key event") {
            if let X11SessionEvent::Key(key) = event {
                observed_key_press = key.pressed && key.keycode == 38;
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    client.destroy_window(child).unwrap().check().unwrap();
    client.flush().unwrap();

    assert!(observed_focus, "session API did not expose a root-propagated XI2 focus event");
    assert!(observed_key_press, "combined session subscription did not deliver the root-focused key press");
}

#[test]
fn x11_session_api_sees_keys_while_a_client_window_has_focus() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::x11::{X11SessionConnection, X11SessionEvent};
    use x11rb::protocol::xproto::EventMask as CoreEventMask;

    set_layout_for_master("us,ir");

let session = X11SessionConnection::connect().expect("connect X11 session API");
    session.subscribe_session_events().expect("subscribe to session events");

    // A real application selects key events on its own window and receives
    // them first, so they are not propagated to the root window. The session
    // API must still observe them (regression: nothing was detected on a real
    // desktop because only focus-propagated events were selected).
    let (client, screen) = x11rb::connect(None).expect("connect second X11 client");
    let root = client.setup().roots[screen].root;
    let app_window = client.generate_id().unwrap();
    client.create_window(
        0,
        app_window,
        root,
        0,
        0,
        100,
        60,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new().event_mask(CoreEventMask::KEY_PRESS | CoreEventMask::KEY_RELEASE),
    ).unwrap().check().unwrap();
    client.map_window(app_window).unwrap().check().unwrap();
    client.set_input_focus(InputFocus::PARENT, app_window, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();

    run_xdotool(&["key", "a"]);

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut observed_key = None;
    while Instant::now() < deadline && observed_key.is_none() {
        if let Some(event) = session.poll_for_session_event().expect("poll key event") {
            if let X11SessionEvent::Key(key) = event {
                if key.pressed && key.keycode == 38 && key.effective_group == 0 {
                    observed_key = Some(key);
                }
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    client.destroy_window(app_window).unwrap().check().unwrap();
    client.flush().unwrap();
    let key = observed_key.expect("session API did not see a key press delivered to a focused client window");
    assert_ne!(key.device_id, 0, "raw XI2 event must identify its master keyboard");
    assert_ne!(key.source_id, 0, "raw XI2 event must preserve its source keyboard ID");
    assert_ne!(key.device_id, key.source_id, "master and source keyboard IDs must not be conflated");

    client.xkb_use_extension(1, 0).unwrap().reply().unwrap();
    let state = client
        .xkb_get_state(key.device_id.into())
        .unwrap()
        .reply()
        .unwrap();
    assert_eq!(u8::from(state.group), key.effective_group, "effective group must come from the event's master keyboard");
}

#[test]
fn xkb_map_notifications_allow_keymap_refresh() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::x11::{X11SessionConnection, X11SessionEvent};

    set_layout_for_master("us");

let mut session = X11SessionConnection::connect().expect("connect X11 session API");
    assert_eq!(session.keymap.layout_count(), 1);
    session.subscribe_xkb_map_events().expect("subscribe to XKB map changes");

    set_layout_for_master("us,ir");

let deadline = Instant::now() + Duration::from_secs(3);
    let mut observed_map_change = false;
    while Instant::now() < deadline && !observed_map_change {
        if let Some(event) = session.poll_for_session_event().expect("poll XKB map event") {
            observed_map_change = matches!(event, X11SessionEvent::KeymapChanged(_));
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    assert!(observed_map_change, "XKB map change notification was not delivered");
    session.refresh_keymap().expect("refresh compiled XKB keymap");
    assert_eq!(session.keymap.layout_count(), 2);
}

#[test]
fn x11_keymap_change_rebuilds_the_session_conversion_map() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::{
        compose::ComposeProcessor,
        session::ComposedTypingSession,
        x11::{X11SessionConnection, X11SessionEvent},
        Dictionaries, Language,
    };

    set_layout_for_master("us,ir");


    let mut connection = X11SessionConnection::connect().expect("connect X11 session API");
    connection.subscribe_xkb_map_events().expect("subscribe to XKB map changes");
    let mut map = connection.layout_map(Language::English).expect("build initial US to Persian map");
    let persian_y_key = connection
        .keymap
        .translate_keycode(29, 1, 0)
        .expect("Persian output for the physical US Y key");
    assert_eq!(map.convert("y"), persian_y_key);

    set_layout_for_master("de,ir");


    let root = std::env::temp_dir().join(format!("typefix-x11-map-refresh-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("en"), "hello\nworld\n").unwrap();
    std::fs::write(root.join("fa"), "سلام\nدنیا\n").unwrap();
    let dicts = Dictionaries::load(root.join("en"), root.join("fa")).unwrap();
    let compose = ComposeProcessor::new(std::ffi::OsStr::new("en_US.UTF-8"))
        .expect("system Compose table is available in CI");
    let mut typing = ComposedTypingSession::new(compose);

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut refreshed = false;
    while Instant::now() < deadline && !refreshed {
        if let Some(event) = connection.poll_for_session_event().expect("poll keymap notification") {
            if matches!(&event, X11SessionEvent::KeymapChanged(_)) {
                connection
                    .handle_session_event_with_map_refresh(
                        &mut typing,
                        event,
                        &dicts,
                        Language::English,
                        &mut map,
                    )
                    .expect("refresh XKB translator and conversion map");
                refreshed = true;
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    assert!(refreshed, "XKB map notification was not delivered");
    assert_eq!(connection.config.layouts.len(), 2);
    assert_eq!(
        typefix_core::x11::english_persian_groups(&connection.config.layouts).unwrap(),
        (0, 1),
        "German should remain the English-side group and Persian the target group"
    );
    assert_eq!(
        map.convert("z"),
        persian_y_key,
        "the new German Z key must map to the same physical Persian key as US Y"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn x11_session_dispatch_clears_typing_on_focus_change() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::{
        compose::ComposeProcessor,
        session::{ComposedTypingSession, SessionAction, SessionEvent},
        Dictionaries, Language, LayoutMap,
    };
    use typefix_core::x11::{X11FocusEvent, X11SessionConnection, X11SessionEvent};

    set_layout_for_master("us,ir");

let root = std::env::temp_dir().join(format!("typefix-x11-dispatch-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("en"), "hello\nworld\nwant\n").unwrap();
    std::fs::write(root.join("fa"), "سلام\nدنیا\n").unwrap();
    let dicts = Dictionaries::load(root.join("en"), root.join("fa")).unwrap();
    let mut map = LayoutMap::default();
    for (from, to) in [('s', "س"), ('g', "ل"), ('h', "ا"), ('l', "م")] {
        map.insert(from, to);
    }

    let compose = ComposeProcessor::new(std::ffi::OsStr::new("en_US.UTF-8"))
        .expect("system Compose table is available in CI");
    let mut typing = ComposedTypingSession::new(compose);
    for ch in "sghl".chars() {
        typing.handle(SessionEvent::Text(ch.to_string()), &dicts, Language::English, &map);
    }
    assert!(matches!(
        typing.handle(SessionEvent::Space, &dicts, Language::English, &map),
        SessionAction::Suggestion(_)
    ));
    let mut connection = X11SessionConnection::connect().expect("connect X11 session API");
    let focus = X11FocusEvent {
        device_id: 3,
        source_id: 5,
        timestamp: 1,
        focused: false,
        event_window: 1,
        child_window: 0,
    };
    assert_eq!(
        connection.handle_session_event(
            &mut typing,
            X11SessionEvent::Focus(focus),
            &dicts,
            Language::English,
            &map,
        ).unwrap(),
        SessionAction::None
    );
    assert!(typing.suggestion().is_none());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn x11_xvfb_session_dispatch_produces_persian_layout_suggestion() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use typefix_core::{
        compose::ComposeProcessor,
        session::{ComposedTypingSession, SessionAction},
        Dictionaries, Language, LayoutMap,
    };
    use typefix_core::x11::{X11SessionConnection, X11SessionEvent};

    set_layout_for_master("us,ir");


    let root_dir = std::env::temp_dir().join(format!("typefix-x11-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&root_dir).unwrap();
    std::fs::write(root_dir.join("en"), "hello\nworld\nwant\n").unwrap();
    std::fs::write(root_dir.join("fa"), "سلام\nدنیا\n").unwrap();
    let dicts = Dictionaries::load(root_dir.join("en"), root_dir.join("fa")).unwrap();
    let mut map = LayoutMap::default();
    for (from, to) in [('s', "س"), ('g', "ل"), ('h', "ا"), ('l', "م")] {
        map.insert(from, to);
    }
    let compose = ComposeProcessor::new(std::ffi::OsStr::new("en_US.UTF-8"))
        .expect("system Compose table is available in CI");
    let mut typing = ComposedTypingSession::new(compose);

    let mut connection = X11SessionConnection::connect().expect("connect X11 session API");
    connection.subscribe_session_events().expect("subscribe to XI2 key and focus events");

    let (client, screen) = x11rb::connect(None).expect("connect X11 test client");
    let root = client.setup().roots[screen].root;
    client.set_input_focus(InputFocus::PARENT, root, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();

    // XTEST is confined to this isolated Xvfb test. Production code only observes.
    run_xdotool(&["type", "--clearmodifiers", "--delay", "1", "sghl"]);
    run_xdotool(&["key", "space"]);

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut suggestion = None;
    while Instant::now() < deadline && suggestion.is_none() {
        if let Some(event) = connection.poll_for_session_event().expect("poll X11 session event") {
            if matches!(event, X11SessionEvent::Key(_)) {
                if let SessionAction::Suggestion(found) = connection.handle_session_event(
                    &mut typing,
                    event,
                    &dicts,
                    Language::English,
                    &map,
                ).expect("dispatch X11 key event") {
                    suggestion = Some(found);
                }
            } else {
                let _ = connection.handle_session_event(
                    &mut typing,
                    event,
                    &dicts,
                    Language::English,
                    &map,
                ).expect("dispatch X11 lifecycle event");
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
    }

    assert_eq!(suggestion.as_ref().map(|s| s.original.as_str()), Some("sghl"));
    assert_eq!(suggestion.as_ref().map(|s| s.converted.as_str()), Some("سلام"));

    std::fs::remove_dir_all(root_dir).unwrap();
}

#[test]
fn x11_foreground_session_loop_reports_suggestion_to_callback() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use std::sync::{Arc, Mutex};
    use typefix_core::{
        compose::ComposeProcessor,
        session::{ComposedTypingSession, SessionAction},
        Dictionaries, Language, Suggestion,
    };
    use typefix_core::x11::X11SessionConnection;

    set_layout_for_master("us,ir");


    let root_dir = std::env::temp_dir().join(format!("typefix-x11-loop-{}", std::process::id()));
    std::fs::create_dir_all(&root_dir).unwrap();
    std::fs::write(root_dir.join("en"), "hello\nworld\nwant\n").unwrap();
    std::fs::write(root_dir.join("fa"), "سلام\nدنیا\n").unwrap();
    let dicts = Dictionaries::load(root_dir.join("en"), root_dir.join("fa")).unwrap();
    let compose = ComposeProcessor::new(std::ffi::OsStr::new("en_US.UTF-8"))
        .expect("system Compose table is available in CI");
    let mut typing = ComposedTypingSession::new(compose);

    let mut connection = X11SessionConnection::connect().expect("connect X11 session API");
    let (client, screen) = x11rb::connect(None).expect("connect X11 test client");
    let root = client.setup().roots[screen].root;
    client.set_input_focus(InputFocus::PARENT, root, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();

    let result = Arc::new(Mutex::new(None::<Suggestion>));
    let callback_result = Arc::clone(&result);
    let stop_result = Arc::clone(&result);
    let deadline = Instant::now() + Duration::from_secs(5);
    let producer = thread::spawn(|| {
        thread::sleep(Duration::from_millis(150));
        run_xdotool(&["type", "--clearmodifiers", "--delay", "1", "sghl"]);
        run_xdotool(&["key", "space"]);
    });

    connection.run_session_loop(
        &mut typing,
        &dicts,
        Language::English,
        move |action| {
            if let SessionAction::Suggestion(suggestion) = action {
                *callback_result.lock().unwrap() = Some(suggestion);
            }
        },
        move || stop_result.lock().unwrap().is_some() || Instant::now() >= deadline,
    ).expect("foreground session loop exits after suggestion or test deadline");

    producer.join().unwrap();
    let suggestion = result.lock().unwrap().clone().expect("suggestion callback invoked");
    assert_eq!(suggestion.original, "sghl");
    assert_eq!(suggestion.converted, "سلام");

    std::fs::remove_dir_all(root_dir).unwrap();
}

#[test]
fn x11_xvfb_session_loop_preserves_repeated_key_presses() {
    let _guard = X11_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    use std::sync::{Arc, Mutex};
    use typefix_core::{
        compose::ComposeProcessor,
        session::{ComposedTypingSession, SessionAction},
        Dictionaries, Language, Suggestion,
    };
    use typefix_core::x11::X11SessionConnection;

    set_layout_for_master("us,ir");


    let root_dir = std::env::temp_dir().join(format!("typefix-x11-repeat-{}", std::process::id()));
    std::fs::create_dir_all(&root_dir).unwrap();
    std::fs::write(root_dir.join("en"), "hello\nworld\nwant\n").unwrap();
    std::fs::write(root_dir.join("fa"), "سلام\nسسلام\nدنیا\n").unwrap();
    let dicts = Dictionaries::load(root_dir.join("en"), root_dir.join("fa")).unwrap();
    let compose = ComposeProcessor::new(std::ffi::OsStr::new("en_US.UTF-8"))
        .expect("system Compose table is available in CI");
    let mut typing = ComposedTypingSession::new(compose);
    let mut connection = X11SessionConnection::connect().expect("connect X11 session API");
    let (client, screen) = x11rb::connect(None).expect("connect X11 test client");
    let root = client.setup().roots[screen].root;
    client.set_input_focus(InputFocus::PARENT, root, x11rb::CURRENT_TIME).unwrap().check().unwrap();
    client.flush().unwrap();

    let result = Arc::new(Mutex::new(None::<Suggestion>));
    let callback_result = Arc::clone(&result);
    let stop_result = Arc::clone(&result);
    let producer_done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let producer_done_thread = Arc::clone(&producer_done);
    let producer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(150));
        // Two consecutive 's' presses model a repeat transition. Both must
        // reach the session; release events are ignored for text purposes.
        run_xdotool(&["type", "--clearmodifiers", "--delay", "1", "ssghl"]);
        run_xdotool(&["key", "space"]);
        // Let the foreground loop drain the final key events before stopping.
        thread::sleep(Duration::from_millis(150));
        producer_done_thread.store(true, std::sync::atomic::Ordering::Release);
    });

    connection.run_session_loop(
        &mut typing,
        &dicts,
        Language::English,
        move |action| {
            if let SessionAction::Suggestion(suggestion) = action {
                *callback_result.lock().unwrap() = Some(suggestion);
            }
        },
        move || {
            stop_result.lock().unwrap().is_some()
                || producer_done.load(std::sync::atomic::Ordering::Acquire)
        },
    ).expect("foreground session loop exits after producer completes");

    producer.join().unwrap();
    let suggestion = result.lock().unwrap().clone().expect("suggestion callback invoked");
    assert_eq!(suggestion.original, "ssghl");
    assert_eq!(suggestion.converted, "سسلام");

    std::fs::remove_dir_all(root_dir).unwrap();
}
