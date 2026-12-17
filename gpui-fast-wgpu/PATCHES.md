# Vendored `gpui-fast-wgpu` Patches (Fast Talk Software Renderer & Backdrop Blur WGSL)

Upstream baseline: `longbridge/gpui-fast` (`crates/gpui_wgpu`) @ `793a29d` (`gpui-fast-wgpu = 0.1.17`)

1. `Cargo.toml`, `src/wgpu_context.rs`, `src/wgpu_renderer.rs`:
   - Adapted for released `wgpu = "=30.0.1"` (`default_queue` removal, `TextureFormat::is_srgb`),
     disabled excluded examples/benches (`autoexamples = false`, `autobenches = false`), and added
     `[dev-dependencies] naga`.
   - Honored `FT_ALLOW_SOFTWARE_RENDERER=1` inside `WgpuContext::new_with_options` so Xvfb + Mesa
     `lavapipe` works even across `new_rejecting_software` recovery paths.
2. `src/shaders.wgsl`, `src/shaders_storage.wgsl`, `src/shaders_webgl.wgsl`, `src/fast/rounded_clip.rs`,
   `src/fast/frame.rs`, `src/wgpu_renderer.rs`:
   - Added `Shadow::inset == 2u` outside cutout shadow branch.
   - Added `BackdropBlur` (128B) WGSL struct, storage & WebGL decoders (`32` u32 words),
     `vs_backdrop_blur` / `fs_backdrop_blur`, `vs_blit` / `fs_blit`, and offscreen `COPY_SRC`
     backdrop target + snapshot textures in both `fast::frame` and fallback `record_frame` paths
     so swapchain surfaces never require `COPY_SRC`/`COPY_DST`.
   - Checked `BackdropBlur` presence recursively across `FastRoundedClip` `LayerFrame` child scenes
     (`scene_has_backdrop_blurs_inner` and `scenes.iter().any(...)`) so intra-window glass renders
     inside rounded/clipped shells.
3. `src/cosmic_text_system.rs`, `src/fast/layers/{tests.rs,rounded_clip_texture_tests.rs}`:
   - Pointed unit-test font fixtures to the repository's bundled `assets/fonts/` (`Inter` / `Geist Mono`),
     fixed `rounded_clip_fixtures.rs` path, and initialized `Harness::target()` backdrop fields.
4. `src/wgpu_context.rs`, `src/wgpu_renderer.rs` (Fast Talk stream A21):
   - `WgpuContext::instance` takes its backends from `WGPU_BACKEND` when it is set (`Backends::with_env`),
     else Vulkan and GL as before.
   - `select_adapter_and_device`: when every adapter is a CPU adapter and one is GL, GL is tried before
     Vulkan: lavapipe's Vulkan in Mesa 22.3 and 23.2 configures the surface and then paints nothing
     (Ubuntu 22.04, Debian 12), while llvmpipe's GL paints. The headless path keeps `sort_adapters`'
     order. The choice is logged at info level.
   - When a window's first context cannot be made (no surface, in `WgpuRenderer::new`; no adapter that
     can configure it, in `WgpuContext::new`), `report_cannot_draw` writes why to stderr, since no
     logger may exist yet; device-loss recovery only logs.
5. `src/cosmic_text_system.rs` (repository split, 2026-11-30): the four test-font `include_bytes!` paths climb one
   more folder (`../../../../assets/fonts/`), because the tree moved from the monorepo's `desktop/vendor/` to
   `third_party/gpui/`.
6. Pruned unbuilt `benches/` (`benches/layout_line.rs`, whose Zed font paths were never vendored; `autobenches = false`).
7. `src/cosmic_text_system.rs` (standalone extraction into `YigMir/fasttalk-gpui`, 2026-12-17): updated test-font
   `include_bytes!` paths to `../../assets/fonts/` using the minimal OFL test fonts stored in this repository.
