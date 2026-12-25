# Vendored `gpui-fast-linux` Patches (Fast Talk Linux Compositor Blur & CSD)

1. `src/linux/wayland/window.rs`:
   - Added `blur_regions: Vec<Bounds<Pixels>>` and implemented `PlatformWindow::set_blur_regions`.
   - Updated `update_window` (cloning `state.blur_regions` and copying `state.client_corner_radii`
     before `add_blur_region` to keep borrows disjoint) so `ext-background-effect`
     (`org_kde_kwin_blur` fallback) honors selective `blur_regions` even on
     `WindowBackgroundAppearance::Transparent` HUD/overlay windows, calling
     `kde_blur.set_region(...)` cleanly before `commit()`.
2. `src/linux/x11/window.rs`:
   - Added `_KDE_NET_WM_BLUR_BEHIND_REGION` atom and implemented `PlatformWindow::set_blur_regions`
     to write/clear physical-pixel `CARDINAL` rectangles for selective compositor blur behind HUDs.
3. `src/linux/x11/window.rs` (Fast Talk stream A21):
   - `X11WindowStatePtr::update_accesskit_bounds()` gives AccessKit the window's bounds on the screen
     (the client window's root origin from TranslateCoordinates, its size, the frame insets), after
     `a11y_init`, after every move or resize in `set_bounds`, and from `a11y_update_window_bounds()`.
     Nothing called `a11y_update_window_bounds()`, so every AT-SPI screen extent equalled its window
     extent; ConfigureNotify's origin is relative to the window manager's frame unless synthetic.
`src/linux/x11/window.rs` (Fast Talk stream B11, commit 8d425a93e): a window with `is_resizable: false` publishes WM_NORMAL_HINTS with equal minimum and maximum size (its opening size), so a tiling window manager floats it; the X11 window ignored `is_resizable` before.
`src/linux/x11/window.rs` (Fast Talk stream B11, commit 533de2f14): `PlatformWindow::set_input_region` for `X11Window` through XShape (`SK::INPUT`, rectangles in physical pixels; an empty list takes no pointer input, `None` gives the whole window back), so the notch window's transparent area passes clicks to the window below.
`src/linux/x11/window.rs` (Fast Talk stream B11, commit 462ed649c): the window's WM_CLASS (instance and class) is the window's `app_id`, set before the window is mapped, so a window manager and a desktop file match the channel's app id.
`src/linux/x11/window.rs` (Fast Talk stream B11, commit f8e382c33): an override-redirect pop-up (`WindowKind::PopUp`) reports server-side decorations: no window manager frames it and it has no frame of its own to draw, so the window wrapper no longer paints a 20 px shadow and a border around the notch and the recorder pill under a compositor.
`src/linux/platform.rs` (Fast Talk stream B11, requested by card b11-5, carried by the integrator): `Platform::set_app_identity` keeps the identifier as the platform's default `app_id`, and `open_window` gives it to every window that names none, so X11 publishes it as WM_CLASS and Wayland as the xdg toplevel app id; the identifier was dropped before.
`src/linux/x11/client.rs` (Fast Talk stream B11, requested by card b11-5, carried by the integrator): `handle_event` closes the window on `DestroyNotify` for a window it still holds (the X server destroyed it behind GPUI, for example another client's `xdotool windowclose`), as the title bar's close does; a window GPUI destroyed itself is no longer registered, so it is not closed twice.
`src/linux/wayland/window.rs` (Fast Talk stream B11, requested by card b11-5, carried by the integrator): `PlatformWindow::request_decorations` on a layer-shell surface records `WindowDecorations::Server` whatever the compositor answers: a layer surface has no frame to draw, and a client-side frame made the window wrapper paint a 20 px shadow and a border around the notch and the recorder pill.
`src/linux/x11/window.rs` (Fast Talk stream B11, requested by card b11-6, carried by the integrator): the window's WM_SIZE_HINTS carry its requested origin as USPosition (user specified) when the origin is not zero, so a window manager places a window the app clamped into the work area where the app put it instead of where it likes (Settings opened partly off-screen on a 1024x768 X11 screen).
`src/linux/x11/window.rs` (Fast Talk stream B11, commit 786102d5c): an override-redirect pop-up (`WindowKind::PopUp`) opened with `focus: true` takes the X input focus when it is mapped (nothing else gives it the keyboard) and gives it back to the window that had it when it goes (b4 / b11-10 request; the live correction box).
`src/linux/x11/display.rs` (Fast Talk stream x11-wa, card w29a): `X11Display::visible_bounds` is the root window's `_NET_WORKAREA` entry for `_NET_CURRENT_DESKTOP` (else the first), read when the display is made, divided by the scale factor and clipped to the screen, so a window placed in the work area clears a panel at the screen's edge (the trait default is the whole screen); no property, a malformed one or an empty intersection give the whole screen as before.
`src/linux/x11/window.rs` (Fast Talk stream x11-wa, card w29a): an override-redirect pop-up (`WindowKind::PopUp`) is created at the origin it was asked for; the 2 px added to x (at CreateWindow, and again by the 0,0 correction) is for a window a window manager frames and moved the recorder HUD 2 px right of its centre.
`src/linux/x11/window.rs` (Fast Talk HiDPI X11 WM_SIZE_HINTS fix): extracted `compute_wm_size_hints` using scaled `bounds: Bounds<DevicePixels>` (both fixed non-resizable min/max sizes and `window_min_size.to_device_pixels(scale_factor)`), so non-resizable windows publish physical pixel dimensions on scaled X11 displays instead of logical dimensions.
`src/fast/x11_focus.rs`, `src/linux/x11/client.rs` (Fast Talk X11 grab focus fix): ignore `FocusIn`/`FocusOut` events with `NotifyMode::GRAB` or `NotifyMode::UNGRAB` (alongside `NotifyDetail::INFERIOR`) while continuing to honor `NotifyMode::NORMAL` and `NotifyMode::WHILE_GRABBED`, so passive `XGrabKey` global shortcuts do not deactivate the focused window and real focus changes during a grab (`SetInputFocus` -> `WHILE_GRABBED`) still update active state.
