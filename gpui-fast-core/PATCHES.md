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
     tests to the repository's `assets/fonts/` (`Inter-Regular.ttf`, `Newsreader-Regular.ttf`,
     `GeistMono-Regular.ttf`).
7. `src/window.rs`: Added `Window::request_a11y_tree`, `Window::release_a11y_tree`, `Window::a11y_tree` and `Window::perform_a11y_action` (Fast Talk's control channel asks for the AccessKit tree per command, reads the last update, performs an action through `handle_a11y_action`, which stays `pub(crate)`, and turns the tree off again when `request_a11y_tree` found it off, so no frame builds a tree once the command is done).
8. `src/app/entity_map.rs` (Fast Talk, requested by cards b7-w1, b6-w1 and b6-w2, carried by the integrator): `pop_access_scope` no longer `debug_assert`s when no scope is open. A nested `Window::draw` (a deferred prepaint, as a picker menu opens) clears the access scopes of the draw around it, so the matching pop found none and a debug build panicked at every picker; a build without debug assertions already returned the empty set, which is all that remains.
9. `src/fast/retained.rs` (Fast Talk, card a1-8 of wave 18): `reuse_retained_prepaint` no longer `debug_assert`s that a reused prepaint range comes out the same length when the only difference is the log of accessibility ops. With accessibility off, `fast::a11y::reuse_prepaint` copies no ops, so a range that held ops while it was on (a screen reader or `fasttalk-ctl snapshot` that has let go; seen at `ShortcutRecorderField` and `DetailPlaybackBar`) is shorter by exactly those ops, the nested records are dropped and rebuilt, and a debug build panicked. Any other difference still asserts; release builds were never affected.
10. `src/svg_renderer.rs` (repository split, 2026-11-30): the two bundled-font `include_bytes!` paths climb one
    more folder (`../../../../assets/fonts/`), because the tree moved from the monorepo's `desktop/vendor/` to
    `third_party/gpui/`.
11. Pruned unbuilt upstream `benches/`, `docs/`, and `examples/` (keeping only the 378-byte test fixture
    `examples/image/exif-orientation-rotate-180.jpg` referenced by `src/platform.rs`), removing ~5.0 MiB of
    uncompiled examples and demo assets (`autoexamples = false`, `autobenches = false`).
12. `src/svg_renderer.rs` (standalone extraction into `YigMir/fasttalk-gpui`, 2026-12-17): updated bundled-font
    test `include_bytes!` paths to `../../assets/fonts/` using the minimal OFL test fonts stored in this repository.
13. `src/fast/tab_stop.rs`: `TabStopIndex::build` clears `tab_stop` on any earlier tab-stop insertion of the same
    `FocusId` only when the later insertion is itself a tab stop, so a focus handle tracked by both an outer semantic
    control (such as `Select`'s `Role::ComboBox`) and an inner key wrapper produces one tab stop without losing it to
    a later `tab_stop(false)` tracking and never traps Shift+Tab.
