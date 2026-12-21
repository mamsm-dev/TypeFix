# Linux implementation

This directory contains TypeFix's Linux Rust implementation. The former macOS and Windows application source trees are not part of this Linux-focused repository.

## Desktop support

The first targets are KDE Plasma (X11 and Wayland), followed by GNOME and XFCE. Desktop detection is informational; the core must not depend on a specific shell, tray, or widget toolkit.

## Input backends

### X11

The X11 backend provides an unprivileged connection, XI2 session-event subscriptions, XKB keymap translation, Compose/dead-key processing, focus lifecycle handling, and explicit keymap refresh.

The `X11SessionConnection::run_session_loop()` API is an explicitly invoked foreground loop. It subscribes to key/focus and XKB map-change events, dispatches them into `ComposedTypingSession`, and passes non-empty session actions to a callback supplied by the caller. It does not create a daemon, UI, tray icon, or automatic startup entry, and it does not inject or replace text.

Automated Xvfb tests cover event delivery, layout-group/modifier snapshots, keymap refresh, lifecycle resets, and an end-to-end English-to-Persian suggestion path. These tests do not replace validation in a real KDE/X11 desktop session. Key-repeat behavior, custom server keymaps, and broader hardware/layout combinations still require validation.

X11 event visibility is server-wide. It offers neither strong per-application isolation nor reliable password-field detection. The session loop must remain an explicit user action and must not be described as secure-input-aware.

### Wayland

Wayland has no global key grabs for ordinary applications, so the conversion shortcut uses the XDG desktop portals (tested target: KDE Plasma): `GlobalShortcuts` registers the shortcut (changeable in System Settings) and `RemoteDesktop` (keyboard only) pastes the result with Shift+Insert. The selection is read from PRIMARY and the result placed on the clipboard through the data-control protocol. Typing suggestions are X11-only; an input-method backend (IBus, then Fcitx5) remains planned for them. Build with `--features wayland` (the release packages do). Tested on Arch Linux with KDE Plasma 6. It does not work on GNOME (no data-control protocol) or KDE Plasma 5 (no GlobalShortcuts portal). The worker releases the shortcut's modifier keys before pasting, retries reading the selection, and waits before restoring the clipboard so slower applications get the text; `typefix` prints each step (never the text) to the terminal for diagnosis.

Input-method support depends on the active input method and on applications accepting its preedit/commit path. It cannot guarantee identical behavior in every application.

## Privacy and security requirements

- No privileged global keyboard-capture service.
- No raw `/dev/input/event*` access and no uinput injection.
- No network access, telemetry, or persistent typing history.
- Typed content is kept only in the short-lived in-memory session state required for detection.
- Clear session and Compose state on focus changes, navigation, shortcuts, cancellation, disable, and keymap changes.
- Do not claim arbitrary password fields can be detected reliably.
- Document each backend's actual visibility and limitations before enabling it.

## Implementation status

Implemented: shared English/Persian detection; backend-neutral typing and Compose state; X11/XInput2 event delivery; XKB translation using server-supplied modifier/group snapshots; key classification; focus and keymap-change handling; and a callback-driven foreground session loop.

Not implemented: a GNOME Wayland backend, IBus and Fcitx5 input-method integration, and typing suggestions on Wayland. Selected-text replacement uses clipboard + Shift+Insert and is only lightly tested across applications. Suggestion events currently produce a generic desktop notification only; the typed and converted text is not included. An in-app preview is not implemented yet.

See [SESSION.md](SESSION.md) for the event/session contract and [SECURITY.md](SECURITY.md) for the privacy boundary.

## Shared behavior and data

The Linux implementation uses the shared English and Persian word-frequency files in `../Resources/`. Layout conversion uses the active XKB keymap rather than a hard-coded US mapping.

## The `typefix-gui` settings window

`src/bin/typefix_gui.rs` (cargo feature `gui`, GTK 3) is the main way to configure TypeFix. It owns a `service::Service`, which runs the shortcut worker (and the optional suggestion worker) on their own threads with their own X11 connections, so a new shortcut can be applied without restarting. The shortcut recorder reads the pressed combination from GDK (key name from the first layout group, so it reads the same under the Persian layout), validates it with `shortcut::Shortcut::parse`, and falls back to the previous shortcut if the grab fails. Settings are written to `~/.config/typefix/config` (`config.rs`). The window uses a custom CSS provider with accent `#18B0B0` and separate light/dark palettes; "system" asks `gsettings` for the desktop's color scheme. The interface is available in English and Persian (right-to-left). Closing the window only hides it; the process keeps the application alive, a second launch presents the existing window, and a tray icon (`ksni`, StatusNotifierItem over D-Bus, icon sent as pixels) offers Open/Quit. The tray runs on its own thread and talks to the GTK thread through a channel.

CI (`linux-ui-preview.yml`) starts the window under Xvfb for the four theme/language combinations and publishes screenshots to the `ui-previews` branch for review.

## The `typefix` app

`src/bin/typefix.rs` is a foreground frontend (X11 or Wayland) with two parts:

- **Shortcut mode (default).** `hotkey.rs` passively grabs one configurable key combination (default `Ctrl+Alt+Space`, set with `--shortcut` or `~/.config/typefix/config`, parsed by `shortcut.rs`/`config.rs`). On a press it waits for the modifiers to be released, reads the PRIMARY selection (`arboard`), converts it with `convert.rs` (direction detected from the text, layout maps built from the active XKB groups: `us` or the first non-`ir` layout, and `ir`), puts the result on the CLIPBOARD only (taking over PRIMARY would make the application drop its selection and the paste would no longer replace it), sends one synthetic Shift+Insert through XTest, and restores the previous clipboard text.
- **Suggestion mode (`--suggest`, off by default).** Runs `X11SessionConnection::run_session_loop()` on a separate connection and emits only a generic, content-free warning through `notify-send` (falling back to a generic terminal warning). The notification never contains the typed word or its conversion. `--source en|fa` selects the direction; dictionaries are found via `--data-dir`, `TYPEFIX_DATA_DIR`, `../share/typefix` next to the binary (AppImage), `/usr/share/typefix`, or the repository's `Resources/`.

Selected and suggested text is processed in memory only. Suggestion notifications contain no typed content; see [SECURITY.md](SECURITY.md).

## Release artifacts

Pushing a tag such as `v0.5.3` (it must match the version in `Cargo.toml`, and `CHANGELOG.md` must have a `## [0.5.3]` section, whose text becomes the release notes) runs `.github/workflows/linux-release.yml`, which builds and attaches to the GitHub Release:

- `.AppImage` (x86_64, via linuxdeploy)
- `.deb` (cargo-deb)
- `.rpm` (cargo-generate-rpm)
- Arch `.pkg.tar.zst` (makepkg in an Arch container, from `packaging/arch/PKGBUILD`; a `typefix-debug` package is produced as well)
- `SHA256SUMS`

Releases v0.1.0 and later were built by this workflow. v0.1.0 did not detect typing on a real desktop (keys were only observed when no application window had focus); this is fixed in v0.1.1. The packages contain both `typefix` and `typefix-gui`; the AppImage bundles GTK through linuxdeploy-plugin-gtk. The Arch package (Wayland) and the .deb (X11, Ubuntu-based VM) have been run on real systems; the AppImage and .rpm have not. All formats are x86_64 only.

## Milestones

1. Shared detection core and backend-neutral typing-session state machine — implemented.
2. X11 connection, XI2 observation, XKB translation, Compose, focus/keymap lifecycle, and foreground session loop — implemented; Xvfb-tested.
3. Real KDE/X11 smoke testing — shortcut conversion verified by hand; key-repeat semantics and broader keymap/device validation pending.
4. Desktop suggestion UI with explicit lifecycle and privacy behavior — notification-based version, settings window and tray icon implemented.
5. Wayland conversion shortcut through XDG portals — implemented (KDE Plasma 6). GNOME Wayland and IBus/Fcitx5 for suggestions — planned.
6. Build and test Linux release formats, then add them to a tag release workflow — implemented (v0.1.0); install testing on real distributions pending.
