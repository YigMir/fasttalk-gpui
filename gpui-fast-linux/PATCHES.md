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
3. `src/linux/xdg_desktop_portal.rs` (Fast Talk stream A21):
   - `listen()` builds its `Settings` proxy on a session connection of its own
     (`ashpd::zbus::Connection::session()` + `Settings::with_connection`) instead of ashpd's
     process-wide connection. zbus binds a connection to Tokio's executor when it is made inside a
     Tokio runtime; when Fast Talk's GlobalShortcuts backend (inside the app's runtime) makes the
     shared one first, the proxy's property cache was spawned on Tokio from this GPUI thread and the
     app panicked at start on KDE ("there is no reactor running", exit 101).
