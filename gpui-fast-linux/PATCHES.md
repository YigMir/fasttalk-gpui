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
