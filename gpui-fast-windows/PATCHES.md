# `gpui-fast-windows` Vendor Patches (Fast Talk M0)

Vendored from upstream `gpui-fast` (`crates/gpui_windows`) into `desktop/vendor/gpui-fast-windows` as package `gpui-fast-windows = "0.1.17"` (`[lib] name = "gpui_windows"`).

## Patches Applied

1. **WIN-M0-01 — Standalone Package & Host-Provided Manifest (Option A)** (`Cargo.toml`):
   - Converted workspace crate inheritance into standalone `gpui-fast-windows = "0.1.17"`, pinning `gpui = { package = "gpui-fast", version = "^0.1.17", default-features = false, features = ["windows-manifest-provided-by-host"] }` and adding `"Win32_System_StationsAndDesktops"` to `windows` features (`src/platform.rs` desktop-station check).
   - Preserved `gpui-pre-* = "=0.3.12"` collection/scheduler/util dependencies matching `gpui-fast = 0.1.17` with zero `gpui-pre` engine dependency and zero duplicate `RT_MANIFEST`.

2. **WIN-M0-02 — Cross-Compile & Embedded HLSL Pipeline + BackdropBlur Shader** (`build.rs`, `src/shaders.hlsl`, `src/fast/rounded_clip_shader_build.rs`, `src/directx_renderer.rs`, `src/fast/{frame.rs,draw_state.rs,partial.rs,rounded_clip.rs,layers/raster.rs,layers/tests.rs}`):
   - Guarded `build.rs` with `CARGO_CFG_TARGET_OS` and generated `rounded_clip_shaders.hlsl` into `$OUT_DIR` whenever targeting Windows, adding `"backdrop_blur"` to both the FXC release module list and `rounded_clip_shader_build.rs`.
   - Replaced runtime `D3DCompileFromFile(CARGO_MANIFEST_DIR/...)` with `D3DCompile` over `include_bytes!(concat!(env!("OUT_DIR"), "/rounded_clip_shaders.hlsl"))` whenever `#[cfg(not(gpui_fxc_shaders))]`, enabling Linux `cargo xwin` release/debug cross-compilations and standalone Windows execution without source paths on disk.
   - Added `BackdropBlur` DX11 pipeline (`ShaderModule::BackdropBlur`), `Shadow::inset == 2u` outside drop-shadow cutout, `backdrop_texture`/`backdrop_srv` (`CopyResource` snapshot bound cleanly to `t4`/`t5` and unbound after draw), `DrawState::set_sampler`, `Key::new(9)` partial-damage signature tracking, and updated `layers/tests.rs` `rounded_clip_fixtures.rs` path.

3. **WIN-M0-03 — Non-Activating `PopUp` Windows & Safe `activate()`** (`src/window.rs`):
   - Applied `WS_POPUP | WS_EX_NOACTIVATE` for `WindowKind::PopUp` when `!params.focus` so glass popovers, panel tooltips, and overlays appear without stealing focus from the user's active target app.
   - Removed synthetic `SendInput(VK_MENU)` keyboard keystroke injection from `activate()` and relied cleanly on `AllowSetForegroundWindow(ASFW_ANY)` + `SetForegroundWindow`.
4. **WIN-A22-01 — `PlatformWindow::set_input_region` (pointer input only inside a region)** (`src/window.rs`; commits 831d161f0, 1d125276b): `Some(rects)` sets a window region (`SetWindowRgn`, union of the rectangles, logical px times the scale factor, offset by the client origin), so a click outside it reaches the window below, including another program's; `Some(&[])` sets `WS_EX_LAYERED | WS_EX_TRANSPARENT` (opaque alpha) and clears the region, because an empty window region would clip everything the window draws and UI Automation's point lookup ignores window regions but skips layered+transparent windows; `None` clears both. Why: the notch's 760x180 transparent window took every click outside the pill (Fast Talk's own library under it, Notepad under it). The default trait method of gpui-fast-core stays a no-op elsewhere.
