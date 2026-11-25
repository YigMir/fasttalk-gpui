# Vendored `gpui-fast-core` Patches (Fast Talk Backdrop & Shadow Cutout)

Upstream baseline: `longbridge/gpui-fast` (`crates/gpui`) @ `793a29d` (`gpui-fast = 0.1.17`)

1. `Cargo.toml`: Standalone manifest matching `gpui-fast = 0.1.17` naming (`[lib] name = "gpui"`),
   `autoexamples = false`, `autobenches = false`, `windows-manifest-provided-by-host` enabled in
   defaults, and `gpui-pre-* = "=0.3.12"` crates.io deps.
2. `src/scene.rs`, `src/fast/scene.rs`, `src/fast/composition.rs`:
   - Added `BackdropBlur` (128 bytes, compile-time size-asserted alongside 112-byte `Shadow`),
     documented `BackdropBlurEffect` fields for `#![warn(missing_docs)]`, `Primitive::BackdropBlur`,
     `PrimitiveKind::BackdropBlur`, `PrimitiveBatch::BackdropBlurs`, and `Scene::backdrop_blurs`
     sorting/replay.
3. `src/window.rs`:
   - Added `Window::paint_backdrop_blur`, `Window::paint_drop_shadows_outside` (`Shadow::inset == 2`),
     and `Window::set_blur_regions`.
4. `src/platform.rs`:
   - Added `PlatformWindow::set_blur_regions(&self, _regions: &[Bounds<Pixels>])`.
5. `src/fast/layers/overlay.rs`:
   - Included `Primitive::BackdropBlur(_)` alongside `Primitive::Path(_)` in overlay splitting so
     retained layer tiles sample live backdrop contents underneath glass surfaces.
6. `src/style.rs`, `src/svg_renderer.rs`, `src/text_system.rs`:
   - Replaced workspace-only `util_macros::perf` with `#[test]`, mapped `.ZedSans`/`.ZedMono`
     fallbacks to `"Inter"`/`"Geist Mono"`, and pointed `svg_renderer` bundled font helpers and
     tests to `desktop/assets/fonts/` (`Inter-Regular.ttf`, `Newsreader-Regular.ttf`,
     `GeistMono-Regular.ttf`).
7. `src/window.rs`: Added `Window::request_a11y_tree`, `Window::a11y_tree` and `Window::perform_a11y_action` (Fast Talk's control channel asks for the AccessKit tree per command, reads the last update and performs an action through `handle_a11y_action`, which stays `pub(crate)`).
