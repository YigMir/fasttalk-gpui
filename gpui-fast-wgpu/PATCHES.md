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
   - Pointed unit-test font fixtures to bundled `desktop/assets/fonts/` (`Inter` / `Geist Mono`),
     fixed `rounded_clip_fixtures.rs` path, and initialized `Harness::target()` backdrop fields.
