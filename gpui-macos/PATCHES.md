# Vendored `gpui-macos` Patches (Fast Talk Windows & Linux Port)

Upstream baseline: `Rhein-Industries/gpui-macos` @ `8e27a49` (2026)

1. **M1 — `gpui-fast` Unconditional Engine Wiring & `gpui-pre` Removal**
   - `Cargo.toml`, `vendor/gpui-{kit,base,component,kit-assets}/Cargo.toml`, and `src/lib.rs`:
     removed `[workspace]` / `[profile.*]`, stripped legacy `gpui-pre` / `gpui-pre-platform` /
     `gpui-pre-web` / `gpui-fast-web` / `gpui-pre-reqwest`, wired `gpui-fast = "=0.1.17"`,
     `gpui-fast-platform = "=0.1.17"`, `gpui-fast-macros = "=0.1.17"` with
     `windows-manifest-provided-by-host`, reconciled `gpui-pre-sum-tree` to `=0.3.12`, and
     stripped unused optional `cpal 0.15.3` / `speech` deps from `gpui-component` so `ft-audio`
     owns the sole `cpal 0.18` (`links = "alsa"`) resolution cleanly.

2. **M2 — Portable Typography & Windows/Linux Accessibility Reads**
   - `src/input.rs`: replaced `"Helvetica Neue"` masked-input font with `"Inter"`.
   - `src/theme.rs`: replaced `".SystemUIFont"` / platform mono defaults with `"Inter"` and
     `"Geist Mono"`, and implemented `Theme::read_accessibility()` for Windows
     (`EnableTransparency` registry + `SPI_GETHIGHCONTRAST`) and Linux (`ashpd` portal with bounded
     timeout + `FT_REDUCE_TRANSPARENCY` / `FT_HIGH_CONTRAST` / `GTK_THEME` fallbacks).

3. **M3 — Pluggable `PlatformGlassHost` Hook**
   - `src/native.rs` & `src/native/panel.rs`: added `PlatformGlassHost`, `PlatformGlassPopup`, and
     `set_platform_glass_host(...)` so `ft-glass` handles `glass_available`, `is_glass_popup`,
     `NativeGlass` underlays, and `install_glass_popup` / `GlassPanel` on Windows and Linux while
     preserving headless test defaults when no host is registered.
   - `NativeGlass::render` stores `children` on `NativeGlass` and emits the underlay `canvas(...)`
     before children so non-macOS frosted underlays paint underneath toolbar/sidebar icons.

4. **M4 — Theme & Glass Root Cooperation**
   - `src/window.rs` & `Cargo.toml`: aligned `WindowStyle` and OS accessibility/window feature
     dependencies for Windows and Linux compositing.

5. **M5 — `gpui-fast 0.1.17` API & All-Target Test Alignment**
   - Removed 15 redundant `impl IntoElement` (`type Element = Self`) blocks in `gpui-component` and
     `Scrollbar` test `Probe` in `gpui-base/src/scrollbar.rs`.
   - Updated `.secondary(cx)`, `Modifiers::secondary_key(cx)`, `Keystroke::parse_with_os`,
     `.unparse(HOST_OS)`, `ScrollEvent` (`PlatformInput::Scroll` + `..Default::default()`), and
     static `cmd-`/`ctrl-` `KeyBinding::new` splits (`gpui-base`, `gpui-component`,
     `examples/gallery/app.rs`).
   - Updated integration test/bench `extern crate` aliases and inline/relative asset fixtures in
     `gpui-macos/tests`, `gpui-kit/tests`, `gpui-kit-assets/tests`, `gpui-base`, and
     `gpui-component` so `cargo check --workspace --all-targets` builds cleanly.
6. **A12-01 — Text inputs report their value to the accessibility tree** (`src/input.rs`): `input()` and `textarea()` report their text as the accessible value (`aria_value` for UI Automation, `TextRun` children for AT-SPI) while the tree is read, never for a masked field; A12, commit 06196e9b8. Why: UI Automation's ValuePattern and AT-SPI text read nothing from the search, note and sheet fields, so a screen reader and the test harness could not see what was typed.
7. **A11-01 — A square glass layer without a host glass underlay takes the theme's inset tone** (`src/native.rs`): `NativeGlass` fills a layer whose corner radius is at most 1 px (the sidebar, `chrome::sidebar`) with `cx.macos().inset` instead of `glass_fill()` when no host glass is available; `PlatformGlassHost::paint_glass_underlay` carries a function-level `#[allow(clippy::too_many_arguments)]` (the base code is at 8 of 7); A11, commit b874e7da7. Why: the 0.745-alpha glass fill is the same white as the detail pane, so on a desktop without a blur the sidebar vanished into it, while the Mac's sidebar measures a different tone from its detail pane.
8. **CPU1-01 — A focused text input rests its caret after five seconds** (`vendor/gpui-base/src/input/base/blink_cursor.rs`): `BlinkCursor` counts its flips and, after ten (five seconds), leaves the caret shown and schedules nothing; a start (focus, window activation) or a pause (a keystroke) blinks it again. Every flip repaints the whole window, and where it is software rendered (Xvfb + llvmpipe) one repaint cost about 180 ms of CPU, so the setup window's practice step (a focused field) used 47% of a core at rest. Windows' caret timeout is five seconds, GTK's ten.
9. **B7-10 — An empty text input keeps one empty text run** (`src/input.rs`): `expose_text` pushes one empty `TextRun` child for an empty field, so the field has its AT-SPI Text interface from the first frame; b7-10. Why: AccessKit gives a field the Text interface only while it has a run, an empty field had none, and a reader that holds its objects between reads (the harness's `expect`, a screen reader) cached the empty field's interfaces and never saw the text typed into it ("hello" typed, the Text interface of the node absent, the same node read by a fresh process "hello"). Windows' UI Automation value was set for the empty field already.
10. **Vendor trim** — Pruned unbuilt upstream `docs/images/` (~5.2 MiB gallery screenshots), `examples/`, `scripts/`, `tools/`, `.github/`, standalone `Cargo.lock`, and standalone `rust-toolchain.toml` (keeping `docs/*.json`, `docs/upstream-component-exports.rs`, `licenses/`, and crate sources/tests intact).
11. **Select keyboard navigation and popup-window focus** (`src/select.rs`, `vendor/gpui-base/src/lib.rs`): exported `gpui_base::root` so popups and menus can handle `root::Tab`/`root::TabPrev`; set the `"Select"`/`"Combobox"` key context and `Role::Group` (with label) on `choice_content`, captured `root::Tab`/`TabPrev` and `focus::Next`/`Previous` in `choice_keys` while open so Tab/Shift+Tab closes both separate `GlassPanel` popup windows and inline popups and advances owner focus; kept owner focus on the trigger when opening a separate popup window and removed the popup window on close (detected by comparing `owner_window` handles, not `is_glass_popup`) so owner focus and pending Tab/Shift+Tab restore cleanly.
