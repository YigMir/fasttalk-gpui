# Fast Talk GPUI trees: upstream, local changes, checks

`YigMir/fasttalk-gpui` hosts the ten patched open-source GPUI and `gpui-macos` packages consumed by
`YigMir/fasttalk-windows-linux` via a pinned 40-character commit SHA in `third_party/gpui.lock`.
The older paths `desktop/vendor/` and `third_party/gpui/` appear in historical `PATCHES.md` entries.

How they are wired in `YigMir/fasttalk-windows-linux` (root `Cargo.toml`):

- `[patch.crates-io]` points `gpui-fast`, `gpui-fast-windows`, `gpui-fast-linux`, and `gpui-fast-wgpu`
  at this repository at the exact commit SHA pinned in `third_party/gpui.lock`.
- `gpui-macos`, `gpui-macos-base`, `gpui-macos-kit`, and `gpui-macos-component` are pinned git dependencies
  in `[workspace.dependencies]` at the same commit SHA. The other two kit crates are reached via relative paths.

The consumer gates in `fasttalk-windows-linux` are `cargo xtask single-gpui-check`, `vendor-patch-check`,
and `shader-validate` (`tools/xtask/src/checks_vendor.rs`). "No check" means no automated gate verifies that row.

## `third_party/gpui/gpui-fast-core` (package `gpui-fast`, lib `gpui`)

Upstream: `longbridge/gpui-fast` (`crates/gpui`) @ `793a29d`, `gpui-fast = 0.1.17`. Changes are listed in [PATCHES.md](gpui-fast-core/PATCHES.md).

| # | Change and why | What fails without it |
|---|---|---|
| 1 | Standalone manifest named like `gpui-fast 0.1.17`, `windows-manifest-provided-by-host` on by default, `gpui-pre-* =0.3.12` | `single-gpui-check` (exactly one `gpui-fast 0.1.17` in `Cargo.lock`, with no duplicate per target) |
| 2 | `BackdropBlur` primitive (128 bytes) in the scene, batches and replay, for glass surfaces | compile-time `assert!(size_of::<BackdropBlur>() == 128)` in `src/scene.rs`; the shader side is checked by `shader-validate` |
| 3 | `Window::paint_backdrop_blur`, `paint_drop_shadows_outside` (`inset == 2`), `set_blur_regions` | no check |
| 4 | `PlatformWindow::set_blur_regions` trait method (no-op default) | no check |
| 5 | Overlay splitting treats `BackdropBlur` like `Path`, so retained tiles sample the live backdrop | no check |
| 6 | Zed fonts mapped to Inter and Geist Mono; `perf` macro replaced by `#[test]`; test fonts read from `assets/fonts/` | `static-font-check` guards only the font files; the paths fail only at compile time (`include_bytes!`) |
| 7 | `Window::request_a11y_tree` / `release_a11y_tree` / `a11y_tree` / `perform_a11y_action` for the control channel | no check |
| 8 | `pop_access_scope` no longer `debug_assert`s with no scope open (debug builds panicked when a picker opened) | no check |
| 9 | `reuse_retained_prepaint` tolerates ranges that differ only in a11y ops (debug panic after a reader let go) | no check |
| 10 | The bundled-font `include_bytes!` paths climb one more folder after the move to `third_party/gpui/` | compile error in `src/svg_renderer.rs` |
| 11 | Pruned unbuilt upstream `benches/`, `docs/`, and `examples/` (keeping only `examples/image/exif-orientation-rotate-180.jpg`) | no check |
| 12 | Standalone extraction into `YigMir/fasttalk-gpui`: bundled test fonts moved to `assets/fonts/` (`../../assets/fonts/`) | compile error in `src/svg_renderer.rs` tests |
| 13 | `TabStopIndex::build` (`src/fast/tab_stop.rs`) keeps at most one active tab stop per `FocusId` (the last `tab_stop(true)` insertion, preserving an earlier stop when a `tab_stop(false)` follows), fixing Shift+Tab traps when two elements track one handle | `tab_stop::tests::duplicate_handle_is_one_tab_stop_in_both_directions`, `tab_stop::tests::non_stop_reinsertion_preserves_earlier_tab_stop` |

## `third_party/gpui/gpui-fast-linux` (lib `gpui_linux`)

Upstream: `Cargo.toml` gives `repository = "https://github.com/longbridge/gpui-fast"` and `version = "0.1.17"`. No commit is stated (see Open questions). Changes are listed in [PATCHES.md](gpui-fast-linux/PATCHES.md).

| Change and why | What fails without it |
|---|---|
| Wayland `set_blur_regions` via `ext-background-effect` / `org_kde_kwin_blur`, also on transparent HUD windows | no check |
| X11 `set_blur_regions` via `_KDE_NET_WM_BLUR_BEHIND_REGION` | no check |
| X11 `update_accesskit_bounds` gives AT-SPI the screen extents (A21) | no check |
| A non-resizable X11 window sets equal min and max size hints, so tiling window managers float it (B11) | no check |
| X11 `set_input_region` via XShape, so clicks pass through the notch's transparent area (B11) | no check |
| WM_CLASS is set from the window's `app_id` (B11) | no check |
| X11 override-redirect pop-ups report server-side decorations: no 20 px shadow or border (B11) | no check |
| `Platform::set_app_identity` becomes the default `app_id` of every window (b11-5) | no check |
| `DestroyNotify` from outside GPUI closes the window (b11-5) | no check |
| A Wayland layer-shell surface records `WindowDecorations::Server` (b11-5) | no check |
| USPosition size hint, so the window manager keeps the app's clamped origin (b11-6) | no check |
| A focused override-redirect pop-up takes the X input focus and gives it back afterwards (b11-10) | no check |
| `visible_bounds` reads `_NET_WORKAREA`, so windows clear panels (w29a) | no check |
| Pop-ups are created at their exact origin, without the 2 px window-manager offset (w29a) | no check |
| `compute_wm_size_hints` scales non-resizable `WM_NORMAL_HINTS` and `window_min_size` to physical device pixels on HiDPI X11 | `non_resizable_wm_normal_hints_use_scaled_physical_pixels` unit test |
| `x11_focus::should_ignore` ignores `FocusIn`/`FocusOut` with `NotifyMode::GRAB` or `UNGRAB` while honoring `NORMAL` and `WHILE_GRABBED` | `fast::x11_focus::tests` unit tests (`ignores_inferior_and_transient_grab_ungrab_modes`, `honors_normal_and_while_grabbed_focus_changes`) |

## `third_party/gpui/gpui-fast-wgpu` (lib `gpui_wgpu`)

Upstream: `longbridge/gpui-fast` (`crates/gpui_wgpu`) @ `793a29d`, `gpui-fast-wgpu = 0.1.17`. Changes are listed in [PATCHES.md](gpui-fast-wgpu/PATCHES.md).

| # | Change and why | What fails without it |
|---|---|---|
| 1 | Adapted to `wgpu =30.0.1`; examples and benches off; `naga` dev-dep | compile error |
| 1 | `FT_ALLOW_SOFTWARE_RENDERER=1` allows lavapipe (Xvfb), also on the recovery paths | `vendor-patch-check` (the string `FT_ALLOW_SOFTWARE_RENDERER` in `src/wgpu_context.rs`) |
| 2 | WGSL `BackdropBlur` and blit passes, `inset == 2u` outside shadows, offscreen `COPY_SRC` backdrop target, recursive blur detection in rounded clips | `shader-validate` (naga strict validation of 3 WGSL variants, plus `vs_/fs_backdrop_blur`); unit tests `*_shader_is_valid_wgsl` and `webgl_record_sizes_match_shader_word_strides` in `src/wgpu_renderer.rs`, which no make target or CI step runs |
| 3 | Test font fixtures moved to `assets/fonts/`; fixture path fixed; harness backdrop fields | the crate's tests fail to compile (no make target or CI step builds them) |
| 4 | `WGPU_BACKEND` honoured; GL tried before Vulkan when all adapters are CPU (lavapipe paints nothing); `report_cannot_draw` to stderr (A21) | no check |
| 5 | Test-font `include_bytes!` paths climb one more folder after the move | the crate's tests fail to compile (no make target or CI step builds them) |
| 6 | Pruned unbuilt `benches/` (`autobenches = false`) | no check |
| 7 | Standalone extraction into `YigMir/fasttalk-gpui`: test-font `include_bytes!` paths updated to `../../assets/fonts/` | compile error in `src/cosmic_text_system.rs` tests |

## `third_party/gpui/gpui-fast-windows` (lib `gpui_windows`)

Upstream: `gpui-fast` (`crates/gpui_windows`), `gpui-fast-windows = "0.1.17"`. `Cargo.toml` gives `repository = "https://github.com/longbridge/gpui-fast"`. No commit is stated (see Open questions). Changes are listed in [PATCHES.md](gpui-fast-windows/PATCHES.md).

| ID | Change and why | What fails without it |
|---|---|---|
| WIN-M0-01 | Standalone manifest, `windows-manifest-provided-by-host` (no duplicate `RT_MANIFEST`), `Win32_System_StationsAndDesktops` | `vendor-patch-check` (feature string in `Cargo.toml`) |
| WIN-M0-02 | HLSL embedded via `OUT_DIR` (the `cargo xwin` cross-compile works with no source paths on disk); DX11 `BackdropBlur` pipeline; outside shadows | `shader-validate` (HLSL entry points, `register(t4)`/`(t5)` and `BACKDROP_MAX_HALF_TAPS` must be present; checked as text only, not compiled) |
| WIN-M0-03 | `WS_POPUP \| WS_EX_NOACTIVATE` pop-ups that do not take focus; no synthetic `VK_MENU` in `activate()` | `vendor-patch-check` (`WS_EX_NOACTIVATE` present, `VK_MENU` absent in `src/window.rs`) |
| WIN-A22-01 | `set_input_region` (window region, or layered and transparent for an empty region), so clicks pass through the notch | no check |
| WIN-PDFX-01 | The save dialog offers the suggested name's extension as the first file type | no check |
| WIN-WL5-01 | Ignore `WM_CLOSE` on the hidden platform dispatcher window so external `WM_CLOSE` cannot destroy the UI wake handle | no check |

## `third_party/gpui/gpui-macos` (package `gpui-macos` 0.1.1)

Upstream: `Rhein-Industries/gpui-macos` @ `8e27a49` (`PATCHES.md`). `Cargo.toml` gives `repository = "https://github.com/Rhein-Industries/gpui-macos"` and `version = "0.1.1"`. Changes are listed in [PATCHES.md](gpui-macos/PATCHES.md).

| ID | Change and why | What fails without it |
|---|---|---|
| M1 | Runs on `gpui-fast =0.1.17` alone: `gpui-pre`, `gpui-pre-platform`, `gpui-pre-web`, `gpui-fast-web` and `gpui-pre-reqwest` removed; `cpal 0.15` removed from `gpui-component` (its `speech` feature is empty), so `ft-audio` owns the only `cpal` | `single-gpui-check` (forbidden in `Cargo.lock`: `gpui-pre-platform`, `-wgpu`, `-windows`, `-linux`, `-web` and `-macos`; also in the Windows and Linux target graphs: `gpui-pre`, `gpui-pre-macros`, `gpui-pre-apple` and `gpui-fast-web`; one `gpui-fast`); `vendor-patch-check` (its `gpui-pre` test reads only `gpui-macos/Cargo.toml`: it fails when `gpui-pre` occurs there and `gpui-pre-sum-tree` does not); the `cpal` part: no check |
| M2 | Inter / Geist Mono instead of Helvetica Neue / `.SystemUIFont`; `Theme::read_accessibility()` for Windows (registry, high contrast) and Linux (portal, env fallbacks) | `vendor-patch-check` (font strings in `src/input.rs`, `src/theme.rs`); accessibility reads: no check |
| M3 | `PlatformGlassHost` hook so `ft-glass` provides glass on Windows and Linux; underlay painted before children | test `parity_scenes_and_platform_glass_host_render_without_global_theme` in `crates/ft-glass/tests/glass_contract.rs` |
| M4 | `WindowStyle` and window/accessibility dependencies aligned for Windows and Linux | no check |
| M5 | API alignment with `gpui-fast 0.1.17` (removed `IntoElement` impls, keystroke/scroll APIs, test aliases and fixtures) | no gate |
| A12-01 | Text inputs report their value to UI Automation and AT-SPI (never for masked fields) | no check |
| A11-01 | Square glass layers without a host underlay use the theme's inset tone (the sidebar no longer vanishes) | no check |
| B7-10 | An empty input keeps one empty `TextRun`, so the AT-SPI Text interface exists from the first frame | no check |
| Trim | Pruned unbuilt upstream `docs/images/`, `examples/`, `scripts/`, `tools/`, `.github/`, nested `Cargo.lock`, and `rust-toolchain.toml` | no check |
| Select keyboard | Export `gpui_base::root`, set `"Select"`/`"Combobox"` key context and `Role::Group` on `choice_content`, capture `root::Tab`/`TabPrev` and `focus::Next`/`Previous` while open, and restore popup-window focus (`src/select.rs`, `vendor/gpui-base/src/lib.rs`) | `select::tests::shift_tab_leaves_select_backward_to_previous_control`, `select::tests::native_popup_select_navigates_commits_and_restores_owner_focus`, `select::tests::select_exposes_combobox_and_active_option_to_accessibility`, `select::tests::tab_in_open_select_inside_root_closes_popup_and_advances_owner_focus` |

CPU1-01 changes `vendor/gpui-base` and is listed under that package below.

## `third_party/gpui/gpui-macos/vendor/*` (five GPUI Kit crates)

Upstream: `longbridge/gpui-kit` @ `0bbd9870ce420af9feacbf948b21d3824d82dc0b`, version 0.7.1. Each `Cargo.toml` records this in
`[package.metadata.gpui-macos-fork]`, and so do [vendor/README.md](gpui-macos/vendor/README.md) and `gpui-macos/docs/upstream-inventory.json`
(`revision`). Each crate is renamed and versioned `0.7.1-macos.1` by gpui-macos upstream. The original library names are kept.

| Folder | Package | Lib |
|---|---|---|
| `gpui-base` | `gpui-macos-base` | `gpui_base` |
| `gpui-kit` | `gpui-macos-kit` | `gpui_kit` |
| `gpui-kit-assets` | `gpui-macos-assets` | `gpui_kit_assets` |
| `gpui-component` | `gpui-macos-component` | `gpui_component` |
| `gpui-component-macros` | `gpui-macos-component-macros` | `gpui_component_macros` |

Changes made by gpui-macos upstream (these came with the vendored copy; see [vendor/README.md](gpui-macos/vendor/README.md) and
[gpui-base/MACOS-PATCH.md](gpui-macos/vendor/gpui-base/MACOS-PATCH.md)). No xtask gate checks any of them.

- All five: manifests normalized to sibling path dependencies and fork names.
- `gpui-base`: disabled buttons report AccessKit's disabled flag; configurable secure-input mask character;
  repeatable popup content factories, presenters and explicit viewport bounds; popovers restore focus to their owner window.
  The unused `reqwest_client` dev-dependency is omitted.
- `gpui-kit-assets`: Rust Embed `debug-embed` on, so binaries embed their SVGs.
- `gpui-component-macros`: `src/crate_path.rs` recognises the renamed fork packages.

Changes made for the Windows and Linux app ([gpui-macos/PATCHES.md](gpui-macos/PATCHES.md)):

| Package | Change and why | What fails without it |
|---|---|---|
| `gpui-kit`, `gpui-base`, `gpui-component`, `gpui-kit-assets` | M1: manifests moved to `gpui-fast =0.1.17` and `gpui-pre-sum-tree =0.3.12`, `gpui-pre` removed | `single-gpui-check` |
| `gpui-component` | M1: optional `cpal 0.15.3` removed, the `speech` feature is empty (one `cpal 0.18`, owned by `ft-audio`) | no check |
| `gpui-component`, `gpui-base` | M5: redundant `IntoElement` impls removed; key bindings and scroll events use the `gpui-fast 0.1.17` APIs | no gate |
| `gpui-kit`, `gpui-kit-assets`, `gpui-base`, `gpui-component` | M5: test and bench `extern crate` aliases and asset fixtures | no gate |
| `gpui-base` | CPU1-01: the caret rests after ten flips (5 s), because each flip repainted the window | no check (the `blink_cursor.rs` tests cover pause and stop, not the rest) |
| `gpui-component-macros` | none | n/a |

## Is gpui-macos needed?

Yes. Both the Linux and the Windows build of `ft-app` need it, so removing it is not proposed. The name says macOS, but the package is the
widget kit the app's screens are built from: `ft-ui` (the screens), `ft-glass` and `ft-app` depend on it in plain `[dependencies]`, with no target gate.

```
$ cargo tree --locked -i gpui-macos --target x86_64-unknown-linux-gnu -p ft-app -e normal
gpui-macos v0.1.1 (.../third_party/gpui/gpui-macos)
├── ft-app v0.1.0 (.../crates/ft-app)
├── ft-glass v0.1.0 (.../crates/ft-glass)
│   ├── ft-app v0.1.0 (.../crates/ft-app)
│   └── ft-ui v0.1.0 (.../crates/ft-ui)
│       └── ft-app v0.1.0 (.../crates/ft-app)
└── ft-ui v0.1.0 (.../crates/ft-ui) (*)
$ cargo tree --locked -i gpui-macos --target x86_64-pc-windows-msvc -p ft-app -e normal
(identical: ft-app, ft-glass, ft-ui)
$ git grep -l -E '\b(gpui_macos|gpui_component|gpui_kit|gpui_base)\b' -- crates | cut -d/ -f2 | sort | uniq -c
     11 ft-app
      7 ft-glass
     70 ft-ui
$ grep -n -E 'gpui-macos' crates/*/Cargo.toml
crates/ft-app/Cargo.toml:76:gpui-macos = { workspace = true }
crates/ft-glass/Cargo.toml:41:gpui-macos.workspace = true
crates/ft-ui/Cargo.toml:24:gpui-macos.workspace = true
crates/ft-ui/Cargo.toml:25-27: gpui-macos-base, gpui-macos-component, gpui-macos-kit (workspace = true)
(plus test-support features in ft-glass:31, ft-ui:12 and the ft-ui gpui-macos-kit dev-dependency, line 40)
```

## Open questions

- `gpui-fast-linux`: no file gives its upstream commit or crate path (`PATCHES.md` has no baseline line). Is it `793a29d`, like core and wgpu?
- `gpui-fast-windows`: `PATCHES.md` names `crates/gpui_windows` and `0.1.17` but no commit. Is it `793a29d`?
- `gpui-macos`: only the short hash `8e27a49` is recorded. The full commit is not in the files. Is the tree identical to crates.io `gpui-macos 0.1.1` apart from the patches?
- `gpui-macos` M4: `PATCHES.md` does not say which dependencies or `WindowStyle` fields were changed.
- `gpui-fast-windows/PATCHES.md` names the old monorepo path `desktop/vendor/gpui-fast-windows` in the paragraph under its heading. Should it be updated?
