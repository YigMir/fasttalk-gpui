# fasttalk-gpui

Pinned Apache-2.0 / MIT fork of [`longbridge/gpui-fast`](https://github.com/longbridge/gpui-fast) (`0.1.17`) and [`Rhein-Industries/gpui-macos`](https://github.com/Rhein-Industries/gpui-macos) (`0.1.1` / `0.7.1-macos.1`) maintained for the Fast Talk Windows and Linux desktop application.

## Packages

| Directory | Cargo package | Upstream | License |
|---|---|---|---|
| `gpui-fast-core/` | `gpui-fast` (`lib gpui`) `0.1.17` | `longbridge/gpui-fast` (`crates/gpui`) | Apache-2.0 |
| `gpui-fast-linux/` | `gpui-fast-linux` `0.1.17` | `longbridge/gpui-fast` (`crates/gpui_linux`) | Apache-2.0 |
| `gpui-fast-wgpu/` | `gpui-fast-wgpu` `0.1.17` | `longbridge/gpui-fast` (`crates/gpui_wgpu`) | Apache-2.0 |
| `gpui-fast-windows/` | `gpui-fast-windows` `0.1.17` | `longbridge/gpui-fast` (`crates/gpui_windows`) | Apache-2.0 |
| `gpui-macos/` | `gpui-macos` `0.1.1` | `Rhein-Industries/gpui-macos` | MIT AND Apache-2.0 |
| `gpui-macos/vendor/gpui-base/` | `gpui-macos-base` `0.7.1-macos.1` | `longbridge/gpui-kit` via `gpui-macos` | Apache-2.0 |
| `gpui-macos/vendor/gpui-kit/` | `gpui-macos-kit` `0.7.1-macos.1` | `longbridge/gpui-kit` via `gpui-macos` | Apache-2.0 |
| `gpui-macos/vendor/gpui-kit-assets/` | `gpui-macos-assets` `0.7.1-macos.1` | `longbridge/gpui-kit` via `gpui-macos` | Apache-2.0 AND ISC AND MIT |
| `gpui-macos/vendor/gpui-component/` | `gpui-macos-component` `0.7.1-macos.1` | `longbridge/gpui-kit` via `gpui-macos` | Apache-2.0 |
| `gpui-macos/vendor/gpui-component-macros/` | `gpui-macos-component-macros` `0.7.1-macos.1` | `longbridge/gpui-kit` via `gpui-macos` | Apache-2.0 |

`assets/fonts/` holds minimal SIL OFL 1.1 test fonts (`Inter-Regular.ttf`, `Newsreader-Regular.ttf`, `GeistMono-Regular.ttf`, `GeistMono-Medium.ttf`) and `LICENSES.txt` for standalone crate unit tests.

## Patch Inventory & Provenance

- [UPSTREAM.md](UPSTREAM.md) lists upstream baselines and every local patch across all five trees.
- Each tree carries its own `PATCHES.md`:
  - [gpui-fast-core/PATCHES.md](gpui-fast-core/PATCHES.md)
  - [gpui-fast-linux/PATCHES.md](gpui-fast-linux/PATCHES.md)
  - [gpui-fast-wgpu/PATCHES.md](gpui-fast-wgpu/PATCHES.md)
  - [gpui-fast-windows/PATCHES.md](gpui-fast-windows/PATCHES.md)
  - [gpui-macos/PATCHES.md](gpui-macos/PATCHES.md)

## Usage

Consumers pin this repository by exact 40-character commit SHA (never a floating branch):

```toml
[patch.crates-io]
gpui-fast = { git = "https://github.com/YigMir/fasttalk-gpui.git", rev = "<commit-sha>" }
gpui-fast-windows = { git = "https://github.com/YigMir/fasttalk-gpui.git", rev = "<commit-sha>" }
gpui-fast-linux = { git = "https://github.com/YigMir/fasttalk-gpui.git", rev = "<commit-sha>" }
gpui-fast-wgpu = { git = "https://github.com/YigMir/fasttalk-gpui.git", rev = "<commit-sha>" }
```

## Verification

```bash
cargo check --workspace
```
